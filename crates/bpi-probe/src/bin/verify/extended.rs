//! 扩展只读取自有账号或公开样例。不扫描 ID，不领取券，不申请风纪案件。
//! 查询不到前置项时跳过相关详情。成功只表示协议和业务码通过，不代表专用数据模型验证。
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
    match filter {
        Some(("--after", name)) => {
            let pos = list
                .iter()
                .position(|ep| ep.name() == name)
                .ok_or("未知起点")?;
            list.drain(..=pos);
        }
        Some(("--only", names)) => {
            let wanted: BTreeSet<_> = names.split(',').collect();
            list.retain(|ep| wanted.contains(ep.name()));
            if list.len() != names.split(',').count() {
                return Err("未知或重复的只读入口");
            }
        }
        Some(_) => return Err("无效的筛选参数"),
        None => {}
    }
    Ok(list)
}

pub fn needs(contract: &str, extra: &[Endpoint]) -> bool {
    if priority(contract) <= 1 {
        return true;
    }
    extra.iter().any(|ep| {
        matches!(
            (contract, ep.name()),
            (
                "creativecenter.videos.archives_list",
                "creative_center.ARCHIVE_EDITS"
                    | "creative_center.ARCHIVE_PAGES"
                    | "video_uploader.UPLOAD_ARGS"
                    | "creative_center.DANMAKU_MANAGER_SEARCH"
            ) | (
                "creativecenter.season.list",
                "user.CHANNEL_SERIES_SEASON_INFO"
            ) | (
                "creativecenter.videos.archive_videos",
                "creative_center.DANMAKU_MANAGER_SEARCH"
            ) | ("dynamic.feed_all", "opus.DETAIL")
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

impl Scan {
    pub async fn extended(
        &mut self,
        cli: &BpiClient,
        s: &State,
        extra: &[Endpoint],
    ) -> BpiResult<()> {
        for &ep in extra {
            let name = ep.name();
            if ep.signing() == Signing::App || name == "video.CID_INFO" {
                self.skip(name);
                continue;
            }
            let Some((query, body)) = sample(ep, s) else {
                self.skip(name);
                continue;
            };
            let mut req = cli.api(ep).query(&query)?;
            if ep.encoding() != Encoding::Query {
                req = req.body(&body)?;
            }
            // 扩展协议覆盖面大，额外留出一秒。遇到限制直接交给全局停止策略。
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.one(name, async {
                if ep.reply() == Reply::Bytes {
                    let bytes = req.read_bytes().await?;
                    if bytes.is_empty() {
                        return Err(BpiError::MissingData);
                    }
                    if bytes.starts_with(b"{") {
                        bpi_rs::ApiEnvelope::<Value>::from_slice(&bytes)?.ensure_success()?;
                    }
                    if bytes.starts_with(b"<") {
                        return Err(BpiError::unsupported_response("非预期网页"));
                    }
                } else {
                    req.read::<Value>().await?;
                }
                Ok(())
            })
            .await?;
        }
        Ok(())
    }
}

fn sample(ep: Endpoint, s: &State) -> Option<(Value, Value)> {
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
        "creative_center.ARCHIVE_EDITS" | "video_uploader.UPLOAD_ARGS" => {
            q = json!({"bvid":s.bv.as_ref()?.to_string()})
        }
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
            q = json!({"avid":948110,"cid":1353986,"qn":16,"fnval":0,"platform":"web"})
        }
        "black_room.INFO" => q = json!({"btype":0,"otype":0,"pn":1}),
        "black_room.DETAIL" => q = json!({"id":1}),
        "black_room.JURY_DETAIL"
        | "black_room.JURY_OPINION"
        | "watchroom.INFO"
        | "watchroom.SEASON"
        | "user.UPOWER_QA_DETAIL" => return None,
        "common.COMMENT_REPLY_BY_SESSION_ID" => q["pagination_str"] = json!("{\"offset\":\"\"}"),
        "common.NICKNAME_CHECK_NICKNAME" => q = json!({"nickName":"bilibili"}),
        "emoji.DETAIL" => q["ids"] = json!("1"),
        "favorite_list.LIST_COURSES" | "user.ALL_FOLLOWINGS" => q["mid"] = json!(mid),
        "garb.DLC_BASIC" | "garb.DLC_DETAIL" => q = json!({"act_id":1,"lottery_id":1}),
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
        "manga.INDEX" => {
            body = json!({"area_id":-1,"style_id":-1,"is_finish":-1,"order":0,"page_num":1,"page_size":5,"is_free":-1})
        }
        "manga.UPDATE" => body["date"] = json!(chrono::Utc::now().format("%Y-%m-%d").to_string()),
        "manga.HOME_RECOMMEND" => body["seed"] = json!(1),
        "opus.DETAIL" => q = json!({"id":s.dynamic?}),
        "rank.LIVE_ENERGY_USER_RANK" => q["date"] = json!("month"),
        "rank.LIVE_WEB_TOP" => {
            q["type"] = json!("user_level");
            q["is_trend"] = json!(1);
        }
        "rank.LIVE_SAILING_RANK" => q["type"] = json!("guard"),
        "rank.PGC_RANKING" => q["day"] = json!(3),
        "topic.SEARCH" => q = json!({"keywords":"编程","page_size":5,"page_num":1}),
        "topic.CARDS" => {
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
            q["t"] = json!(chrono::Utc::now().timestamp_millis())
        }
        "user.FOLLOWERS" => q["order"] = json!("desc"),
        "user.AUDIO" => q["order"] = json!(1),
        "video_tag.GET_HISTORY_LIST" => q["offset_dynamic_id"] = json!(0),
        "video_uploader.CHECK_TAG_NAME" => q["tag"] = json!("Rust"),
        "video_uploader.PRE" => q["lang"] = json!("zh_CN"),
        "video_zone.RANKING_GET_TOP10" => q["day"] = json!(3),
        "rank.MANGA_RANK" => body = json!({"id":7}),
        "rank.PLAYLET_RANK_INFO" => body = json!({"phaseID":1}),
        "rank.VIP_RANK" => q = json!({"rank_id":279}),
        "show.GET" => q = json!({"id":1}),
        "user.CHANNEL_SERIES_SEASON_INFO" => q["season_id"] = json!(s.sid?),
        "user.MEDIA_LIST" => q = json!({"biz_id":2,"type":1,"ps":5,"mobi_app":"web"}),
        "video_uploader.AVAILABLE_TOPICS" => q = json!({"type_id":122,"pn":0,"ps":5}),
        "video_uploader.MISSIONS" => q = json!({"tid":122}),
        "vote.VOTE_INFO" => q = json!({"vote_id":1}),
        _ => {}
    }
    Some((q, body))
}
