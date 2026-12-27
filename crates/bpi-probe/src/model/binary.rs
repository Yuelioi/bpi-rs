//! 验证探针保存的二进制响应封装，并将压缩弹幕交给 SDK 解析。
use base64::{Engine as _, engine::general_purpose::STANDARD};
use bpi_rs::{BpiError, BpiResult, danmaku::danmaku_xml::parse_deflate_danmaku_xml};
use serde::Deserialize;

#[derive(Deserialize)]
struct BinaryResponse<'a> {
    kind: &'a str,
    encoding: &'a str,
    content_type: &'a str,
    body_base64: &'a str,
    length: usize,
}

fn unpack(bytes: &[u8]) -> BpiResult<BinaryResponse<'_>> {
    let capture: BinaryResponse = serde_json::from_slice(bytes)?;
    if capture.kind != "binary" || capture.encoding != "base64" {
        return Err(BpiError::parse("二进制响应封装不正确"));
    }
    Ok(capture)
}

impl BinaryResponse<'_> {
    fn decode(&self) -> BpiResult<Vec<u8>> {
        let body = STANDARD
            .decode(self.body_base64)
            .map_err(|_| BpiError::parse("二进制响应 Base64 编码错误"))?;
        if body.is_empty() || body.len() != self.length {
            return Err(BpiError::parse("二进制响应为空或长度不匹配"));
        }
        Ok(body)
    }
}

pub(super) fn protobuf(bytes: &[u8]) -> BpiResult<Vec<u8>> {
    let capture = unpack(bytes)?;
    if capture.content_type != "application/octet-stream" {
        return Err(BpiError::parse("弹幕 Protobuf 内容类型不匹配"));
    }
    capture.decode()
}

pub(super) fn segment(bytes: &[u8]) -> BpiResult<()> {
    bpi_rs::danmaku::DanmakuSegment::from_slice(&protobuf(bytes)?).map(drop)
}

pub(super) fn view(bytes: &[u8]) -> BpiResult<()> {
    bpi_rs::danmaku::DanmakuView::from_slice(&protobuf(bytes)?).map(drop)
}

// 仅保留原始字节的历史接口。
pub(super) fn raw(bytes: &[u8]) -> BpiResult<()> {
    let capture = unpack(bytes)?;
    if !matches!(
        capture.content_type,
        "text/xml" | "application/octet-stream"
    ) {
        return Err(BpiError::parse("弹幕二进制响应类型不正确"));
    }
    capture.decode()?;
    Ok(())
}

pub(super) fn danmaku_xml(bytes: &[u8]) -> BpiResult<()> {
    let capture = unpack(bytes)?;
    if capture.content_type != "text/xml" {
        return Err(BpiError::parse("弹幕 XML 响应类型不正确"));
    }
    parse_deflate_danmaku_xml(&capture.decode()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_binary_contents_before_xml_decode() -> BpiResult<()> {
        let mut fixture = serde_json::json!({
            "kind":"binary", "encoding":"base64", "content_type":"text/xml",
            "length":3, "body_base64":"YWJj"
        });
        let bytes = serde_json::to_vec(&fixture)?;
        raw(&bytes)?;
        assert!(danmaku_xml(&bytes).is_err());
        fixture["length"] = 1.into();
        assert!(raw(&serde_json::to_vec(&fixture)?).is_err());
        fixture["body_base64"] = "!".into();
        assert!(raw(&serde_json::to_vec(&fixture)?).is_err());
        Ok(())
    }
}
