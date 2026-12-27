use crate::endpoint_contract::*;

use bpi_rs::BpiError;
use bpi_rs::login::LoginVipInfo;
use bpi_rs::response::ApiEnvelope;

#[test]
fn endpoint_contract_groups_profiles_under_one_request() -> Result<(), BpiError> {
    let contract = EndpointContract::from_slice(include_bytes!(
        "../../../tests/contracts/login/vip-info/contract.json"
    ))?;

    assert_eq!(contract.schema_version, Some(2));
    assert_eq!(contract.name, "login.vip_info");
    assert_eq!(contract.module.as_deref(), Some("login"));
    assert_eq!(contract.batch.as_deref(), Some("vip-info"));
    assert_eq!(contract.endpoint.as_deref(), Some("vip-info"));
    assert_eq!(contract.risk, Some(ApiRisk::AuthenticatedRead));
    assert_eq!(contract.status, Some(ContractStatus::Promoted));
    assert_eq!(contract.profiles, ["anonymous", "normal", "vip"]);
    assert_eq!(
        contract.request.url.as_str(),
        "https://api.bilibili.com/x/vip/web/user/info"
    );
    assert_eq!(contract.cases.len(), 3);
    assert_eq!(contract.cases[0].name, "anonymous");
    assert_eq!(contract.cases[0].response.api_code, Some(-101));
    assert_eq!(
        contract.cases[2].response.fixture.as_deref(),
        Some("responses/vip.success.json")
    );
    Ok(())
}

#[test]
fn endpoint_contract_deserializes_v2_metadata() -> Result<(), BpiError> {
    let contract = EndpointContract::from_slice(
        br#"{
                "schema_version": 2,
                "name": "video.view",
                "module": "video",
                "batch": "info-read",
                "endpoint": "view",
                "risk": "public-read",
                "status": "promoted",
                "profiles": ["anonymous"],
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/web-interface/view"
                },
                "sanitize": {
                    "preset": ["account"],
                    "replace": {
                        "$.data.owner.mid": 1000001,
                        "$.data.owner.name": "sanitized-user"
                    },
                    "drop": ["$.data.email"],
                    "keep": ["$.data.title"]
                },
                "provenance": {
                    "source": "local_probe_output",
                    "observed_at": "2026-07-06",
                    "tool": "bpi-probe",
                    "tool_version": "0.2.0",
                    "privacy": "account fields sanitized before commit"
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "http_status": 200,
                            "api_code": 0
                        }
                    }
                ]
            }"#,
    )?;

    assert_eq!(contract.schema_version, Some(2));
    assert_eq!(contract.risk, Some(ApiRisk::PublicRead));
    assert_eq!(contract.status, Some(ContractStatus::Promoted));
    assert_eq!(contract.profiles, ["anonymous"]);

    let sanitize = contract
        .sanitize
        .as_ref()
        .ok_or_else(|| BpiError::unsupported_response("missing sanitize"))?;
    assert_eq!(sanitize.preset, ["account"]);
    assert_eq!(sanitize.replace["$.data.owner.mid"], 1000001);
    assert_eq!(sanitize.replace["$.data.owner.name"], "sanitized-user");
    assert_eq!(sanitize.drop, ["$.data.email"]);
    assert_eq!(sanitize.keep, ["$.data.title"]);

    let provenance = contract
        .provenance
        .as_ref()
        .ok_or_else(|| BpiError::unsupported_response("missing provenance"))?;
    assert_eq!(provenance.source.as_deref(), Some("local_probe_output"));
    assert_eq!(provenance.tool.as_deref(), Some("bpi-probe"));
    Ok(())
}

#[test]
fn endpoint_contract_success_fixture_parses_declared_rust_model() -> Result<(), BpiError> {
    let contract = EndpointContract::from_slice(include_bytes!(
        "../../../tests/contracts/login/vip-info/contract.json"
    ))?;
    let vip_case = contract
        .cases
        .iter()
        .find(|case| case.name == "vip")
        .ok_or_else(|| BpiError::unsupported_response("missing vip contract case"))?;

    assert_eq!(
        vip_case.response.rust_model.as_deref(),
        Some("LoginVipInfo")
    );

    let payload = ApiEnvelope::<LoginVipInfo>::from_slice(include_bytes!(
        "../../../tests/contracts/login/vip-info/responses/vip.success.json"
    ))?
    .into_payload()?;

    assert!(payload.is_active());
    Ok(())
}

#[test]
fn endpoint_contract_supports_non_numeric_api_code_response() -> Result<(), BpiError> {
    let contract = EndpointContract::from_slice(
        br#"{
                "name": "manga.coupons",
                "request": {
                    "method": "POST",
                    "url": "https://manga.bilibili.com/twirp/user.v1.User/GetCoupons",
                    "auth": { "requires": [] }
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "profile": "anonymous",
                        "auth": { "requires": [] },
                        "response": {
                            "http_status": 401,
                            "api_code_text": "unauthenticated",
                            "fixture": "responses/anonymous.requires_login.json",
                            "fixture_kind": "probe_error_body",
                            "error": "requires_login"
                        }
                    }
                ]
            }"#,
    )?;

    let response = &contract.cases[0].response;

    assert_eq!(response.http_status, Some(401));
    assert_eq!(response.api_code, None);
    assert_eq!(response.api_code_text.as_deref(), Some("unauthenticated"));
    Ok(())
}

#[test]
fn endpoint_contract_rejects_error_label_that_disagrees_with_observed_api_code() {
    let err = EndpointContract::from_slice(
        br#"{
                "name": "login.vip_info",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/vip/web/user/info"
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "http_status": 200,
                            "api_code": -101,
                            "error": "risk_control"
                        }
                    }
                ]
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "response.error",
            ..
        }
    ));
}

#[test]
fn endpoint_contract_rejects_unknown_error_label() {
    let err = EndpointContract::from_slice(
        br#"{
                "name": "login.vip_info",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/vip/web/user/info"
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "http_status": 401,
                            "error": "login_required"
                        }
                    }
                ]
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "response.error",
            ..
        }
    ));
}

#[test]
fn endpoint_contract_rejects_incomplete_v2_metadata() {
    let err = EndpointContract::from_slice(
        br#"{
                "schema_version": 2,
                "name": "video.view",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/web-interface/view"
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "http_status": 200,
                            "api_code": 0
                        }
                    }
                ]
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "module",
            ..
        }
    ));
}

#[test]
fn endpoint_contract_rejects_unknown_schema_version() {
    let err = EndpointContract::from_slice(
        br#"{
                "schema_version": 99,
                "name": "video.view",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/web-interface/view"
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "http_status": 200,
                            "api_code": 0
                        }
                    }
                ]
            }"#,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        BpiError::InvalidParameter {
            field: "schema_version",
            ..
        }
    ));
}
