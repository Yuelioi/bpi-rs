use std::{fs, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::contract::ProbeResult;
use crate::endpoint_contract::{ApiRisk, EndpointContract};
use crate::flow::ProbeFlow;
use crate::{BpiError, BpiResult};

pub const SANITIZED_MID: u64 = 1_000_001;
// 已提交的两类账号样本保留不同的虚构编号，便于验证账号隔离。
const SANITIZED_VIP_MID: u64 = 1_000_002;
pub const SANITIZED_USER: &str = "sanitized-user";
pub const REDACTED: &str = "<redacted>";
pub const SANITIZED_AVATAR_URL: &str = "https://example.invalid/avatar.png";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizeFinding {
    pub path: String,
    pub reason: String,
}

/// 命令行审计与 promote 都要求可验证的契约。禁止把缺失的风险等级当作公开读取。
pub fn read_contract_risk(path: &Path) -> BpiResult<ApiRisk> {
    let bytes = fs::read(path).map_err(|err| {
        BpiError::parse(format!("无法读取契约 {} ({})", path.display(), err.kind()))
    })?;
    parse_contract_risk(&bytes).map_err(|_| {
        BpiError::parse(format!(
            "契约或风险等级无效，无法脱敏检查 {}",
            path.display()
        ))
    })
}

fn parse_contract_risk(bytes: &[u8]) -> BpiResult<ApiRisk> {
    #[derive(Deserialize)]
    struct Metadata {
        risk: ApiRisk,
        steps: Option<serde::de::IgnoredAny>,
    }
    let metadata: Metadata = serde_json::from_slice(bytes)?;
    if metadata.steps.is_some() {
        ProbeFlow::from_slice(bytes)?;
    } else {
        EndpointContract::from_slice(bytes)?;
    }
    Ok(metadata.risk)
}

/// 在完成模型校验、分页和流程变量提取后生成输出副本，不改变运行中的数据。
pub fn for_output(result: &ProbeResult, risk: ApiRisk) -> BpiResult<ProbeResult> {
    let mut output = result.sanitized();
    let mut query = serde_json::to_value(&output.request.query)?;
    sanitize_value(&mut query, Some(risk));
    output.request.query = serde_json::from_value(query)?;
    if let Some(body) = &mut output.request.body {
        sanitize_value(body, Some(risk));
    }
    if risk == ApiRisk::LoginSession
        && let Some(link) = output.response.body.pointer_mut("/data/url")
        && link.is_string()
    {
        *link = Value::from(REDACTED);
    }
    sanitize_value(&mut output.response.body, Some(risk));
    if !audit_value(&output.response.body, Some(risk)).is_empty() {
        return Err(BpiError::unsupported_response(
            "响应中仍有敏感字段，已停止输出",
        ));
    }
    Ok(output)
}

pub fn sanitize_value(value: &mut Value, risk: Option<ApiRisk>) {
    sanitize_at_path(value, "", risk);
}

pub fn audit_value(value: &Value, risk: Option<ApiRisk>) -> Vec<SanitizeFinding> {
    let mut findings = Vec::new();
    if risk.is_none() {
        findings.push(SanitizeFinding {
            path: "$".into(),
            reason: "缺少契约风险等级".into(),
        });
    }
    audit_at_path(value, "", risk, &mut findings);
    findings
}

fn sanitize_at_path(value: &mut Value, path: &str, risk: Option<ApiRisk>) {
    match value {
        Value::Object(map) => {
            let label = name_is_label(path, map);
            for (key, child) in map.iter_mut() {
                if let Some(replacement) = replacement_for(path, key, child, risk, label) {
                    *child = replacement;
                } else {
                    sanitize_at_path(child, &child_path(path, key), risk);
                }
            }
        }
        Value::Array(items) => {
            let item_path = format!("{path}[]");
            for item in items {
                sanitize_at_path(item, &item_path, risk);
            }
        }
        _ => {}
    }
}

fn audit_at_path(
    value: &Value,
    path: &str,
    risk: Option<ApiRisk>,
    findings: &mut Vec<SanitizeFinding>,
) {
    match value {
        Value::Object(map) => {
            let label = name_is_label(path, map);
            for (key, child) in map {
                let child_path = child_path(path, key);
                if replacement_for(path, key, child, risk, label).is_some() {
                    findings.push(SanitizeFinding {
                        path: child_path.clone(),
                        reason: "认证或账号标识字段未脱敏".into(),
                    });
                }
                audit_at_path(child, &child_path, risk, findings);
            }
        }
        Value::Array(items) => {
            let item_path = format!("{path}[]");
            for item in items {
                audit_at_path(item, &item_path, risk, findings);
            }
        }
        _ => audit_scalar_value(value, path, findings),
    }
}

// name 也用于分区、标签、勋章和专栏文集。只排除已知标签位置，不能按整个对象跳过审计。
fn name_is_label(path: &str, object: &Map<String, Value>) -> bool {
    path.ends_with(".categories[]")
        || path.ends_with(".category")
        || path.ends_with(".tags[]")
        || path.ends_with(".nameplate")
        || path.ends_with(".pendant")
        || path == "$.data.tab[]"
        || (path == "$.data[]" && object.contains_key("tagid") && object.contains_key("count"))
        || (path.ends_with(".list") && object.contains_key("id") && object.contains_key("summary"))
}

// 用同一套决策生成占位值和检查存量样本，保留原接口中的数字、数字字符串和无值状态。
fn replacement_for(
    path: &str,
    key: &str,
    value: &Value,
    risk: Option<ApiRisk>,
    label: bool,
) -> Option<Value> {
    if value.is_null() || value.as_str() == Some("") {
        return None;
    }
    let normalized = normalize_key(key);
    let key = normalized.as_str();
    if value.as_str() == Some(REDACTED) {
        return None;
    }
    if always_redact_key(key) {
        let mock = match key {
            "token" => "sanitized-captcha-token",
            "qrcodekey" => "sanitized-qrcode-key",
            "gt" => "sanitized-geetest-gt",
            "challenge" => "sanitized-geetest-challenge",
            _ => REDACTED,
        };
        return (value.as_str() != Some(mock)).then(|| Value::from(REDACTED));
    }
    if key == "ip"
        && let Some(text) = value.as_str()
    {
        // 账号历史中的虚构 IP 使用文档保留段，保持字段可被 IP 模型解析。
        return (!is_example_address(text)).then(|| Value::from("192.0.2.1"));
    }
    if matches!(key, "email" | "phone" | "tel" | "mobile") && value.is_string() {
        // 评论会员标记中的 mobile 是移动端跳转链接；必须继续检查链接参数。
        if key == "mobile"
            && path.ends_with(".vip.label.label_goto")
            && value.as_str().is_some_and(|text| {
                ["https://", "http://", "//"]
                    .into_iter()
                    .any(|prefix| text.starts_with(prefix))
            })
        {
            return None;
        }
        return Some(Value::from(REDACTED));
    }
    if risk == Some(ApiRisk::PublicRead) {
        return None;
    }
    if account_id_key(key) {
        if let Some(id) = value.as_str() {
            return (!matches!(id, "0" | "1000001" | "1000002"))
                .then(|| Value::String(SANITIZED_MID.to_string()));
        }
        return (!matches!(value.as_u64(), Some(0 | SANITIZED_MID | SANITIZED_VIP_MID)))
            .then(|| Value::from(SANITIZED_MID));
    }
    let placeholder = match key {
        "name" if label => return None,
        "uname" | "name" | "nickname" | "nick" | "authorname" | "ownername" => SANITIZED_USER,
        "face" | "avatar" | "authorface" | "ownerface" => SANITIZED_AVATAR_URL,
        _ => return None,
    };
    (value.as_str() != Some(placeholder)).then(|| Value::from(placeholder))
}

fn audit_scalar_value(value: &serde_json::Value, path: &str, findings: &mut Vec<SanitizeFinding>) {
    let Some(value) = value.as_str() else {
        return;
    };
    let lower = value.to_ascii_lowercase();
    if lower.contains("sessdata=")
        || lower.contains("bili_jct=")
        || lower.contains("dedeuserid=")
        || lower.contains("buvid3=")
        || lower.contains("refresh_token=")
        || lower.contains("access_token=")
        || lower.contains("access_key=")
        || lower.contains("qrcode_key=")
        || lower.contains("csrf=")
        || lower.contains("w_rid=")
        || looks_like_email(value)
    {
        findings.push(SanitizeFinding {
            path: path.to_string(),
            reason: "字符串值疑似包含账号凭据或联系方式".to_string(),
        });
    }
}

fn child_path(path: &str, key: &str) -> String {
    if path.is_empty() {
        format!("$.{key}")
    } else {
        format!("{path}.{key}")
    }
}

fn normalize_key(key: &str) -> String {
    key.chars()
        .filter(|ch| *ch != '_' && *ch != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

fn always_redact_key(key: &str) -> bool {
    matches!(
        key,
        "sessdata"
            | "bilijct"
            | "csrf"
            | "cookie"
            | "authorization"
            | "setcookie"
            | "buvid3"
            | "qrcodekey"
            | "csrftoken"
            | "xcsrftoken"
            | "accesstoken"
            | "accesskey"
            | "refreshtoken"
            | "token"
            | "couponbatchtoken"
            | "captchakey"
            | "dedeuserid"
            | "dedeuseridckmd5"
            | "password"
            | "proxyauthorization"
            | "gt"
            | "challenge"
            | "seccode"
            | "validate"
            | "sessionid"
            | "deviceid"
            | "buvid4"
    )
}

fn account_id_key(key: &str) -> bool {
    matches!(
        key,
        "mid"
            | "uid"
            | "ownermid"
            | "authoruid"
            | "memberid"
            | "targetid"
            | "authormid"
            | "replymid"
            | "senderuid"
            | "receiverid"
            | "talkerid"
            | "userid"
    )
}

fn is_example_address(text: &str) -> bool {
    match text.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => matches!(
            ip.octets(),
            [192, 0, 2, _] | [198, 51, 100, _] | [203, 0, 113, _]
        ),
        Ok(std::net::IpAddr::V6(ip)) => ip.segments()[..2] == [0x2001, 0x0db8],
        Err(_) => false,
    }
}

fn looks_like_email(value: &str) -> bool {
    if value.contains('/') || value.contains('\\') || value.contains(' ') {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.ends_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_keeps_runtime_material_out_of_saved_results() -> BpiResult<()> {
        let input: ProbeResult = serde_json::from_value(serde_json::json!({
            "contract":"example", "request": {
                "url":"https://example.invalid/qr?qrcode_key=private-material",
                "method":"GET","query":{"qrcode_key":"private-material"},
                "headers":{"X-Upos-Auth":"private-material"},"body":{"csrf":"private-material"}
            },
            "response":{"status":200,"headers":{},"body":{
                "code":0,"data":{"url":"https://example.invalid/qr?key=private-material",
                  "refresh_token":"private-material","qrcode_key":"private-material"}
            }}
        }))?;
        let output = for_output(&input, ApiRisk::LoginSession)?;
        assert!(!serde_json::to_string(&output)?.contains("private-material"));
        assert_eq!(
            input.response.body["data"]["qrcode_key"],
            "private-material"
        );
        Ok(())
    }

    #[test]
    fn missing_or_invalid_risk_cannot_pass() {
        for raw in [
            r#"{}"#,
            r#"{"risk":"other"}"#,
            r#"{"risk":"public-read"}"#,
            "{",
        ] {
            assert!(parse_contract_risk(raw.as_bytes()).is_err());
        }
        assert!(!audit_value(&serde_json::json!({}), None).is_empty());
    }

    #[test]
    fn auth_fields_are_protected_even_in_public_fixtures() {
        let risk = Some(ApiRisk::PublicRead);
        let mut body = serde_json::json!({
            "refresh_token":"sanitized-secret","Access-Key":"secret","nested":[{"csrf_token":"secret"}],
            "ip":"127.0.0.1","tel":true,"phone":"secret"
        });
        assert_eq!(audit_value(&body, risk).len(), 5);
        sanitize_value(&mut body, risk);
        assert!(!body.to_string().contains("secret"));
        assert_eq!(body["ip"], "192.0.2.1");
        assert_eq!(body["tel"], true);
        assert!(audit_value(&body, risk).is_empty());
    }

    #[test]
    fn label_links_do_not_exempt_phone_numbers_or_nested_user_credentials() {
        let risk = Some(ApiRisk::PrivateRead);
        let body = serde_json::json!({"data":{"mobile":"secret","vip":{"label":{"label_goto":{
            "mobile":"https://example.invalid/?refresh_token=secret",
            "owner":{"name":"secret"}
        }}}}});
        let findings = audit_value(&body, risk);
        assert_eq!(findings.len(), 3);
    }

    #[test]
    fn handles_string_ids_and_preserves_empty_and_label_fields() {
        let risk = Some(ApiRisk::AuthenticatedRead);
        let mut body = serde_json::json!({"data": {
            "category":{"name":"category","uid":"42"},
            "owner":{"mid":0,"avatar":"","name":"test-user","face":null},
            "tags":[{"name":"tag","nested":{"name":"test-user"}}]
        }});
        assert_eq!(audit_value(&body, risk).len(), 3);
        sanitize_value(&mut body, risk);
        assert_eq!(body["data"]["category"]["uid"], SANITIZED_MID.to_string());
        assert_eq!(body["data"]["category"]["name"], "category");
        assert_eq!(body["data"]["tags"][0]["name"], "tag");
        assert_eq!(body["data"]["owner"]["name"], SANITIZED_USER);
        assert_eq!(body["data"]["owner"]["mid"], 0);
        assert_eq!(body["data"]["owner"]["avatar"], "");
        assert!(body["data"]["owner"]["face"].is_null());
        assert!(audit_value(&body, risk).is_empty());
    }

    #[test]
    fn sanitize_redacts_credentials_and_private_account_fields() {
        let mut value = serde_json::json!({
            "data": {
                "mid": 42,
                "name": "real-user",
                "face": "https://example.com/face.jpg",
                "csrf": "secret",
                "title": "public title"
            }
        });

        sanitize_value(&mut value, Some(ApiRisk::PrivateRead));

        assert_eq!(value["data"]["mid"], SANITIZED_MID);
        assert_eq!(value["data"]["name"], SANITIZED_USER);
        assert_eq!(value["data"]["face"], SANITIZED_AVATAR_URL);
        assert_eq!(value["data"]["csrf"], REDACTED);
        assert_eq!(value["data"]["title"], "public title");
    }

    #[test]
    fn public_read_keeps_account_like_public_fields() {
        let mut value = serde_json::json!({
            "data": {
                "owner": {
                    "mid": 42,
                    "name": "public-up"
                }
            }
        });

        sanitize_value(&mut value, Some(ApiRisk::PublicRead));

        assert_eq!(value["data"]["owner"]["mid"], 42);
        assert_eq!(value["data"]["owner"]["name"], "public-up");
    }

    #[test]
    fn audit_reports_unsanitized_private_fields() {
        let value = serde_json::json!({
            "data": {
                "mid": 42,
                "name": "real-user",
                "cookie": "SESSDATA=secret"
            }
        });

        let findings = audit_value(&value, Some(ApiRisk::PrivateRead));

        assert!(findings.iter().any(|finding| finding.path == "$.data.mid"));
        assert!(
            findings
                .iter()
                .any(|finding| finding.path == "$.data.cookie")
        );
    }

    #[test]
    fn sanitize_applies_private_path_overrides() {
        let mut value = serde_json::json!({
            "data": {
                "list": [
                    {
                        "owner": {
                            "mid": 42,
                            "name": "real-user",
                            "face": "https://example.com/face.jpg"
                        }
                    }
                ],
                "cooperators": [
                    {
                        "mid": 43,
                        "nick_name": "real-cooperator"
                    }
                ]
            }
        });

        sanitize_value(&mut value, Some(ApiRisk::PrivateRead));

        assert_eq!(value["data"]["list"][0]["owner"]["mid"], SANITIZED_MID);
        assert_eq!(value["data"]["list"][0]["owner"]["name"], SANITIZED_USER);
        assert_eq!(
            value["data"]["list"][0]["owner"]["face"],
            SANITIZED_AVATAR_URL
        );
        assert_eq!(value["data"]["cooperators"][0]["mid"], SANITIZED_MID);
        assert_eq!(value["data"]["cooperators"][0]["nick_name"], SANITIZED_USER);
    }

    #[test]
    fn audit_reports_unsanitized_path_overrides() {
        let value = serde_json::json!({
            "data": {
                "cooperators": [
                    {
                        "mid": 43,
                        "nick_name": "real-cooperator"
                    }
                ]
            }
        });

        let findings = audit_value(&value, Some(ApiRisk::PrivateRead));

        assert!(
            findings
                .iter()
                .any(|finding| finding.path == "$.data.cooperators[].mid")
        );
        assert!(
            findings
                .iter()
                .any(|finding| finding.path == "$.data.cooperators[].nick_name")
        );
    }
}
