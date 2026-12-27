use tokio::time::Instant;

use reqwest::{Client, RequestBuilder};

use crate::{BpiError, BpiResult};

use super::{ResponseMetadata, TransportResponse};

/// 复用一个连接池，统一检查 HTTP 状态。业务响应由协议层处理。
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: Client,
}

impl ReqwestTransport {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// 需要 Cookie 等响应头的登录接口也使用相同的 HTTP 状态与错误处理。
    pub(crate) async fn send_checked(builder: RequestBuilder) -> BpiResult<reqwest::Response> {
        let response = builder.send().await?;
        if !response.status().is_success() {
            return Err(BpiError::http(response.status().as_u16()));
        }
        Ok(response)
    }

    /// 私密请求不得把路径、临时签名、文件名或正文传给日志。
    #[cfg(feature = "creativecenter")]
    pub(crate) async fn send_private(builder: RequestBuilder) -> BpiResult<bytes::Bytes> {
        Ok(Self::send_checked(builder).await?.bytes().await?)
    }

    pub async fn send_request_builder(
        builder: RequestBuilder,
        endpoint: &str,
    ) -> BpiResult<TransportResponse> {
        // 不克隆含表单或上传流的请求，也不保留地址、查询串和请求头。
        tracing::info!(endpoint, "发送请求");
        let start = Instant::now();
        let response = Self::send_checked(builder).await?;
        let status = response.status();
        let body = response.bytes().await?;
        let duration = start.elapsed();
        tracing::info!(
            endpoint,
            status = status.as_u16(),
            duration_ms = duration.as_millis(),
            "已收到 HTTP 响应"
        );

        Ok(TransportResponse {
            metadata: ResponseMetadata {
                status: status.as_u16(),
                duration,
                api_code: None,
            },
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reqwest_transport_exposes_inner_client() {
        let client = Client::new();
        let transport = ReqwestTransport::new(client);

        let _ = transport.client();
    }
}
