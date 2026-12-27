//! 扩展只读取自有账号或公开样例。不扫描 ID，不领取券，不申请风纪案件。
//! 查询不到前置项时跳过相关详情。每个响应都使用 SDK 对应的强类型解码器。
use super::*;
use bpi_rs::api::{Encoding, Endpoint, Reply, Signing};

/// 筛选只收窄已审核的扩展只读集。禁止任意 URL、未知名称和重复请求。
pub fn extra_plan(
    known: &BTreeSet<(&str, &str)>,
    filter: Option<(&str, &str)>,
) -> Result<Vec<Endpoint>, &'static str> {
    let mut list: Vec<_> = api::ALL
        .iter()
        .copied()
        .filter(|ep| ep.is_read() && !known.contains(&(ep.method(), ep.url())))
        .collect();
    // 前置项排在详情前面。将需要网页环境的分区列表放在最后，保留全局限流停止策略。
    list.sort_by_key(|ep| match ep.name() {
        "live_area.LIST" => 2,
        name if dependency(name).is_some() => 1,
        _ => 0,
    });
    match filter {
        Some(("--after", name)) => {
            let pos = list
                .iter()
                .position(|ep| ep.name() == name)
                .ok_or("未知起点")?;
            list.drain(..=pos);
        }
        Some(("--only", names)) => {
            let mut wanted: BTreeSet<_> = names.split(',').collect();
            if wanted.len() != names.split(',').count() {
                return Err("重复的只读入口");
            }
            wanted.extend(names.split(',').filter_map(dependency));
            list.retain(|ep| wanted.contains(ep.name()));
            if list.len() != wanted.len() {
                return Err("未知或重复的只读入口");
            }
        }
        Some(_) => return Err("无效的筛选参数"),
        None => {}
    }
    Ok(list)
}

pub fn needs(contract: &str, extra: &[Endpoint]) -> bool {
    if stage(contract).preflight() {
        return true;
    }
    extra.iter().any(|ep| {
        matches!(
            (contract, ep.name()),
            (
                "creativecenter.videos.archives_list",
                "creative_center.ARCHIVE_EDITS"
                    | "creative_center.ARCHIVE_PAGES"
                    | "interactive_video.VIDEOLIST"
                    | "video_uploader.UPLOAD_ARGS"
                    | "creative_center.DANMAKU_MANAGER_SEARCH"
            ) | (
                "creativecenter.season.list",
                "user.CHANNEL_SERIES_SEASON_INFO"
            ) | (
                "creativecenter.videos.archive_videos",
                "creative_center.DANMAKU_MANAGER_SEARCH"
            ) | ("opus.space_feed", "opus.DETAIL")
                | ("message.sessions", "session.GET_SESSION_DETAIL")
                | (
                    "audio.hot_menu",
                    "audio.LIST_INFO_INFO" | "audio.LIST_INFO_SONG_LIST" | "audio.LIST_INFO_TAG"
                )
                | (
                    "audio.rank_music_list",
                    "music.DETAIL" | "music.VIDEO_RECOMMEND_LIST"
                )
        ) || (contract == "dynamic.feed_all" && ep.fields().0.split(',').any(|f| f == "dynamic_id"))
    })
}

/// 仅在显式点选相应查询时读取本进程的样例。全量计划绝不意外读取私人房间。
#[derive(Default)]
pub struct Samples {
    room: Option<std::num::NonZeroU64>,
    qa_author: Option<std::num::NonZeroU64>,
}

impl Samples {
    pub fn selected(
        filter: Option<(&str, &str)>,
        get: impl Fn(&str) -> Option<std::ffi::OsString>,
    ) -> Result<Self, &'static str> {
        let Some(("--only", spec)) = filter else {
            return Ok(Self::default());
        };
        let selected = |a: &str, b: &str| spec.split(',').any(|s| s == a || s == b);
        let read = |key| {
            get(key)
                .map(|raw| {
                    raw.to_str()
                        .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
                        .and_then(|s| s.parse::<std::num::NonZeroU64>().ok())
                        .ok_or("样例编号必须为非零十进制整数")
                })
                .transpose()
        };
        let mut values = Self::default();
        if selected("watchroom.INFO", "watchroom.SEASON") {
            values.room = read("BPI_VERIFY_WATCH_ROOM_ID")?;
        }
        if selected("user.UPOWER_QA_LIST", "user.UPOWER_QA_DETAIL") {
            values.qa_author = read("BPI_VERIFY_QA_UP_MID")?;
        }
        Ok(values)
    }
}

