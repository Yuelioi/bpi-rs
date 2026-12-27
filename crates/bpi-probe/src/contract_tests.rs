use crate::BpiError;
use crate::BpiResult;
use crate::contract::*;

fn vip_info_contract(
    profile: &str,
    requires_cookie: bool,
    expect: serde_json::Value,
) -> BpiResult<ApiContract> {
    let required_headers = if requires_cookie {
        serde_json::json!(["user-agent", "referer", "origin", "cookie"])
    } else {
        serde_json::json!(["user-agent", "referer", "origin"])
    };
    let auth = if requires_cookie {
        serde_json::json!({ "profile": profile, "requires": ["cookie"] })
    } else {
        serde_json::json!({ "requires": [] })
    };

    ApiContract::from_value(serde_json::json!({
        "name": format!("login.vip_info.{profile}"),
        "request": {
            "method": "GET",
            "url": "https://api.bilibili.com/x/vip/web/user/info",
            "query": {},
            "required_headers": required_headers,
            "headers": {},
            "auth": auth
        },
        "expect": expect
    }))
}

#[test]
fn contract_deserializes_get_cookie_request() -> Result<(), BpiError> {
    let contract = vip_info_contract("vip", true, serde_json::json!({ "api_code": 0 }))?;

    assert_eq!(contract.name, "login.vip_info.vip");
    assert_eq!(contract.request.method, HttpMethod::Get);
    assert_eq!(
        contract.request.url.as_str(),
        "https://api.bilibili.com/x/vip/web/user/info"
    );
    assert_eq!(contract.request.auth.profile.as_deref(), Some("vip"));
    assert_eq!(
        contract.request.required_headers,
        ["user-agent", "referer", "origin", "cookie"]
    );
    assert_eq!(contract.request.response_decoding, ResponseDecoding::Auto);
    assert!(contract.request.auth.requires_cookie());
    Ok(())
}

#[test]
fn contract_deserializes_normal_account_variant() -> Result<(), BpiError> {
    let contract = vip_info_contract(
        "normal",
        true,
        serde_json::json!({ "api_code": 0, "vip_active": false }),
    )?;

    assert_eq!(contract.name, "login.vip_info.normal");
    assert_eq!(contract.request.auth.profile.as_deref(), Some("normal"));
    assert_eq!(contract.expect["vip_active"], false);
    Ok(())
}

#[test]
fn contract_deserializes_anonymous_variant() -> Result<(), BpiError> {
    let contract = vip_info_contract("anonymous", false, serde_json::json!({ "api_code": -101 }))?;

    assert_eq!(contract.name, "login.vip_info.anonymous");
    assert_eq!(contract.request.auth.profile, None);
    assert!(!contract.request.auth.requires_cookie());
    assert_eq!(contract.expect["api_code"], -101);
    Ok(())
}

#[test]
fn captured_request_serializes_method_as_uppercase() -> Result<(), BpiError> {
    let captured = CapturedRequest {
        method: HttpMethod::Get,
        url: "https://api.bilibili.com/x/vip/web/user/info".to_string(),
        headers: Default::default(),
        query: Default::default(),
        body: None,
    };

    let value = serde_json::to_value(captured)?;

    assert_eq!(value["method"], "GET");
    Ok(())
}

#[test]
fn probe_result_validates_expected_api_code() -> Result<(), BpiError> {
    let contract = vip_info_contract("anonymous", false, serde_json::json!({ "api_code": -101 }))?;
    let result = ProbeResult {
        contract: contract.name.clone(),
        request: CapturedRequest {
            method: HttpMethod::Get,
            url: contract.request.url.as_str().to_string(),
            headers: Default::default(),
            query: Default::default(),
            body: None,
        },
        response: ProbeResponse {
            status: 200,
            headers: Default::default(),
            body: serde_json::json!({
                "code": -101,
                "message": "账号未登录"
            }),
        },
    };

    result.validate_expectations(&contract)?;
    Ok(())
}

#[test]
fn probe_result_rejects_mismatched_vip_active_expectation() -> Result<(), BpiError> {
    let contract = vip_info_contract(
        "vip",
        true,
        serde_json::json!({ "api_code": 0, "vip_active": true }),
    )?;
    let result = ProbeResult {
        contract: contract.name.clone(),
        request: CapturedRequest {
            method: HttpMethod::Get,
            url: contract.request.url.as_str().to_string(),
            headers: Default::default(),
            query: Default::default(),
            body: None,
        },
        response: ProbeResponse {
            status: 200,
            headers: Default::default(),
            body: serde_json::json!({
                "code": 0,
                "data": {
                    "mid": 1,
                    "vip_type": 0,
                    "vip_status": 0,
                    "vip_due_date": 0,
                    "vip_pay_type": 0,
                    "theme_type": 0
                },
                "message": "0"
            }),
        },
    };

    let err = result.validate_expectations(&contract).unwrap_err();

    assert!(matches!(
        err,
        BpiError::UnsupportedResponse { .. } | BpiError::InvalidParameter { .. }
    ));
    Ok(())
}

#[test]
fn contract_rejects_unsupported_method() {
    let err = ApiContract::from_slice(
        br#"{
                "name": "bad",
                "request": {
                    "method": "TRACE",
                    "url": "https://api.bilibili.com/x/test"
                }
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "method",
            ..
        }
    ));
}

