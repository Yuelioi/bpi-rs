//! 只审计契约引用的响应。数组下标归并，动态数字键不进入报告。
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::audit::contract_files;
use crate::endpoint_contract::{ApiRisk, EndpointContract};
use crate::{BpiError, BpiResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldValueKind {
    Object,
    Array,
    String,
    NumericString,
    Integer,
    Float,
    Bool,
    Null,
}

#[derive(Default, Serialize)]
pub struct FieldStat {
    pub count: usize,
    pub missing: usize,
    pub nulls: usize,
    pub numeric_strings: usize,
    pub negative: usize,
    pub zero: usize,
    pub positive: usize,
    pub value_kinds: BTreeSet<FieldValueKind>,
    // 仅在内存中保留精确整数范围。i128 可同时覆盖 i64 和 u64。
    #[serde(skip)]
    pub min: Option<i128>,
    #[serde(skip)]
    pub max: Option<i128>,
    #[serde(skip)]
    objects: usize,
}

impl FieldStat {
    fn observe(&mut self, value: &Value) {
        self.count += 1;
        let kind = match value {
            Value::Object(_) => {
                self.objects += 1;
                FieldValueKind::Object
            }
            Value::Array(_) => FieldValueKind::Array,
            Value::String(s) => {
                let digits = s.strip_prefix('-').unwrap_or(s);
                if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                    self.numeric_strings += 1;
                    FieldValueKind::NumericString
                } else {
                    FieldValueKind::String
                }
            }
            Value::Number(n) => {
                if let Some(i) = n
                    .as_i64()
                    .map(i128::from)
                    .or_else(|| n.as_u64().map(i128::from))
                {
                    match i.cmp(&0) {
                        std::cmp::Ordering::Less => self.negative += 1,
                        std::cmp::Ordering::Equal => self.zero += 1,
                        std::cmp::Ordering::Greater => self.positive += 1,
                    }
                    self.min = Some(self.min.map_or(i, |v| v.min(i)));
                    self.max = Some(self.max.map_or(i, |v| v.max(i)));
                    FieldValueKind::Integer
                } else {
                    FieldValueKind::Float
                }
            }
            Value::Bool(_) => FieldValueKind::Bool,
            Value::Null => {
                self.nulls += 1;
                FieldValueKind::Null
            }
        };
        self.value_kinds.insert(kind);
    }
}

#[derive(Default, Serialize)]
pub struct FieldAuditReport {
    pub files: usize,
    pub groups: Vec<FieldGroup>,
}

#[derive(Serialize)]
pub struct FieldGroup {
    pub endpoint: String,
    pub model: Option<String>,
    pub public: bool,
    pub fields: BTreeMap<String, FieldStat>,
}

#[derive(Default)]
struct Observations {
    fields: BTreeMap<String, FieldStat>,
    // 仅有父对象时才能判断字段缺失。数组元素与对象键分别统计。
    parents: BTreeMap<String, (String, usize)>,
}

/// 归并以业务标识作为键的对象，区分视频、专栏与直播卡片。
pub fn field_key(key: &str) -> &str {
    for (prefix, pattern) in [("av", "av*"), ("cv", "cv*"), ("live", "live*")] {
        if key
            .strip_prefix(prefix)
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return pattern;
        }
    }
    if key
        .as_bytes()
        .windows(5)
        .any(|w| w.iter().all(u8::is_ascii_digit))
    {
        return "*";
    }
    if key.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && key
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
    {
        key
    } else {
        "*"
    }
}

impl Observations {
    fn collect(&mut self, path: &str, value: &Value) {
        self.fields
            .entry(path.to_owned())
            .or_default()
            .observe(value);
        match value {
            Value::Object(map) => {
                let mut present = BTreeSet::new();
                for (key, child) in map {
                    let key = field_key(key);
                    let child_path = format!("{path}.{key}");
                    if present.insert(key) {
                        self.parents
                            .entry(child_path.clone())
                            .or_insert_with(|| (path.to_owned(), 0))
                            .1 += 1;
                    }
                    self.collect(&child_path, child);
                }
            }
            Value::Array(items) => {
                let child_path = format!("{path}[]");
                for item in items {
                    self.collect(&child_path, item);
                }
            }
            _ => {}
        }
    }

    fn finish(mut self) -> BTreeMap<String, FieldStat> {
        for (path, (parent, present)) in self.parents {
            let missing = self.fields[&parent].objects - present;
            if let Some(stat) = self.fields.get_mut(&path) {
                stat.missing = missing;
            }
        }
        self.fields
    }
}