/// 临时保存前置查询返回的编号，不从历史日志或枚举范围猜测。
#[derive(Default)]
struct Context {
    samples: Samples,
    playback: Option<(u64, u64)>,
    block: Option<u64>,
    case: Option<String>,
    topic: Option<u64>,
    lottery: Option<(u64, u64)>,
    question: Option<u64>,
    phase: Option<u64>,
    comic: Option<u64>,
}

impl Context {
    fn validate(&mut self, ep: Endpoint, bytes: &[u8]) -> BpiResult<()> {
        use bpi_rs::api::typed;
        match ep.name() {
            "opus.DETAIL" => {
                let api::models::opus::OpusResponse::Article(article) =
                    typed::opus::DETAIL.decode(bytes)?
                else {
                    return Err(BpiError::MissingData);
                };
                if article.id_str.is_empty() || article.modules.is_empty() {
                    return Err(BpiError::MissingData);
                }
            }
            "black_room.INFO" => {
                self.block = typed::black_room::INFO
                    .decode(bytes)?
                    .into_iter()
                    .find(|v| v.id > 0)
                    .map(|entry| entry.id);
            }
            "black_room.JURY_CASE_LIST" => {
                self.case = typed::black_room::JURY_CASE_LIST
                    .decode(bytes)?
                    .list
                    .into_iter()
                    .flatten()
                    .map(|c| c.case_id)
                    .find(|id| !id.trim().is_empty());
            }
            "topic.SEARCH" => {
                self.topic = typed::topic::SEARCH
                    .decode(bytes)?
                    .topic_items
                    .into_iter()
                    .flatten()
                    .map(|t| t.id)
                    .find(|i| *i > 0);
            }
            "garb.DLC_LIST" => {
                self.lottery = typed::garb::DLC_LIST
                    .decode(bytes)?
                    .list
                    .into_iter()
                    .find(|a| a.act_id > 0 && a.lottery_id > 0)
                    .map(|a| (a.act_id, a.lottery_id));
            }
            "watchroom.INFO" => {
                self.playback = None;
                let room = typed::watchroom::INFO.decode(bytes)?;
                if self.samples.room.map(|id| id.get()) != Some(room.room_id) {
                    return Err(BpiError::parse("一起看房间与请求不符"));
                }
                self.playback = room
                    .season_id
                    .zip(room.episode_id)
                    .filter(|(season, episode)| *season > 0 && *episode > 0);
            }
            "watchroom.SEASON" => {
                let season = typed::watchroom::SEASON.decode(bytes)?;
                if self.playback.map(|(id, _)| id) != Some(season.season_id) {
                    return Err(BpiError::parse("一起看片集与房间不符"));
                }
            }
            "user.UPOWER_QA_DETAIL" => {
                let detail = typed::user::UPOWER_QA_DETAIL.decode(bytes)?;
                if Some(detail.qa_id) != self.question {
                    return Err(BpiError::parse("充电问答与请求不符"));
                }
            }
            "user.UPOWER_QA_LIST" => {
                self.question = None;
                let list = typed::user::UPOWER_QA_LIST.decode(bytes)?;
                if self
                    .samples
                    .qa_author
                    .is_some_and(|mid| mid.get() != list.up_info.mid)
                {
                    return Err(BpiError::parse("问答列表与指定 UP 主不符"));
                }
                self.question = list
                    .qa_list
                    .into_iter()
                    .flatten()
                    .map(|q| q.qa_id)
                    .find(|i| *i > 0);
            }
            "rank.PLAYLET_RANK_PHASE" => {
                self.phase = typed::rank::PLAYLET_RANK_PHASE
                    .decode(bytes)?
                    .hot_phase_list
                    .into_iter()
                    .map(|q| q.phase_id)
                    .find(|i| *i > 0);
            }
            "manga.HOME_RECOMMEND" => {
                self.comic = typed::manga::HOME_RECOMMEND
                    .decode(bytes)?
                    .list
                    .into_iter()
                    .map(|c| c.comic_id)
                    .find(|i| *i > 0);
            }
            _ => {
                ep.response_model()
                    .ok_or_else(|| BpiError::parse("协议缺少解码器"))?
                    .validate(bytes)?;
            }
        }
        Ok(())
    }
}

