//! 在脱敏契约副本上一次只改一个值。用生产解码器验证边界，不改动基准样本。
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use bpi_probe::audit::contract_files;
use bpi_probe::endpoint_contract::EndpointContract;
use bpi_probe::field_audit::audit_contract_fields;
use bpi_probe::model::parse_registered_response_model;
use serde_json::{Value, json};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/contracts");
const WIDE: i64 = 1_i64 << 32;

#[test]
fn fields_cover_response_models_without_counting_request_metadata()
-> Result<(), Box<dyn std::error::Error>> {
    let report = audit_contract_fields(ROOT)?;
    let mut references = BTreeSet::new();
    let mut groups = BTreeSet::new();
    for file in contract_files(Path::new(ROOT))? {
        let body = fs::read(&file)?;
        if serde_json::from_slice::<Value>(&body)?
            .get("steps")
            .is_some()
        {
            continue;
        }
        let contract = EndpointContract::from_slice(&body)?;
        for case in contract.cases {
            if let Some(fixture) = case.response.fixture {
                let group = (contract.name.clone(), case.response.rust_model);
                references.insert((group.clone(), fixture));
                groups.insert(group);
            }
        }
    }
    assert_eq!(report.files, references.len());
    assert_eq!(report.groups.len(), groups.len());
    let mut integers = 0;
    let mut negatives = 0;
    let mut zeros_only = 0;
    for group in report.groups {
        assert!(groups.remove(&(group.endpoint, group.model.clone())));
        if group.model.is_none() {
            continue;
        }
        for (path, stat) in group.fields {
            if stat.min.is_none() || matches!(path.as_str(), "$.code" | "$.ttl") {
                continue;
            }
            integers += 1;
            negatives += usize::from(stat.negative > 0);
            zeros_only += usize::from(stat.min == Some(0) && stat.max == Some(0));
        }
    }
    assert!(groups.is_empty());
    println!(
        "{} 个去重的契约响应，已声明模型中 {integers} 条整数路径，{negatives} 条见过负数，{zeros_only} 条整数观测仅有零",
        report.files
    );
    Ok(())
}

// 只把有业务依据的字段当作带符号数。不能按 total、state、id 等通用名字全局猜测。
fn boundaries(model: &str, path: &str, value: &Value) -> &'static [i64] {
    let leaf = path.rsplit('.').next().unwrap_or_default();
    match leaf {
        "aid" | "mid" | "cid" | "uid" | "oid" | "rpid" => &[WIDE],
        "last_play_cid" | "last_play_time" => &[-1000, 0, WIDE],
        "pid" if path.ends_with(".pendant.pid") => &[-1, 0, WIDE],
        "vt" if path.ends_with(".stat.vt")
            || path.ends_with(".seasonStat.vt")
            || path.ends_with(".hour_stat.vt") =>
        {
            &[-1, 0, WIDE]
        }
        "view" | "vv" if path.ends_with(".stat.view") || path.ends_with(".stat.vv") => &[WIDE],
        "state"
            if path.ends_with(".season.state")
                || (model == "SeasonByAidData" && path == "$.data.state") =>
        {
            &[-6, 0, 1]
        }
        "state"
            if path.ends_with(".archives[].state")
                || path.ends_with(".list[].state")
                    && matches!(
                        model,
                        "PopularListData"
                            | "PopularSeriesOneData"
                            | "PreciousVideoData"
                            | "RankingListData"
                    ) =>
        {
            &[-1, 0, 1]
        }
        "archiveState" if matches!(model, "SeasonListData" | "SeasonSectionEpisodesData") => {
            &[-1, 0, 1]
        }
        "like_num" if model == "UserCardProfile" => &[WIDE],
        "playback_position" => &[-1, 0, 100],
        "progress" if matches!(model, "HistoryListData" | "ToViewListData") => &[-1, 0, 1],
        "total"
            if matches!(
                (model, path),
                ("BangumiDetailResult", "$.result.total")
                    | ("HistoryListData", "$.data.list[].total")
            ) =>
        {
            &[-1, 0, 1]
        }
        "type" if path.ends_with(".official_verify.type") || path.ends_with(".official.type") => {
            &[-1, 0, 1]
        }
        "tagid" if model == "Vec<UserFollowTag>" => &[-10, 0, 1],
        _ if value.as_i64().is_some_and(|v| v < 0) => &[0, 1],
        _ => &[],
    }
}

#[derive(Default)]
struct Coverage {
    seen: BTreeSet<(String, String)>,
    rejected: usize,
    checks: usize,
}