fn read_json(path: &Path) -> BpiResult<Value> {
    let bytes = fs::read(path)
        .map_err(|err| BpiError::parse(format!("读取 {} 失败 {err}", path.display())))?;
    serde_json::from_slice(&bytes)
        .map_err(|_| BpiError::parse(format!("JSON 无效 {}", path.display())))
}

pub fn audit_contract_fields(root: impl AsRef<Path>) -> BpiResult<FieldAuditReport> {
    let root = root.as_ref();
    let mut report = FieldAuditReport::default();
    if root.is_file() && !root.ends_with("contract.json") {
        let mut stats = Observations::default();
        stats.collect("$", &read_json(root)?);
        report.files = 1;
        report.groups.push(FieldGroup {
            endpoint: "single".into(),
            model: None,
            public: false,
            fields: stats.finish(),
        });
        return Ok(report);
    }
    for file in contract_files(root)? {
        let bytes = fs::read(&file).map_err(|err| BpiError::parse(err.to_string()))?;
        if serde_json::from_slice::<Value>(&bytes)?
            .get("steps")
            .is_some()
        {
            continue;
        }
        let contract = EndpointContract::from_slice(&bytes)?;
        let mut groups = BTreeMap::<Option<String>, Observations>::new();
        let mut seen = BTreeSet::new();
        for case in contract.cases {
            let Some(fixture) = case.response.fixture else {
                continue;
            };
            let model = case.response.rust_model;
            if !seen.insert((model.clone(), fixture.clone())) {
                continue;
            }
            let path = file.with_file_name(&fixture);
            let value = read_json(&path)?;
            groups.entry(model).or_default().collect("$", &value);
            report.files += 1;
        }
        for (model, group) in groups {
            report.groups.push(FieldGroup {
                endpoint: contract.name.clone(),
                model,
                public: contract.risk == Some(ApiRisk::PublicRead),
                fields: group.finish(),
            });
        }
    }
    if report.files == 0 {
        return Err(BpiError::invalid_parameter(
            "path",
            "没有可统计的契约响应样本",
        ));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn field_audit_collapses_array_indices() {
        let mut stats = Observations::default();
        stats.collect("$", &json!({"data":{"list":[{"owner":{"mid":1,"name":"a"}},{"owner":{"mid":2,"name":"b"}}]}}));
        let fields = stats.finish();
        assert_eq!(fields["$.data.list[].owner.mid"].count, 2);
        assert_eq!(fields["$.data.list[].owner.name"].count, 2);
        assert!(
            fields["$.data.list[].owner.mid"]
                .value_kinds
                .contains(&FieldValueKind::Integer)
        );
    }

    #[test]
    fn ranges_and_presence_use_actual_parent_objects() {
        let mut stats = Observations::default();
        stats.collect(
            "$",
            &json!({"list":[{"v":-1},{"v":null},{},null,{"v":"-1"},{"v":0}]}),
        );
        stats.collect(
            "$",
            &json!({"list":[{"v":u64::MAX},{"v":i64::MIN},{"v":1.5},{"v":"none"}]}),
        );
        let fields = stats.finish();
        let v = &fields["$.list[].v"];
        assert_eq!(
            (v.count, v.missing, v.nulls, v.numeric_strings),
            (8, 1, 1, 1)
        );
        assert_eq!((v.negative, v.zero, v.positive), (2, 1, 1));
        assert_eq!(
            (v.min, v.max),
            (Some(i128::from(i64::MIN)), Some(i128::from(u64::MAX)))
        );
        assert!(v.value_kinds.contains(&FieldValueKind::Float));
        assert!(v.value_kinds.contains(&FieldValueKind::String));
    }

    #[test]
    fn card_keys_share_a_path_but_count_the_parent_once() {
        let mut stats = Observations::default();
        stats.collect("$", &json!([{"av11":{},"cv11":{},"cv12":{}},{"av12":{}}]));
        let fields = stats.finish();
        assert_eq!((fields["$[].cv*"].count, fields["$[].cv*"].missing), (2, 1));
        assert_eq!(fields["$[].av*"].missing, 0);
    }

    #[test]
    fn scalar_arrays_and_dynamic_keys_do_not_leak_identifiers() {
        let mut stats = Observations::default();
        stats.collect("$", &json!([{"12345":[1,2],"98765":[-1]},{}]));
        let fields = stats.finish();
        assert_eq!(fields["$[].*"].missing, 1);
        assert_eq!(fields["$[].*[]"].count, 3);
        assert_eq!(fields["$[].*[]"].negative, 1);
        assert!(!serde_json::to_string(&fields).unwrap().contains("12345"));
    }
}
