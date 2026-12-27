//! UPOS 视频与封面音频上传。申请上传使用账号登录态，存储节点只收到短期上传授权。
use reqwest::{Client, Url, header::HeaderValue};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt};

use crate::creativecenter::{CreativeCenterClient, wire};
use crate::ids::Cid;
use crate::{BpiError, BpiResult};

const PREUPLOAD: &str = "https://member.bilibili.com/preupload";
const MAX_CHUNK: u64 = 64 * 1024 * 1024;
const MAX_PARTS: u64 = 100_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Profile {
    Video,
    CoverAudio,
}

impl Profile {
    fn name(self) -> &'static str {
        match self {
            Self::Video => "ugcupos/bup",
            Self::CoverAudio => "aicovers/bup",
        }
    }
}

/// 已经合并成功、可用于投稿的素材。它本身不会公开展示。
pub struct UploadedVideo {
    pub(crate) filename: String,
    pub(crate) cid: Cid,
}

impl UploadedVideo {
    /// 由预上传服务分配给该素材的标识。
    pub fn cid(&self) -> Cid {
        self.cid
    }

    /// 服务端素材名，不带扩展名。
    pub fn filename(&self) -> &str {
        &self.filename
    }
}

/// 进度仅统计存储服务已经确认接收的字节。全部分片到达后还需合并成功。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UploadProgress {
    /// 已确认上传的字节数。
    pub uploaded: u64,
    /// 源文件字节数。
    pub total: u64,
}

#[derive(Deserialize)]
struct Bucket {
    chunk_size: u64,
    auth: String,
    endpoint: String,
    biz_id: u64,
    upos_uri: String,
}

#[derive(Deserialize)]
struct Started {
    // 仅在一次分片上传中使用，不传给网页投稿的推荐接口。
    upload_id: String,
}

struct UploadedMaterial {
    key: String,
    biz_id: u64,
    upos_uri: String,
}

impl UploadedMaterial {
    fn into_video(self) -> BpiResult<UploadedVideo> {
        Ok(UploadedVideo {
            filename: self.key,
            cid: Cid::new(self.biz_id)?,
        })
    }
}