#[test]
fn contract_deserializes_disabled_response_decoding() -> Result<(), BpiError> {
    let contract = ApiContract::from_slice(
        br#"{
                "name": "danmaku.history_xml.normal",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/v2/dm/history",
                    "query": {
                        "type": "1",
                        "oid": "16546",
                        "date": "2022-01-01"
                    },
                    "auth": {
                        "profile": "normal",
                        "requires": ["cookie"]
                    },
                    "response_decoding": "disabled"
                }
            }"#,
    )?;

    assert_eq!(
        contract.request.response_decoding,
        ResponseDecoding::Disabled
    );
    Ok(())
}

#[test]
fn contract_auth_detects_csrf_requirement() -> Result<(), BpiError> {
    let contract = ApiContract::from_slice(
        br#"{
                "name": "wallet.info.normal",
                "request": {
                    "method": "POST",
                    "url": "https://pay.bilibili.com/paywallet/wallet/getUserWallet",
                    "auth": {
                        "profile": "normal",
                        "requires": ["cookie", "csrf"]
                    },
                    "body": {
                        "csrf": "${csrf}"
                    }
                }
            }"#,
    )?;

    assert!(contract.request.auth.requires_cookie());
    assert!(contract.request.auth.requires_csrf());
    Ok(())
}

#[test]
fn contract_deserializes_form_body() -> Result<(), BpiError> {
    let contract = ApiContract::from_slice(
        br#"{
                "name": "misc.b23tv.anonymous",
                "request": {
                    "method": "POST",
                    "url": "https://api.biliapi.net/x/share/click",
                    "form": {
                        "platform": "unix",
                        "share_channel": "COPY",
                        "oid": "10001"
                    }
                }
            }"#,
    )?;

    let form = contract
        .request
        .form
        .as_ref()
        .ok_or_else(|| BpiError::unsupported_response("missing form"))?;

    assert_eq!(form.get("platform").map(String::as_str), Some("unix"));
    assert_eq!(form.get("oid").map(String::as_str), Some("10001"));
    assert!(contract.request.body.is_none());
    Ok(())
}

#[test]
fn contract_rejects_json_body_and_form_together() {
    let err = ApiContract::from_slice(
        br#"{
                "name": "bad",
                "request": {
                    "method": "POST",
                    "url": "https://api.bilibili.com/x/test",
                    "body": { "csrf": "${csrf}" },
                    "form": { "csrf": "${csrf}" }
                }
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "request",
            ..
        }
    ));
}

#[test]
fn probe_result_redacts_sensitive_headers() -> Result<(), BpiError> {
    let result = ProbeResult {
        contract: "login.vip_info.vip".to_string(),
        request: CapturedRequest {
            method: HttpMethod::Get,
            url: "https://api.bilibili.com/x/vip/web/user/info".to_string(),
            headers: [
                (
                    "cookie".to_string(),
                    "SESSDATA=secret; bili_jct=csrf".to_string(),
                ),
                ("user-agent".to_string(), "bpi-probe-test".to_string()),
            ]
            .into_iter()
            .collect(),
            query: Default::default(),
            body: None,
        },
        response: ProbeResponse {
            status: 200,
            headers: Default::default(),
            body: serde_json::json!({ "code": 0 }),
        },
    };

    let sanitized = result.sanitized();

    assert_eq!(sanitized.request.headers["cookie"], "<redacted>");
    assert_eq!(sanitized.request.headers["user-agent"], "bpi-probe-test");
    Ok(())
}

#[test]
fn probe_result_redacts_sensitive_request_body_fields() -> Result<(), BpiError> {
    let result = ProbeResult {
        contract: "manga.example.normal".to_string(),
        request: CapturedRequest {
            method: HttpMethod::Post,
            url: "https://manga.bilibili.com/example".to_string(),
            headers: Default::default(),
            query: Default::default(),
            body: Some(serde_json::json!({
                "pageNum": 1,
                "csrf": "secret",
                "nested": { "bili_jct": "secret" }
            })),
        },
        response: ProbeResponse {
            status: 200,
            headers: Default::default(),
            body: serde_json::json!({ "code": 0 }),
        },
    };

    let sanitized = result.sanitized();
    let body = sanitized.request.body.expect("body should remain present");

    assert_eq!(body["pageNum"], 1);
    assert_eq!(body["csrf"], "<redacted>");
    assert_eq!(body["nested"]["bili_jct"], "<redacted>");
    Ok(())
}

#[test]
fn numeric_text_and_binary_statuses_stay_distinct() -> BpiResult<()> {
    use serde_json::json;
    let expected = json!({"api_code":-101});
    validate_code(&json!({"errno":-101}), &expected)?;
    validate_code(&json!({"code":-101,"errno":-101}), &expected)?;
    validate_code(
        &json!({"code":"unauthenticated"}),
        &json!({"api_code_text":"unauthenticated"}),
    )?;
    let binary = json!({"kind":"binary"});
    validate_code(&binary, &json!({"binary":true}))?;
    for body in [
        binary,
        json!({}),
        json!({"code":-101,"errno":0}),
        json!({"code":"-101"}),
        json!({"code":u64::MAX}),
        json!({"code":"private-marker"}),
    ] {
        let err = validate_code(&body, &expected).unwrap_err();
        assert!(!format!("{err:?}").contains("private-marker"));
    }
    Ok(())
}
