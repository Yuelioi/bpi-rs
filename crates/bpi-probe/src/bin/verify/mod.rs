use super::*;
use bpi_probe::{
    batch::probe_contracts_for_case,
    contract::ApiContract,
    model::{parse_registered_model, validate_binding},
    run::ContractSession,
};
use bpi_rs::ids::Bvid;
use serde_json::json;
use std::future::Future;
mod creator;
mod current;
mod extended;
pub use current::Current;
pub use extended::{Samples, extra_plan, needs};

/// 先核对身份和每日任务，再运行分页与需要列表提供编号的详情。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Login,
    Vip,
    Reward,
    Prerequisite,
    Season,
    Regular,
    Detail,
}

impl Stage {
    pub fn preflight(self) -> bool {
        matches!(self, Self::Login | Self::Vip)
    }

    pub fn for_creator(self) -> bool {
        self.preflight() || matches!(self, Self::Prerequisite | Self::Season)
    }
}

pub fn stage(n: &str) -> Stage {
    match n {
        "login.nav" => Stage::Login,
        "login.vip_info" => Stage::Vip,
        "login.daily_reward" => Stage::Reward,
        "creativecenter.videos.archives_list"
        | "creativecenter.season.list"
        | "message.unread_count"
        | "message.sessions"
        | "note.user_private_list"
        | "electric.remark_list"
        | "dynamic.feed_all" => Stage::Prerequisite,
        "creativecenter.season.info" => Stage::Season,
        "video.collection.series_info"
        | "video.collection.series_archives"
        | "dynamic.detail_pic" => Stage::Detail,
        _ => Stage::Regular,
    }
}
// 公开系列页。系列信息与视频列表都使用同一次列表查询返回的真实编号。
const SERIES_OWNER: u64 = 698_029_620;

pub fn prerequisite(name: &str) -> Option<&str> {
    match name {
        "video.collection.series_info" | "video.collection.series_archives" => {
            Some("video.collection.seasons_series_list")
        }
        "dynamic.detail_pic" => Some("opus.space_feed"),
        _ => None,
    }
}

fn id(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n > 0)
}