#[derive(Deserialize)]
struct Completed {
    #[serde(rename = "OK")]
    ok: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Part {
    part_number: u64,
    e_tag: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Range<'a> {
    upload_id: &'a str,
    chunks: u64,
    total: u64,
    chunk: u64,
    size: usize,
    part_number: u64,
    start: u64,
    end: u64,
}

struct Target {
    url: Url,
    auth: HeaderValue,
    chunk_size: u64,
    material: UploadedMaterial,
}

fn invalid_target() -> BpiError {
    BpiError::unsupported_response("上传节点、分片大小或授权不符合要求")
}

impl Target {
    fn from_bucket(bucket: Bucket, profile: Profile) -> BpiResult<Self> {
        // 只接受预上传协议的 //主机 形式。上传凭据不能随重定向发送给别的主机。
        let host = bucket
            .endpoint
            .strip_prefix("//")
            .ok_or_else(invalid_target)?;
        if !host.starts_with("upos-")
            || !(host.ends_with(".bilivideo.com") || host.ends_with(".bilivideo.cn"))
            || !host
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-')
            || !(1..=MAX_CHUNK).contains(&bucket.chunk_size)
            // 视频的 biz_id 会成为 CID，封面音轨则只使用 UPOS 地址，没有独立 CID。
            || (profile == Profile::Video && bucket.biz_id == 0)
            || bucket.auth.trim().is_empty()
        {
            return Err(invalid_target());
        }
        let path = bucket
            .upos_uri
            .strip_prefix("upos://")
            .ok_or_else(invalid_target)?;
        if !path.contains('/')
            || path
                .split('/')
                .any(|s| s.is_empty() || s == "." || s == "..")
            || path.contains(['?', '#', '\\', '%'])
        {
            return Err(invalid_target());
        }
        let key = Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(invalid_target)?
            .to_owned();
        let url = Url::parse(&format!("https://{host}/{path}")).map_err(|_| invalid_target())?;
        let mut auth = HeaderValue::from_str(&bucket.auth).map_err(|_| invalid_target())?;
        auth.set_sensitive(true);
        Ok(Self {
            url,
            auth,
            chunk_size: bucket.chunk_size,
            material: UploadedMaterial {
                key,
                biz_id: bucket.biz_id,
                upos_uri: bucket.upos_uri,
            },
        })
    }
}

fn file_error(error: std::io::Error) -> BpiError {
    BpiError::parse(format!("无法读取素材文件（{}）", error.kind()))
}

fn check_part(body: &bytes::Bytes) -> BpiResult<()> {
    // 空的 HTTP 成功回执没有额外业务状态。非空回执必须明确确认分片。
    if body.is_empty() || body.trim_ascii() == b"MULTIPART_PUT_SUCCESS" {
        return Ok(());
    }
    if body.trim_ascii_start().starts_with(b"{") {
        wire::check_upload(body)?;
    }
    Err(BpiError::unsupported_response("未收到分片上传成功确认"))
}

impl Target {
    async fn transfer(
        self,
        profile: Profile,
        mut reader: impl AsyncRead + Unpin,
        name: &str,
        total: u64,
        mut progress: impl FnMut(UploadProgress),
        mut send: impl AsyncFnMut(reqwest::RequestBuilder) -> BpiResult<bytes::Bytes>,
    ) -> BpiResult<UploadedMaterial> {
        let chunks = total.div_ceil(self.chunk_size);
        if !(1..=MAX_PARTS).contains(&chunks) {
            return Err(BpiError::unsupported_response("上传分片数量超出允许范围"));
        }
        let storage = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(300))
            .build()?;
        let mut start_url = self.url.clone();
        start_url.set_query(Some("uploads&output=json"));
        let init = storage
            .post(start_url)
            .header("X-Upos-Auth", self.auth.clone());
        let body = send(init).await?;
        wire::check_upload(&body)?;
        let Started { upload_id } = wire::decode(&body)?;
        if upload_id.trim().is_empty() {
            return Err(BpiError::MissingData);
        }
        let mut parts = Vec::new();
        for chunk in 0..chunks {
            let start = chunk * self.chunk_size;
            let length = (total - start).min(self.chunk_size);
            let end = start + length;
            let size = usize::try_from(length)
                .map_err(|_| BpiError::unsupported_response("分片长度超出本机可用范围"))?;
            let mut data = vec![0; size];
            reader.read_exact(&mut data).await.map_err(file_error)?;
            let range = Range {
                upload_id: &upload_id,
                chunks,
                total,
                chunk,
                size,
                part_number: chunk + 1,
                start,
                end,
            };
            let put = storage
                .put(self.url.clone())
                .header("X-Upos-Auth", self.auth.clone())
                .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
                .query(&range)
                .body(data);
            check_part(&send(put).await?)?;
            parts.push(Part {
                part_number: chunk + 1,
                e_tag: "etag",
            });
            progress(UploadProgress {
                uploaded: end,
                total,
            });
        }
        if reader.read(&mut [0u8; 1]).await.map_err(file_error)? != 0 {
            return Err(BpiError::invalid_parameter(
                "video",
                "上传期间文件大小改变，已停止合并",
            ));
        }
        let complete = storage
            .post(self.url)
            .header("X-Upos-Auth", self.auth)
            .query(&[
                ("name", name),
                ("uploadId", upload_id.as_str()),
                ("biz_id", &self.material.biz_id.to_string()),
                ("output", "json"),
                ("profile", profile.name()),
            ])
            .json(&serde_json::json!({"parts":parts}));
        let body = send(complete).await?;
        wire::check_upload(&body)?;
        let result: Completed = wire::decode(&body)?;
        if result.ok != 1 {
            return Err(BpiError::unsupported_response("素材分片合并未成功"));
        }
        Ok(self.material)
    }
}

