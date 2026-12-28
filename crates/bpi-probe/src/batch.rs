use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::account::RawProbeConfig;
use crate::contract::{ApiContract, ProbeResult};
use crate::endpoint_contract::{ApiRisk, EndpointCase, EndpointContract};
use crate::model::parse_registered_response_model;
use crate::run::execute_contract;
use crate::{BpiError, BpiResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchRunConfig {
    pub root: PathBuf,
    pub account_path: PathBuf,
    pub output_root: PathBuf,
    pub profiles: BTreeSet<String>,
    pub pages: usize,
    pub risk_mode: BatchRiskMode,
    pub gate: BatchRunGate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BatchRiskMode {
    #[default]
    All,
    ReadOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatchRunGate {
    pub probe: bool,
    pub mutating: bool,
    pub spending: bool,
    pub login_session: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRunSummary {
    pub attempted: usize,
    pub written: usize,
    pub skipped: usize,
}

impl BatchRunGate {
    pub fn from_env() -> Self {
        Self {
            probe: env_flag("BPI_PROBE"),
            mutating: env_flag("BPI_MUTATING_TEST"),
            spending: env_flag("BPI_SPENDING_TEST"),
            login_session: env_flag("BPI_LOGIN_SESSION_TEST"),
        }
    }
}

impl BatchRunConfig {
    pub fn from_env(
        root: PathBuf,
        account_path: PathBuf,
        output_root: PathBuf,
        profiles: BTreeSet<String>,
        pages: usize,
    ) -> Self {
        Self {
            root,
            account_path,
            output_root,
            profiles,
            pages,
            risk_mode: BatchRiskMode::All,
            gate: BatchRunGate::from_env(),
        }
    }
}

pub fn parse_profile_set(input: &str) -> BpiResult<BTreeSet<String>> {
    let profiles = input
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    if profiles.is_empty() {
        return Err(BpiError::invalid_parameter(
            "profiles",
            "profiles must not be empty",
        ));
    }
    Ok(profiles)
}

pub fn parse_page_count(input: &str) -> BpiResult<usize> {
    let pages = input
        .parse::<usize>()
        .map_err(|_| BpiError::invalid_parameter("pages", "pages must be a positive integer"))?;
    if pages == 0 {
        return Err(BpiError::invalid_parameter(
            "pages",
            "pages must be greater than 0",
        ));
    }
    Ok(pages)
}

pub async fn run_batch(config: BatchRunConfig) -> BpiResult<BatchRunSummary> {
    if !config.gate.probe {
        return Err(BpiError::invalid_parameter(
            "BPI_PROBE",
            "set BPI_PROBE=1 to run network probes",
        ));
    }

    let accounts = if config.account_path.is_file() {
        RawProbeConfig::load(&config.account_path)?
    } else {
        RawProbeConfig::default()
    };
    let mut summary = BatchRunSummary {
        attempted: 0,
        written: 0,
        skipped: 0,
    };

    for path in contract_files(&config.root)? {
        let bytes = fs::read(&path)
            .map_err(|err| BpiError::parse(format!("failed to read {}: {err}", path.display())))?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|err| BpiError::parse(format!("failed to parse {}: {err}", path.display())))?;
        if value.get("steps").is_some() {
            summary.skipped += 1;
            continue;
        }

        let contract = EndpointContract::from_slice(&bytes)?;
        if should_skip_for_risk_mode(contract.risk, config.risk_mode) {
            summary.skipped += 1;
            continue;
        }
        enforce_risk_gate(contract.risk, config.gate)?;

        for case in &contract.cases {
            let profile = case_profile(case);
            if !config.profiles.contains(profile) {
                summary.skipped += 1;
                continue;
            }

            if is_history_cursor_contract(&contract) {
                run_history_cursor_case(&config, &accounts, &contract, case, &mut summary).await?;
                continue;
            }

            for probe_case in probe_contracts_for_case(&contract, case, config.pages)? {
                summary.attempted += 1;
                let result = execute_contract(&probe_case.contract, &accounts).await?;
                validate_case_model(case, &result)?;
                let done = probe_case.reached_last_page(&contract, &result.response.body)?;
                write_probe_result(
                    &config.output_root,
                    &contract,
                    case,
                    probe_case.page,
                    &result,
                )?;
                summary.written += 1;
                if done {
                    break;
                }
            }
        }
    }

    Ok(summary)
}

fn should_skip_for_risk_mode(risk: Option<ApiRisk>, mode: BatchRiskMode) -> bool {
    matches!(mode, BatchRiskMode::ReadOnly)
        && matches!(
            risk,
            Some(ApiRisk::Mutating | ApiRisk::Spending | ApiRisk::LoginSession)
        )
}

pub fn enforce_risk_gate(risk: Option<ApiRisk>, gate: BatchRunGate) -> BpiResult<()> {
    match risk {
        None => Err(BpiError::invalid_parameter(
            "risk",
            "网络请求必须声明风险等级",
        )),
        Some(ApiRisk::Mutating) if !gate.mutating => Err(BpiError::invalid_parameter(
            "BPI_MUTATING_TEST",
            "set BPI_MUTATING_TEST=1 to run mutating API probes",
        )),
        Some(ApiRisk::Spending) if !(gate.mutating && gate.spending) => {
            Err(BpiError::invalid_parameter(
                "BPI_SPENDING_TEST",
                "set BPI_MUTATING_TEST=1 and BPI_SPENDING_TEST=1 to run spending API probes",
            ))
        }
        Some(ApiRisk::LoginSession) if !gate.login_session => Err(BpiError::invalid_parameter(
            "BPI_LOGIN_SESSION_TEST",
            "set BPI_LOGIN_SESSION_TEST=1 to run login session probes",
        )),
        _ => Ok(()),
    }
}

#[derive(Debug, Clone)]
pub struct BatchProbeCase {
    pub contract: ApiContract,
    pub page: Option<i64>,
}

impl BatchProbeCase {
    /// 回放列表不用通用 list 字段。两个巡检入口都要在空页、末页或
    /// 预期的未登录响应后停止，服务端重复返回前一页时不能计作成功。
    pub fn reached_last_page(
        &self,
        endpoint: &EndpointContract,
        body: &serde_json::Value,
    ) -> BpiResult<bool> {
        use bpi_rs::live::live_replay::ReplayListData;
        if endpoint.name != "live.replay_list" {
            return Ok(false);
        }
        if body["code"].as_i64().is_some_and(|code| code != 0) {
            return Ok(true);
        }
        let page = ReplayListData::deserialize(&body["data"])
            .map_err(|_| BpiError::parse("直播回放分页数据无效"))?;
        if self.page != Some(i64::from(page.pagination.page)) || page.pagination.page_size <= 0 {
            return Err(BpiError::unsupported_response(
                "直播回放页码或每页数量不符合请求",
            ));
        }
        Ok(page.next_page().is_none())
    }
}

pub fn probe_contracts_for_case(
    contract: &EndpointContract,
    case: &EndpointCase,
    pages: usize,
) -> BpiResult<Vec<BatchProbeCase>> {
    let base_request = request_value_for_case(contract, case)?;
    let Some(value) = find_page_value(&base_request) else {
        return Ok(vec![BatchProbeCase {
            contract: api_contract_for_request(contract, case, base_request)?,
            page: None,
        }]);
    };
    let range = page_range(value, pages)?;
    let mut requests = Vec::new();
    requests
        .try_reserve_exact(pages)
        .map_err(|_| BpiError::invalid_parameter("pages", "页数过大"))?;
    for page in range {
        let mut request = base_request.clone();
        replace_page_value(&mut request, page);
        requests.push(BatchProbeCase {
            contract: api_contract_for_request(contract, case, request)?,
            page: Some(page),
        });
    }
    Ok(requests)
}

fn page_range(value: &serde_json::Value, pages: usize) -> BpiResult<std::ops::RangeInclusive<i64>> {
    let start = value
        .as_i64()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|&page| page >= 0)
        .ok_or_else(|| BpiError::invalid_parameter("page", "页码必须是非负整数"))?;
    let end = pages
        .checked_sub(1)
        .and_then(|offset| i64::try_from(offset).ok())
        .and_then(|offset| start.checked_add(offset))
        .ok_or_else(|| BpiError::invalid_parameter("pages", "页数无效或末页超出范围"))?;
    Ok(start..=end)
}

pub fn probe_contract_for_case(
    contract: &EndpointContract,
    case: &EndpointCase,
) -> BpiResult<ApiContract> {
    let request = request_value_for_case(contract, case)?;
    api_contract_for_request(contract, case, request)
}

async fn run_history_cursor_case(
    config: &BatchRunConfig,
    accounts: &RawProbeConfig,
    contract: &EndpointContract,
    case: &EndpointCase,
    summary: &mut BatchRunSummary,
) -> BpiResult<()> {
    let mut probe_contract = probe_contract_for_case(contract, case)?;
    let mut last_cursor = None;

    let page_count = i64::try_from(config.pages)
        .map_err(|_| BpiError::invalid_parameter("pages", "页数过大"))?;
    for page_index in 1..=page_count {
        summary.attempted += 1;
        let result = execute_contract(&probe_contract, accounts).await?;
        validate_case_model(case, &result)?;
        write_probe_result(
            &config.output_root,
            contract,
            case,
            Some(page_index),
            &result,
        )?;
        summary.written += 1;

        let Some(cursor) = history_cursor_from_body(&result.response.body)? else {
            break;
        };
        if cursor.max == 0 || last_cursor.as_ref() == Some(&cursor) {
            break;
        }

        apply_history_cursor(&mut probe_contract, &cursor);
        last_cursor = Some(cursor);
    }

    Ok(())
}

fn validate_case_model(case: &EndpointCase, result: &ProbeResult) -> BpiResult<()> {
    if let Some(model) = case.response.rust_model.as_deref() {
        parse_registered_response_model(model, &result.response.body)?;
    }
    Ok(())
}

fn write_probe_result(
    root: &Path,
    contract: &EndpointContract,
    case: &EndpointCase,
    page: Option<i64>,
    result: &ProbeResult,
) -> BpiResult<()> {
    let output_path = output_path_for_case(root, contract, case, page);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            BpiError::parse(format!("failed to create {}: {err}", parent.display()))
        })?;
    }
    let risk = contract
        .risk
        .ok_or_else(|| BpiError::invalid_parameter("risk", "缺少风险等级"))?;
    let output = serde_json::to_string_pretty(&crate::sanitize::for_output(result, risk)?)?;
    fs::write(&output_path, format!("{output}\n"))
        .map_err(|err| BpiError::parse(format!("failed to write {}: {err}", output_path.display())))
}

