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

impl ProbeResult {
    pub fn sanitized(&self) -> Self {
        let mut output = self.clone();
        output.request = output.request.sanitized();
        redact_headers(&mut output.response.headers);
        output
    }

    pub fn validate_expectations(&self, contract: &ApiContract) -> BpiResult<()> {
        if let Some(expected_code) = contract.expect.get("api_code") {
            let actual_code = self
                .response
                .body
                .get("code")
                .ok_or_else(|| BpiError::unsupported_response("probe response missing code"))?;
            if actual_code != expected_code {
                return Err(BpiError::unsupported_response(format!(
                    "probe api_code mismatch: expected {expected_code}, got {actual_code}"
                )));
            }
        }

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
                return Err(BpiError::unsupported_response(format!(
                    "probe vip_active mismatch: expected {expected_vip_active}, got {actual_vip_active}"
                )));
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