impl CreativeCenterClient<'_> {
    /// 上传本机视频并等待分片合并，不会发布稿件。
    pub async fn upload_video(&self, path: impl AsRef<Path>) -> BpiResult<UploadedVideo> {
        self.upload_video_with_progress(path, |_| {}).await
    }

    /// 顺序读取并上传文件，每个分片确认后回调一次。取消时丢弃此异步任务即可停止后续请求。
    /// 请求失败不会自动重新上传、合并或投稿。
    pub async fn upload_video_with_progress(
        &self,
        path: impl AsRef<Path>,
        progress: impl FnMut(UploadProgress),
    ) -> BpiResult<UploadedVideo> {
        self.upload_material(Profile::Video, path.as_ref(), progress)
            .await?
            .into_video()
    }

    /// 上传用于 AI 封面推荐的 M4A 音频。音频应从同一视频提取，最大 50 MiB。
    /// 返回的 UPOS 地址供 [crate::creativecenter::media::AiCoverInput] 使用，不会自动启动生成任务。
    pub async fn upload_ai_cover_audio(&self, path: impl AsRef<Path>) -> BpiResult<String> {
        let audio = self
            .upload_material(Profile::CoverAudio, path.as_ref(), |_| {})
            .await?;
        Ok(audio.upos_uri)
    }

    async fn upload_material(
        &self,
        profile: Profile,
        path: &Path,
        progress: impl FnMut(UploadProgress),
    ) -> BpiResult<UploadedMaterial> {
        let session = self.client.session();
        if !session.has_login_cookies() {
            return Err(BpiError::auth_required());
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| BpiError::invalid_parameter("video", "请使用有效的 UTF-8 文件名"))?;
        if !tokio::fs::metadata(path)
            .await
            .map_err(file_error)?
            .is_file()
        {
            return Err(BpiError::invalid_parameter("file", "请选择普通素材文件"));
        }
        let file = tokio::fs::File::open(path).await.map_err(file_error)?;
        let metadata = file.metadata().await.map_err(file_error)?;
        if !metadata.is_file() || metadata.len() == 0 {
            return Err(BpiError::invalid_parameter(
                "file",
                "请选择非空的普通素材文件",
            ));
        }
        let total = metadata.len();
        session.ensure_current()?;
        Self::upload_stream(&session, profile, file, name, total, progress, wire::send).await
    }

    async fn upload_stream(
        session: &crate::session::RequestSession<'_>,
        profile: Profile,
        file: impl AsyncRead + Unpin,
        name: &str,
        total: u64,
        progress: impl FnMut(UploadProgress),
        mut send: impl AsyncFnMut(reqwest::RequestBuilder) -> BpiResult<bytes::Bytes>,
    ) -> BpiResult<UploadedMaterial> {
        let mut request = session
            .get(PREUPLOAD)
            .query(&[
                ("name", name),
                ("size", &total.to_string()),
                ("r", "upos"),
                ("profile", profile.name()),
                ("ssl", "0"),
                ("build", "2140000"),
            ])
            .timeout(Duration::from_secs(60));
        request = match profile {
            Profile::Video => request.query(&[("version", "2.14.0")]),
            Profile::CoverAudio => {
                if !name.to_ascii_lowercase().ends_with(".m4a") || total > 50 * 1024 * 1024 {
                    return Err(BpiError::invalid_parameter(
                        "audio",
                        "请选择不超过 50 MiB 的 M4A 音频",
                    ));
                }
                request.query(&[
                    ("version", "2.14.0.0"),
                    ("webVersion", "2.14.0"),
                    ("threads", "2"),
                ])
            }
        };
        let body = send(request).await?;
        wire::check_upload(&body)?;
        let bucket: Bucket = wire::decode(&body)?;
        session.ensure_current()?;
        Target::from_bucket(bucket, profile)?
            .transfer(profile, file, name, total, progress, send)
            .await
    }
}

#[cfg(test)]
mod tests;
