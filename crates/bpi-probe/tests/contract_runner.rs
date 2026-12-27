use std::fs;
use std::path::{Path, PathBuf};

use bpi_probe::audit::audit_contracts;
use bpi_probe::endpoint_contract::{EndpointContract, EndpointResponse};
use bpi_probe::flow::ProbeFlow;
use bpi_probe::model::parse_registered_model;
use bpi_probe::sanitize::audit_value;
use bpi_rs::{BpiError, BpiResult};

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

            assert_fixture_api_code_matches(&fixture_path, &fixture_value, &case.response);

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
    println!("已验证 {checked_fixtures} 个响应样本，其中 {parsed_models} 个按 SDK 类型解析");
    assert!(parsed_models > 0, "没有解析到任何已注册模型");
    Ok(())
}

fn assert_fixture_api_code_matches(
    path: &Path,
    value: &serde_json::Value,
    expected: &EndpointResponse,
) {
    // 二进制端点没有 JSON 业务码，契约中的 0 表示拿到成功的原始字节。
    if expected.fixture_kind.as_deref() == Some("probe_binary_body") {
        assert_eq!(
            value.get("kind").and_then(|v| v.as_str()),
            Some("binary"),
            "{}",
            path.display()
        );
        assert!(
            expected.rust_model.is_some(),
            "二进制回执缺少模型 {}",
            path.display()
        );
        return;
    }
    let actual = value.get("code").or_else(|| value.get("errno"));
    if let Some(code) = expected.api_code {
        assert_eq!(
            actual.and_then(|v| v.as_i64()),
            Some(i64::from(code)),
            "业务码不一致 {}",
            path.display()
        );
    }
    if let Some(text) = expected.api_code_text.as_deref() {
        assert!(
            actual.and_then(|v| v.as_str()) == Some(text),
            "文本业务码不一致 {}",
            path.display()
        );
    }
}

fn contract_files(root: &Path) -> BpiResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_contract_files(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_contract_files(path: &Path, files: &mut Vec<PathBuf>) -> BpiResult<()> {
    if path.is_file() {
        if path.file_name().and_then(|value| value.to_str()) == Some("contract.json") {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }

    if !path.is_dir() {
        return Err(BpiError::invalid_parameter(
            "path",
            "contract runner path must be a contract.json file or directory",
        ));
    }

    for entry in fs::read_dir(path).map_err(|err| BpiError::parse(err.to_string()))? {
        let entry = entry.map_err(|err| BpiError::parse(err.to_string()))?;
        collect_contract_files(&entry.path(), files)?;
    }
    Ok(())
}
