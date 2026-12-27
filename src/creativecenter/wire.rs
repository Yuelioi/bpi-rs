//! 投稿请求含临时凭据、稿件信息或文件名。错误和日志中不保留请求地址。
use bytes::Bytes;
use reqwest::RequestBuilder;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{ApiEnvelope, BpiError, BpiResult};

pub(super) async fn required<T: DeserializeOwned>(request: RequestBuilder) -> BpiResult<T> {
    payload(&send(request).await?)?.ok_or(BpiError::MissingData)
}

pub(super) async fn send(request: RequestBuilder) -> BpiResult<Bytes> {
    let response = request.send().await.map_err(reqwest::Error::without_url)?;
    if !response.status().is_success() {
        return Err(BpiError::http(response.status().as_u16()));
    }
    Ok(response
        .bytes()
        .await
        .map_err(reqwest::Error::without_url)?)
}

pub(super) fn decode<T: DeserializeOwned>(body: &Bytes) -> BpiResult<T> {
    serde_json::from_slice(body).map_err(|e| BpiError::response_decode(e, body.clone()))
}

/// 写请求必须有明确的业务状态。错误回执中的 data 不一定符合成功模型。
pub(super) fn payload<T: DeserializeOwned>(body: &Bytes) -> BpiResult<Option<T>> {
    #[derive(Deserialize)]
    struct Status {
        code: i32,
    }
    let status: Status = decode(body)?;
    if status.code != 0 {
        return Err(BpiError::from_code(status.code));
    }
    decode::<ApiEnvelope<T>>(body)?.into_optional_payload()
}

/// 上传服务成功时返回专用结构，业务拒绝时仍可能返回平台错误码。
pub(super) fn check_upload(body: &Bytes) -> BpiResult<()> {
    #[derive(Deserialize)]
    struct UploadStatus {
        code: Option<i32>,
        #[serde(rename = "OK")]
        ok: Option<i32>,
    }
    let status: UploadStatus = decode(body)?;
    if let Some(code) = status.code.filter(|&c| c != 0) {
        return Err(BpiError::from_code(code));
    }
    if status.ok.is_some_and(|ok| ok != 1) {
        return Err(BpiError::unsupported_response("上传服务拒绝了请求"));
    }
    Ok(())
}

/// 只允许立即完成的内存操作。测试不创建 Tokio 运行时，也不等待网络或文件事件。
#[cfg(test)]
pub(super) fn offline<T>(work: impl Future<Output = T>) -> T {
    use std::task::{Context, Poll, Waker};

    let mut context = Context::from_waker(Waker::noop());
    match std::pin::pin!(work).poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("离线模拟必须使用立即就绪的输入和响应"),
    }
}
