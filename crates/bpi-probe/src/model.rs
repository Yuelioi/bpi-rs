//! 离线契约和实时探针使用同一组 SDK 响应模型。
//! 只有契约明确标注为可选的模型才接受成功响应缺少数据。

mod binary;
mod registry;

use bpi_rs::{ApiEnvelope, BpiError, BpiResult, search::hot::HotWordDataResponse};
use serde::de::DeserializeOwned;

/// 验证实时探针取得的 JSON 或二进制封装。
pub fn parse_registered_response_model(model: &str, body: &serde_json::Value) -> BpiResult<bool> {
    parse_registered_model(model, &serde_json::to_vec(body)?)
}

/// 成功时返回 true。模型名未注册、业务失败和数据结构变化都会中止校验。
pub fn parse_registered_model(model: &str, bytes: &[u8]) -> BpiResult<bool> {
    let decode = registry::decoder(model)?;
    // serde 的原始错误可能包含响应中的字符串，只报告类型和位置。
    decode(bytes).map_err(|err| match err {
        BpiError::Decode { source } => BpiError::parse(format!(
            "契约响应与 {model} 不匹配（第 {} 行，第 {} 列）",
            source.line(),
            source.column()
        )),
        BpiError::Api { code, .. } => BpiError::from_code(code),
        other => other,
    })?;
    Ok(true)
}

fn required<T: DeserializeOwned>(bytes: &[u8]) -> BpiResult<()> {
    ApiEnvelope::<T>::from_slice(bytes)?.into_payload()?;
    Ok(())
}

fn optional<T: DeserializeOwned>(bytes: &[u8]) -> BpiResult<()> {
    ApiEnvelope::<T>::from_slice(bytes)?.into_optional_payload()?;
    Ok(())
}

// 热搜词的 list 在根节点，直接用 SDK 返回结构解析。
fn hotwords(bytes: &[u8]) -> BpiResult<()> {
    let response: HotWordDataResponse = serde_json::from_slice(bytes)?;
    if response.code != 0 {
        return Err(BpiError::unsupported_response("热搜词请求失败"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_registered_history_model() -> BpiResult<()> {
        let bytes = include_bytes!(
            "../../../tests/contracts/historytoview/read/history-list/responses/authenticated.success.json"
        );
        assert!(parse_registered_model("HistoryListData", bytes)?);
        Ok(())
    }

    #[test]
    fn rejects_unregistered_model_even_with_valid_envelope() {
        assert!(parse_registered_model("UnknownModel", br#"{"code":0,"data":1}"#).is_err());
    }

    #[test]
    fn optional_payload_still_checks_code_and_element_types() -> BpiResult<()> {
        let missing = br#"{"code":0,"data":null}"#;
        assert!(parse_registered_model("Vec<String>", missing).is_err());
        assert!(parse_registered_model("Option<Vec<String>>", missing)?);
        let invalid = serde_json::json!({"code":0,"data":[1]});
        assert!(parse_registered_response_model("Option<Vec<String>>", &invalid).is_err());
        let denied = br#"{"code":-101,"data":null}"#;
        assert_eq!(
            parse_registered_model("Option<Vec<String>>", denied)
                .unwrap_err()
                .code(),
            Some(-101)
        );
        Ok(())
    }

    #[test]
    fn type_errors_do_not_echo_response_values() {
        let err = parse_registered_model("i32", br#"{"code":0,"data":"synthetic-private-value"}"#)
            .unwrap_err();
        assert!(!format!("{err:?}").contains("synthetic-private-value"));
    }
}
