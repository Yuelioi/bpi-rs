//! 只连接测试进程自身的临时端口。覆盖从 SDK 组装请求到调用方拿到结果的完整路径。
use bpi_rs::{BilibiliRequest, BpiClient, BpiError};
use serde_json::Value;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

#[tokio::test]
async fn transport_distinguishes_delivery_from_business_success() {
    let client = BpiClient::builder()
        .cookie("SESSDATA=synthetic")
        .build()
        .unwrap();
    for (status, body) in [
        ("200 OK", r#"{"code":0}"#),
        ("200 OK", r#"{"message":"failure"}"#),
        ("200 OK", r#"{"code":-101,"data":"wrong type"}"#),
        ("302 Found", r#"{"code":0}"#),
        ("503 Service Unavailable", r#"{"code":0}"#),
    ] {
        let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/test", server.local_addr().unwrap());
        let reply = async {
            let (mut stream, _) = server.accept().await.unwrap();
            let mut request = Vec::new();
            let mut chunk = [0u8; 512];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                assert!(n > 0 && request.len() < 8192);
                request.extend_from_slice(&chunk[..n]);
            }
            let text = String::from_utf8_lossy(&request).to_ascii_lowercase();
            assert!(text.starts_with("post /test "));
            assert!(!text.contains("cookie:"));
            assert_eq!(text.matches("user-agent:").count(), 1);
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nLocation: /elsewhere\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        };
        let send = client
            .post(&url)
            .send_bpi_optional_payload::<Vec<Value>>("test.receipt");
        let (_, result) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            tokio::join!(reply, send)
        })
        .await
        .unwrap();
        match status {
            "302 Found" => assert_eq!(result.unwrap_err().http_status(), Some(302)),
            "503 Service Unavailable" => assert_eq!(result.unwrap_err().http_status(), Some(503)),
            _ if body.contains("failure") => {
                let err = result.unwrap_err();
                assert!(matches!(err, BpiError::ResponseDecode { .. }));
                assert_eq!(err.response_body(), Some(body.as_bytes()));
            }
            _ if body.contains("-101") => assert_eq!(result.unwrap_err().code(), Some(-101)),
            _ => assert!(result.unwrap().is_none()),
        }
    }
}

#[tokio::test]
async fn transport_error_does_not_expose_query_or_path() {
    // 保留一个无监听端的已绑定端口，确保请求只在本机失败。
    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let url = format!(
        "http://{}/private-name?refresh_token=private-token",
        socket.local_addr().unwrap()
    );
    let err = BpiClient::builder()
        .timeout(std::time::Duration::from_millis(500))
        .build()
        .unwrap()
        .get(&url)
        .send_request("test.failed")
        .await
        .unwrap_err();
    assert!(matches!(err, BpiError::Transport { .. }));
    assert!(!format!("{err} {err:?}").contains("private-"));
}
