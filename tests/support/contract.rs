use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{BpiError, BpiResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApiContract {
    pub name: String,
    pub request: ContractRequest,
    #[serde(default)]
    pub expect: serde_json::Value,
}

impl ApiContract {
    pub fn from_slice(bytes: &[u8]) -> BpiResult<Self> {
        let raw: RawApiContract = serde_json::from_slice(bytes)?;
        raw.try_into()
    }

    pub fn from_value(value: serde_json::Value) -> BpiResult<Self> {
        let raw: RawApiContract = serde_json::from_value(value)?;
        raw.try_into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractRequest {
    pub method: HttpMethod,
    pub url: ContractUrl,
    pub query: BTreeMap<String, String>,
    pub required_headers: Vec<String>,
    pub headers: BTreeMap<String, String>,
    pub auth: ContractAuth,
    pub body: Option<serde_json::Value>,
    pub form: Option<BTreeMap<String, String>>,
    pub response_decoding: ResponseDecoding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractUrl(String);

impl ContractUrl {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseDecoding {
    #[default]
    Auto,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ContractAuth {
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub requires: Vec<AuthRequirement>,
}

impl ContractAuth {
    pub fn requires_cookie(&self) -> bool {
        self.requires
            .iter()
            .any(|requirement| matches!(requirement, AuthRequirement::Cookie))
    }

    pub fn requires_wbi(&self) -> bool {
        self.requires
            .iter()
            .any(|requirement| matches!(requirement, AuthRequirement::Wbi))
    }

    pub fn requires_csrf(&self) -> bool {
        self.requires
            .iter()
            .any(|requirement| matches!(requirement, AuthRequirement::Csrf))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthRequirement {
    Cookie,
    Csrf,
    Wbi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub query: BTreeMap<String, String>,
    pub body: Option<serde_json::Value>,
}

impl CapturedRequest {
    pub fn sanitized(&self) -> Self {
        let mut output = self.clone();
        redact_headers(&mut output.headers);
        // 只保留请求路径。查询字段已单独记录，禁止凭据以 URL 副本的形式漏出。
        output.url = reqwest::Url::parse(&self.url)
            .map(|mut url| {
                url.set_query(None);
                url.set_fragment(None);
                let _ = url.set_username("");
                let _ = url.set_password(None);
                url.to_string()
            })
            .unwrap_or_else(|_| "<invalid-url>".into());
        for (key, value) in &mut output.query {
            if sensitive_key(key) {
                *value = "<redacted>".to_owned();
            }
        }
        if let Some(body) = &mut output.body {
            redact_json_value(body);
        }
        output
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeResult {
    pub contract: String,
    pub request: CapturedRequest,
    pub response: ProbeResponse,
}

/// 只接受一致的 code/errno。业务码的数字和字符串形式不相互转换。
pub fn business_code(body: &serde_json::Value) -> BpiResult<&serde_json::Value> {
    let code = match (body.get("code"), body.get("errno")) {
        (Some(a), Some(b)) if a != b => {
            return Err(BpiError::unsupported_response("code 和 errno 冲突"));
        }
        (code, errno) => code
            .or(errno)
            .ok_or_else(|| BpiError::unsupported_response("缺少业务码"))?,
    };
    if code.as_str().is_some_and(|s| !s.is_empty())
        || code.as_i64().is_some_and(|n| i32::try_from(n).is_ok())
    {
        return Ok(code);
    }
    Err(BpiError::unsupported_response(
        "业务码必须是 i32 或非空文本",
    ))
}

/// 供离线契约和实时探针共用，避免将响应内容写进错误消息。
pub fn validate_code(body: &serde_json::Value, expect: &serde_json::Value) -> BpiResult<()> {
    if expect.get("binary").and_then(|b| b.as_bool()) == Some(true) {
        if body.get("kind").and_then(|k| k.as_str()) != Some("binary")
            || body.get("code").is_some()
            || body.get("errno").is_some()
        {
            return Err(BpiError::unsupported_response("未收到预期的二进制响应"));
        }
        return Ok(());
    }
    let expected = match (expect.get("api_code"), expect.get("api_code_text")) {
        (Some(n), None) if n.is_i64() => n,
        (None, Some(s)) if s.is_string() => s,
        (None, None) => return Ok(()),
        _ => {
            return Err(BpiError::invalid_parameter(
                "expect",
                "业务码预期类型不一致",
            ));
        }
    };
    if business_code(body)? != expected {
        return Err(BpiError::unsupported_response("探针响应业务码与契约不符"));
    }
    Ok(())
}

impl ProbeResult {
    pub fn sanitized(&self) -> Self {
        let mut output = self.clone();
        output.request = output.request.sanitized();
        redact_headers(&mut output.response.headers);
        output
    }

    pub fn validate_expectations(&self, contract: &ApiContract) -> BpiResult<()> {
        validate_code(&self.response.body, &contract.expect)?;

        if let Some(expected_vip_active) = contract.expect.get("vip_active") {
            let expected_vip_active = expected_vip_active.as_bool().ok_or_else(|| {
                BpiError::invalid_parameter("vip_active", "vip_active expectation must be boolean")
            })?;
            let data = self
                .response
                .body
                .get("data")
                .ok_or_else(|| BpiError::unsupported_response("probe response missing data"))?;
            let vip_status = data
                .get("vip_status")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| {
                    BpiError::unsupported_response("probe response missing data.vip_status")
                })?;
            let vip_due_date = data
                .get("vip_due_date")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| {
                    BpiError::unsupported_response("probe response missing data.vip_due_date")
                })?;
            let actual_vip_active = vip_status == 1 && vip_due_date > 0;

            if actual_vip_active != expected_vip_active {
                return Err(BpiError::unsupported_response("会员状态与契约不符"));
            }
        }

        Ok(())
    }
}

fn redact_headers(headers: &mut BTreeMap<String, String>) {
    for (key, value) in headers.iter_mut() {
        let normalized = key.to_ascii_lowercase();
        if matches!(
            normalized.as_str(),
            "cookie"
                | "authorization"
                | "proxy-authorization"
                | "set-cookie"
                | "x-csrf-token"
                | "x-upos-auth"
        ) {
            *value = "<redacted>".to_string();
        }
    }
}

fn sensitive_key(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "sessdata"
            | "bili_jct"
            | "csrf"
            | "csrf_token"
            | "dedeuserid"
            | "dedeuserid__ckmd5"
            | "dede_user_id"
            | "dede_user_id_ckmd5"
            | "buvid3"
            | "authorization"
            | "cookie"
            | "qrcode_key"
            | "refresh_token"
            | "access_token"
            | "access_key"
            | "token"
            | "captcha_key"
            | "password"
            | "w_rid"
            | "sign"
            | "hexsign"
            | "tel"
            | "seccode"
    )
}

fn redact_json_value(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                if sensitive_key(key) {
                    *value = serde_json::Value::String("<redacted>".to_string());
                } else {
                    redact_json_value(value);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                redact_json_value(item);
            }
        }
        _ => {}
    }
}

#[derive(Debug, Deserialize)]
struct RawApiContract {
    name: String,
    request: RawContractRequest,
    #[serde(default)]
    expect: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct RawContractRequest {
    method: String,
    url: String,
    #[serde(default)]
    query: BTreeMap<String, String>,
    #[serde(default)]
    required_headers: Vec<String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    auth: ContractAuth,
    #[serde(default)]
    body: Option<serde_json::Value>,
    #[serde(default)]
    form: Option<BTreeMap<String, String>>,
    #[serde(default)]
    response_decoding: RawResponseDecoding,
}

impl TryFrom<RawApiContract> for ApiContract {
    type Error = BpiError;

    fn try_from(raw: RawApiContract) -> Result<Self, Self::Error> {
        let method = parse_method(&raw.request.method)?;
        let url = parse_url(raw.request.url)?;
        if raw.request.body.is_some() && raw.request.form.is_some() {
            return Err(BpiError::invalid_parameter(
                "request",
                "body and form cannot both be set",
            ));
        }

        Ok(Self {
            name: raw.name,
            request: ContractRequest {
                method,
                url,
                query: raw.request.query,
                required_headers: raw.request.required_headers,
                headers: raw.request.headers,
                auth: raw.request.auth,
                body: raw.request.body,
                form: raw.request.form,
                response_decoding: raw.request.response_decoding.into(),
            },
            expect: raw.expect,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawResponseDecoding {
    #[default]
    Auto,
    Disabled,
}

impl From<RawResponseDecoding> for ResponseDecoding {
    fn from(value: RawResponseDecoding) -> Self {
        match value {
            RawResponseDecoding::Auto => Self::Auto,
            RawResponseDecoding::Disabled => Self::Disabled,
        }
    }
}

fn parse_method(method: &str) -> BpiResult<HttpMethod> {
    match method {
        "GET" => Ok(HttpMethod::Get),
        "POST" => Ok(HttpMethod::Post),
        _ => Err(BpiError::invalid_parameter(
            "method",
            "supported methods are GET and POST",
        )),
    }
}

fn parse_url(url: String) -> BpiResult<ContractUrl> {
    reqwest::Url::parse(&url)
        .map(|_| ContractUrl(url))
        .map_err(|_| BpiError::invalid_parameter("url", "invalid URL"))
}
