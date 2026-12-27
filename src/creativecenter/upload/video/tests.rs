use super::*;
use crate::BpiClient;
use bytes::Bytes;
use reqwest::{Method, RequestBuilder, header::COOKIE};
use serde_json::{Value, json};
use std::collections::HashMap;

fn preupload() -> Bytes {
    Bytes::from(
        json!({
            "chunk_size": 4, "biz_id": 7, "auth":"test-only-ticket",
            "endpoint":"//upos-test.bilivideo.com", "upos_uri":"upos://bucket/video-key.mp4"
        })
        .to_string(),
    )
}

#[test]
fn uploads_only_acknowledged_ranges_then_merges_in_order() -> BpiResult<()> {
    wire::offline(async {
        let client = BpiClient::builder()
            .cookie("SESSDATA=fixture; bili_jct=test; DedeUserID=7; buvid3=fixture")
            .build()?;
        let file = b"abcdefghij";
        let mut progress = vec![];
        let mut sequence = 0;
        let sender = async |builder: RequestBuilder| -> BpiResult<Bytes> {
            let request = builder.build()?;
            let query: HashMap<_, _> = request.url().query_pairs().collect();
            sequence += 1;
            if sequence == 1 {
                assert_eq!(request.method(), Method::GET);
                assert_eq!(request.url().path(), "/preupload");
                assert!(request.headers().contains_key(COOKIE));
                assert_eq!(query["name"], "测试.mp4");
                assert_eq!(query["size"], "10");
                assert_eq!(query["profile"], "ugcupos/bup");
                return Ok(preupload());
            }
            assert!(!request.headers().contains_key(COOKIE));
            assert!(request.headers()["X-Upos-Auth"].is_sensitive());
            assert_eq!(request.url().scheme(), "https");
            assert_eq!(request.url().path(), "/bucket/video-key.mp4");
            if sequence == 2 {
                assert_eq!(request.method(), Method::POST);
                assert!(query.contains_key("uploads"));
                return Ok(Bytes::from_static(br#"{"upload_id":"session"}"#));
            }
            assert_eq!(query["uploadId"], "session");
            let body = request.body().unwrap().as_bytes().unwrap();
            match sequence {
                3..=5 => {
                    let i = sequence - 3;
                    assert_eq!(request.method(), Method::PUT);
                    assert_eq!(query["chunks"], "3");
                    assert_eq!(query["chunk"], i.to_string());
                    assert_eq!(query["partNumber"], (i + 1).to_string());
                    assert_eq!(query["start"], (i * 4).to_string());
                    assert_eq!(query["end"], ((i + 1) * 4).min(file.len()).to_string());
                    assert_eq!(query["size"], body.len().to_string());
                    assert_eq!(body, &file[i * 4..((i + 1) * 4).min(file.len())]);
                    Ok(Bytes::new())
                }
                6 => {
                    assert_eq!(request.method(), Method::POST);
                    assert_eq!(query["biz_id"], "7");
                    let parts: Value = serde_json::from_slice(body)?;
                    assert_eq!(
                        parts,
                        json!({"parts":[{"partNumber":1,"eTag":"etag"},{"partNumber":2,"eTag":"etag"},{"partNumber":3,"eTag":"etag"}]})
                    );
                    Ok(Bytes::from_static(br#"{"OK":1}"#))
                }
                _ => panic!("不应有额外请求"),
            }
        };
        let video = client
            .creativecenter()
            .upload_stream(
                Profile::Video,
                &file[..],
                "测试.mp4",
                10,
                |p| progress.push((p.uploaded, p.total)),
                sender,
            )
            .await?
            .into_video()?;
        assert_eq!(video.filename(), "video-key");
        assert_eq!(video.cid().get(), 7);
        assert_eq!(sequence, 6);
        assert_eq!(progress, [(4, 10), (8, 10), (10, 10)]);
        Ok(())
    })
}

#[test]
fn stops_before_merge_on_failed_part_or_changed_length() -> BpiResult<()> {
    wire::offline(async {
        let client = BpiClient::new()?;
        for (source, calls, confirmed) in [
            (&b"abcdefgh"[..], 4, 4),
            (&b"abc"[..], 2, 0),
            (&b"abcde"[..], 3, 4),
        ] {
            let mut n = 0;
            let mut uploaded = 0;
            let sender = async |_: RequestBuilder| -> BpiResult<Bytes> {
                n += 1;
                match n {
                    1 => Ok(preupload()),
                    2 => Ok(Bytes::from_static(br#"{"upload_id":"session"}"#)),
                    3 => Ok(Bytes::new()),
                    4 => Err(BpiError::http(503)),
                    _ => panic!("失败后不得重发或合并"),
                }
            };
            let result = client
                .creativecenter()
                .upload_stream(
                    Profile::Video,
                    source,
                    "a.mp4",
                    if source.len() == 8 { 8 } else { 4 },
                    |p| uploaded = p.uploaded,
                    sender,
                )
                .await;
            assert!(result.is_err());
            assert_eq!((n, uploaded), (calls, confirmed));
        }
        Ok(())
    })
}

#[test]
fn rejects_untrusted_targets_before_sending_auth() -> BpiResult<()> {
    for host in [
        "//attacker.invalid",
        "//upos-b.bilivideo.com@attacker.invalid",
        "//upos-test.bilivideo.com/redirect",
        "//upos-eb.bilivideo.com.evil.test",
    ] {
        let mut bucket: Bucket = wire::decode(&preupload())?;
        bucket.endpoint = host.to_owned();
        assert!(Target::from_bucket(bucket, Profile::Video).is_err());
    }
    for size in [0, MAX_CHUNK + 1] {
        let mut bucket: Bucket = wire::decode(&preupload())?;
        bucket.chunk_size = size;
        assert!(Target::from_bucket(bucket, Profile::Video).is_err());
    }
    let mut bucket: Bucket = wire::decode(&preupload())?;
    bucket.biz_id = 0;
    assert!(Target::from_bucket(bucket, Profile::Video).is_err());
    Ok(())
}

#[test]
fn merge_requires_positive_confirmation() -> BpiResult<()> {
    wire::offline(async {
        let client = BpiClient::new()?;
        let mut responses = [
            preupload(),
            Bytes::from_static(br#"{"upload_id":"session"}"#),
            Bytes::new(),
            Bytes::from_static(br#"{"OK":0}"#),
        ]
        .into_iter();
        let failed = client
            .creativecenter()
            .upload_stream(
                Profile::Video,
                &b"abcd"[..],
                "a.mp4",
                4,
                |_| {},
                async |_: RequestBuilder| Ok(responses.next().unwrap()),
            )
            .await;
        assert!(matches!(failed, Err(BpiError::UnsupportedResponse { .. })));
        assert!(responses.next().is_none());
        Ok(())
    })
}

#[test]
fn rejected_chunk_never_advances_progress_or_merges() -> BpiResult<()> {
    wire::offline(async {
        let client = BpiClient::new()?;
        for rejected in [
            r#"{"code":-101}"#,
            r#"{"OK":0}"#,
            r#"{"code":0}"#,
            "<html>blocked</html>",
            "MULTIPART_PUT_FAILED",
        ] {
            let mut n = 0;
            let failed = client
                .creativecenter()
                .upload_stream(
                    Profile::Video,
                    &b"abcd"[..],
                    "a.mp4",
                    4,
                    |_| panic!("失败分片不能报告进度"),
                    async |req: RequestBuilder| {
                        n += 1;
                        match n {
                            1 => Ok(preupload()),
                            2 => Ok(Bytes::from_static(br#"{"upload_id":"session"}"#)),
                            3 => {
                                assert_eq!(
                                    req.build()?.headers()[reqwest::header::CONTENT_TYPE],
                                    "application/octet-stream"
                                );
                                Ok(Bytes::from(rejected))
                            }
                            _ => panic!("分片失败后不应合并或重试"),
                        }
                    },
                )
                .await;
            assert!(failed.is_err());
            assert_eq!(n, 3);
            if rejected.contains("-101") {
                assert_eq!(failed.err().unwrap().code(), Some(-101));
            }
        }
        check_part(&Bytes::from_static(b"MULTIPART_PUT_SUCCESS\r\n"))?;
        assert!(
            wire::check_upload(&Bytes::from_static(br#"{"OK":0,"upload_id":"ignored"}"#)).is_err()
        );
        Ok(())
    })
}

#[test]
fn cover_audio_uses_dedicated_profile_and_returns_uri_only_after_merge() -> BpiResult<()> {
    wire::offline(async {
        let client = BpiClient::builder()
            .cookie("SESSDATA=fixture; bili_jct=test; DedeUserID=7; buvid3=fixture")
            .build()?;
        let creator = client.creativecenter();
        for (name, length) in [("movie.mp4", 4), ("big.m4a", 50 * 1024 * 1024 + 1)] {
            let result = creator
                .upload_stream(
                    Profile::CoverAudio,
                    &b"abcd"[..],
                    name,
                    length,
                    |_| {},
                    async |_: RequestBuilder| -> BpiResult<Bytes> {
                        panic!("音频无效时不应申请预上传")
                    },
                )
                .await;
            assert!(result.is_err());
        }
        let mut count = 0;
        let sender = async |builder: RequestBuilder| -> BpiResult<Bytes> {
            let req = builder.build()?;
            let q: HashMap<_, _> = req.url().query_pairs().collect();
            count += 1;
            if count == 1 {
                assert!(req.headers().contains_key(COOKIE));
                assert_eq!(q["profile"], "aicovers/bup");
                assert_eq!(q["name"], "voice.m4a");
                assert_eq!(q["webVersion"], "2.14.0");
                let mut bucket: Value = serde_json::from_slice(&preupload())?;
                bucket["upos_uri"] = json!("upos://bucket/clip.m4a");
                bucket["biz_id"] = json!(0);
                return Ok(Bytes::from(bucket.to_string()));
            }
            assert!(!req.headers().contains_key(COOKIE));
            assert_eq!(req.url().path(), "/bucket/clip.m4a");
            match count {
                2 => Ok(Bytes::from_static(br#"{"upload_id":"voice-session"}"#)),
                3 => Ok(Bytes::new()),
                4 => {
                    assert_eq!(q["profile"], "aicovers/bup");
                    assert_eq!(q["biz_id"], "0");
                    assert_eq!(q["uploadId"], "voice-session");
                    Ok(Bytes::from_static(br#"{"OK":1}"#))
                }
                _ => panic!("不应继续创建任务或上传"),
            }
        };
        let result = creator
            .upload_stream(
                Profile::CoverAudio,
                &b"abcd"[..],
                "voice.m4a",
                4,
                |_| {},
                sender,
            )
            .await?;
        assert_eq!(result.upos_uri, "upos://bucket/clip.m4a");
        assert_eq!(count, 4);
        Ok(())
    })
}