#[derive(Default)]
pub struct State {
    pub mid: Option<u64>,
    pub vip: bool,
    aid: Option<u64>,
    cid: Option<u64>,
    bv: Option<Bvid>,
    sid: Option<u64>,
    section: Option<u64>,
    part: Option<u64>,
    talker: Option<u64>,
    reply: bool,
    note: Option<(u64, u64, u64)>,
    remark: Option<u64>,
    dynamic: Option<u64>,
    menu: Option<u64>,
    music: Option<String>,
    series: Option<u64>,
    opus: Option<u64>,
}
impl State {
    fn observe(&mut self, n: &str, d: &Value) {
        match n {
            "login.nav" if d["isLogin"] == true => self.mid = id(&d["mid"]),
            "login.vip_info" => {
                self.vip = d["vip_status"] == 1
                    && id(&d["vip_due_date"]).is_some()
                    && id(&d["mid"]) == self.mid
            }
            "audio.hot_menu" => self.menu = id(&d["data"][0]["menuId"]),
            "audio.rank_music_list" => {
                self.music = d["list"][0]["music_id"]
                    .as_str()
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
            }
            "video.collection.seasons_series_list" => {
                self.series = id(&d["items_lists"]["series_list"][0]["meta"]["series_id"])
            }
            "creativecenter.videos.archives_list" => {
                if let Some(a) = d["arc_audits"].as_array().and_then(|l| {
                    l.iter().map(|a| &a["Archive"]).find(|a| {
                        id(&a["aid"]).is_some()
                            && a["bvid"].as_str().is_some_and(|s| Bvid::new(s).is_ok())
                    })
                }) {
                    self.aid = id(&a["aid"]);
                    self.bv = a["bvid"].as_str().and_then(|s| Bvid::new(s).ok())
                }
            }
            "creativecenter.videos.archive_videos" if id(&d["archive"]["aid"]) == self.aid => {
                self.cid = id(&d["videos"][0]["cid"]);
            }
            "creativecenter.season.list" => {
                let a = &d["seasons"][0];
                self.sid = id(&a["season"]["id"]);
                self.part = id(&a["part_episodes"][0]["aid"]);
                self.section = id(&a["sections"]["sections"][0]["id"])
            }
            "creativecenter.season.info" => {
                self.section = id(&d["sections"]["sections"][0]["id"]).or(self.section);
                self.part = id(&d["part_episodes"][0]["aid"]).or(self.part)
            }
            "message.unread_count" => self.reply = d["recv_reply"] == 0,
            "message.sessions" => {
                self.talker = d["session_list"]
                    .as_array()
                    .and_then(|l| {
                        l.iter()
                            .find(|a| a["session_type"] == 1 && a["unread_count"] == 0)
                    })
                    .and_then(|a| id(&a["talker_id"]))
            }
            "note.user_private_list" => {
                let a = &d["list"][0];
                self.note = id(&a["note_id"])
                    .zip(id(&a["arc"]["oid"]))
                    .zip(a["arc"]["oid_type"].as_u64())
                    .map(|((i, o), k)| (i, o, k))
            }
            "electric.remark_list" => self.remark = id(&d["list"][0]["id"]),
            "opus.space_feed" => {
                self.opus = d["items"].as_array().and_then(|items| {
                    items
                        .iter()
                        .filter(|item| item["cover"].is_object())
                        .find_map(|item| {
                            item["opus_id"].as_str()?.parse().ok().filter(|id| *id > 0)
                        })
                })
            }
            "dynamic.feed_all" => {
                self.dynamic = d["items"]
                    .as_array()
                    .and_then(|a| a.iter().find(|it| it["visible"] == true))
                    .and_then(|it| it["id_str"].as_str()?.parse::<u64>().ok())
            }
            _ => {}
        }
    }
    fn bind(&self, n: &str, r: &mut ApiContract) -> Option<()> {
        let q = &mut r.request.query;
        match n {
            "video.collection.seasons_series_list" => {
                q.insert("mid".into(), SERIES_OWNER.to_string());
                q.insert("page_size".into(), "20".into());
            }
            "video.collection.series_archives" => {
                q.insert("mid".into(), SERIES_OWNER.to_string());
                q.insert("series_id".into(), self.series?.to_string());
            }
            "opus.space_feed" => {
                // 固定公开样例从首屏挑选带封面的图文，再按真实编号测试详情与图片。
                q.insert("host_mid".into(), "2".into());
            }
            "dynamic.detail_pic" => {
                q.insert("id".into(), self.opus?.to_string());
            }
            "video.collection.series_info" => {
                q.insert("series_id".into(), self.series?.to_string());
            }
            "login.notice" => {
                q.insert("mid".into(), self.mid?.to_string());
            }
            "user.bangumi_follow_list" => {
                q.insert("vmid".into(), self.mid?.to_string());
            }
            "live.banned_users" => {
                q.insert("anchor_id".into(), self.mid?.to_string());
            }
            "creativecenter.videos.archive_videos" => {
                q.insert("aid".into(), self.aid?.to_string());
            }
            "creativecenter.season.aid" => {
                if let Some(id) = self.part {
                    q.insert("id".into(), id.to_string());
                }
            }
            "creativecenter.season.info" => {
                if let Some(id) = self.sid {
                    q.insert("id".into(), id.to_string());
                }
            }
            "creativecenter.season.section" => {
                if let Some(id) = self.section {
                    q.insert("id".into(), id.to_string());
                }
            }
            "video.collection.seasons_archives_list" if self.sid.is_some() => {
                q.insert("mid".into(), self.mid?.to_string());
                q.insert("season_id".into(), self.sid?.to_string());
            }
            "dynamic.detail" | "dynamic.detail_reaction" if self.dynamic.is_some() => {
                q.insert("id".into(), self.dynamic?.to_string());
            }
            "message.reply_feed" if !self.reply => return None,
            "message.session_messages" => {
                q.insert("talker_id".into(), self.talker?.to_string());
                q.insert("size".into(), "3".into());
            }
            "note.private_info" => {
                let (i, o, k) = self.note?;
                q.insert("note_id".into(), i.to_string());
                q.insert("oid".into(), o.to_string());
                q.insert("oid_type".into(), k.to_string());
            }
            _ => {}
        }
        Some(())
    }
}
// serde 的缺字段错误只包含模型声明的字段名。类型不符时原始消息可能含有私人值，严禁输出。
fn missing_field(err: &serde_json::Error) -> Option<String> {
    let msg = err.to_string();
    let (key, _) = msg.strip_prefix("missing field `")?.split_once('`')?;
    (!key.is_empty()
        && key.len() <= 48
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
    .then(|| key.to_owned())
}

#[derive(Default)]
pub struct Scan {
    pub ok: usize,
    pub failed: usize,
    pub skipped: usize,
    limited: usize,
}
impl Scan {
    fn skip(&mut self, n: &str) {
        self.skipped += 1;
        println!("SKIP {n} prerequisite")
    }
    async fn failure(&mut self, n: &str, e: BpiError) -> BpiResult<()> {
        self.failed += 1;
        if let BpiError::Decode { source } = &e
            && let Some(field) = missing_field(source)
        {
            println!("FIELD {n} {field}");
        }
        if let Some(code) = e.code() {
            println!("API {n} {code}")
        } else if let Some(s) = e.http_status() {
            println!("HTTP {n} {s}")
        } else {
            let kind = match e {
                BpiError::Decode { .. }
                | BpiError::ResponseDecode { .. }
                | BpiError::Parse { .. } => "DECODE",
                BpiError::Transport { .. } | BpiError::Network { .. } => "NETWORK",
                BpiError::MissingData => "EMPTY",
                _ => "INVALID",
            };
            println!("{kind} {n}");
        }
        if e.http_status() == Some(429) {
            return Err(e);
        }
        if matches!(e.code(), Some(-352 | -412 | -509)) || e.http_status() == Some(412) {
            self.limited += 1;
            if self.limited >= 2 {
                return Err(e);
            }
            tokio::time::sleep(Duration::from_secs(15)).await;
        }
        Ok(())
    }
    async fn one<T>(
        &mut self,
        n: &str,
        fut: impl Future<Output = BpiResult<T>>,
    ) -> BpiResult<Option<T>> {
        match paced(fut).await {
            Ok(value) => {
                self.ok += 1;
                println!("OK {n}");
                Ok(Some(value))
            }
            Err(e) => {
                self.failure(n, e).await?;
                Ok(None)
            }
        }
    }
    pub async fn contract(
        &mut self,
        c: &EndpointContract,
        session: &mut ContractSession<'_>,
        state: &mut State,
        pages: usize,
    ) -> BpiResult<()> {
        let n = c.name.as_str();
        let case = c
            .cases
            .iter()
            .find(|a| a.profile.as_deref() == Some("vip"))
            .ok_or_else(BpiError::auth_required)?;
        let model = case.response.rust_model.as_deref().unwrap_or(match n {
            "login.daily_reward" => "LoginDailyReward",
            "video_ranking.region_dynamic" => "RegionArchivesData",
            _ => "",
        });
        let mut requests = probe_contracts_for_case(c, case, pages)?
            .into_iter()
            .map(|v| v.contract);
        let mut count = 0;
        let mut cursor = None;
        while let Some(mut r) = cursor.take().or_else(|| requests.next()) {
            r.expect = json!({});
            if state.bind(n, &mut r).is_none() {
                self.skip(n);
                return Ok(());
            }
            let res = match paced(session.execute(&r)).await {
                Ok(x) => x.response,
                Err(e) => return self.failure(n, e).await,
            };
            if !(200..300).contains(&res.status) {
                return self.failure(n, BpiError::http(res.status)).await;
            }
            let b = res.body;
            if let Some(code) = b
                .get("code")
                .or_else(|| b.get("errno"))
                .and_then(Value::as_i64)
                .and_then(|x| i32::try_from(x).ok())
                .filter(|x| *x != 0)
            {
                return self.failure(n, BpiError::from_code(code)).await;
            }
            let input = serde_json::to_vec(&b)?;
            if let Err(e) =
                parse_registered_model(model, &input).and_then(|_| validate_binding(c, &input))
            {
                return self.failure(n, e).await;
            }
            let data = &b["data"];
            count += 1;
            if count == 1 {
                state.observe(n, data)
            }
            if count >= pages || empty_page(data) {
                break;
            }
            if n == "historytoview.history_list" {
                let v = &data["cursor"];
                if let (Some(max), Some(at), Some(business)) =
                    (id(&v["max"]), id(&v["view_at"]), v["business"].as_str())
                {
                    let q = &mut r.request.query;
                    if q.get("max") == Some(&max.to_string())
                        && q.get("view_at") == Some(&at.to_string())
                    {
                        break;
                    }
                    q.insert("max".into(), max.to_string());
                    q.insert("view_at".into(), at.to_string());
                    q.insert("business".into(), business.to_owned());
                    cursor = Some(r);
                }
            }
        }
        self.ok += 1;
        println!("OK {n} {count}");
        Ok(())
    }
}
fn empty_page(d: &Value) -> bool {
    let empty = |v: &Value| v.is_null() || v.as_array().is_some_and(|l| l.is_empty());
    empty(d)
        || [
            "list",
            "items",
            "archives",
            "result",
            "seasons",
            "arc_audits",
            "replies",
            "medal_list",
            "medals",
            "vlist",
            "ep_list",
            "episodes",
        ]
        .iter()
        .any(|k| d.get(k).is_some_and(empty))
        || d["has_more"] == false
        || d["has_more"] == 0
        || d["cursor"]["is_end"] == true
}
async fn paced<T>(fut: impl Future<Output = BpiResult<T>>) -> BpiResult<T> {
    tokio::time::sleep(Duration::from_millis(700)).await;
    tokio::time::timeout(Duration::from_secs(20), fut)
        .await
        .map_err(|_| BpiError::network("超时"))?
}