fn request_value_for_case(
    contract: &EndpointContract,
    case: &EndpointCase,
) -> BpiResult<serde_json::Value> {
    let mut request = serde_json::to_value(&contract.request)?;
    request["auth"] = serde_json::to_value(&case.auth)?;
    Ok(request)
}

fn api_contract_for_request(
    contract: &EndpointContract,
    case: &EndpointCase,
    request: serde_json::Value,
) -> BpiResult<ApiContract> {
    let mut expect = serde_json::Map::new();
    if case.response.fixture_kind.as_deref() == Some("probe_binary_body") {
        if case.response.rust_model.is_none()
            || case.response.api_code.is_some_and(|c| c != 0)
            || case.response.api_code_text.is_some()
        {
            return Err(BpiError::invalid_parameter(
                "fixture_kind",
                "二进制回执需声明模型且不能预期业务错误",
            ));
        }
        expect.insert("binary".to_owned(), true.into());
    } else if let Some(api_code_text) = &case.response.api_code_text {
        expect.insert("api_code_text".to_owned(), api_code_text.clone().into());
    } else if let Some(api_code) = case.response.api_code {
        expect.insert("api_code".to_string(), api_code.into());
    }

    ApiContract::from_value(serde_json::json!({
        "name": format!("{}.{}", contract.name, case.name),
        "request": request,
        "expect": expect
    }))
}

