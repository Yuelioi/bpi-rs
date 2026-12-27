use std::fs;
use std::path::Path;

use bpi_probe::audit::{audit_contracts, contract_files};
use bpi_probe::batch::probe_contract_for_case;
use bpi_probe::contract::validate_code;
use bpi_probe::endpoint_contract::EndpointContract;
use bpi_probe::flow::ProbeFlow;
use bpi_probe::model::{parse_registered_model, validate_binding};
use bpi_probe::sanitize::audit_value;

#[test]
fn contract_runner_validates_committed_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/contracts"
    ));
    let report = audit_contracts(root)?;
    assert_eq!(
        report.errors, 0,
        "契约结构审计发现 {} 个错误: {:?}",
        report.errors, report.findings
    );

    let mut checked_fixtures = 0usize;
    let mut bound_routes = std::collections::BTreeSet::new();
    let mut bound_fixtures = 0usize;
    let mut parsed_models = 0usize;
    let mut declared_models = 0usize;
    for path in contract_files(root)? {
        let bytes = fs::read(&path)?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)?;
        if value.get("steps").is_some() {
            ProbeFlow::from_slice(&bytes)?;
            continue;
        }

        let contract = EndpointContract::from_slice(&bytes)?;
        for case in &contract.cases {
            let Some(fixture) = &case.response.fixture else {
                assert!(
                    case.response.rust_model.is_none(),
                    "声明模型却缺少样本 {}",
                    path.display()
                );
                continue;
            };
            let fixture_path = path.parent().unwrap_or_else(|| Path::new("")).join(fixture);
            let fixture_bytes = fs::read(&fixture_path)?;
            let fixture_value: serde_json::Value = serde_json::from_slice(&fixture_bytes)?;

            let probe = probe_contract_for_case(&contract, case)?;
            validate_code(&fixture_value, &probe.expect)
                .unwrap_or_else(|err| panic!("{} 业务码校验失败 {err}", fixture_path.display()));
            if let Some(code) = case.response.api_code {
                if case.response.fixture_kind.as_deref() != Some("probe_binary_body") {
                    assert_eq!(probe.expect["api_code"].as_i64(), Some(i64::from(code)));
                } else {
                    assert_eq!(probe.expect["binary"], true);
                }
            }
            if let Some(code) = &case.response.api_code_text {
                assert!(probe.expect["api_code_text"].as_str() == Some(code.as_str()));
            }

            let risk = contract.risk.expect("样本契约必须声明风险等级");
            let findings = audit_value(&fixture_value, Some(risk));
            assert!(
                findings.is_empty(),
                "fixture 脱敏审计失败: {} {:?}",
                fixture_path.display(),
                findings
            );

            if let Some(model) = case.response.rust_model.as_deref() {
                declared_models += 1;
                let verified =
                    parse_registered_model(model, &fixture_bytes).unwrap_or_else(|err| {
                        panic!("{} 模型 {model} 验证失败 {err}", fixture_path.display())
                    });
                assert!(verified, "模型未执行 {model} {}", fixture_path.display());
                parsed_models += 1;
                if let Some(name) = validate_binding(&contract, &fixture_bytes)
                    .unwrap_or_else(|e| panic!("协议回放失败 {} {e}", fixture_path.display()))
                {
                    bound_routes.insert(name);
                    bound_fixtures += 1;
                }
            } else {
                assert!(
                    case.response.error.is_some()
                        || case.response.api_code.is_some_and(|c| c != 0)
                        || case.response.api_code_text.is_some(),
                    "成功回执缺少模型 {}",
                    fixture_path.display()
                );
            }

            checked_fixtures += 1;
        }
    }

    assert!(checked_fixtures > 0, "没有检查到任何 fixture");
    assert_eq!(declared_models, parsed_models);
    assert!(!bound_routes.is_empty());
    println!(
        "按 {} 个同址协议模型复核 {bound_fixtures} 份回执",
        bound_routes.len()
    );
    println!("已验证 {checked_fixtures} 个响应样本，其中 {parsed_models} 个按 SDK 类型解析");
    assert!(parsed_models > 0, "没有解析到任何已注册模型");
    Ok(())
}
