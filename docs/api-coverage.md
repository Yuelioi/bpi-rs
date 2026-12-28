# 怎样找到并验证一个接口

- 先查[业务客户端](api-index.md)。投稿见[上传和投稿指南](creator-publishing.md)，实时弹幕见[直播连接指南](live-socket.md)。
- 已知 Python 名称时，搜[协议入口速查](api-routes.md)。例如 `game.info.info` 对应 `api::typed::game::INFO`，直接返回 `GameInfo`。
- 需要判断接口是否仍然可用时，先看[已知限制](#已知限制)。同一个需求在网页端和旧协议中可能使用不同的地址。

## 用法

默认的 `full` 功能包含全部 451 组强类型响应绑定。精简构建至少启用 `api`。复用业务模块类型的绑定还需启用速查表列出的功能，例如 `api` 加 `video`。只启用 `api` 时能直接使用 299 组强类型绑定，仍能查到全部地址、参数与风险分类。

```rust,no_run
use bpi_rs::{BpiClient, BpiResult, api::{self, Endpoint, typed, services::Page}};

async fn example() -> BpiResult<()> {
    let client = BpiClient::new()?;

    // 业务方法能校验编号。拿到详情后，可在本地提取评分，无需再次请求。
    let info = client.game(94)?.info().await?;
    let _rating = info.score();

    // 也可直接使用协议常量。下面展示同一查询的另一种写法。
    let detail = client.typed(typed::game::INFO)
        .query(&[("game_base_id", 94u64)])?
        .read().await?;
    let _name = detail.game_name;

    // 如果入口名来自配置，可以查看当前构建是否启用了该模型。
    let ep = Endpoint::from_reference("game.info.info").unwrap();
    assert_eq!(ep, api::game::INFO);
    let _model = ep.response_model().unwrap();
    let _topics = client.search_topics("编程", Page::new(1, 5)?).await?;
    Ok(())
}
```

| 需要做的事 | 调用方式 |
| --- | --- |
| 视频统计与分镜 | `client.video().stats(params)` 返回统计，`snapshot(params, cid)` 返回分镜拼图及时间索引 |
| 弹幕内容与设置 | `client.danmaku().segment(params)`、`history_segment(params)`、`view(params)` 解码 protobuf。需要原始字节时选用名称以 `_proto` 结尾的方法 |
| 话题和动态 | `client.search_topics(keyword, page)` 查话题，`client.topic(id)?.cards(order, size, offset)` 查动态。投稿的话题请用 `client.creativecenter().search_topics(...)` |
| 游戏 | `client.game(id)?.info()`、`score()`、`client.game_rank(...)` 和 `client.game_tests(...)` |
| 小黑屋和风纪委员会 | `client.jury().blocked(...)` 查公示，`cases(page)` 查已有案件。`claim_case` 会领取任务 |
| 投票 | `client.votes().info(id)` 查投票。创建与修改传 `Poll`，图片投票每个选项都要有图片 |
| 一起看 | `client.watch_room(id)?.info()` 查询已有房间。创建、匹配和加入房间都会改变状态 |
| 展出与票档 | `client.show_project(id)` 只查项目。订单准备和下单均属于消费类操作 |

### 响应与错误

`client.typed(入口).read()` 只允许读取。`Operation` 类型的常量没有 `read()` 方法。业务码失败时可用 `error.code()` 读取原始错误码。必需数据缺失会返回 `MissingData`，字段类型错误会返回解码错误。创作中心 JSON 需要明确的 `code`。

- `T` 表示成功后必须返回指定类型的实体。模型只声明所需业务字段，服务端额外字段可被忽略。
- `Option<T>` 区分实体和空数据。`Ok(None)` 表示平台确认成功但未返回内容，不能据此推断数值为零。
- `Acknowledged` 只承诺业务状态成功。例如昵称检查成功时可以没有 `data`。写入涉及的对象和最终状态仍需回查。
- 离线回放用 `typed::game::INFO.decode(bytes)`。按名称查找时用 `ep.response_model()`，得到的模型提供 `name` 和 `validate(bytes)`。关闭依赖功能时，查询模型返回 `None`。回放前请自行核对 HTTP 状态。
- 自选 serde 模型用 `client.api(ep).read::<T>()`。原始响应可用 `read_bytes()` 或 `response(expected_risk)`。不要打印原始回执、账号字段或含签名的 URL。

### 参数和权限

`params` 按协议字段分配查询和正文，未知字段会在本地报错。可显式调用 `query` 或 `body`。表单与 URL 只接受标量，文件通过 `file(reqwest::multipart::Part)` 传入。视频上传请使用 UPOS 客户端。

`Risk::Public` 和 `Private` 为只读。会话、变更与消费操作分别要求 `Session`、`Action`、`Spending`。核对账号、目标和后果后，才可调用 `execute` 并显式指定风险。不要将外部输入直接映射到 `execute(ep.risk())`。即使是 GET 也可能领取任务或发送心跳。操作结果未确认时先回查，避免重复发送。

## 覆盖范围

[参考发布包 17.4.2](https://pypi.org/project/bilibili-api-python/17.4.2/) 含 43 份协议 JSON。468 个名称按 HTTP 方法与完整 URL 合并为 451 组，保留地址自带参数。包括 191 组公开读取、109 组登录读取、116 组变更、10 组消费和 25 组会话。

在 451 组绑定中，368 组返回具体数据，11 组允许没有数据，72 组仅确认操作或校验结果。举例来说，分享视频的回执按[社区协议说明](https://github.com/felix-huzongkai/bilibili-API-collect-fork/blob/master/docs/video/action.md)解析为当前分享次数。分享会改变平台数据，仅用合成回执验证。

**协议绑定、离线验证、在线可用分别统计。** 同地址契约只证明指定样例。历史协议、无权限的响应和未实测的写操作仍需在使用场景中复核。原定义中撤回弹幕登记为 GET，实际操作请使用 `danmaku` 模块的 POST 方法。投稿标签检查使用当前 Web 端的 `tag` 字段。


## 已知限制

[只读复查清单](verification.md)列出最近一次检查的日期、结果和建议。已知的 HTTP 错误、业务错误、缺少前提和复测通过分别标记。通过 `bpi_rs::verification::find("login.daily_reward")` 或协议常量的 `verification()` 方法查询，不会产生网络请求。

协议表保留参考包的原始目标。下表列出对应业务在只读复查中的表现。高层方法直接请求列出的服务，失败时不会自动换地址重试。HTTP 状态与 JSON 里的业务码分开记录。

| 原入口或现象 | 使用建议 |
| --- | --- |
| `video.STAT`、`video.VIDEO_SNAPSHOT_PVIDEO` 返回 HTTP 404 | 用 `video().stats(...)` 读取视频信息中的统计，`video().snapshot(...)` 读取当前播放器分镜。已有详情可直接取 `stat` |
| `live.gift_types`、`video_ranking.region_dynamic` 的原地址返回业务码 `-404` | `live().gift_types()` 现在从 PC 礼物目录取编号、名称与价格。`gift_catalog()` 保留完整配置。`video_ranking().region_dynamic(...)` 请求分区新稿。旧协议名 `video_zone.NEW` 仍指向原始地址 |
| `album` 组的 6 个历史地址返回 HTTP 404 | 用户相册用 `user().album(mid, page)`。业务页码从 1 开始，底层 `doc_list` 从 0 开始。可在本页按作者与 `doc_id` 定位图片，找不到时不能推断作品已删除。话题卡片的 `gallery()` 只列本页可见图片动态，无法还原旧首页推荐 |
| `user.DYNAMIC`、`dynamic.GET_REPOST`、`dynamic.LIKES` 返回 HTTP 404 | 空间动态用 `dynamic().space_feed(mid, offset)`，转发用 `forwards(...)`，互动列表用 `reactions(...)`。对返回页调用 `likes()` 只列明确标为「赞了」的用户，`total` 仍是所有互动的总数 |
| `dynamic.detail_pic` 原地址返回业务码 `-403` | `dynamic().pics(...)` 直接读取动态详情的图文卡片。已有动态详情时调用 `pictures()` 即可。图文正文是 `OpusResponse::Article`，跳转为 `Redirect`，SDK 不会自动跟随 |
| `video_tag.GET_LIST` 和 `GET_HISTORY_LIST` 返回 HTTP 404 | 浏览话题可用 `search_topics(...)` 取得 **话题编号**，再用 `topic(id)?.cards(...)` 查热门或最新动态。视频标签 ID 不能直接当话题 ID 用 |
| `game.SCORE` 和 `game.COMMENT` 返回业务码 `-1203` | 评分和评论数量用 `game(id)?.score()`。评论正文没有确认可用的入口 |
| `audio.LIST_INFO_SONG_LIST` 返回 HTTP 404 | `audio().playlist(menu_id)` 从[移动网页歌单](https://wiki.biligame.com/tools/Widget%3ABiliau-aplayer)一次读取歌单说明和可见曲目。页面标注总数为 `menu.song_num`，当前可见条目数为 `songs.len()` |
| `creative_center.DATA_UP_ARTICLE_SOURCE` 和 `search.CHANNEL` 返回 HTTP 404 | 专栏概览无法提供阅读终端分布。话题与频道是不同对象。两者都未确认等价查询 |
| `user.EVENTS` 返回 HTTP 404 | 可读取本人 `creative_center.UPLOAD_MANAGER_VIDEO` 的 `ctime` 和正数 `dtime`，按页整理创建记录与设置的定时时间，不能据此断定实际公开时间 |
| `video.PBP` 返回 HTTP 404 | 对 `danmaku().segment(...)` 的结果调用 `density(bucket_seconds)`，按视频绝对时间统计当前段的弹幕量。只保留非空区间，负进度另计。没有还原平台高能曲线 |
| `bangumi.COLLECTIVE_INFO_OVERSEA` 返回 HTTP 502 | [国际站](https://www.bilibili.tv/en/play/2433174)公开资料用 `bangumi().international_season(id)`，传国际站的非零季编号。独立请求不携带国内站账号信息，也不取播放地址。国内站仍用 `bangumi().detail_by_season_id(...)` |
| `live.replay_list` 返回空列表或 `-504` | 读取本人的直播回放后用 `ReplayListData::next_page()` 判断是否继续。空列表、末页时停止。业务码 `-504` 表示平台调用超时，不能据此判断没有回放 |
| `login.daily_reward` 可能返回 HTTP 412 | 需要已登录账号。遇到平台限制时停止，不能判断任务完成状态。只查今日投币经验有独立的 `login().today_coin_exp()` |
| 动态转发可能返回 `-352` | `dynamic().forwards(...)` 使用当前客户端的身份。请求前选择匿名或已配置账号，受限时不自动换身份重试 |
| `live_area.LIST` 返回 `-352` | `live().area_list()` 可查分区名称和编号。关键词搜索 `live_room` 可以查直播间，结果不代表完整的分区列表 |
| 漫画 `DETAIL`、`INDEX`、`EPISODE_IMAGES` 返回 `99` | `search.MANGA` 可按关键词查概要，`manga.INDEX_PARAMS` 仅提供筛选条件，`manga.EPISODE_INFO` 仅提供单话资料。完整章节和正文请用官方阅读器 |
| `app.SPLASH_BRAND`、`watchroom.INFO`、`watchroom.SEASON`、`user.UPOWER_QA_DETAIL` 缺少前提 | 需要已获授权的应用签名、已有房间或可访问的提问。SDK 不提供应用密钥，探针不会创建房间或付费获取数据 |
| `video.CID_INFO` 在第三方域名上 | 只接受一个非零公开 CID，不发送 Cookie、CSRF、站内来源头。是否可达取决于网络和第三方服务 |
| 无数据的成功回执 | `common.NICKNAME_CHECK_NICKNAME` 仅返回确认。专栏排行、专栏管理、动态推荐话题、用户预约可能没有数据，此时返回 `Ok(None)`，实体字段仍需有内容的样例验证 |

### 操作前的核对

- 票务先用 `show_project(id)`，再对返回项目调用 `subtotal(screen_id, sku_id, quantity)`。校验票档、场次、所属项目和乘法溢出。结果只含标价小计，不包含优惠、配送费、实名资格或库存确认。
- 创作中心稿件和编辑回执上的 `interactive` 可能缺失。只用明确标为互动稿件的样本测试互动视频。音乐投稿关联前核对 BV 号、分区、CID 和 `is_avid_correlated`，缺少状态不能当作未关联。
- `live().web_start_status(room_id, area_v2)` 会实际开播，`live().live_stop(room_id, "pc")` 会结束直播。调用前核对本人身份、房间和场次。前者仅反序列化状态、变更标记和人脸验证提示，避免把推流信息传给只需要状态的调用方。两项均未在本轮执行线上写入。

### 查到有效编号再请求详情

- 风纪公示、个人案件、系列、图文、装扮活动和话题先查列表。活动详情使用同一条记录里的 `act_id` 与 `lottery_id`，案件使用本人已有的 `case_id`，图文列表的 `opus_id` 对应详情中的 `id_str`。
- 投稿编辑预览和互动视频的作者接口使用本人稿件列表返回的 BV 号。普通稿件管理页与合集管理页字段不同。前者不会要求 `season_add_state`。
- 番剧播放使用有权访问的剧集编号。音频 MV 列表可传空关键词，按标题筛选作者投稿时，空标题可查列表。专栏查询使用当前 WBI 请求，票务项目详情用 `show_project(id)` 组装必要字段。


## 持续检查

```sh
# 仅检查固定清单与索引，不访问平台
task check_api_coverage
# 用本地 wheel 逐个对比定义名、HTTP 方法和完整地址，无需安装 Python 库
python3 scripts/check-api-coverage.py --wheel /path/to/bilibili_api_python-17.4.2-py3-none-any.whl
# 构造全部协议请求，运行离线测试、模块编译矩阵及契约检查
task ci
# 只查看计划
cargo run --locked -p bpi-probe --bin bpi-verify
```

账号验证只在获准的本机运行，使用已有 `account.toml` 的 `[vip]`，不更新凭据。默认验证器和 GitHub Actions 均不发起账号请求。

```sh
# 全部可测只读项，分页契约最多检查 10 页，遇空页提前结束
task verify_readonly
# 在仓库根目录按范围运行
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 contracts
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 contracts --only video.collection.seasons_series_list,video.collection.series_info
# 单独检查每日奖励和本人回放，最多三页。会先核对登录及会员状态。
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 3 contracts --only login.daily_reward,live.replay_list
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 creator
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 current --only current.dynamic.pictures,current.topic.latest
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 extended --only game.INFO,vote.VOTE_INFO
```


| 验证范围 | 检查内容 |
| --- | --- |
| `contracts` | 契约模型。若存在同方法同地址的协议绑定，同一回执还要通过协议解码器。筛选系列详情、动态图片时会带上列表查询 |
| `creator` | 投稿模板、预检、线路和作者可读取的稿件等。不会创建草稿或投稿 |
| `extended` | 没有同地址 VIP 契约的只读协议。需要详情编号时先取前置列表，验证实际响应类型 |
| `current` | 现用业务方法。确认有效条目、匹配的编号、可读的分镜等。按方法名筛选时会包含必要的相册或话题搜索 |
| `all` | 合并以上范围。不同业务方法可能共用一个地址，检查项数和 URL 数不能相加 |

有权访问的样例可以通过本次进程的环境变量提供。它们只在对应的 `extended --only` 查询中生效。不要把实际编号写在脚本或仓库里。`all`、未筛选的 `extended` 和 `--after` 不读取这两项。

| 只读目标 | 样例来源和检查 |
| --- | --- |
| `watchroom.INFO` 或 `watchroom.SEASON` | `BPI_VERIFY_WATCH_ROOM_ID` 指定已有房间。先检查房间号，再用该房间返回的季与集编号取片集。缺少房间或当前片集时跳过依赖项，不创建或加入房间 |
| `user.UPOWER_QA_LIST` 或 `user.UPOWER_QA_DETAIL` | 可用 `BPI_VERIFY_QA_UP_MID` 指定有权访问的 UP 主。详情只读取本次列表中返回的提问编号，列表为空时跳过。不购买访问权限 |

账号验证先检查当前登录与 VIP 状态。`bpi-verify` 在每日奖励请求前留出 3 秒，其他契约保留 700 毫秒的间隔。没有符合条件的内容或权限时跳过相关详情。身份预检受限或任意请求出现 HTTP 429 时立即停止。其他请求遇到 HTTP 412 或业务码 `-352`、`-412`、`-509` 首次出现后，下一项最早在 60 秒后开始，第二次出现就停止。受限请求不自动重试。

`BpiError::is_request_limited()` 可识别上述限制，`is_service_timeout()` 对应业务码 `-504` 或 HTTP 504。两类错误都保留原始状态码。超时不能证明写入已经失败，应先核对结果。

`extended --after <协议名>` 只运行该入口之后的项目，不会重建前半段的列表结果。需要单独重查某组时，先确认限制解除，再用 `--only` 指定详情名。

结果标记为 `OK`、`SKIP`、`API`、`HTTP`、`EMPTY`、`DECODE`、`NETWORK` 或 `INVALID`。`ABSENT` 是明确允许无实体的成功回执，`EMPTY` 表示缺少必需数据。`FIELD` 只显示缺失的模型字段名。`FAILED_PAGE` 是带页码契约失败时的附加信息，不另计一次失败。输出不保存原始响应。`DONE` 表示跑至末尾。`HALT` 记录因平台限制停止时已核对的数量，尚未执行的项目不计入跳过。退出码 0 表示无失败项，1 表示完成但有失败，2 表示中止，跳过数单列。