fn find_page_value(value: &serde_json::Value) -> Option<&serde_json::Value> {
    value
        .get("query")
        .and_then(find_page_value_in_object)
        .or_else(|| value.get("body").and_then(find_page_value_in_object))
}

fn find_page_value_in_object(value: &serde_json::Value) -> Option<&serde_json::Value> {
    let object = value.as_object()?;
    for key in ["page", "pn", "pageNum"] {
        if let Some(value) = object.get(key) {
            return Some(value);
        }
    }
    None
}

fn replace_page_value(value: &mut serde_json::Value, page: i64) -> bool {
    replace_page_value_in_object(&mut value["query"], page)
        || replace_page_value_in_object(&mut value["body"], page)
}

fn replace_page_value_in_object(value: &mut serde_json::Value, page: i64) -> bool {
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    for key in ["page", "pn", "pageNum"] {
        if let Some(value) = object.get_mut(key) {
            *value = match value {
                serde_json::Value::String(_) => serde_json::Value::String(page.to_string()),
                _ => serde_json::Value::Number(page.into()),
            };
            return true;
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HistoryCursorPage {
    max: u64,
    view_at: u64,
    business: Option<String>,
}

fn is_history_cursor_contract(contract: &EndpointContract) -> bool {
    contract.name == "historytoview.history_list"
        || (contract.module.as_deref() == Some("historytoview")
            && contract.endpoint.as_deref() == Some("history-list"))
}

fn history_cursor_from_body(body: &serde_json::Value) -> BpiResult<Option<HistoryCursorPage>> {
    let Some(cursor) = body.pointer("/data/cursor").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let number = |key: &str| {
        let value = &cursor[key];
        value
            .as_u64()
            .or_else(|| value.as_str()?.parse::<u64>().ok())
            .ok_or_else(|| BpiError::parse(format!("历史记录游标 {key} 无效")))
    };
    Ok(Some(HistoryCursorPage {
        max: number("max")?,
        view_at: number("view_at")?,
        business: cursor.get("business").and_then(value_as_string),
    }))
}

fn apply_history_cursor(contract: &mut ApiContract, cursor: &HistoryCursorPage) {
    contract
        .request
        .query
        .insert("max".to_string(), cursor.max.to_string());
    contract
        .request
        .query
        .insert("view_at".to_string(), cursor.view_at.to_string());
    if let Some(business) = &cursor.business {
        contract
            .request
            .query
            .insert("business".to_string(), business.clone());
    }
}

fn value_as_string(value: &serde_json::Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_string)
        .or_else(|| value.as_i64().map(|value| value.to_string()))
}

fn output_path_for_case(
    root: &Path,
    contract: &EndpointContract,
    case: &EndpointCase,
    page: Option<i64>,
) -> PathBuf {
    let module = contract.module.as_deref().unwrap_or("unknown");
    let batch = contract.batch.as_deref().unwrap_or("default");
    let endpoint = contract.endpoint.as_deref().unwrap_or(&contract.name);
    let file_name = match page {
        Some(page) => format!("{}.page{page}.response.json", case.name),
        None => format!("{}.response.json", case.name),
    };
    root.join(module).join(batch).join(endpoint).join(file_name)
}

fn case_profile(case: &EndpointCase) -> &str {
    case.profile
        .as_deref()
        .or(case.auth.profile.as_deref())
        .unwrap_or("anonymous")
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
            "batch-run path must be a contract.json file or directory",
        ));
    }

    let entries = fs::read_dir(path)
        .map_err(|err| BpiError::parse(format!("failed to read {}: {err}", path.display())))?;
    for entry in entries {
        let entry = entry.map_err(|err| BpiError::parse(err.to_string()))?;
        collect_contract_files(&entry.path(), files)?;
    }
    Ok(())
}