impl Coverage {
    fn visit(&mut self, model: &str, body: &mut Value, path: &str, pointer: &str) {
        match body.pointer(pointer).unwrap() {
            Value::Array(items) => {
                for index in 0..items.len() {
                    self.visit(
                        model,
                        body,
                        &format!("{path}[]"),
                        &format!("{pointer}/{index}"),
                    );
                }
            }
            Value::Object(object) => {
                for key in object.keys().cloned().collect::<Vec<_>>() {
                    let escaped = key.replace('~', "~0").replace('/', "~1");
                    let field = bpi_probe::field_audit::field_key(&key);
                    self.visit(
                        model,
                        body,
                        &format!("{path}.{field}"),
                        &format!("{pointer}/{escaped}"),
                    );
                }
            }
            n if n.is_i64() || n.is_u64() => {
                let cases = boundaries(model, path, n);
                let key = (model.to_owned(), path.to_owned());
                if cases.is_empty() || !self.seen.insert(key) {
                    return;
                }
                let original = std::mem::replace(body.pointer_mut(pointer).unwrap(), json!({}));
                // 不能让未建模字段、任意 JSON 或 Unknown 分支掩盖数值错误。
                assert!(
                    parse_registered_response_model(model, body).is_err(),
                    "{model} {path} 意外接受了对象"
                );
                self.rejected += 1;
                // 音量测量值本身是浮点数，某些样本恰好为负整数。
                if !path.ends_with(".volume.target_i") && !path.ends_with(".volume.target_tp") {
                    *body.pointer_mut(pointer).unwrap() = json!(1.25);
                    assert!(
                        parse_registered_response_model(model, body).is_err(),
                        "{model} {path} 意外接受了小数"
                    );
                    self.rejected += 1;
                }
                if cases.iter().any(|v| *v < 0) {
                    *body.pointer_mut(pointer).unwrap() = json!(u64::MAX);
                    assert!(
                        parse_registered_response_model(model, body).is_err(),
                        "{model} {path} 意外接受了超出有符号整数范围的数值"
                    );
                    self.rejected += 1;
                }
                for &sample in cases {
                    *body.pointer_mut(pointer).unwrap() = json!(sample);
                    assert!(
                        parse_registered_response_model(model, body).is_ok(),
                        "{model} {path} 无法接收合成边界 {sample}"
                    );
                    self.checks += 1;
                }
                *body.pointer_mut(pointer).unwrap() = original;
            }
            _ => {}
        }
    }
}

#[test]
fn numeric_boundaries_use_registered_decoders() -> Result<(), Box<dyn std::error::Error>> {
    let mut coverage = Coverage::default();
    for file in contract_files(Path::new(ROOT))? {
        let bytes = fs::read(&file)?;
        if serde_json::from_slice::<Value>(&bytes)?
            .get("steps")
            .is_some()
        {
            continue;
        }
        let contract = EndpointContract::from_slice(&bytes)?;
        let mut seen = BTreeSet::new();
        for case in contract.cases {
            let (Some(model), Some(fixture)) = (case.response.rust_model, case.response.fixture)
            else {
                continue;
            };
            if !seen.insert((model.clone(), fixture.clone())) {
                continue;
            }
            let mut body = serde_json::from_slice(&fs::read(file.with_file_name(fixture))?)?;
            parse_registered_response_model(&model, &body)?;
            coverage.visit(&model, &mut body, "$", "");
        }
    }
    println!(
        "已对 {} 条模型路径验证 {} 个可接受的边界和 {} 个应拒绝的输入",
        coverage.seen.len(),
        coverage.checks,
        coverage.rejected
    );
    for (model, path) in [
        (
            "GetSeasonsArchivesData",
            "$.data.archives[].playback_position",
        ),
        (
            "GetSeriesArchivesData",
            "$.data.archives[].playback_position",
        ),
        (
            "GetSeasonsSeriesData",
            "$.data.items_lists.seasons_list[].archives[].stat.vt",
        ),
        ("ToViewListData", "$.data.list[].stat.vt"),
        ("SeasonListData", "$.data.seasons[].season.state"),
        ("RankingListData", "$.data.list[].stat.vt"),
        ("CardData", "$.data.av*.stat.vt"),
        ("CourseInfo", "$.data.up_info.pendant.pid"),
        ("SeasonListData", "$.data.seasons[].seasonStat.vt"),
        ("HistoryListData", "$.data.list[].total"),
        ("PlayerInfoResponseData", "$.data.last_play_cid"),
        ("CommentListData", "$.data.replies[].rpid"),
    ] {
        assert!(
            coverage.seen.contains(&(model.to_owned(), path.to_owned())),
            "缺少数值边界覆盖 {model} {path}"
        );
    }
    Ok(())
}