fn dependency(name: &str) -> Option<&str> {
    Some(match name {
        "black_room.DETAIL" => "black_room.INFO",
        "black_room.JURY_DETAIL" | "black_room.JURY_OPINION" => "black_room.JURY_CASE_LIST",
        "garb.DLC_BASIC" | "garb.DLC_DETAIL" => "garb.DLC_LIST",
        "topic.INFO" | "topic.CARDS" => "topic.SEARCH",
        "user.UPOWER_QA_DETAIL" => "user.UPOWER_QA_LIST",
        "watchroom.SEASON" => "watchroom.INFO",
        "manga.DETAIL" => "manga.HOME_RECOMMEND",
        "rank.PLAYLET_RANK_INFO" => "rank.PLAYLET_RANK_PHASE",
        _ => return None,
    })
}

impl Scan {
    pub async fn extended(
        &mut self,
        cli: &BpiClient,
        s: &State,
        extra: &[Endpoint],
        samples: Samples,
    ) -> BpiResult<()> {
        let anonymous = BpiClient::new()?;
        let mut context = Context {
            samples,
            ..Context::default()
        };
        for &ep in extra {
            let name = ep.name();
            if ep.signing() == Signing::App {
                self.skip(name);
                continue;
            }
            let Some((query, body)) = sample(ep, s, &context) else {
                self.skip(name);
                continue;
            };
            // 反查只使用公开样例，绝不把带登录态的客户端交给第三方。
            let client = if ep == api::video::CID_INFO {
                &anonymous
            } else {
                cli
            };
            let mut req = client.api(ep).query(&query)?;
            if ep.encoding() != Encoding::Query {
                req = req.body(&body)?;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.one(name, async {
                let bytes = req.read_bytes().await?;
                context.validate(ep, &bytes)?;
                // 只在模型已确认成功后标注没有实体数据的回执，不替代模型校验。
                if matches!(ep.reply(), Reply::Envelope | Reply::Ticket)
                    && bpi_rs::ApiEnvelope::<serde::de::IgnoredAny>::from_slice(&bytes)?
                        .into_optional_payload()?
                        .is_none()
                {
                    println!("ABSENT {name}");
                }
                Ok(())
            })
            .await?;
        }
        Ok(())
    }
}

fn sample(ep: Endpoint, s: &State, ctx: &Context) -> Option<(Value, Value)> {
    let n = ep.name();
    let mid = s.mid?;
    let (qs, ds) = ep.fields();
    let mut q = json!({});
    let mut body = json!({});
    for key in qs.split(',').chain(ds.split(',')) {
        let value = match key {
            "pn" | "page" | "page_num" | "x-fix-page-num" => json!(1),
            "ps" | "size" | "page_size" | "pagesize" | "pageSize" | "limit" | "num" => json!(5),
            "mid" | "vmid" | "fid" | "host_mid" | "host_uid" | "up_mid" | "uid" | "poster_uid" => {
                json!(2)
            }
            "target_id" | "ruid" => json!(504140200),
            "room_id" | "roomId" | "roomid" => json!(23174842),
            "season_id" => json!(1172),
            "media_id" => json!(28220978),
            "game_base_id" => json!(94),
            "key_word" | "word" | "keyword" | "title" | "content" => json!("编程"),
            "bvid" => json!("BV17x411w7KC"),
            "aid" | "avid" | "oid" => json!(170001),
            "cid" => json!(279786),
            "platform" => "web".into(),
            "mobi_app" => "android".into(),
            "device" => "pc".into(),
            "sort" | "mode" | "type" | "day" | "ranking_type" | "qn" | "season_type" => json!(1),
            "rid" => json!(1),
            "dynamic_id" => json!(s.dynamic?),
            "sid" => json!(13603),
            "s_locale" => json!("zh_CN"),
            "period" => json!(1),
            "topic_id" | "tid" | "tag_id" => json!(1),
            "business" => json!("reply"),
            "music_id" => json!(s.music.as_deref()?),
            "ep_id" | "id" if n.starts_with("manga.") => json!(293323),
            "comic_id" => json!(27355),
            "web_location" => json!("333.1387"),
            "nov" => json!(25),
            _ => continue,
        };
        if qs.split(',').any(|k| k == key) {
            q[key] = value
        } else {
            body[key] = value
        }
    }
    match n {
        "session.GET_SESSION_DETAIL" => q = json!({"talker_id":s.talker?,"session_type":1}),
        "session.NEW" => q = json!({"begin_ts":chrono::Utc::now().timestamp_micros()}),
        "creative_center.ARCHIVE_EDITS"
        | "interactive_video.VIDEOLIST"
        | "video_uploader.UPLOAD_ARGS" => q = json!({"bvid":s.bv.as_ref()?.to_string()}),
        "creative_center.ARCHIVE_PAGES" => q = json!({"aid":s.aid?}),
        "creative_center.COMMENT_MANAGER_FULLLIST" => {
            q = json!({"pn":1,"ps":10,"order":1,"filter":-1,"charge_plus_filter":0,"type":1})
        }
        "creative_center.DANMAKU_MANAGER_SEARCH" => {
            q = json!({"oid":s.cid?,"pn":1,"ps":10,"type":1,"order":"ctime","sort":"desc","cp_filter":0,"select_type":0})
        }
        "creative_center.OVERVIEW_NUM" => q["tab"] = json!(0),
        "common.FAVORITE_GET_FAVORITE_LIST_OLD" => {
            q = json!({"up_mid":mid,"type":12,"pn":1,"ps":100,"rid":13603})
        }
        "hot.BUZZWORDS" => q["type_id"] = json!(4),
        "garb.COMMON_LIST" => q = json!({"group_id":0,"part_id":6,"sort_type":0,"pn":1,"ps":5}),
        "live.GIFT_SPECIAL" => {
            q = json!({"room_id":23174842,"platform":"pc","source":"live","tab_id":2,"build":1})
        }
        "live.BAG_LIST" => {
            q = json!({"room_id":23174842,"t":chrono::Utc::now().timestamp_millis()})
        }
        "creative_center.OVERVIEW_GRAPH" => {
            q = json!({"period":1,"type":"play","s_locale":"zh_CN"})
        }
        "creative_center.DATA_UP_FAN_GRAPH" => q = json!({"period":2,"type":"all_fans"}),
        "creative_center.DATA_UP_VIDEO_PLAYANALYSIS" => {
            q = json!({"copyright":0,"t":chrono::Utc::now().timestamp_millis()})
        }
        "creative_center.UPLOAD_MANAGER_VIDEO" => {
            q = json!({"pn":1,"ps":5,"status":"is_pubing,pubed,not_pubed","order":"pubdate"})
        }
        "creative_center.UPLOAD_MANAGER_ARTICLE" => {
            q = json!({"pn":1,"group":0,"sort":"publish_time","mobi_app":"pc"})
        }
        "audio_uploader.GET_UPINFO" => q = json!({"param":"test"}),
        "app.SPLASH_LIST" => {
            q = json!({"platform":"android","mobi_app":"android","height":1920,"width":1080,"birth":false})
        }
        "album.DETAIL" => q = json!({"doc_id":1}),
        "article.RANK" | "article_category.RECOMMENDS" => q["cid"] = json!(0),
        "audio.LIST_INFO_INFO" | "audio.LIST_INFO_SONG_LIST" | "audio.LIST_INFO_TAG" => {
            q["sid"] = json!(s.menu?)
        }
        "bangumi.PLAYURL" => {
            q = json!({"ep_id":21265,"fnver":0,"qn":32,"fnval":16,"platform":"web"})
        }
        "audio.AUDIO_INFO_AUDIO_LIST" => {
            q = json!({"type":1,"pn":1,"ps":10,"genre":"","lang":"","keyword":""})
        }
        "audio_uploader.GET_VIDEO_BY_TITLE" => q = json!({"title":"","pagesize":5}),
        "black_room.INFO" => q = json!({"pn":1,"otype":0}),
        "black_room.DETAIL" => q = json!({"id":ctx.block?}),
        "black_room.JURY_DETAIL" => q = json!({"case_id":ctx.case.as_deref()?}),
        "black_room.JURY_OPINION" => q = json!({"case_id":ctx.case.as_deref()?,"pn":1,"ps":5}),
        "watchroom.INFO" => q = json!({"room_id":ctx.samples.room?,"platform":"web"}),
        "watchroom.SEASON" => {
            let (season, episode) = ctx.playback?;
            q = json!({"room_id":ctx.samples.room?,"platform":"web","season_id":season,"ep_id":episode});
        }
        "user.UPOWER_QA_DETAIL" => {
            q = json!({"qa_id":ctx.question?,"t":chrono::Utc::now().timestamp_millis()})
        }
        "user.ARTICLE" => {
            q = json!({"mid":2,"pn":1,"ps":5,"sort":"publish_time","web_location":"444.8"})
        }
        "video.VIDEO_SNAPSHOT" => q["index"] = json!(1),
        "common.COMMENT_REPLY_BY_SESSION_ID" => q["pagination_str"] = json!("{\"offset\":\"\"}"),
        "common.NICKNAME_CHECK_NICKNAME" => q = json!({"nickName":"bilibili"}),
        "emoji.DETAIL" => q["ids"] = json!("1"),
        "favorite_list.LIST_COURSES" | "user.ALL_FOLLOWINGS" => q["mid"] = json!(mid),
        "garb.DLC_BASIC" => q = json!({"act_id":ctx.lottery?.0}),
        "garb.DLC_DETAIL" => q = json!({"act_id":ctx.lottery?.0,"lottery_id":ctx.lottery?.1}),
        "garb.DLC_LIST" => q = json!({"scene":1,"site":1}),
        "garb.GARB_DETAIL" => q = json!({"item_id":1}),
        "homepage.LINKS" => q = json!({"pf":0,"ids":"4694"}),
        "homepage.LIST_RESOURCE" => q["media_id"] = json!(1052622027),
        "live.ROOM_PLAY_URL" => {
            q = json!({"cid":23174842,"platform":"web","qn":80,"https_url_req":1,"ptype":16})
        }
        "live.ROOM_PLAY_INFO_V2" => {
            q = json!({"room_id":23174842,"protocol":"0,1","format":"0,1,2","codec":"0,1","qn":80,"platform":"web","ptype":8})
        }
        "live.GENERAL_INFO" => {
            q["uid"] = json!(504140200);
            q["actId"] = json!(100061);
        }
        "live_area.LIST" => {
            q = json!({"platform":"web","parent_area_id":1,"area_id":0,"page":1,"sort_type":"online"})
        }
        "manga.DETAIL" => body = json!({"comic_id":ctx.comic?}),
        "manga.INDEX" => {
            body = json!({"area_id":-1,"style_id":-1,"is_finish":-1,"order":0,"page_num":1,"page_size":5,"is_free":-1})
        }
        "manga.UPDATE" => body["date"] = json!(chrono::Utc::now().format("%Y-%m-%d").to_string()),
        "manga.HOME_RECOMMEND" => body["seed"] = json!(1),
        "opus.DETAIL" => q = json!({"id":s.opus?,"timezone_offset":-480}),
        "rank.LIVE_ENERGY_USER_RANK" => q["date"] = json!("month"),
        "rank.LIVE_WEB_TOP" => {
            q["type"] = json!("user_level");
            q["is_trend"] = json!(1);
        }
        "rank.LIVE_SAILING_RANK" => q["type"] = json!("guard"),
        "rank.PGC_RANKING" => q["day"] = json!(3),
        "topic.SEARCH" => q = json!({"keywords":"编程","page_size":5,"page_num":1}),
        "topic.INFO" => q = json!({"topic_id":ctx.topic?}),
        "topic.DYNAMIC_PAGE_TOPICS" => q = json!({"page_size":10}),
        "topic.CARDS" => {
            q["topic_id"] = json!(ctx.topic?);
            q["source"] = json!("Web");
            q["sort_by"] = json!(1);
            q["offset"] = json!("");
        }
        "search.CHEESE" => q["sort_type"] = json!(0),
        "user.ALBUM" => q["biz"] = json!("all"),
        "user.EVENTS" => q["ts"] = json!(chrono::Utc::now().timestamp()),
        "user.DYNAMIC_NEW" => {
            q["offset"] = json!("");
            q["timezone_offset"] = json!(-480);
            q["features"] = json!("itemOpusStyle");
        }
        "user.DYNAMIC" => {
            q["offset_dynamic_id"] = json!(0);
            q["need_top"] = json!(1);
        }
        "user.TOP_FOLLOWERS" | "user.UPOWER_QA_LIST" => {
            if n == "user.UPOWER_QA_LIST"
                && let Some(mid) = ctx.samples.qa_author
            {
                q["up_mid"] = json!(mid);
            }
            q["t"] = json!(chrono::Utc::now().timestamp_millis())
        }
        "user.FOLLOWERS" => q["order"] = json!("desc"),
        "user.AUDIO" => q["order"] = json!(1),
        "video_tag.GET_HISTORY_LIST" => q["offset_dynamic_id"] = json!(0),
        "video_uploader.CHECK_TAG_NAME" => q["tag"] = json!("Rust"),
        "video_uploader.PRE" => q["lang"] = json!("zh_CN"),
        "video_zone.RANKING_GET_TOP10" => q["day"] = json!(3),
        "rank.MANGA_RANK" => body = json!({"id":7}),
        "rank.PLAYLET_RANK_INFO" => body = json!({"phaseID":ctx.phase?}),
        "rank.VIP_RANK" => q = json!({"rank_id":279}),
        "show.GET" => q = json!({"id":1007527,"project_id":1007527,"version":134}),
        "user.CHANNEL_SERIES_SEASON_INFO" => q["season_id"] = json!(s.sid?),
        "user.MEDIA_LIST" => q = json!({"biz_id":2,"type":1,"ps":5,"mobi_app":"web"}),
        "video_uploader.AVAILABLE_TOPICS" => q = json!({"type_id":122,"pn":0,"ps":5}),
        "video_uploader.MISSIONS" => q = json!({"tid":122}),
        "vote.VOTE_INFO" => q = json!({"vote_id":1}),
        _ => {}
    }
    Some((q, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_details_only_use_a_selected_room_and_its_verified_playback() -> BpiResult<()> {
        use api::watchroom::{INFO, SEASON};
        let s = State {
            mid: Some(42),
            ..State::default()
        };
        let mut ctx = Context::default();
        assert!(sample(INFO, &s, &ctx).is_none());
        assert!(sample(SEASON, &s, &ctx).is_none());
        let filter = Some(("--only", "watchroom.SEASON"));
        let list = extra_plan(&BTreeSet::new(), filter).unwrap();
        assert_eq!(list, [INFO, SEASON]);
        for invalid in ["0", "-1", "17x", "18446744073709551616"] {
            assert!(Samples::selected(filter, |_| Some(invalid.into())).is_err());
        }
        ctx.samples = Samples::selected(filter, |key| {
            assert_eq!(key, "BPI_VERIFY_WATCH_ROOM_ID");
            Some("7".into())
        })
        .unwrap();
        assert_eq!(
            sample(INFO, &s, &ctx).unwrap().0,
            json!({"room_id":7,"platform":"web"})
        );
        assert!(sample(SEASON, &s, &ctx).is_none());
        ctx.validate(INFO, br#"{"code":0,"data":{"room_id":7,"season_id":22}}"#)?;
        assert!(sample(SEASON, &s, &ctx).is_none());
        ctx.validate(
            INFO,
            br#"{"code":0,"data":{"room_id":7,"season_id":22,"episode_id":33}}"#,
        )?;
        assert_eq!(
            sample(SEASON, &s, &ctx).unwrap().0,
            json!({"room_id":7,"platform":"web","season_id":22,"ep_id":33})
        );
        ctx.validate(SEASON, br#"{"code":0,"data":{"season_id":22}}"#)?;
        assert!(
            ctx.validate(SEASON, br#"{"code":0,"data":{"season_id":44}}"#)
                .is_err()
        );
        assert!(
            ctx.validate(INFO, br#"{"code":0,"data":{"room_id":8}}"#)
                .is_err()
        );
        assert!(sample(SEASON, &s, &ctx).is_none());
        Ok(())
    }

    #[test]
    fn questions_are_scoped_to_a_selected_creator_and_returned_id() -> BpiResult<()> {
        use api::user::{UPOWER_QA_DETAIL as DETAIL, UPOWER_QA_LIST as LIST};
        for filter in [
            None,
            Some(("--after", "watchroom.INFO")),
            Some(("--only", "game.INFO")),
        ] {
            Samples::selected(filter, |_| panic!("unrelated samples must not be read")).unwrap();
        }
        let s = State {
            mid: Some(42),
            ..State::default()
        };
        let samples = Samples::selected(Some(("--only", "user.UPOWER_QA_DETAIL")), |key| {
            assert_eq!(key, "BPI_VERIFY_QA_UP_MID");
            Some("123".into())
        })
        .unwrap();
        let mut ctx = Context {
            samples,
            ..Context::default()
        };
        assert_eq!(sample(LIST, &s, &ctx).unwrap().0["up_mid"], 123);
        assert!(sample(DETAIL, &s, &ctx).is_none());
        let list = |mid| {
            serde_json::to_vec(&json!({"code":0,"data":{
            "up_info":{"mid":mid,"nickname":"example","face":""},"identity_state":0,"up_open_state":1,
            "up_qa_state":1,"server_time":0,"allow_private":false,"is_all":true,"qa_list":[{"qa_id":22}]
        }})).unwrap()
        };
        ctx.validate(LIST, &list(123))?;
        assert_eq!(sample(DETAIL, &s, &ctx).unwrap().0["qa_id"], 22);
        ctx.validate(DETAIL, br#"{"code":0,"data":{"qa_id":22}}"#)?;
        assert!(
            ctx.validate(DETAIL, br#"{"code":0,"data":{"qa_id":23}}"#)
                .is_err()
        );
        assert!(ctx.validate(LIST, &list(124)).is_err());
        assert!(sample(DETAIL, &s, &ctx).is_none());
        Ok(())
    }

    #[test]
    fn private_previews_require_an_owned_video() {
        let mut state = State {
            mid: Some(2),
            ..State::default()
        };
        let ctx = Context::default();
        for endpoint in [
            api::interactive_video::VIDEOLIST,
            api::video_uploader::UPLOAD_ARGS,
        ] {
            assert!(needs("creativecenter.videos.archives_list", &[endpoint]));
            assert!(sample(endpoint, &state, &ctx).is_none());
        }
        state.bv = Some(Bvid::new("BV17x411w7KC").unwrap());
        let (q, _) = sample(api::interactive_video::VIDEOLIST, &state, &ctx).unwrap();
        assert_eq!(q, json!({"bvid":"BV17x411w7KC"}));
    }

    #[test]
    fn selected_details_require_their_list_before_any_lookup() {
        let plan = extra_plan(
            &BTreeSet::new(),
            Some(("--only", "topic.CARDS,topic.INFO,black_room.JURY_DETAIL")),
        )
        .unwrap();
        let position = |name| plan.iter().position(|e| e.name() == name).unwrap();
        assert_eq!(plan.len(), 5);
        assert!(position("topic.SEARCH") < position("topic.CARDS"));
        assert!(position("topic.SEARCH") < position("topic.INFO"));
        assert!(position("black_room.JURY_CASE_LIST") < position("black_room.JURY_DETAIL"));
        let mut ctx = Context::default();
        let state = State {
            mid: Some(1),
            ..State::default()
        };
        assert!(sample(api::topic::CARDS, &state, &ctx).is_none());
        ctx.topic = Some(42);
        let (q, _) = sample(api::topic::CARDS, &state, &ctx).unwrap();
        assert_eq!(q["topic_id"], 42);
    }
}
