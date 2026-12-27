# 协议入口速查

共 43 组，451 个不同的方法和完整地址，其中 108 个有同方法、同地址的独立契约。契约只代表所列场景，空白表示没有精确匹配。详见[调用与验证](api-coverage.md)。

[activity (1)](#activity) · [album (6)](#album) · [app (2)](#app) · [article (8)](#article) · [article_category (1)](#article_category) · [audio (13)](#audio) · [audio_uploader (9)](#audio_uploader) · [bangumi (14)](#bangumi) · [black_room (7)](#black_room) · [channel_series (2)](#channel_series) · [cheese (3)](#cheese) · [client (2)](#client) · [common (17)](#common) · [creative_center (22)](#creative_center) · [credential (8)](#credential) · [dynamic (25)](#dynamic) · [emoji (4)](#emoji) · [favorite_list (14)](#favorite_list) · [game (9)](#game) · [garb (6)](#garb) · [homepage (5)](#homepage) · [hot (1)](#hot) · [interactive_video (4)](#interactive_video) · [live (40)](#live) · [live_area (1)](#live_area) · [login (17)](#login) · [manga (11)](#manga) · [music (2)](#music) · [note (3)](#note) · [opus (2)](#opus) · [rank (20)](#rank) · [search (10)](#search) · [session (11)](#session) · [show (4)](#show) · [topic (7)](#topic) · [toview (4)](#toview) · [user (64)](#user) · [video (44)](#video) · [video_tag (4)](#video_tag) · [video_uploader (8)](#video_uploader) · [video_zone (3)](#video_zone) · [vote (3)](#vote) · [watchroom (10)](#watchroom)

<!-- 由 scripts/check-api-coverage.py --write 生成 -->

## activity

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`activity::LIST`](../src/api/endpoints.rs#L24) | GET Query | Public | plat, mold, http, pn, ps |  | Envelope | [activity.list](../tests/contracts/activity/list/contract.json) | activity.info.list |

## album

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`album::DETAIL`](../src/api/endpoints.rs#L27) | GET Query | Public | doc_id |  | Envelope |  | album.info.detail |
| [`album::HOMEPAGE_PAINTER_ALBUMS_LIST`](../src/api/endpoints.rs#L28) | GET Query | Public | type, page_num, page_size |  | Envelope |  | album.info.homepage_painter_albums_list、album.info.painter_list |
| [`album::HOMEPAGE_PHOTOS_ALBUMS_LIST`](../src/api/endpoints.rs#L29) | GET Query | Public | type, page_num, page_size |  | Envelope |  | album.info.homepage_photos_albums_list、album.info.photos_list |
| [`album::HOMEPAGE_RECOMMENDED_PAINTERS`](../src/api/endpoints.rs#L30) | GET Query | Public | num |  | Envelope |  | album.info.homepage_recommended_painters |
| [`album::HOMEPAGE_RECOMMENDED_PHOTOS_UPPERS`](../src/api/endpoints.rs#L31) | GET Query | Public | num |  | Envelope |  | album.info.homepage_recommended_photos_uppers |
| [`album::USER_ALBUMS`](../src/api/endpoints.rs#L32) | GET Query | Public | biz, poster_uid, page_num, page_size |  | Envelope |  | album.info.user_albums |

## app

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`app::SPLASH_BRAND`](../src/api/endpoints.rs#L35) | GET Query | Public · App | mobi_app, platform, screen_height, screen_width |  | Envelope |  | app.splash.brand |
| [`app::SPLASH_LIST`](../src/api/endpoints.rs#L36) | GET Query | Public | mobi_app, platform, height, width, birth |  | Envelope |  | app.splash.list |

## article

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`article::ADD_FAVORITE`](../src/api/endpoints.rs#L39) | POST Form | Action · 登录 · CSRF(Body) |  | id | Envelope |  | article.operate.add_favorite |
| [`article::COIN`](../src/api/endpoints.rs#L40) | POST Form | Spending · 登录 · CSRF(Body) |  | aid, bvid, multiply, select_like, upid, avtype | Envelope |  | article.operate.coin、video.operate.coin |
| [`article::DEL_FAVORITE`](../src/api/endpoints.rs#L41) | POST Form | Action · 登录 · CSRF(Body) |  | id | Envelope |  | article.operate.del_favorite |
| [`article::DETAIL`](../src/api/endpoints.rs#L42) | GET Query | Public | id |  | Envelope | [article.view](../tests/contracts/article/view/contract.json) | article.info.detail |
| [`article::LIKE`](../src/api/endpoints.rs#L43) | POST Form | Action · 登录 · CSRF(Body) |  | id, type | Envelope |  | article.operate.like |
| [`article::LIST`](../src/api/endpoints.rs#L44) | GET Query | Public | id |  | Envelope | [article.articles_info](../tests/contracts/article/articles/contract.json) | article.info.list |
| [`article::RANK`](../src/api/endpoints.rs#L45) | GET Query | Public | cid |  | Envelope |  | article.info.rank |
| [`article::VIEW`](../src/api/endpoints.rs#L46) | GET Query | Public | id |  | Envelope | [article.info](../tests/contracts/article/info/contract.json) | article.info.view |

## article_category

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`article_category::RECOMMENDS`](../src/api/endpoints.rs#L49) | GET Query | Public | cid, sort, pn, ps |  | Envelope |  | article-category.info.recommends |

## audio

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`audio::AUDIO_INFO_AUDIO_LIST`](../src/api/endpoints.rs#L52) | GET Query | Public | type, genre, lang, keyword, pn, ps |  | Envelope |  | audio.audio_info.audio_list |
| [`audio::AUDIO_INFO_DOWNLOAD_URL`](../src/api/endpoints.rs#L53) | GET Query | Public | sid, privilege, quality |  | Envelope | [audio.stream_url_web](../tests/contracts/audio/stream-url-web/contract.json) | audio.audio_info.download_url |
| [`audio::AUDIO_INFO_HOMEPAGE_RECOMMEND`](../src/api/endpoints.rs#L54) | GET Query | Public |  |  | Envelope |  | audio.audio_info.homepage_recommend |
| [`audio::AUDIO_INFO_INFO`](../src/api/endpoints.rs#L55) | GET Query | Public | sid |  | Envelope | [audio.info](../tests/contracts/audio/info/contract.json) | audio.audio_info.info |
| [`audio::AUDIO_INFO_TAG`](../src/api/endpoints.rs#L56) | GET Query | Public | sid |  | Envelope | [audio.tags](../tests/contracts/audio/tags/contract.json) | audio.audio_info.tag |
| [`audio::AUDIO_INFO_USER`](../src/api/endpoints.rs#L57) | GET Query | Public | uid |  | Envelope |  | audio.audio_info.user |
| [`audio::AUDIO_OPERATE_COIN`](../src/api/endpoints.rs#L58) | POST Form | Spending · 登录 · CSRF(Body) |  | sid, multiply | Envelope |  | audio.audio_operate.coin |
| [`audio::LIST_INFO_HOT`](../src/api/endpoints.rs#L59) | GET Query | Public | pn, ps |  | Envelope | [audio.hot_menu](../tests/contracts/audio/hot-menu/contract.json) | audio.list_info.hot |
| [`audio::LIST_INFO_INFO`](../src/api/endpoints.rs#L60) | GET Query | Public | sid |  | Envelope |  | audio.list_info.info |
| [`audio::LIST_INFO_SONG_LIST`](../src/api/endpoints.rs#L61) | GET Query | Public | sid, pn, ps |  | Envelope |  | audio.list_info.song_list |
| [`audio::LIST_INFO_TAG`](../src/api/endpoints.rs#L62) | GET Query | Public | sid |  | Envelope |  | audio.list_info.tag |
| [`audio::LIST_OPERATE_DEL_FAVORITE`](../src/api/endpoints.rs#L63) | DELETE Form | Action · 登录 · CSRF(Body) | sid | csrf | Envelope |  | audio.list_operate.del_favorite |
| [`audio::LIST_OPERATE_SET_FAVORITE`](../src/api/endpoints.rs#L64) | POST Form | Action · 登录 · CSRF(Body) |  | sid | Envelope |  | audio.list_operate.set_favorite |

## audio_uploader

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`audio_uploader::COMPILATION_CATEGORIES`](../src/api/endpoints.rs#L67) | GET Query | Public |  |  | Envelope |  | audio_uploader.compilation_categories |
| [`audio_uploader::GET_UPINFO`](../src/api/endpoints.rs#L68) | GET Query | Public | param |  | Envelope |  | audio_uploader.get_upinfo |
| [`audio_uploader::GET_VIDEO_BY_TITLE`](../src/api/endpoints.rs#L69) | GET Query | Private · 登录 | title, pagesize |  | Envelope |  | audio_uploader.get_video_by_title |
| [`audio_uploader::IMAGE`](../src/api/endpoints.rs#L70) | POST Multipart | Action · 登录 |  | file | Envelope |  | audio_uploader.image |
| [`audio_uploader::LRC`](../src/api/endpoints.rs#L71) | POST Form | Action · 登录 · CSRF(Body) |  | song_id, lrc | Envelope |  | audio_uploader.lrc |
| [`audio_uploader::PREUPLOAD`](../src/api/endpoints.rs#L72) | GET Query | Action · 登录 | profile, name, size, r, ssl, version, build, upcdn, probe_version |  | Document |  | audio_uploader.preupload、video_uploader.preupload、video_uploader.probe |
| [`audio_uploader::SUBMIT_COMPILATION`](../src/api/endpoints.rs#L73) | POST Json | Action · 登录 · CSRF(Body) |  | cover_url, intro, is_synch, song_counts, song_ids, dict_items, title | Envelope |  | audio_uploader.submit_compilation |
| [`audio_uploader::SUBMIT_SINGLE_SONG`](../src/api/endpoints.rs#L74) | POST Json | Action · 登录 · CSRF(Body) |  | lyric_url, cover_url, song_id, mid, cr_type, music_type_id, avid, tid, cid, title, intro, member_with_type, song_tags, create_time, activity_id, is_bgm, source | Envelope |  | audio_uploader.submit_single_song |
| [`audio_uploader::SUBMIT_SONGS`](../src/api/endpoints.rs#L75) | POST Json | Action · 登录 · CSRF(Body) |  | lyric_url, song_id, avid, tid, cid, title, member_with_type, song_tags, mid | Envelope |  | audio_uploader.submit_songs |

## bangumi

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`bangumi::COLLECTIVE_INFO`](../src/api/endpoints.rs#L78) | GET Query | Public | season_id |  | Envelope |  | bangumi.info.collective_info |
| [`bangumi::COLLECTIVE_INFO_OVERSEA`](../src/api/endpoints.rs#L79) | GET Query | Public | season_id |  | Envelope |  | bangumi.info.collective_info_oversea |
| [`bangumi::EPISODES_LIST`](../src/api/endpoints.rs#L80) | GET Query | Public | season_id |  | Envelope | [bangumi.info.season_section](../tests/contracts/bangumi/info/season-section/contract.json) | bangumi.info.episodes_list |
| [`bangumi::FOLLOW_ADD`](../src/api/endpoints.rs#L81) | POST Form | Action · 登录 · CSRF(Body) |  | season_id | Envelope |  | bangumi.operate.follow_add |
| [`bangumi::FOLLOW_DEL`](../src/api/endpoints.rs#L82) | POST Form | Action · 登录 · CSRF(Body) |  | season_id | Envelope |  | bangumi.operate.follow_del |
| [`bangumi::FOLLOW_STATUS`](../src/api/endpoints.rs#L83) | POST Form | Action · 登录 · CSRF(Body) |  | season_id, status | Envelope |  | bangumi.operate.follow_status |
| [`bangumi::INDEX`](../src/api/endpoints.rs#L84) | GET Query | Public | order, sort, page, season_type, pagesize, type |  | Envelope |  | bangumi.info.index |
| [`bangumi::LONG_COMMENT`](../src/api/endpoints.rs#L85) | GET Query | Public | media_id, ps, sort, cursor |  | Envelope |  | bangumi.info.long_comment |
| [`bangumi::META`](../src/api/endpoints.rs#L86) | GET Query | Public | media_id |  | Envelope | [bangumi.info.review_user](../tests/contracts/bangumi/info/review-user/contract.json) | bangumi.info.meta |
| [`bangumi::PLAYURL`](../src/api/endpoints.rs#L87) | GET Query | Public | avid, cid, qn, otype, fnval, platform |  | Envelope |  | bangumi.info.playurl |
| [`bangumi::RELATE_VIDEO`](../src/api/endpoints.rs#L88) | GET Query | Public | tid, ps, sort, cursor |  | Envelope |  | bangumi.info.relate_video |
| [`bangumi::SEASON_STATUS`](../src/api/endpoints.rs#L89) | GET Query | Public | season_id |  | Envelope |  | bangumi.info.season_status |
| [`bangumi::SHORT_COMMENT`](../src/api/endpoints.rs#L90) | GET Query | Public | media_id, ps, sort, cursor |  | Envelope |  | bangumi.info.short_comment |
| [`bangumi::TIMELINE`](../src/api/endpoints.rs#L91) | GET Query | Public | types, before, after |  | Envelope | [bangumi.timeline](../tests/contracts/bangumi/timeline/contract.json) | bangumi.info.timeline |

## black_room

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`black_room::DETAIL`](../src/api/endpoints.rs#L94) | GET Query | Public | id |  | Envelope |  | black-room.black_room.detail |
| [`black_room::INFO`](../src/api/endpoints.rs#L95) | GET Query | Public | btype, otype, pn |  | Envelope |  | black-room.black_room.info |
| [`black_room::JURY_CASE_LIST`](../src/api/endpoints.rs#L96) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | black-room.jury.case_list |
| [`black_room::JURY_DETAIL`](../src/api/endpoints.rs#L97) | GET Query | Private · 登录 | case_id |  | Envelope |  | black-room.jury.detail |
| [`black_room::JURY_NEXT_CASE`](../src/api/endpoints.rs#L98) | GET Query | Action · 登录 |  |  | Envelope |  | black-room.jury.next_case |
| [`black_room::JURY_OPINION`](../src/api/endpoints.rs#L99) | GET Query | Private · 登录 | case_id, pn, ps |  | Envelope |  | black-room.jury.opinion |
| [`black_room::JURY_VOTE`](../src/api/endpoints.rs#L100) | POST Form | Action · 登录 · CSRF(Body) |  | case_id, vote, content, insiders, anonymous, csrf | Envelope |  | black-room.jury.vote |

## channel_series

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`channel_series::FAV`](../src/api/endpoints.rs#L103) | POST Form | Action · 登录 · CSRF(Body) |  | season | Envelope |  | channel-series.operate.fav |
| [`channel_series::UNFAV`](../src/api/endpoints.rs#L104) | POST Form | Action · 登录 · CSRF(Body) |  | season | Envelope |  | channel-series.operate.unfav |

## cheese

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`cheese::LIST`](../src/api/endpoints.rs#L107) | GET Query | Public | season_id, pn, ps |  | Envelope | [cheese.info.ep_list](../tests/contracts/cheese/info/ep-list/contract.json) | cheese.info.list |
| [`cheese::META`](../src/api/endpoints.rs#L108) | GET Query | Public | season_id, ep_id |  | Envelope | [cheese.info.season_detail_by_ep_id](../tests/contracts/cheese/info/season-detail-episode/contract.json)、[cheese.info.season_detail_by_season_id](../tests/contracts/cheese/info/season-detail-season/contract.json) | cheese.info.meta |
| [`cheese::PLAYURL`](../src/api/endpoints.rs#L109) | GET Query | Public | avid, ep_id, cid, qn, fnval, fourk |  | Envelope | [cheese.playurl](../tests/contracts/cheese/playurl/contract.json) | cheese.info.playurl |

## client

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`client::LIVE_ZONE`](../src/api/endpoints.rs#L112) | GET Query | Public |  |  | Envelope |  | client.live_zone |
| [`client::ZONE`](../src/api/endpoints.rs#L113) | GET Query | Public |  |  | Envelope |  | client.zone |

## common

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`common::COMMENT_DEL`](../src/api/endpoints.rs#L116) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, rpid, csrf | Envelope |  | common.comment.del、creative_center.comment-manager.del |
| [`common::COMMENT_GET`](../src/api/endpoints.rs#L117) | GET Query | Public | pn, type, oid, sort |  | Envelope | [comment.read.list](../tests/contracts/comment/read/list/contract.json) | common.comment.get |
| [`common::COMMENT_HATE`](../src/api/endpoints.rs#L118) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, action, rpid | Envelope |  | common.comment.hate |
| [`common::COMMENT_LIKE`](../src/api/endpoints.rs#L119) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, action, rpid | Envelope |  | common.comment.like |
| [`common::COMMENT_PIN`](../src/api/endpoints.rs#L120) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, action, rpid | Envelope |  | common.comment.pin |
| [`common::COMMENT_REPLY_BY_SESSION_ID`](../src/api/endpoints.rs#L121) | GET Query | Public · Wbi | oid, type, mode, pagination_str, next, ps |  | Envelope |  | common.comment.reply_by_session_id |
| [`common::COMMENT_REPLY_LAZY_LOADING`](../src/api/endpoints.rs#L122) | GET Query | Public | next, ps, type, oid, mode |  | Envelope |  | common.comment.reply_lazy_loading |
| [`common::COMMENT_REPORT`](../src/api/endpoints.rs#L123) | POST Form | Action · 登录 · CSRF(Body) |  | type, oid, rpid, reason, content, csrf | Envelope |  | common.comment.report |
| [`common::COMMENT_SEND`](../src/api/endpoints.rs#L124) | POST Form | Action · 登录 · Wbi · CSRF(Body) |  | oid, type, message, plat, statistics, root, parent, pictures | Envelope |  | common.comment.send |
| [`common::COMMENT_SUB_REPLY`](../src/api/endpoints.rs#L125) | GET Query | Public | pn, ps, type, oid, root |  | Envelope | [comment.read.replies](../tests/contracts/comment/read/replies/contract.json) | common.comment.sub_reply |
| [`common::DYNAMIC_SHARE`](../src/api/endpoints.rs#L126) | POST Form | Action · 登录 · CSRF(Body) |  | uid, type, share_uid, content, rid | Envelope |  | common.dynamic_share |
| [`common::FAVORITE_GET_FAVORITE_LIST`](../src/api/endpoints.rs#L127) | GET Query | Private · 登录 | up_mid, type, rid, web_location |  | Envelope | [fav.created_list](../tests/contracts/fav/read/created-list/contract.json) | common.favorite.get_favorite_list、favorite-list.info.list_list、video.info.media_list |
| [`common::FAVORITE_GET_FAVORITE_LIST_CONTENT`](../src/api/endpoints.rs#L128) | GET Query | Private · 登录 | media_id, ps, pn, keyword, order, type, tid, platform, web_location |  | Envelope | [fav.list_detail](../tests/contracts/fav/read/list-detail/contract.json) | common.favorite.get_favorite_list_content、favorite-list.info.list_content |
| [`common::FAVORITE_GET_FAVORITE_LIST_OLD`](../src/api/endpoints.rs#L129) | GET Query | Private · 登录 | up_mid, type, pn, ps, rid |  | Envelope |  | common.favorite.get_favorite_list_old |
| [`common::FAVORITE_OPERATE_FAVORITE`](../src/api/endpoints.rs#L130) | POST Form | Action · 登录 · CSRF(Body) |  | rid, type, add_media_ids, del_media_ids | Envelope |  | common.favorite.operate_favorite |
| [`common::NICKNAME_CHECK_NICKNAME`](../src/api/endpoints.rs#L131) | GET Query | Public | nickName |  | Envelope |  | common.nickname.check_nickname |
| [`common::ONLINE`](../src/api/endpoints.rs#L132) | GET Query | Public |  |  | Envelope | [web_widget.online](../tests/contracts/web_widget/online/contract.json) | common.online、video_zone.count |

## creative_center

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`creative_center::ARCHIVE_EDITS`](../src/api/endpoints.rs#L135) | GET Query | Private · 登录 | bvid |  | Envelope |  | creative_center.archive.edits |
| [`creative_center::ARCHIVE_PAGES`](../src/api/endpoints.rs#L136) | GET Query | Private · 登录 | aid |  | Envelope |  | creative_center.archive.pages |
| [`creative_center::COMMENT_MANAGER_FULLLIST`](../src/api/endpoints.rs#L137) | GET Query | Private · 登录 | oid, order, pn, ps, type, filter, charge_plus_filter, keyword |  | Envelope |  | creative_center.comment-manager.fulllist |
| [`creative_center::DANMAKU_MANAGER_POOL`](../src/api/endpoints.rs#L138) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, dmids, pool | Envelope |  | creative_center.danmaku-manager.pool |
| [`creative_center::DANMAKU_MANAGER_RECENT`](../src/api/endpoints.rs#L139) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | creative_center.danmaku-manager.recent |
| [`creative_center::DANMAKU_MANAGER_SEARCH`](../src/api/endpoints.rs#L140) | GET Query | Private · 登录 | oid, type, select_type, mids, keyword, progress_from, progress_to, ctime_from, ctime_to, modes, pool, attrs, order, sort, pn, ps, cp_filter |  | Envelope |  | creative_center.danmaku-manager.search |
| [`creative_center::DANMAKU_MANAGER_STATE`](../src/api/endpoints.rs#L141) | POST Form | Action · 登录 · CSRF(Body) |  | oid, type, dmids, state | Envelope |  | creative_center.danmaku-manager.state、video.danmaku.edit_danmaku |
| [`creative_center::DATA_UP_ARTICLE_GRAPH`](../src/api/endpoints.rs#L142) | GET Query | Private · 登录 | type |  | Envelope | [creativecenter.statistics.article_trend](../tests/contracts/creativecenter/statistics/article-trend/contract.json) | creative_center.data-up.article.graph |
| [`creative_center::DATA_UP_ARTICLE_OVERVIEW`](../src/api/endpoints.rs#L143) | GET Query | Private · 登录 |  |  | Envelope | [creativecenter.statistics.article_stat](../tests/contracts/creativecenter/statistics/article-stat/contract.json) | creative_center.data-up.article.overview |
| [`creative_center::DATA_UP_ARTICLE_RANK`](../src/api/endpoints.rs#L144) | GET Query | Private · 登录 | type |  | Envelope |  | creative_center.data-up.article.rank |
| [`creative_center::DATA_UP_ARTICLE_SOURCE`](../src/api/endpoints.rs#L145) | GET Query | Private · 登录 |  |  | Envelope |  | creative_center.data-up.article.source |
| [`creative_center::DATA_UP_FAN_GRAPH`](../src/api/endpoints.rs#L146) | GET Query | Private · 登录 | period, type |  | Envelope |  | creative_center.data-up.fan.graph |
| [`creative_center::DATA_UP_FAN_OVERVIEW`](../src/api/endpoints.rs#L147) | GET Query | Private · 登录 | period |  | Envelope |  | creative_center.data-up.fan.overview |
| [`creative_center::DATA_UP_VIDEO_PLAYANALYSIS`](../src/api/endpoints.rs#L148) | GET Query | Private · 登录 | copyright |  | Envelope |  | creative_center.data-up.video.playanalysis |
| [`creative_center::DATA_UP_VIDEO_SOURCE`](../src/api/endpoints.rs#L149) | GET Query | Private · 登录 | s_locale |  | Envelope |  | creative_center.data-up.video.source |
| [`creative_center::DATA_UP_VIDEO_SURVEY`](../src/api/endpoints.rs#L150) | GET Query | Private · 登录 | type |  | Envelope |  | creative_center.data-up.video.survey |
| [`creative_center::OVERVIEW_COMPARE`](../src/api/endpoints.rs#L151) | GET Query | Private · 登录 |  |  | Envelope |  | creative_center.overview.compare |
| [`creative_center::OVERVIEW_GRAPH`](../src/api/endpoints.rs#L152) | GET Query | Private · 登录 | period, s_locale, type |  | Envelope |  | creative_center.overview.graph |
| [`creative_center::OVERVIEW_NUM`](../src/api/endpoints.rs#L153) | GET Query | Private · 登录 | period, s_locale, tab |  | Envelope |  | creative_center.overview.num |
| [`creative_center::UPLOAD_MANAGER_ARTICLE`](../src/api/endpoints.rs#L154) | GET Query | Private · 登录 | group, sort, pn, mobi_app |  | Envelope |  | creative_center.upload-manager.article、creative_center.upload-manager.article_list |
| [`creative_center::UPLOAD_MANAGER_VIDEO`](../src/api/endpoints.rs#L155) | GET Query | Private · 登录 | pn, ps, coop, status, order, interactive, tid |  | Envelope |  | creative_center.upload-manager.video |
| [`creative_center::UPLOAD_MANAGER_VIDEO_DRAFT`](../src/api/endpoints.rs#L156) | GET Query | Private · 登录 |  |  | Envelope | [creativecenter.drafts.drafts](../tests/contracts/creativecenter/publishing-read/drafts/contract.json) | creative_center.upload-manager.video_draft |

## credential

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`credential::ACTIVE`](../src/api/endpoints.rs#L159) | POST Json | Session |  |  | Envelope |  | credential.operate.active |
| [`credential::CHECK_COOKIES`](../src/api/endpoints.rs#L160) | GET Query | Session · 登录 |  |  | Envelope |  | credential.info.check_cookies |
| [`credential::CONFIRM_REFRESH`](../src/api/endpoints.rs#L161) | POST Form | Session · 登录 · CSRF(Body) |  | csrf, refresh_token | Envelope |  | credential.operate.confirm_refresh |
| [`credential::GET_REFRESH_CSRF`](../src/api/endpoints.rs#L162) | GET Path | Session · 登录 | correspondPath |  | Bytes |  | credential.operate.get_refresh_csrf |
| [`credential::REFRESH_COOKIES`](../src/api/endpoints.rs#L163) | POST Form | Session · 登录 · CSRF(Body) |  | refresh_csrf, csrf, source, refresh_token | Envelope |  | credential.operate.refresh_cookies |
| [`credential::SPI`](../src/api/endpoints.rs#L164) | GET Query | Session |  |  | Envelope | [misc.buvid](../tests/contracts/misc/buvid/contract.json) | credential.info.spi |
| [`credential::TICKET`](../src/api/endpoints.rs#L165) | POST Form | Session · CSRF(Body) |  | key_id, hexsign, content[ts], csrf | Envelope | [misc.bili_ticket](../tests/contracts/misc/sign/bili-ticket/contract.json) | credential.info.ticket |
| [`credential::VALID`](../src/api/endpoints.rs#L166) | GET Query | Session |  |  | Envelope | [login.nav](../tests/contracts/login/nav/contract.json) | credential.info.valid |

## dynamic

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`dynamic::ATTENTION_LIVE`](../src/api/endpoints.rs#L169) | GET Query | Private · 登录 | size |  | Envelope | [dynamic.live_users](../tests/contracts/dynamic/content/live-users/contract.json) | dynamic.info.attention_live |
| [`dynamic::ATTENTION_NEW_DYNAMIC`](../src/api/endpoints.rs#L170) | GET Query | Private · 登录 |  |  | Envelope | [dynamic.up_users](../tests/contracts/dynamic/content/up-users/contract.json) | dynamic.info.attention_new_dynamic |
| [`dynamic::DELETE`](../src/api/endpoints.rs#L171) | POST Form | Action · 登录 · CSRF(Body) |  | dynamic_id | Envelope |  | dynamic.operate.delete |
| [`dynamic::DETAIL`](../src/api/endpoints.rs#L172) | GET Query | Public · Wbi | timezone_offset, dynamic_id, features, x-bili-device-req-json, x-bili-web-req-json |  | Envelope | [dynamic.detail](../tests/contracts/dynamic/detail/detail/contract.json) | dynamic.info.detail |
| [`dynamic::DYNAMIC_PAGE_INFO`](../src/api/endpoints.rs#L173) | GET Query | Private · 登录 | timezone_offset, type, page, features, offset, host_mid |  | Envelope | [dynamic.feed_all](../tests/contracts/dynamic/feed/all/contract.json) | dynamic.info.dynamic_page_info |
| [`dynamic::DYNAMIC_PAGE_UPS_INFO`](../src/api/endpoints.rs#L174) | GET Query | Private · 登录 |  |  | Envelope | [dynamic.recent_up](../tests/contracts/dynamic/content/recent-up/contract.json) | dynamic.info.dynamic_page_UPs_info |
| [`dynamic::GET_REPOST`](../src/api/endpoints.rs#L175) | GET Query | Public | dynamic_id, offset |  | Envelope |  | dynamic.info.repost |
| [`dynamic::HOT_DYNAMICS`](../src/api/endpoints.rs#L176) | GET Query | Public | page |  | Envelope |  | dynamic.info.hot_dynamics |
| [`dynamic::LIKE`](../src/api/endpoints.rs#L177) | POST Form | Action · 登录 · CSRF(Body) |  | dynamic_id, up, uid | Envelope |  | dynamic.operate.like |
| [`dynamic::LIKES`](../src/api/endpoints.rs#L178) | GET Query | Public | dynamic_id, pn, ps |  | Envelope |  | dynamic.info.likes |
| [`dynamic::LOTTERY`](../src/api/endpoints.rs#L179) | GET Query | Private · 登录 | business_id, business_type, web_location |  | Envelope | [dynamic.lottery_notice](../tests/contracts/dynamic/lottery-notice-read/lottery-notice/contract.json) | dynamic.info.lottery |
| [`dynamic::REACTION`](../src/api/endpoints.rs#L180) | GET Query | Public | web_location, id, offset |  | Envelope | [dynamic.detail_reaction](../tests/contracts/dynamic/detail/reactions/contract.json) | dynamic.info.reaction |
| [`dynamic::REPOST`](../src/api/endpoints.rs#L181) | POST Form | Action · 登录 · CSRF(Body) |  | dynamic_id, content, extension | Envelope |  | dynamic.operate.repost |
| [`dynamic::RM_TOP`](../src/api/endpoints.rs#L182) | POST Json | Action · 登录 · CSRF(Query) | csrf | dyn_str | Envelope |  | dynamic.operate.rm_top |
| [`dynamic::SCHEDULE_DELETE`](../src/api/endpoints.rs#L183) | POST Form | Action · 登录 · CSRF(Body) |  | draft_id | Envelope |  | dynamic.schedule.delete |
| [`dynamic::SCHEDULE_LIST`](../src/api/endpoints.rs#L184) | GET Query | Private · 登录 |  |  | Envelope |  | dynamic.schedule.list |
| [`dynamic::SCHEDULE_MODIFY`](../src/api/endpoints.rs#L185) | POST Form | Action · 登录 · CSRF(Body) |  | draft_id | Envelope |  | dynamic.schedule.modify |
| [`dynamic::SCHEDULE_PUBLISH_NOW`](../src/api/endpoints.rs#L186) | POST Form | Action · 登录 · CSRF(Body) |  | draft_id | Envelope |  | dynamic.schedule.publish_now |
| [`dynamic::SEND_INSTANT`](../src/api/endpoints.rs#L187) | POST Json | Action · 登录 · Wbi · CSRF(Query) |  | content, scene, pics, topic | Envelope |  | dynamic.send.instant |
| [`dynamic::SEND_INSTANT_DRAW`](../src/api/endpoints.rs#L188) | POST Form | Action · 登录 · CSRF(Body) |  | biz, category, type, pictures, title, tags, description, content, from, up_choose_comment, extension, at_uids, at_control, setting | Envelope |  | dynamic.send.instant_draw |
| [`dynamic::SEND_INSTANT_TEXT`](../src/api/endpoints.rs#L189) | POST Form | Action · 登录 · CSRF(Body) |  | dynamic_id, type, rid, content, extension, at_uids, ctrl | Envelope |  | dynamic.send.instant_text |
| [`dynamic::SEND_SCHEDULE`](../src/api/endpoints.rs#L190) | POST Form | Action · 登录 · CSRF(Body) |  | type, publish_time, request | Envelope |  | dynamic.send.schedule |
| [`dynamic::SEND_SUB_CHECK`](../src/api/endpoints.rs#L191) | POST Form | Action · 登录 · CSRF(Body) |  |  | Envelope |  | dynamic.send.sub_check |
| [`dynamic::SEND_UPLOAD_IMG`](../src/api/endpoints.rs#L192) | POST Multipart | Action · 登录 · CSRF(Body) |  | biz, category, file_up | Envelope |  | dynamic.send.upload_img |
| [`dynamic::SET_TOP`](../src/api/endpoints.rs#L193) | POST Json | Action · 登录 · CSRF(Query) | csrf | dyn_str | Envelope |  | dynamic.operate.set_top |

## emoji

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`emoji::ADD`](../src/api/endpoints.rs#L196) | POST Form | Action · 登录 · CSRF(Body) |  | package_id, business, csrf | Envelope |  | emoji.add |
| [`emoji::ALL`](../src/api/endpoints.rs#L197) | GET Query | Private · 登录 | business |  | Envelope |  | emoji.all |
| [`emoji::DETAIL`](../src/api/endpoints.rs#L198) | GET Query | Public | business, ids |  | Envelope |  | emoji.detail |
| [`emoji::LIST`](../src/api/endpoints.rs#L199) | GET Query | Public | business |  | Envelope |  | emoji.list |

## favorite_list

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`favorite_list::COLLECTED`](../src/api/endpoints.rs#L202) | GET Query | Private · 登录 | pn, ps, up_mid |  | Envelope | [fav.collected_list](../tests/contracts/fav/read/collected-list/contract.json) | favorite-list.info.collected |
| [`favorite_list::CONTENT_CLEAN`](../src/api/endpoints.rs#L203) | POST Form | Action · 登录 · CSRF(Body) |  | media_id | Envelope |  | favorite-list.operate.content_clean |
| [`favorite_list::CONTENT_COPY`](../src/api/endpoints.rs#L204) | POST Form | Action · 登录 · CSRF(Body) |  | src_media_id, tar_media_id, mid, resources | Envelope |  | favorite-list.operate.content_copy |
| [`favorite_list::CONTENT_MOVE`](../src/api/endpoints.rs#L205) | POST Form | Action · 登录 · CSRF(Body) |  | src_media_id, tar_media_id, resources | Envelope |  | favorite-list.operate.content_move |
| [`favorite_list::CONTENT_RM`](../src/api/endpoints.rs#L206) | POST Form | Action · 登录 · CSRF(Body) |  | media_id, resources | Envelope |  | favorite-list.operate.content_rm |
| [`favorite_list::DELETE`](../src/api/endpoints.rs#L207) | POST Form | Action · 登录 · CSRF(Body) |  | media_ids | Envelope |  | favorite-list.operate.delete |
| [`favorite_list::INFO`](../src/api/endpoints.rs#L208) | GET Query | Public | media_id |  | Envelope | [fav.folder_info](../tests/contracts/fav/read/folder-info/contract.json) | favorite-list.info.info |
| [`favorite_list::LIST_ARTICLES`](../src/api/endpoints.rs#L209) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | favorite-list.info.list_articles |
| [`favorite_list::LIST_CONTENT_ID_LIST`](../src/api/endpoints.rs#L210) | GET Query | Public | media_id, platform |  | Envelope | [fav.resource_ids](../tests/contracts/fav/read/resource-ids/contract.json) | favorite-list.info.list_content_id_list |
| [`favorite_list::LIST_COURSES`](../src/api/endpoints.rs#L211) | GET Query | Private · 登录 | pn, ps, mid |  | Envelope |  | favorite-list.info.list_courses |
| [`favorite_list::LIST_NOTES`](../src/api/endpoints.rs#L212) | GET Query | Private · 登录 | pn, ps |  | Envelope | [note.user_private_list](../tests/contracts/note/read/user-private-list/contract.json) | favorite-list.info.list_notes、user.info.all_notes |
| [`favorite_list::LIST_TOPICS`](../src/api/endpoints.rs#L213) | GET Query | Private · 登录 | page_num, page_size |  | Envelope |  | favorite-list.info.list_topics |
| [`favorite_list::MODIFY`](../src/api/endpoints.rs#L214) | POST Form | Action · 登录 · CSRF(Body) |  | title, intro, privacy, cover, media_id | Envelope |  | favorite-list.operate.modify |
| [`favorite_list::NEW`](../src/api/endpoints.rs#L215) | POST Form | Action · 登录 · CSRF(Body) |  | title, intro, privacy, cover | Envelope |  | favorite-list.operate.new |

## game

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`game::COMMENT`](../src/api/endpoints.rs#L218) | GET Query | Public | game_base_id |  | Envelope |  | game.info.comment |
| [`game::DETAIL`](../src/api/endpoints.rs#L219) | GET Query | Public | game_base_id |  | Envelope |  | game.info.detail |
| [`game::INFO`](../src/api/endpoints.rs#L220) | GET Query | Public | game_base_id |  | Envelope |  | game.info.info |
| [`game::RANK`](../src/api/endpoints.rs#L221) | GET Query | Public | ranking_type, page_num, page_size |  | Envelope |  | game.info.rank |
| [`game::SCORE`](../src/api/endpoints.rs#L222) | GET Query | Public | game_base_id |  | Envelope |  | game.info.score |
| [`game::START_TEST`](../src/api/endpoints.rs#L223) | GET Query | Public | x-fix-page-num, page_num, page_size |  | Envelope |  | game.info.start_test |
| [`game::UP`](../src/api/endpoints.rs#L224) | GET Query | Public | game_base_id |  | Envelope |  | game.info.UP |
| [`game::VIDEOS`](../src/api/endpoints.rs#L225) | GET Query | Public | game_base_id |  | Envelope |  | game.info.videos |
| [`game::WIKI`](../src/api/endpoints.rs#L226) | GET Query | Public | game_base_id |  | Envelope |  | game.info.wiki |

## garb

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`garb::COMMON_LIST`](../src/api/endpoints.rs#L229) | GET Query | Public · CSRF(Query) | group_id, part_id, sort_type, pn, ps, csrf |  | Envelope |  | garb.common.list |
| [`garb::COMMON_SEARCH`](../src/api/endpoints.rs#L230) | GET Query | Public · CSRF(Query) | key_word, pn, ps, csrf |  | Envelope |  | garb.common.search |
| [`garb::DLC_BASIC`](../src/api/endpoints.rs#L231) | GET Query | Public · CSRF(Query) | act_id, csrf |  | Envelope |  | garb.dlc.basic |
| [`garb::DLC_DETAIL`](../src/api/endpoints.rs#L232) | GET Query | Public · CSRF(Query) | act_id, lottery_id, csrf |  | Envelope |  | garb.dlc.detail |
| [`garb::DLC_LIST`](../src/api/endpoints.rs#L233) | GET Query | Public · CSRF(Query) | scene, site, csrf |  | Envelope |  | garb.dlc.list |
| [`garb::GARB_DETAIL`](../src/api/endpoints.rs#L234) | GET Query | Public · CSRF(Query) | item_id, csrf |  | Envelope |  | garb.garb.detail |

## homepage

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`homepage::LINKS`](../src/api/endpoints.rs#L237) | GET Query | Public | pf, ids |  | Envelope |  | homepage.info.links、homepage.info.popularize |
| [`homepage::LIST_FOLDER`](../src/api/endpoints.rs#L238) | GET Query | Private · 登录 | web_location |  | Envelope |  | homepage.list.folder |
| [`homepage::LIST_RESOURCE`](../src/api/endpoints.rs#L239) | GET Query | Private · 登录 | web_location, platform, media_id |  | Envelope |  | homepage.list.resource |
| [`homepage::TOP_PHOTO`](../src/api/endpoints.rs#L240) | GET Query | Public | resource_id |  | Envelope | [web_widget.header_page](../tests/contracts/web_widget/header-page/contract.json) | homepage.info.top_photo |
| [`homepage::VIDEOS`](../src/api/endpoints.rs#L241) | GET Query | Public · Wbi |  |  | Envelope | [video.homepage_recommendations](../tests/contracts/video/player-read/homepage-recommendations/contract.json) | homepage.info.videos |

## hot

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`hot::BUZZWORDS`](../src/api/endpoints.rs#L244) | GET Query | Public | type_id, pn, ps |  | Envelope |  | hot.buzzwords |

## interactive_video

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`interactive_video::EDGE_INFO`](../src/api/endpoints.rs#L247) | GET Query | Public | bvid, graph_version, edge_id |  | Envelope | [video.interactive_video_info](../tests/contracts/video/player-read/interactive-info/contract.json) | interactive_video.info.edge_info |
| [`interactive_video::MARK_SCORE`](../src/api/endpoints.rs#L248) | POST Form | Action · 登录 · CSRF(Body) |  | mark, bvid | Envelope |  | interactive_video.operate.mark_score |
| [`interactive_video::SAVESTORY`](../src/api/endpoints.rs#L249) | POST Form | Action · 登录 · CSRF(Body) |  | preview, data | Envelope |  | interactive_video.operate.savestory |
| [`interactive_video::VIDEOLIST`](../src/api/endpoints.rs#L250) | GET Query | Private · 登录 | bvid |  | Envelope | [creativecenter.publishing.editable_archive](../tests/contracts/creativecenter/publishing-read/editable-archive/contract.json) | interactive_video.info.videolist |

## live

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`live::ADD_BLOCK`](../src/api/endpoints.rs#L253) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, tuid, mobile_app, hour, visit_id | Envelope |  | live.operate.add_block |
| [`live::AREA_INFO`](../src/api/endpoints.rs#L254) | GET Query | Public |  |  | Envelope | [live.area_list](../tests/contracts/live/public-core/area-list/contract.json) | live.info.area_info |
| [`live::BAG_LIST`](../src/api/endpoints.rs#L255) | GET Query | Private · 登录 |  |  | Envelope |  | live.info.bag_list |
| [`live::BLACK_LIST`](../src/api/endpoints.rs#L256) | POST Form | Private · 登录 · CSRF(Body) |  | room_id, ps | Envelope | [live.silent_users](../tests/contracts/live/moderation-private-read/silent-users/contract.json) | live.info.black_list |
| [`live::CREATE_RESERVE`](../src/api/endpoints.rs#L257) | POST Form | Action · 登录 · CSRF(Body) |  | type, title, live_plan_start_time, stime, from | Envelope |  | live.operate.create_reserve |
| [`live::DAHANGHAI`](../src/api/endpoints.rs#L258) | GET Query | Public | roomid, page, ruid, page_size |  | Envelope |  | live.info.dahanghai |
| [`live::DANMU_INFO`](../src/api/endpoints.rs#L259) | GET Query | Public · Wbi | id, type, web_location |  | Envelope | [live.danmu_info](../tests/contracts/live/room-interaction-read/danmu-info/contract.json) | live.info.danmu_info |
| [`live::DEL_BLOCK`](../src/api/endpoints.rs#L260) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, tuid | Envelope |  | live.operate.del_block |
| [`live::EMOTICONS`](../src/api/endpoints.rs#L261) | GET Query | Private · 登录 | platform, room_id |  | Envelope | [live.emoticons](../tests/contracts/live/room-interaction-read/emoticons/contract.json) | live.info.emoticons |
| [`live::FANS_MEDAL_RANK`](../src/api/endpoints.rs#L262) | GET Query | Public | roomid, ruid |  | Envelope |  | live.info.fans_medal_rank |
| [`live::FAN_MODEL`](../src/api/endpoints.rs#L263) | GET Query | Private · 登录 | roomId, page, target_id, pageSize |  | Envelope |  | live.info.fan_model |
| [`live::FOLLOWERS_LIVE_INFO`](../src/api/endpoints.rs#L264) | GET Query | Public | filterRule, need_recommend |  | Envelope |  | live.info.followers_live_info |
| [`live::FOLLOWERS_UNLIVE_INFO`](../src/api/endpoints.rs#L265) | GET Query | Public | page, pagesize |  | Envelope |  | live.info.followers_unlive_info |
| [`live::GAONENGBANG`](../src/api/endpoints.rs#L266) | GET Query | Public | roomId, page, ruid, pageSize |  | Envelope |  | live.info.gaonengbang |
| [`live::GENERAL_INFO`](../src/api/endpoints.rs#L267) | GET Query | Private · 登录 · CSRF(Query) | actId, roomId, uid, csrf, csrf_token |  | Envelope |  | live.info.general_info |
| [`live::GIFT_COMMON`](../src/api/endpoints.rs#L268) | GET Query | Public | room_id, platform, source, area_id, area_parent_id |  | Envelope |  | live.info.gift_common |
| [`live::GIFT_CONFIG`](../src/api/endpoints.rs#L269) | GET Query | Public | room_id, platform, source, area_id, area_parent_id |  | Envelope |  | live.info.gift_config |
| [`live::GIFT_SPECIAL`](../src/api/endpoints.rs#L270) | GET Query | Public | room_id, platform, source, tab_id, build, area_id, area_parent_id |  | Envelope |  | live.info.gift_special |
| [`live::HEARTBEAT_WEB`](../src/api/endpoints.rs#L271) | GET Query | Action | pf, hb |  | Envelope | [live.web_heart_beat](../tests/contracts/live/telemetry-read/heartbeat/contract.json) | live.operate.heartbeat_web |
| [`live::LIVE_HISTORY`](../src/api/endpoints.rs#L272) | GET Query | Private · 登录 |  |  | Envelope |  | live.info.live_history |
| [`live::LIVE_INFO`](../src/api/endpoints.rs#L273) | GET Query | Public |  |  | Envelope |  | live.info.live_info |
| [`live::POPULAR_TICKET`](../src/api/endpoints.rs#L274) | GET Query | Private · 登录 | ruid, source |  | Envelope |  | live.info.popular_ticket |
| [`live::RECEIVE_REWARD`](../src/api/endpoints.rs#L275) | POST Form | Action · 登录 · CSRF(Body) |  | ruid, receive_type | Envelope |  | live.operate.receive_reward |
| [`live::ROOM_INFO`](../src/api/endpoints.rs#L276) | GET Query | Public | room_id |  | Envelope |  | live.info.room_info |
| [`live::ROOM_PLAY_INFO`](../src/api/endpoints.rs#L277) | GET Query | Public | room_id |  | Envelope |  | live.info.room_play_info |
| [`live::ROOM_PLAY_INFO_V2`](../src/api/endpoints.rs#L278) | GET Query | Public | room_id, protocol, format, codec, qn, platform, ptype |  | Envelope |  | live.info.room_play_info_v2 |
| [`live::ROOM_PLAY_URL`](../src/api/endpoints.rs#L279) | GET Query | Public | cid, platform, qn, https_url_req, ptype |  | Envelope |  | live.info.room_play_url |
| [`live::SEND_DANMAKU`](../src/api/endpoints.rs#L280) | POST Form | Action · 登录 · CSRF(Body) |  | roomid, color, fontsize, mode, msg, rnd, bubble, reply_mid, dm_type, emoticonOptions | Envelope |  | live.operate.send_danmaku、live.operate.send_emoticon |
| [`live::SEND_GIFT_FROM_BAG`](../src/api/endpoints.rs#L281) | POST Form | Spending · 登录 · CSRF(Body) |  | uid, bag_id, gift_id, gift_num, platform, send_ruid, storm_beat_id, price, biz_code, biz_id, ruid | Envelope |  | live.operate.send_gift_from_bag |
| [`live::SEND_GIFT_GOLD`](../src/api/endpoints.rs#L282) | POST Form | Spending · 登录 · CSRF(Body) |  | uid, gift_id, ruid, send_ruid, gift_num, coin_type, bag_id, platform, biz_code, biz_id, rnd, storm_beat_id, price, visit_id | Envelope |  | live.operate.send_gift_gold |
| [`live::SEND_GIFT_SILVER`](../src/api/endpoints.rs#L283) | POST Form | Spending · 登录 · CSRF(Body) |  | uid, gift_id, ruid, send_ruid, gift_num, coin_type, bag_id, platform, biz_code, biz_id, rnd, storm_beat_id, price, visit_id | Envelope |  | live.operate.send_gift_silver |
| [`live::SEND_POPULAR_TICKET`](../src/api/endpoints.rs#L284) | POST Form | Spending · 登录 · CSRF(Body) |  | ruid, visit_id | Envelope |  | live.operate.send_popular_ticket |
| [`live::SEVEN_RANK`](../src/api/endpoints.rs#L285) | GET Query | Public | roomid, ruid |  | Envelope |  | live.info.seven_rank |
| [`live::SIGN_UP_DAHANGHAI`](../src/api/endpoints.rs#L286) | POST Form | Spending · 登录 · CSRF(Body) |  | task_id, uid | Envelope |  | live.operate.sign_up_dahanghai |
| [`live::START`](../src/api/endpoints.rs#L287) | POST Form | Action · 登录 · App · CSRF(Body) |  | room_id, platform, area_v2 | Envelope |  | live.info.start |
| [`live::STOP`](../src/api/endpoints.rs#L288) | POST Form | Action · 登录 · App · CSRF(Body) |  | room_id, platform | Envelope |  | live.info.stop |
| [`live::UPDATE_NEWS`](../src/api/endpoints.rs#L289) | POST Form | Action · 登录 · CSRF(Body) |  | roomId, uid, content, csrf, csrf_token | Envelope |  | live.info.update_news |
| [`live::USER_GUARDS`](../src/api/endpoints.rs#L290) | GET Query | Private · 登录 | page, page_size |  | Envelope |  | live.info.user_guards |
| [`live::USER_INFO`](../src/api/endpoints.rs#L291) | GET Query | Private · 登录 |  |  | Envelope |  | live.info.user_info |
| [`live::USER_INFO_IN_ROOM`](../src/api/endpoints.rs#L292) | GET Query | Private · 登录 | room_id |  | Envelope |  | live.info.user_info_in_room |

## live_area

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`live_area::LIST`](../src/api/endpoints.rs#L295) | GET Query | Public · Wbi | platform, parent_area_id, area_id, page, sort_type |  | Envelope |  | live-area.info.list |

## login

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`login::PASSWORD_CAPTCHA`](../src/api/endpoints.rs#L298) | GET Query | Session |  |  | Envelope | [login.captcha_generate](../tests/contracts/login/captcha/generate/contract.json) | login.password.captcha |
| [`login::PASSWORD_GET_TOKEN`](../src/api/endpoints.rs#L299) | GET Query | Session |  |  | Envelope |  | login.password.get_token |
| [`login::PASSWORD_LOGIN`](../src/api/endpoints.rs#L300) | POST Form | Session |  | username, password, keep, key, token, challenge, validate, seccode | Envelope |  | login.password.login |
| [`login::QRCODE_OLD_GET_EVENTS`](../src/api/endpoints.rs#L301) | POST Form | Session |  | oauthKey | Envelope |  | login.qrcode.old.get_events |
| [`login::QRCODE_OLD_GET_QRCODE_AND_TOKEN`](../src/api/endpoints.rs#L302) | GET Query | Session |  |  | Envelope |  | login.qrcode.old.get_qrcode_and_token |
| [`login::QRCODE_TV_GET_EVENTS`](../src/api/endpoints.rs#L303) | POST Form | Session · App |  | appkey, sign, ts, local_id, auth_code | Envelope |  | login.qrcode.tv.get_events |
| [`login::QRCODE_TV_GET_QRCODE_AND_AUTH_CODE`](../src/api/endpoints.rs#L304) | POST Form | Session · App |  | ts, local_id | Envelope |  | login.qrcode.tv.get_qrcode_and_auth_code |
| [`login::QRCODE_WEB_GET_EVENTS`](../src/api/endpoints.rs#L305) | GET Query | Session | qrcode_key, source |  | Envelope | [login.qr_poll](../tests/contracts/login/qr/poll/contract.json) | login.qrcode.web.get_events |
| [`login::QRCODE_WEB_GET_QRCODE_AND_TOKEN`](../src/api/endpoints.rs#L306) | GET Query | Session |  |  | Envelope |  | login.qrcode.web.get_qrcode_and_token |
| [`login::SAFECENTER_CAPTCHA`](../src/api/endpoints.rs#L307) | POST Form | Session |  |  | Envelope |  | login.safecenter.captcha |
| [`login::SAFECENTER_CHECK_INFO`](../src/api/endpoints.rs#L308) | GET Query | Session | tmp_code |  | Envelope |  | login.safecenter.check_info |
| [`login::SAFECENTER_GET_COOKIES`](../src/api/endpoints.rs#L309) | POST Form | Session |  | code, go_url | Envelope |  | login.safecenter.get_cookies |
| [`login::SAFECENTER_GET_EXCHANGE`](../src/api/endpoints.rs#L310) | POST Form | Session |  | type, code, tmp_code, request_id, captcha_key | Envelope |  | login.safecenter.get_exchange |
| [`login::SAFECENTER_GET_EXCHANGE_NO_REQUEST_ID`](../src/api/endpoints.rs#L311) | POST Form | Session |  | verify_type, code, tmp_code, captcha_key | Envelope |  | login.safecenter.get_exchange_no_request_id |
| [`login::SAFECENTER_SEND`](../src/api/endpoints.rs#L312) | POST Form | Session |  | sms_type, tmp_code, gee_challenge, gee_gt, gee_seccode, gee_validate, recaptcha_token | Envelope |  | login.safecenter.send |
| [`login::SMS_LOGIN`](../src/api/endpoints.rs#L313) | POST Form | Session |  | tel, cid, code, source, captcha_key, keep, go_url | Envelope |  | login.sms.login |
| [`login::SMS_SEND`](../src/api/endpoints.rs#L314) | POST Form | Session |  | tel, cid, source, token, challenge, validate, seccode | Envelope |  | login.sms.send |

## manga

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`manga::ADD_FAVORITE`](../src/api/endpoints.rs#L317) | POST Json | Action · 登录 · CSRF(Body) | device, platform, nov | comic_ids | Envelope |  | manga.operate.add_favorite |
| [`manga::DEL_FAVORITE`](../src/api/endpoints.rs#L318) | POST Json | Action · 登录 · CSRF(Body) | device, platform, nov | comic_ids | Envelope |  | manga.operate.del_favorite |
| [`manga::DETAIL`](../src/api/endpoints.rs#L319) | POST Json | Public | device, platform, nov | comic_id | Envelope |  | manga.info.detail |
| [`manga::EPISODE_IMAGES`](../src/api/endpoints.rs#L320) | POST Json | Public | device, platform, nov | ep_id | Envelope |  | manga.info.episode_images |
| [`manga::EPISODE_INFO`](../src/api/endpoints.rs#L321) | POST Json | Public | device, platform, nov | id | Envelope |  | manga.info.episode_info |
| [`manga::FOLLOWED_MANGA`](../src/api/endpoints.rs#L322) | POST Json | Private · 登录 | device, platform, nov | page_num, page_size, order, wait_free | Envelope |  | manga.info.followed_manga |
| [`manga::HOME_RECOMMEND`](../src/api/endpoints.rs#L323) | POST Json | Public | device, platform, nov | seed, page_num | Envelope |  | manga.info.home_recommend |
| [`manga::IMAGE_TOKEN`](../src/api/endpoints.rs#L324) | POST Json | Action | device, platform, nov | urls, m1 | Envelope |  | manga.info.image_token |
| [`manga::INDEX`](../src/api/endpoints.rs#L325) | POST Json | Public | device, platform, nov | area_id, style_id, is_finish, order, page_num, page_size, is_free | Envelope |  | manga.info.index |
| [`manga::INDEX_PARAMS`](../src/api/endpoints.rs#L326) | POST Json | Public |  | device, platform, nov | Envelope |  | manga.info.index_params |
| [`manga::UPDATE`](../src/api/endpoints.rs#L327) | POST Json | Public | device, platform, nov | date, page_num, page_size | Envelope |  | manga.info.update |

## music

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`music::DETAIL`](../src/api/endpoints.rs#L330) | GET Query | Public | music_id |  | Envelope |  | music.info.detail |
| [`music::VIDEO_RECOMMEND_LIST`](../src/api/endpoints.rs#L331) | GET Query | Public | music_id |  | Envelope |  | music.info.video_recommend_list |

## note

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`note::PRIVATE_DETAIL`](../src/api/endpoints.rs#L334) | GET Query | Private · 登录 | oid, oid_type, note_id |  | Envelope | [note.private_info](../tests/contracts/note/read/private-info/contract.json) | note.private.detail |
| [`note::PUBLIC_DETAIL`](../src/api/endpoints.rs#L335) | GET Query | Public | cvid |  | Envelope | [note.public_info](../tests/contracts/note/read/public-info/contract.json) | note.public.detail |
| [`note::UPLOAD_IMG`](../src/api/endpoints.rs#L336) | POST Multipart | Action · 登录 · CSRF(Body) |  | file | Envelope |  | note.operate.upload_img |

## opus

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`opus::DETAIL`](../src/api/endpoints.rs#L339) | GET Query | Public | timezone_offset, id |  | Envelope |  | opus.info.detail |
| [`opus::SIMPLE_ACTION`](../src/api/endpoints.rs#L340) | POST Json | Action · 登录 · CSRF(Query) |  | meta, entity, action | Envelope |  | opus.operate.simple_action |

## rank

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`rank::HISTORY_POPULAR`](../src/api/endpoints.rs#L343) | GET Query | Public · Wbi | page_size, page, web_location |  | Envelope | [video_ranking.popular_precious](../tests/contracts/video_ranking/read/popular-precious/contract.json) | rank.info.history_popular |
| [`rank::HOT`](../src/api/endpoints.rs#L344) | GET Query | Public · Wbi | ps, pn, web_location |  | Envelope | [video_ranking.popular_list](../tests/contracts/video_ranking/read/popular-list/contract.json) | rank.info.hot |
| [`rank::LIVE_ENERGY_USER_RANK`](../src/api/endpoints.rs#L345) | GET Query | Public | date, page, page_size |  | Envelope |  | rank.info.live_energy_user_rank |
| [`rank::LIVE_HOT_RANK`](../src/api/endpoints.rs#L346) | GET Query | Public |  |  | Envelope |  | rank.info.live_hot_rank |
| [`rank::LIVE_MEDAL_LEVEL_RANK`](../src/api/endpoints.rs#L347) | GET Query | Public | page, page_size |  | Envelope |  | rank.info.live_medal_level_rank |
| [`rank::LIVE_SAILING_RANK`](../src/api/endpoints.rs#L348) | GET Query | Public | type |  | Envelope |  | rank.info.live_sailing_rank |
| [`rank::LIVE_WEB_TOP`](../src/api/endpoints.rs#L349) | GET Query | Public | type, page, page_size, is_trend |  | Envelope |  | rank.info.live_web_top |
| [`rank::MANGA_RANK`](../src/api/endpoints.rs#L350) | POST Json | Public | device, platform | id | Envelope |  | rank.info.manga_rank |
| [`rank::MANGA_RANK_TYPE`](../src/api/endpoints.rs#L351) | POST Json | Public |  | device, platform | Envelope |  | rank.info.manga_rank_type |
| [`rank::MUSIC_WEEKLY_CONTENT`](../src/api/endpoints.rs#L352) | GET Query | Public | list_id |  | Envelope | [audio.rank_music_list](../tests/contracts/audio/rank-music-list/contract.json) | rank.info.music_weekly_content |
| [`rank::MUSIC_WEEKLY_DETAILS`](../src/api/endpoints.rs#L353) | GET Query | Public | list_id |  | Envelope | [audio.rank_detail](../tests/contracts/audio/rank-detail/contract.json) | rank.info.music_weekly_details |
| [`rank::MUSIC_WEEKLY_SERIES`](../src/api/endpoints.rs#L354) | GET Query | Public | list_type |  | Envelope | [audio.rank_period](../tests/contracts/audio/rank-period/contract.json) | rank.info.music_weekly_series |
| [`rank::PGC_RANKING`](../src/api/endpoints.rs#L355) | GET Query | Public · Wbi | day, season_type, web_location |  | Envelope |  | rank.info.pgc_ranking |
| [`rank::PLAYLET_RANK_INFO`](../src/api/endpoints.rs#L356) | POST Json | Public |  | phaseID | Envelope |  | rank.info.playlet_rank_info |
| [`rank::PLAYLET_RANK_PHASE`](../src/api/endpoints.rs#L357) | POST Json | Public |  |  | Envelope |  | rank.info.playlet_rank_phase |
| [`rank::SUBSCRIBE`](../src/api/endpoints.rs#L358) | POST Form | Action · 登录 · CSRF(Body) |  | list_id, state | Envelope |  | rank.operate.subscribe |
| [`rank::V2_RANKING`](../src/api/endpoints.rs#L359) | GET Query | Public · Wbi | rid, type, web_location |  | Envelope | [video_ranking.ranking_list](../tests/contracts/video_ranking/read/ranking-list/contract.json) | rank.info.v2_ranking |
| [`rank::VIP_RANK`](../src/api/endpoints.rs#L360) | GET Query | Public | rank_id |  | Envelope |  | rank.info.VIP_rank |
| [`rank::WEEKLY_DETAILS`](../src/api/endpoints.rs#L361) | GET Query | Public · Wbi | number, web_location |  | Envelope | [video_ranking.popular_series_one](../tests/contracts/video_ranking/read/popular-series-one/contract.json) | rank.info.weekly_details |
| [`rank::WEEKLY_SERIES`](../src/api/endpoints.rs#L362) | GET Query | Public · Wbi | web_location |  | Envelope | [video_ranking.popular_series_list](../tests/contracts/video_ranking/read/popular-series-list/contract.json) | rank.info.weekly_series |

## search

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`search::APP_HOT_SEARCH_KEYWORDS`](../src/api/endpoints.rs#L365) | GET Query | Public | limit |  | Envelope |  | search.search.app_hot_search_keywords |
| [`search::CHANNEL`](../src/api/endpoints.rs#L366) | GET Query | Public | page, page_size, keyword |  | Envelope |  | search.search.channel |
| [`search::CHEESE`](../src/api/endpoints.rs#L367) | GET Query | Public | page, page_size, word, sort_type |  | Envelope |  | search.search.cheese |
| [`search::DEFAULT_SEARCH_KEYWORD`](../src/api/endpoints.rs#L368) | GET Query | Public |  |  | Envelope | [search.default](../tests/contracts/search/read/default/contract.json) | search.search.default_search_keyword |
| [`search::GAME`](../src/api/endpoints.rs#L369) | GET Query | Public | keyword |  | Envelope |  | search.search.game |
| [`search::HOT_SEARCH_KEYWORDS`](../src/api/endpoints.rs#L370) | GET Query | Public |  |  | Envelope | [search.hotwords](../tests/contracts/search/read/hotwords/contract.json) | search.search.hot_search_keywords |
| [`search::MANGA`](../src/api/endpoints.rs#L371) | POST Json | Private · 登录 |  | key_word, page_num, page_size | Envelope |  | search.search.manga |
| [`search::SUGGEST`](../src/api/endpoints.rs#L372) | GET Query | Public |  |  | Envelope | [search.suggest](../tests/contracts/search/read/suggest/contract.json) | search.search.suggest |
| [`search::WEB_SEARCH`](../src/api/endpoints.rs#L373) | GET Query | Public | keyword, page |  | Envelope |  | search.search.web_search |
| [`search::WEB_SEARCH_BY_TYPE`](../src/api/endpoints.rs#L374) | GET Query | Public | keyword, search_type, page |  | Envelope | [search.article](../tests/contracts/search/read/article/contract.json)、[search.bangumi](../tests/contracts/search/read/bangumi/contract.json)、[search.bili_user](../tests/contracts/search/read/bili-user/contract.json)、[search.live](../tests/contracts/search/read/live/contract.json)、[search.live_room](../tests/contracts/search/read/live-room/contract.json)、[search.live_user](../tests/contracts/search/read/live-user/contract.json)、[search.movie](../tests/contracts/search/read/movie/contract.json)、[search.video](../tests/contracts/search/read/video/contract.json) | search.search.web_search_by_type |

## session

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`session::AT`](../src/api/endpoints.rs#L377) | GET Query | Action · 登录 |  |  | Envelope |  | session.session.at |
| [`session::FETCH`](../src/api/endpoints.rs#L378) | GET Query | Private · 登录 · Wbi | talker_id, session_type, begin_seqno |  | Envelope | [message.session_messages](../tests/contracts/message/private-read/session-messages/contract.json) | session.session.fetch |
| [`session::GET`](../src/api/endpoints.rs#L379) | GET Query | Private · 登录 | session_type, group_fold, unfollow_fold, sort_rule, build, mobi_app |  | Envelope | [message.sessions](../tests/contracts/message/private-read/sessions/contract.json) | session.session.get |
| [`session::GET_SESSION_DETAIL`](../src/api/endpoints.rs#L380) | GET Query | Private · 登录 | talker_id, session_type |  | Envelope |  | session.session.get_session_detail |
| [`session::LIKES`](../src/api/endpoints.rs#L381) | GET Query | Action · 登录 |  |  | Envelope |  | session.session.likes |
| [`session::NEW`](../src/api/endpoints.rs#L382) | GET Query | Private · 登录 | begin_ts |  | Envelope |  | session.session.new |
| [`session::REPLIES`](../src/api/endpoints.rs#L383) | GET Query | Action · 登录 |  |  | Envelope | [message.reply_feed](../tests/contracts/message/read/reply-feed/contract.json) | session.session.replies |
| [`session::SEND_MSG`](../src/api/endpoints.rs#L384) | POST Form | Action · 登录 · Wbi · CSRF(Body) | sender_uid, receiver_id | msg[sender_uid], msg[receiver_id], msg[receiver_type], msg[msg_type], msg[msg_status], msg[content] | Envelope | [message.private.send](../tests/contracts/message/private-write/send/contract.json) | session.operate.send_msg |
| [`session::SESSION_SETTINGS`](../src/api/endpoints.rs#L385) | GET Query | Private · 登录 |  |  | Envelope |  | session.session.session_settings |
| [`session::SYSTEM_MSG`](../src/api/endpoints.rs#L386) | GET Query | Action · 登录 | page_size |  | Envelope |  | session.session.system_msg |
| [`session::UNREAD`](../src/api/endpoints.rs#L387) | GET Query | Private · 登录 |  |  | Envelope |  | session.session.unread |

## show

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`show::BUYER_INFO`](../src/api/endpoints.rs#L390) | GET Query | Private · 登录 |  |  | Ticket |  | show.info.buyer_info |
| [`show::GET`](../src/api/endpoints.rs#L391) | GET Query | Public | id |  | Ticket |  | show.info.get |
| [`show::ORDER`](../src/api/endpoints.rs#L392) | POST Json | Spending · 登录 | project_id |  | Ticket |  | show.operate.order |
| [`show::TOKEN`](../src/api/endpoints.rs#L393) | POST Json | Spending · 登录 |  | project_id, screen_id, sku_id | Ticket |  | show.info.token |

## topic

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`topic::ADD_FAVORITE`](../src/api/endpoints.rs#L396) | POST Form | Action · 登录 · CSRF(Body) |  | topic_id | Envelope |  | topic.operate.add_favorite |
| [`topic::CANCEL_FAVORITE`](../src/api/endpoints.rs#L397) | POST Form | Action · 登录 · CSRF(Body) |  | topic_id | Envelope |  | topic.operate.cancel_favorite |
| [`topic::CARDS`](../src/api/endpoints.rs#L398) | GET Query | Public | topic_id, page_size, sort_by, source, offset |  | Envelope |  | topic.info.cards |
| [`topic::DYNAMIC_PAGE_TOPICS`](../src/api/endpoints.rs#L399) | GET Query | Public | page_size |  | Envelope |  | topic.info.dynamic_page_topics |
| [`topic::INFO`](../src/api/endpoints.rs#L400) | GET Query | Public | topic_id |  | Envelope |  | topic.info.info |
| [`topic::LIKE`](../src/api/endpoints.rs#L401) | POST Form | Action · 登录 · CSRF(Body) |  | topic_id, action, business, up_mid | Envelope |  | topic.operate.like |
| [`topic::SEARCH`](../src/api/endpoints.rs#L402) | GET Query | Public | keywords, keyword, page_num, page_size, content, upload_id |  | Envelope |  | topic.info.search |

## toview

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`toview::ADD`](../src/api/endpoints.rs#L405) | POST Form | Action · 登录 · CSRF(Body) |  | aid, csrf | Envelope |  | toview.operate.add |
| [`toview::CLEAR`](../src/api/endpoints.rs#L406) | POST Form | Action · 登录 · CSRF(Body) |  | csrf | Envelope |  | toview.operate.clear |
| [`toview::DEL`](../src/api/endpoints.rs#L407) | POST Form | Action · 登录 · CSRF(Body) |  | aid, viewed | Envelope |  | toview.operate.del |
| [`toview::LIST`](../src/api/endpoints.rs#L408) | GET Query | Private · 登录 |  |  | Envelope | [historytoview.toview_list](../tests/contracts/historytoview/read/toview-list/contract.json) | toview.info.list |

## user

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`user::ALBUM`](../src/api/endpoints.rs#L411) | GET Query | Public | uid, page_size, page_num, biz |  | Envelope |  | user.info.album |
| [`user::ALL_FOLLOWINGS`](../src/api/endpoints.rs#L412) | GET Query | Private · 登录 | mid |  | Envelope |  | user.info.all_followings |
| [`user::ARTICLE`](../src/api/endpoints.rs#L413) | GET Query | Public | mid, ps, pn, sort |  | Envelope |  | user.info.article |
| [`user::ARTICLE_LISTS`](../src/api/endpoints.rs#L414) | GET Query | Public | mid, sort |  | Envelope |  | user.info.article_lists |
| [`user::AUDIO`](../src/api/endpoints.rs#L415) | GET Query | Public | uid, ps, pn, order |  | Envelope |  | user.info.audio |
| [`user::BANGUMI`](../src/api/endpoints.rs#L416) | GET Query | Public | vmid, pn, ps, type, follow_status |  | Envelope | [user.bangumi_follow_list](../tests/contracts/user/public-read/bangumi-follow-list/contract.json) | user.info.bangumi |
| [`user::CHANNEL_LIST`](../src/api/endpoints.rs#L417) | GET Query | Public | mid, page_num, page_size |  | Envelope | [video.collection.seasons_series_list](../tests/contracts/video/collection-read/seasons-series-list/contract.json) | user.info.channel_list |
| [`user::CHANNEL_SERIES_ADD_CHANNEL_AIDS_SERIES`](../src/api/endpoints.rs#L418) | POST Form | Action · 登录 · CSRF(Body) |  | mid, series_id, aids | Envelope |  | user.channel_series.add_channel_aids_series |
| [`user::CHANNEL_SERIES_CREATE`](../src/api/endpoints.rs#L419) | POST Form | Action · 登录 · CSRF(Body) |  | mid, aids, name, keywords, description | Envelope |  | user.channel_series.create |
| [`user::CHANNEL_SERIES_DEL_CHANNEL_AIDS_SERIES`](../src/api/endpoints.rs#L420) | POST Form | Action · 登录 · CSRF(Body) |  | mid, series_id, aids | Envelope |  | user.channel_series.del_channel_aids_series |
| [`user::CHANNEL_SERIES_DEL_CHANNEL_SERIES`](../src/api/endpoints.rs#L421) | POST Form | Action · 登录 · CSRF(Body) |  |  | Envelope |  | user.channel_series.del_channel_series |
| [`user::CHANNEL_SERIES_INFO`](../src/api/endpoints.rs#L422) | GET Query | Public | series_id |  | Envelope | [video.collection.series_info](../tests/contracts/video/collection-read/series-info/contract.json) | user.channel_series.info |
| [`user::CHANNEL_SERIES_SEASON_INFO`](../src/api/endpoints.rs#L423) | GET Query | Public | season_id |  | Envelope |  | user.channel_series.season_info |
| [`user::CHANNEL_VIDEO_SEASON`](../src/api/endpoints.rs#L424) | GET Query | Public | mid, season_id, sort_reverse, page_num, page_size |  | Envelope | [video.collection.seasons_archives_list](../tests/contracts/video/collection-read/seasons-archives-list/contract.json) | user.info.channel_video_season |
| [`user::CHANNEL_VIDEO_SERIES`](../src/api/endpoints.rs#L425) | GET Query | Public | mid, series_id, pn, ps |  | Envelope | [video.collection.series_archives](../tests/contracts/video/collection-read/series-archives/contract.json) | user.info.channel_video_series |
| [`user::CREATE_SUBSCRIBE_GROUP`](../src/api/endpoints.rs#L426) | POST Form | Action · 登录 · CSRF(Body) |  | tag | Envelope |  | user.operate.create_subscribe_group |
| [`user::DEL_SUBSCRIBE_GROUP`](../src/api/endpoints.rs#L427) | POST Form | Action · 登录 · CSRF(Body) |  | tagid | Envelope |  | user.operate.del_subscribe_group |
| [`user::DYNAMIC`](../src/api/endpoints.rs#L428) | GET Query | Public | host_uid, offset_dynamic_id, need_top |  | Envelope |  | user.info.dynamic |
| [`user::DYNAMIC_NEW`](../src/api/endpoints.rs#L429) | GET Query | Public · Wbi | host_mid, offset, timezone_offset, features, x-bili-device-req-json, x-bili-web-req-json |  | Envelope |  | user.info.dynamic_new |
| [`user::EDIT_MY_INFO`](../src/api/endpoints.rs#L430) | POST Form | Action · 登录 · CSRF(Body) |  | birthday, sex, uname, usersign | Envelope |  | user.info.edit_my_info |
| [`user::ELEC_USER_MONTHLY`](../src/api/endpoints.rs#L431) | GET Query | Private · 登录 | up_mid |  | Envelope | [electric.month_up_list](../tests/contracts/electric/public-read/month-up-list/contract.json) | user.info.elec_user_monthly |
| [`user::EVENTS`](../src/api/endpoints.rs#L432) | GET Query | Private · 登录 | ts |  | Envelope |  | user.info.events |
| [`user::EXP_LOG`](../src/api/endpoints.rs#L433) | GET Query | Private · 登录 |  |  | Envelope |  | user.info.exp_log |
| [`user::FOLLOWERS`](../src/api/endpoints.rs#L434) | GET Query | Private · 登录 | vmid, ps, pn, order |  | Envelope |  | user.info.followers |
| [`user::FOLLOWINGS`](../src/api/endpoints.rs#L435) | GET Query | Private · 登录 | vmid, ps, pn, order, order_type |  | Envelope | [user.followings](../tests/contracts/user/relation-read/followings/contract.json) | user.info.followings、user.info.all_followings2 |
| [`user::GET_BLACK_LIST`](../src/api/endpoints.rs#L436) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | user.info.get_black_list |
| [`user::GET_COINS`](../src/api/endpoints.rs#L437) | GET Query | Private · 登录 |  |  | Envelope | [login.coin](../tests/contracts/login/coin/contract.json) | user.info.get_coins |
| [`user::GET_FRIENDS`](../src/api/endpoints.rs#L438) | GET Query | Private · 登录 |  |  | Envelope |  | user.info.get_friends |
| [`user::GET_SAME_FOLLOWINGS`](../src/api/endpoints.rs#L439) | GET Query | Private · 登录 | vmid, pn, ps |  | Envelope |  | user.info.get_same_followings |
| [`user::GET_SPECIAL_FOLLOWINGS`](../src/api/endpoints.rs#L440) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | user.info.get_special_followings |
| [`user::GET_USER_IN_WHICH_SUBSCRIBE_GROUPS`](../src/api/endpoints.rs#L441) | GET Query | Private · 登录 | fid |  | Envelope |  | user.info.get_user_in_which_subscribe_groups |
| [`user::GET_WHISPER_FOLLOWINGS`](../src/api/endpoints.rs#L442) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | user.info.get_whisper_followings |
| [`user::HISTORY`](../src/api/endpoints.rs#L443) | GET Query | Private · 登录 | pn, ps |  | Envelope |  | user.info.history |
| [`user::HISTORY_NEW`](../src/api/endpoints.rs#L444) | GET Query | Private · 登录 | type, view_at, business, max, ps |  | Envelope | [historytoview.history_list](../tests/contracts/historytoview/read/history-list/contract.json) | user.info.history_new |
| [`user::INFO`](../src/api/endpoints.rs#L445) | GET Query | Public · Wbi | mid, w_webid |  | Envelope | [user.space_info](../tests/contracts/user/public-read/space-info/contract.json) | user.info.info、user.info.live |
| [`user::JURY`](../src/api/endpoints.rs#L446) | GET Query | Private · 登录 |  |  | Envelope |  | user.info.jury |
| [`user::LOGIN_LOG`](../src/api/endpoints.rs#L447) | GET Query | Private · 登录 |  |  | Envelope | [login.log](../tests/contracts/login/notice/login-log/contract.json) | user.info.login_log |
| [`user::MASTERPIECE`](../src/api/endpoints.rs#L448) | GET Query | Public | vmid |  | Envelope |  | user.info.masterpiece |
| [`user::MEDIA_LIST`](../src/api/endpoints.rs#L449) | GET Query | Public · Wbi | mobi_app, type, biz_id, oid, otype, ps, direction, desc, sort_field, tid, with_current |  | Envelope |  | user.info.media_list |
| [`user::MODIFY`](../src/api/endpoints.rs#L450) | POST Form | Action · 登录 · CSRF(Body) |  | fid, act, re_src | Envelope |  | user.operate.modify |
| [`user::MORAL_LOG`](../src/api/endpoints.rs#L451) | GET Query | Private · 登录 |  |  | Envelope |  | user.info.moral_log |
| [`user::MY_INFO`](../src/api/endpoints.rs#L452) | GET Query | Private · 登录 |  |  | Envelope |  | user.info.my_info |
| [`user::NAME_TO_UID`](../src/api/endpoints.rs#L453) | GET Query | Public | names |  | Envelope | [user.name_to_uid](../tests/contracts/user/public-read/name-to-uid/contract.json) | user.info.name_to_uid |
| [`user::OPUS`](../src/api/endpoints.rs#L454) | GET Query | Public · Wbi | host_mid, page, offset, type, web_location, w_webid |  | Envelope | [opus.space_feed](../tests/contracts/opus/space-read/space-feed/contract.json) | user.info.opus |
| [`user::OVERVIEW`](../src/api/endpoints.rs#L455) | GET Query | Public | mid, jsonp |  | Envelope | [user.nav_stat](../tests/contracts/user/public-read/nav-stat/contract.json) | user.info.overview |
| [`user::PUBLIC_NOTES`](../src/api/endpoints.rs#L456) | GET Query | Private · 登录 | pn, ps |  | Envelope | [note.user_public_list](../tests/contracts/note/read/user-public-list/contract.json) | user.info.public_notes |
| [`user::PUGV`](../src/api/endpoints.rs#L457) | GET Query | Public | mid |  | Envelope |  | user.info.pugv |
| [`user::RELATION`](../src/api/endpoints.rs#L458) | GET Query | Private · 登录 · Wbi | mid |  | Envelope |  | user.info.relation |
| [`user::RELATION_STAT`](../src/api/endpoints.rs#L459) | GET Query | Public | vmid |  | Envelope | [user.relation_stat](../tests/contracts/user/public-read/relation-stat/contract.json) | user.info.relation_stat |
| [`user::RENAME_SUBSCRIBE_GROUP`](../src/api/endpoints.rs#L460) | POST Form | Action · 登录 · CSRF(Body) |  | tagid, name | Envelope |  | user.operate.rename_subscribe_group |
| [`user::RESERVATION`](../src/api/endpoints.rs#L461) | GET Query | Public · Wbi | vmid |  | Envelope |  | user.info.reservation |
| [`user::SELF_SUBSCRIBE_GROUP`](../src/api/endpoints.rs#L462) | GET Query | Private · 登录 |  |  | Envelope | [user.follow_tags](../tests/contracts/user/relation-read/follow-tags/contract.json) | user.info.self_subscribe_group |
| [`user::SET_SPACE_NOTICE`](../src/api/endpoints.rs#L463) | POST Form | Action · 登录 · CSRF(Body) |  | notice, csrf | Envelope |  | user.operate.set_space_notice |
| [`user::SET_USER_SUBSCRIBE_GROUP`](../src/api/endpoints.rs#L464) | POST Form | Action · 登录 · CSRF(Body) |  | fids, tagids | Envelope |  | user.operate.set_user_subscribe_group |
| [`user::SPACE_NOTICE`](../src/api/endpoints.rs#L465) | GET Query | Public | mid |  | Envelope | [user.space_notice](../tests/contracts/user/public-read/space-notice/contract.json) | user.info.space_notice |
| [`user::TOP_FOLLOWERS`](../src/api/endpoints.rs#L466) | GET Query | Public | t |  | Envelope |  | user.info.top_followers |
| [`user::UPLIKEIMG`](../src/api/endpoints.rs#L467) | GET Query | Private · 登录 | aid, vmid |  | Envelope |  | user.info.uplikeimg |
| [`user::UPOWER_QA_DETAIL`](../src/api/endpoints.rs#L468) | GET Query | Private · 登录 | qa_id, t |  | Envelope |  | user.info.upower_qa_detail |
| [`user::UPOWER_QA_LIST`](../src/api/endpoints.rs#L469) | GET Query | Private · 登录 | up_mid, anchor, privilege_type, fans_filter, up_filter, ps, t |  | Envelope |  | user.info.upower_qa_list |
| [`user::UPSTAT`](../src/api/endpoints.rs#L470) | GET Query | Public | mid |  | Envelope | [user.up_stat](../tests/contracts/user/public-read/up-stat/contract.json) | user.info.upstat |
| [`user::USER_MEDAL`](../src/api/endpoints.rs#L471) | GET Query | Private · 登录 | target_id |  | Envelope | [user.medal_wall](../tests/contracts/user/public-read/medal-wall/contract.json) | user.info.user_medal |
| [`user::USER_TAG`](../src/api/endpoints.rs#L472) | GET Query | Public | vmid, pn, ps |  | Envelope |  | user.info.user_tag |
| [`user::USER_TOP_VIDEOS`](../src/api/endpoints.rs#L473) | GET Query | Public | vmid |  | Envelope |  | user.info.user_top_videos |
| [`user::VIDEO`](../src/api/endpoints.rs#L474) | GET Query | Public · Wbi | mid, ps, tid, pn, keyword, w_webid |  | Envelope | [user.uploaded_videos](../tests/contracts/user/public-read/uploaded-videos/contract.json) | user.info.video |

## video

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`video::ADD_TAG`](../src/api/endpoints.rs#L477) | POST Form | Action · 登录 · CSRF(Body) |  | aid, tag_name | Envelope |  | video.operate.add_tag |
| [`video::AI_CONCLUSION`](../src/api/endpoints.rs#L478) | GET Query | Public · Wbi | aid, bvid, cid, up_mid |  | Envelope | [video.ai_summary](../tests/contracts/video/player-read/ai-summary/contract.json) | video.info.ai_conclusion |
| [`video::APPEAL`](../src/api/endpoints.rs#L479) | POST Form | Action · 登录 · CSRF(Body) |  | aid, tid, desc, attach | Envelope |  | video.operate.appeal |
| [`video::CHARGERS`](../src/api/endpoints.rs#L480) | GET Query | Public | aid, bvid, mid |  | Envelope | [electric.video_show](../tests/contracts/electric/public-read/video-show/contract.json) | video.info.chargers |
| [`video::CID_INFO`](../src/api/endpoints.rs#L481) | GET Query | Public | cid |  | Envelope |  | video.info.cid_info |
| [`video::DANMAKU_GET_DANMAKU`](../src/api/endpoints.rs#L482) | GET Query | Public · Wbi | oid, type, segment_index, pid |  | Bytes | [danmaku.web.seg_wbi](../tests/contracts/danmaku/non-json-read/web-seg-wbi/contract.json) | video.danmaku.get_danmaku |
| [`video::DANMAKU_GET_HISTORY_DANMAKU`](../src/api/endpoints.rs#L483) | GET Query | Private · 登录 | oid, type, date |  | Bytes | [danmaku.web.history_seg](../tests/contracts/danmaku/non-json-read/web-history-seg/contract.json) | video.danmaku.get_history_danmaku |
| [`video::DANMAKU_GET_HISTORY_DANMAKU_INDEX`](../src/api/endpoints.rs#L484) | GET Query | Private · 登录 | oid, type, month |  | Envelope | [danmaku.history.dates](../tests/contracts/danmaku/json-read/history-dates/contract.json) | video.danmaku.get_history_danmaku_index |
| [`video::DANMAKU_HAS_LIKED_DANMAKU`](../src/api/endpoints.rs#L485) | GET Query | Private · 登录 | oid, ids |  | Envelope | [danmaku.thumbup.stats](../tests/contracts/danmaku/json-read/thumbup-stats/contract.json) | video.danmaku.has_liked_danmaku |
| [`video::DANMAKU_LIKE_DANMAKU`](../src/api/endpoints.rs#L486) | POST Form | Action · 登录 · CSRF(Body) |  | dmid, oid, op, platform | Envelope |  | video.danmaku.like_danmaku |
| [`video::DANMAKU_RECALL`](../src/api/endpoints.rs#L487) | GET Query | Action · 登录 · CSRF(Query) | dmid, cid, csrf |  | Envelope |  | video.danmaku.recall |
| [`video::DANMAKU_SEND_DANMAKU`](../src/api/endpoints.rs#L488) | POST Form | Action · 登录 · CSRF(Body) |  | type, oid, msg, bvid, progress, color, fontsize, pool, mode, plat | Envelope |  | video.danmaku.send_danmaku |
| [`video::DANMAKU_SNAPSHOT`](../src/api/endpoints.rs#L489) | GET Query | Public | aid |  | Envelope | [danmaku.snapshot](../tests/contracts/danmaku/json-read/snapshot/contract.json) | video.danmaku.snapshot |
| [`video::DANMAKU_VIEW`](../src/api/endpoints.rs#L490) | GET Query | Public | type, oid, pid |  | Bytes | [danmaku.web.view](../tests/contracts/danmaku/non-json-read/web-view/contract.json) | video.danmaku.view |
| [`video::DEL_TAG`](../src/api/endpoints.rs#L491) | POST Form | Action · 登录 · CSRF(Body) |  | aid, tag_id | Envelope |  | video.operate.del_tag |
| [`video::DETAIL`](../src/api/endpoints.rs#L492) | GET Query | Public | aid, bvid, need_operation_card, need_elec |  | Envelope |  | video.info.detail |
| [`video::FAVORITE`](../src/api/endpoints.rs#L493) | POST Form | Action · 登录 · CSRF(Body) |  | rid, type, add_media_ids, del_media_ids | Envelope |  | video.operate.favorite |
| [`video::GET_PAY_COINS`](../src/api/endpoints.rs#L494) | GET Query | Private · 登录 | aid, bvid |  | Envelope |  | video.info.get_pay_coins |
| [`video::GET_PLAYER_INFO`](../src/api/endpoints.rs#L495) | GET Query | Private · 登录 · Wbi | aid, cid, ep_id, isGaiaAvoided, web_location |  | Envelope | [video.player_info_v2](../tests/contracts/video/player-read/player-info-v2/contract.json) | video.info.get_player_info |
| [`video::HAS_FAVOURED`](../src/api/endpoints.rs#L496) | GET Query | Private · 登录 | aid |  | Envelope |  | video.info.has_favoured |
| [`video::HAS_LIKED`](../src/api/endpoints.rs#L497) | GET Query | Private · 登录 | aid, bvid |  | Envelope |  | video.info.has_liked |
| [`video::INFO`](../src/api/endpoints.rs#L498) | GET Query | Public | aid, bvid |  | Envelope | [video.view](../tests/contracts/video/info-read/view/contract.json) | video.info.info |
| [`video::IS_FORBID`](../src/api/endpoints.rs#L499) | GET Query | Private · 登录 | aid |  | Envelope | [note.is_forbid](../tests/contracts/note/read/is-forbid/contract.json) | video.info.is_forbid |
| [`video::LIKE`](../src/api/endpoints.rs#L500) | POST Form | Action · 登录 · CSRF(Body) |  | aid, bvid, like | Envelope |  | video.operate.like |
| [`video::ONLINE`](../src/api/endpoints.rs#L501) | GET Query | Public | aid, bvid, cid |  | Envelope | [video.online_total](../tests/contracts/video/player-read/online-total/contract.json) | video.info.online |
| [`video::PAGES`](../src/api/endpoints.rs#L502) | GET Query | Public | aid, bvid |  | Envelope | [video.pagelist](../tests/contracts/video/info-read/pagelist/contract.json) | video.info.pages |
| [`video::PBP`](../src/api/endpoints.rs#L503) | GET Query | Public | cid, bvid, aid |  | Bytes |  | video.info.pbp |
| [`video::PLAYURL`](../src/api/endpoints.rs#L504) | GET Query | Public | avid, cid, qn, otype, fnval, platform |  | Envelope | [video.play_url](../tests/contracts/video/playurl/play-url/contract.json) | video.info.playurl |
| [`video::PRIVATE_NOTES`](../src/api/endpoints.rs#L505) | GET Query | Private · 登录 | oid, oid_type |  | Envelope | [note.archive_list](../tests/contracts/note/read/archive-list/contract.json) | video.info.private_notes |
| [`video::PUBLIC_NOTES`](../src/api/endpoints.rs#L506) | GET Query | Private · 登录 | oid, oid_type, pn, ps |  | Envelope | [note.public_archive_list](../tests/contracts/note/read/public-archive-list/contract.json) | video.info.public_notes |
| [`video::RELATED`](../src/api/endpoints.rs#L507) | GET Query | Public | aid, bvid |  | Envelope | [video.related_videos](../tests/contracts/video/player-read/related-videos/contract.json) | video.info.related |
| [`video::RELATION`](../src/api/endpoints.rs#L508) | GET Query | Private · 登录 | aid, bvid |  | Envelope |  | video.info.relation |
| [`video::REPORT_HISTORY`](../src/api/endpoints.rs#L509) | POST Form | Action · 登录 · CSRF(Body) |  | aid, cid, progress, csrf | Envelope |  | video.operate.report_history |
| [`video::REPORT_START_WATCHING`](../src/api/endpoints.rs#L510) | POST Form | Action · 登录 · CSRF(Body) |  | aid, cid, mid, part, csrf | Envelope |  | video.operate.report_start_watching |
| [`video::SHARE`](../src/api/endpoints.rs#L511) | POST Form | Action · 登录 · CSRF(Body) |  | aid, bvid, csrf | Envelope |  | video.operate.share |
| [`video::STAT`](../src/api/endpoints.rs#L512) | GET Query | Public | aid, bvid |  | Envelope |  | video.info.stat |
| [`video::SUBMIT_SUBTITLE`](../src/api/endpoints.rs#L513) | POST Form | Action · 登录 · CSRF(Body) |  | type, oid, lan, data, submit, sign, bvid | Envelope |  | video.operate.submit_subtitle |
| [`video::SUBSCRIBE_TAG`](../src/api/endpoints.rs#L514) | POST Form | Action · 登录 · CSRF(Body) |  | tag_id | Envelope |  | video.operate.subscribe_tag |
| [`video::TAGS`](../src/api/endpoints.rs#L515) | GET Query | Public | aid, bvid |  | Envelope | [video.tags](../tests/contracts/video/player-read/tags/contract.json) | video.info.tags |
| [`video::UNSUBSCRIBE_TAG`](../src/api/endpoints.rs#L516) | POST Form | Action · 登录 · CSRF(Body) |  | tag_id | Envelope |  | video.operate.unsubscribe_tag |
| [`video::VIDEO_ONLINE_BROADCAST_SERVERS`](../src/api/endpoints.rs#L517) | GET Query | Public |  |  | Envelope |  | video.info.video_online_broadcast_servers |
| [`video::VIDEO_SNAPSHOT`](../src/api/endpoints.rs#L518) | GET Query | Public | aid, bvid, cid, index |  | Envelope |  | video.info.video_snapshot |
| [`video::VIDEO_SNAPSHOT_PVIDEO`](../src/api/endpoints.rs#L519) | GET Query | Public | aid |  | Envelope |  | video.info.video_snapshot_pvideo |
| [`video::YJSL`](../src/api/endpoints.rs#L520) | POST Form | Spending · 登录 · CSRF(Body) |  | aid, bvid | Envelope |  | video.operate.yjsl |

## video_tag

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`video_tag::GET_HISTORY_LIST`](../src/api/endpoints.rs#L523) | GET Query | Public | topic_id, offset_dynamic_id |  | Envelope |  | video_tag.info.get_history_list |
| [`video_tag::GET_LIST`](../src/api/endpoints.rs#L524) | GET Query | Public | topic_id |  | Envelope |  | video_tag.info.get_list |
| [`video_tag::GET_SIMILAR`](../src/api/endpoints.rs#L525) | GET Query | Public | tag_id |  | Envelope |  | video_tag.info.get_similar |
| [`video_tag::TAG_INFO`](../src/api/endpoints.rs#L526) | GET Query | Public | tag_name, tag_id |  | Envelope |  | video_tag.info.tag_info |

## video_uploader

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`video_uploader::AVAILABLE_TOPICS`](../src/api/endpoints.rs#L529) | GET Query | Private · 登录 | type_id, pn, ps |  | Envelope |  | video_uploader.available_topics |
| [`video_uploader::CHECK_TAG_NAME`](../src/api/endpoints.rs#L530) | GET Query | Private · 登录 | tag |  | Envelope | [creativecenter.publishing.check_tag](../tests/contracts/creativecenter/publishing-read/check-tag/contract.json) | video_uploader.check_tag_name |
| [`video_uploader::COVER_UP`](../src/api/endpoints.rs#L531) | POST Form | Action · 登录 · CSRF(Body) |  | cover | Envelope |  | video_uploader.cover_up |
| [`video_uploader::EDIT`](../src/api/endpoints.rs#L532) | POST Json | Action · 登录 · CSRF(Query) |  | act_reserve_create, copyright, source, cover, desc, desc_format_id, dynamic, interactive, no_reprint, open_elec, origin_state, subtitles, tag, tid, title, up_close_danmaku, up_close_reply, up_selection_reply, videos | Envelope |  | video_uploader.edit |
| [`video_uploader::MISSIONS`](../src/api/endpoints.rs#L533) | GET Query | Public | tid |  | Envelope |  | video_uploader.missions |
| [`video_uploader::PRE`](../src/api/endpoints.rs#L534) | GET Query | Private · 登录 | lang |  | Envelope | [creativecenter.checks.submission_options](../tests/contracts/creativecenter/publishing-read/submission-options/contract.json) | video_uploader.pre |
| [`video_uploader::SUBMIT`](../src/api/endpoints.rs#L535) | POST Json | Action · 登录 · CSRF(Query) |  | act_reserve_create, copyright, source, cover, desc, desc_format_id, dynamic, interactive, no_reprint, open_elec, origin_state, subtitles, tag, tid, title, up_close_danmaku, up_close_reply, up_selection_reply, videos, dtime | Envelope |  | video_uploader.submit |
| [`video_uploader::UPLOAD_ARGS`](../src/api/endpoints.rs#L536) | GET Query | Private · 登录 | bvid |  | Envelope |  | video_uploader.upload_args |

## video_zone

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`video_zone::GET_HOT_TAGS`](../src/api/endpoints.rs#L539) | GET Query | Public | rid |  | Envelope |  | video_zone.get_hot_tags |
| [`video_zone::NEW`](../src/api/endpoints.rs#L540) | GET Query | Public | ps, pn, rid |  | Envelope | [video_ranking.region_dynamic](../tests/contracts/video_ranking/read/region-dynamic/contract.json) | video_zone.new |
| [`video_zone::RANKING_GET_TOP10`](../src/api/endpoints.rs#L541) | GET Query | Public | rid, day |  | Envelope |  | video_zone.ranking.get_top10 |

## vote

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`vote::CREATE`](../src/api/endpoints.rs#L544) | POST Form | Action · 登录 · CSRF(Body) |  | info[title], info[desc], info[type], info[choice_cnt], info[duration], info[options][n][desc], info[options][n][img_url] | Envelope |  | vote.operate.create |
| [`vote::UPDATE`](../src/api/endpoints.rs#L545) | POST Form | Action · 登录 · CSRF(Body) |  | info[title], info[desc], info[type], info[choice_cnt], info[duration], info[options][n][desc], info[options][n][img_url], info[vote_id] | Envelope |  | vote.operate.update |
| [`vote::VOTE_INFO`](../src/api/endpoints.rs#L546) | GET Query | Public | vote_id |  | Envelope |  | vote.info.vote_info |

## watchroom

| 入口 | 请求 | 风险与认证 | 查询字段 | 正文或文件 | 回执 | 独立契约 | Python 定义名 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`watchroom::CREATE`](../src/api/endpoints.rs#L549) | POST Form | Action · 登录 · CSRF(Body) |  | season_id, episode_id, is_open, platform, csrf | Envelope |  | watchroom.operate.create |
| [`watchroom::INFO`](../src/api/endpoints.rs#L550) | GET Query | Private · 登录 | room_id, platform |  | Envelope |  | watchroom.info.info |
| [`watchroom::JOIN`](../src/api/endpoints.rs#L551) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, platform, csrf, token | Envelope |  | watchroom.operate.join |
| [`watchroom::KICKOUT`](../src/api/endpoints.rs#L552) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, mid, platform, csrf | Envelope |  | watchroom.operate.kickout |
| [`watchroom::MATCH`](../src/api/endpoints.rs#L553) | POST Form | Action · 登录 · CSRF(Body) |  | fail_fast, season_id, from_type, season_type, platform, csrf | Envelope |  | watchroom.operate.match |
| [`watchroom::OPEN`](../src/api/endpoints.rs#L554) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, is_open, platform, csrf | Envelope |  | watchroom.operate.open |
| [`watchroom::PROGRESS`](../src/api/endpoints.rs#L555) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, status, progress, platform, csrf | Envelope |  | watchroom.operate.progress |
| [`watchroom::SEASON`](../src/api/endpoints.rs#L556) | GET Query | Private · 登录 · CSRF(Query) | season_id, ep_id, room_id, platform, csrf |  | Envelope |  | watchroom.info.season |
| [`watchroom::SEND`](../src/api/endpoints.rs#L557) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, content_type, content, req_id, platform, csrf | Envelope |  | watchroom.operate.send |
| [`watchroom::SET_SEASON`](../src/api/endpoints.rs#L558) | POST Form | Action · 登录 · CSRF(Body) |  | room_id, season_id, episode_id, platform, csrf | Envelope |  | watchroom.operate.season |