fn env_flag(name: &str) -> bool {
    std::env::var(name).as_deref() == Ok("1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_gate_rejects_unspecified_risk() {
        assert!(enforce_risk_gate(None, BatchRunGate::default()).is_err());
    }

    #[test]
    fn risk_gate_blocks_spending_without_double_opt_in() {
        let gate = BatchRunGate {
            probe: true,
            mutating: true,
            spending: false,
            login_session: false,
        };

        let err = enforce_risk_gate(Some(ApiRisk::Spending), gate).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "BPI_SPENDING_TEST",
                ..
            }
        ));
    }

    #[test]
    fn risk_gate_allows_public_read_without_extra_opt_in() -> Result<(), BpiError> {
        enforce_risk_gate(Some(ApiRisk::PublicRead), BatchRunGate::default())
    }

    #[test]
    fn read_only_mode_skips_side_effect_risks() {
        assert!(should_skip_for_risk_mode(
            Some(ApiRisk::Mutating),
            BatchRiskMode::ReadOnly
        ));
        assert!(should_skip_for_risk_mode(
            Some(ApiRisk::Spending),
            BatchRiskMode::ReadOnly
        ));
        assert!(should_skip_for_risk_mode(
            Some(ApiRisk::LoginSession),
            BatchRiskMode::ReadOnly
        ));
        assert!(!should_skip_for_risk_mode(
            Some(ApiRisk::PrivateRead),
            BatchRiskMode::ReadOnly
        ));
    }

    #[test]
    fn probe_contract_for_case_uses_case_auth_and_expectation() -> Result<(), BpiError> {
        let contract = EndpointContract::from_slice(
            br#"{
                "name": "login.vip_info",
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/vip/web/user/info"
                },
                "cases": [
                    {
                        "name": "vip",
                        "auth": {
                            "profile": "vip",
                            "requires": ["cookie"]
                        },
                        "response": {
                            "api_code": 0
                        }
                    }
                ]
            }"#,
        )?;
        let probe = probe_contract_for_case(&contract, &contract.cases[0])?;

        assert_eq!(probe.name, "login.vip_info.vip");
        assert_eq!(probe.request.auth.profile.as_deref(), Some("vip"));
        assert!(probe.request.auth.requires_cookie());
        assert_eq!(probe.expect["api_code"], 0);
        Ok(())
    }

    #[test]
    fn replay_probe_stops_at_empty_pages_and_rejects_repeated_pages() -> BpiResult<()> {
        let contract = EndpointContract::from_slice(include_bytes!(
            "../../../tests/contracts/live/account-private-read/replay-list/contract.json"
        ))?;
        let vip = contract
            .cases
            .iter()
            .find(|c| case_profile(c) == "vip")
            .unwrap();
        let pages = probe_contracts_for_case(&contract, vip, 10)?;
        let mut response = serde_json::json!({"code":0,"data":{
            "pagination":{"page":1,"page_size":2},"replay_info":null
        }});
        assert!(pages[0].reached_last_page(&contract, &response)?);
        response["data"]["replay_info"] = serde_json::json!([]);
        assert!(pages[0].reached_last_page(&contract, &response)?);
        assert!(pages[1].reached_last_page(&contract, &response).is_err());
        assert!(pages[0].reached_last_page(&contract, &serde_json::json!({"code":-101}))?);
        Ok(())
    }

    #[test]
    fn probe_contracts_for_case_expands_query_pages() -> Result<(), BpiError> {
        let contract = EndpointContract::from_slice(
            br#"{
                "schema_version": 2,
                "name": "history.list",
                "module": "historytoview",
                "batch": "read",
                "endpoint": "history-list",
                "risk": "private-read",
                "status": "promoted",
                "profiles": ["normal"],
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/web-interface/history/cursor",
                    "query": {
                        "page": "1"
                    }
                },
                "cases": [
                    {
                        "name": "normal",
                        "auth": {
                            "profile": "normal",
                            "requires": ["cookie"]
                        },
                        "response": {
                            "api_code": 0
                        }
                    }
                ]
            }"#,
        )?;

        let cases = probe_contracts_for_case(&contract, &contract.cases[0], 3)?;

        assert_eq!(cases.len(), 3);
        assert_eq!(cases[0].page, Some(1));
        assert_eq!(cases[1].contract.request.query["page"], "2");
        assert_eq!(cases[2].contract.request.query["page"], "3");
        Ok(())
    }

    #[test]
    fn probe_contracts_for_case_expands_zero_based_body_pages() -> Result<(), BpiError> {
        let contract = EndpointContract::from_slice(
            br#"{
                "schema_version": 2,
                "name": "manga.coupons",
                "module": "manga",
                "batch": "read-core",
                "endpoint": "coupons",
                "risk": "public-read",
                "status": "promoted",
                "profiles": ["anonymous"],
                "request": {
                    "method": "POST",
                    "url": "https://manga.bilibili.com/twirp/user.v1.User/GetCoupons",
                    "body": {
                        "pageNum": 0
                    }
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "api_code": 0
                        }
                    }
                ]
            }"#,
        )?;

        let cases = probe_contracts_for_case(&contract, &contract.cases[0], 2)?;

        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].page, Some(0));
        assert_eq!(
            cases[1].contract.request.body.as_ref().unwrap()["pageNum"],
            1
        );
        Ok(())
    }

    #[test]
    fn probe_contracts_for_case_keeps_non_paginated_single_case() -> Result<(), BpiError> {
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
                    "url": "https://api.bilibili.com/x/web-interface/view",
                    "query": {
                        "bvid": "BV1xx411c7mD"
                    }
                },
                "cases": [
                    {
                        "name": "anonymous",
                        "response": {
                            "api_code": 0
                        }
                    }
                ]
            }"#,
        )?;

        let cases = probe_contracts_for_case(&contract, &contract.cases[0], 10)?;

        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].page, None);
        Ok(())
    }

    #[test]
    fn parse_profile_set_trims_and_deduplicates() -> Result<(), BpiError> {
        let profiles = parse_profile_set(" anonymous,normal,normal ")?;

        assert_eq!(
            profiles,
            ["anonymous".to_string(), "normal".to_string()]
                .into_iter()
                .collect()
        );
        Ok(())
    }

    #[test]
    fn page_range_rejects_narrowing_and_overflow() -> BpiResult<()> {
        use serde_json::json;
        assert_eq!(page_range(&json!(i64::MAX), 1)?, i64::MAX..=i64::MAX);
        assert!(page_range(&json!(i64::MAX), 2).is_err());
        assert!(page_range(&json!(0), 0).is_err());
        for value in [json!(-1), json!(u64::MAX), json!("abc"), json!(1.5)] {
            assert!(page_range(&value, 1).is_err());
        }
        Ok(())
    }

    #[test]
    fn history_cursor_preserves_large_ids_and_rejects_invalid_values() -> BpiResult<()> {
        use serde_json::json;
        let body = |max| json!({"data":{"cursor":{"max":max,"view_at":1}}});
        for max in [json!(u64::MAX), json!(u64::MAX.to_string())] {
            assert_eq!(history_cursor_from_body(&body(max))?.unwrap().max, u64::MAX);
        }
        for max in [
            json!(-1),
            json!("18446744073709551616"),
            json!(null),
            json!(0.25),
        ] {
            assert!(history_cursor_from_body(&body(max)).is_err());
        }
        assert!(history_cursor_from_body(&json!({"data":null}))?.is_none());
        Ok(())
    }

    #[test]
    fn parse_page_count_rejects_zero() {
        let err = parse_page_count("0").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "pages", .. }
        ));
    }

    #[test]
    fn history_cursor_from_body_extracts_next_query_values() {
        let body = serde_json::json!({
            "code": 0,
            "data": {
                "cursor": {
                    "max": 42,
                    "view_at": "1234567890",
                    "business": "archive",
                    "ps": 5
                }
            }
        });

        let cursor = history_cursor_from_body(&body).unwrap().unwrap();

        assert_eq!(cursor.max, 42);
        assert_eq!(cursor.view_at, 1234567890);
        assert_eq!(cursor.business.as_deref(), Some("archive"));
    }

    #[test]
    fn apply_history_cursor_updates_probe_query() -> Result<(), BpiError> {
        let contract = EndpointContract::from_slice(
            br#"{
                "schema_version": 2,
                "name": "historytoview.history_list",
                "module": "historytoview",
                "batch": "read",
                "endpoint": "history-list",
                "risk": "private-read",
                "status": "promoted",
                "profiles": ["normal"],
                "request": {
                    "method": "GET",
                    "url": "https://api.bilibili.com/x/web-interface/history/cursor",
                    "query": {
                        "ps": "5"
                    }
                },
                "cases": [
                    {
                        "name": "normal",
                        "auth": {
                            "profile": "normal",
                            "requires": ["cookie"]
                        },
                        "response": {
                            "api_code": 0
                        }
                    }
                ]
            }"#,
        )?;
        let mut probe = probe_contract_for_case(&contract, &contract.cases[0])?;

        apply_history_cursor(
            &mut probe,
            &HistoryCursorPage {
                max: 42,
                view_at: 1234567890,
                business: Some("archive".to_string()),
            },
        );

        assert_eq!(probe.request.query["ps"], "5");
        assert_eq!(probe.request.query["max"], "42");
        assert_eq!(probe.request.query["view_at"], "1234567890");
        assert_eq!(probe.request.query["business"], "archive");
        Ok(())
    }
}
