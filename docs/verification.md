# 只读接口复查清单

记录曾经失败或缺少前提的查询。日期为北京时间。每行保留该操作最近一次核对结果，没有列出的操作不能据此判定已通过。业务方法和旧地址可能使用不同的请求。

清单内 29 项最近一次未通过，4 项缺少验证前提，1 项复测通过。各行并非来自同一轮测试。

`HTTP` 为响应状态，`API` 为响应正文里的业务码。平台限制时请停止连续调用。查看[现用方法和限制](api-coverage.md#已知限制)或[协议索引](api-routes.md)。

```rust
if let Some(check) = bpi_rs::verification::find("login.daily_reward") {
    println!("{} {:?} {}", check.checked_on, check.outcome, check.note);
}
```

启用 `api` 时也可调用 `bpi_rs::api::video::STAT.verification()`。记录不会改变调用权限、选择其他接口或发出请求。

<!-- 由 scripts/check-api-coverage.py --write 生成 -->

| 操作 | 验证结果 | 检查日期 | 影响与建议 |
| --- | --- | --- | --- |
| `album.DETAIL` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 user().album(...) 在作者相册的指定页核对作品编号。 |
| `album.HOMEPAGE_PAINTER_ALBUMS_LIST` | 未通过 · HTTP 404 | 2026-12-27 | 旧绘画列表不可用。话题图集只包含该话题下的内容。 |
| `album.HOMEPAGE_PHOTOS_ALBUMS_LIST` | 未通过 · HTTP 404 | 2026-12-27 | 旧摄影列表不可用。话题图集只包含该话题下的内容。 |
| `album.HOMEPAGE_RECOMMENDED_PAINTERS` | 未通过 · HTTP 404 | 2026-12-27 | 旧画师推荐不可用。可以从当前图集提取作者，缺少推荐排序。 |
| `album.HOMEPAGE_RECOMMENDED_PHOTOS_UPPERS` | 未通过 · HTTP 404 | 2026-12-27 | 旧摄影作者推荐不可用。可以从当前图集提取作者，缺少推荐排序。 |
| `album.USER_ALBUMS` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 user().album(...) 按作者编号和页码查相册。 |
| `app.SPLASH_BRAND` | 缺前提 | 2026-12-27 | 缺少应用签名，未发起品牌启动图查询。 |
| `audio.LIST_INFO_SONG_LIST` | 未通过 · HTTP 404 | 2026-12-27 | 旧歌单接口不可用。移动网页只包含当前可见的曲目。 |
| `bangumi.COLLECTIVE_INFO_OVERSEA` | 未通过 · HTTP 502 | 2026-12-27 | 旧地址返回网关错误。国际站公开资料需使用国际站季编号。 |
| `creative_center.DATA_UP_ARTICLE_SOURCE` | 未通过 · HTTP 404 | 2026-12-27 | 缺少专栏阅读来源分布。专栏总览只提供汇总数据。 |
| `dynamic.GET_REPOST` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 dynamic().forwards(...) 查询转发列表。 |
| `dynamic.LIKES` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。互动页只能筛选当前页中明确标为赞的记录。 |
| `dynamic.detail_pic` | 未通过 · API -403 | 2026-12-27 | 仅指旧图文契约。现行 dynamic().pics(...) 读取动态详情，已单独验证。 |
| `game.COMMENT` | 未通过 · API -1203 | 2026-12-27 | 游戏详情可查评论数，缺少评论正文。 |
| `game.SCORE` | 未通过 · API -1203 | 2026-12-27 | 游戏详情可查综合评分，缺少各星级分布。 |
| `live.gift_types` | 未通过 · API -404 | 2026-12-27 | 仅指旧礼物契约。现行 live().gift_types() 读取 PC 礼物目录，已单独验证。 |
| `live.replay_list` | 复测通过 | 2026-12-28 | 此前返回业务码 -504。复测成功并在第一页结束，未验证后续页。 |
| `live_area.LIST` | 未通过 · API -352 | 2026-12-27 | 平台限制分区房间列表。分区目录只提供名称和编号。 |
| `login.daily_reward` | 未通过 · HTTP 412 | 2026-12-28 | SDK 巡检的登录和会员检查通过，奖励查询受限。任务进度未知，停止重试。此前 MCP 单独查询曾通过。 |
| `manga.DETAIL` | 未通过 · API 99 | 2026-12-27 | 完整作品详情受限。可查搜索概要，章节目录请在官方客户端查看。 |
| `manga.EPISODE_IMAGES` | 未通过 · API 99 | 2026-12-27 | 正文图片受限。请使用官方阅读器。 |
| `manga.INDEX` | 未通过 · API 99 | 2026-12-27 | 完整索引受限。筛选条件和推荐列表无法确认分类结果。 |
| `search.CHANNEL` | 未通过 · HTTP 404 | 2026-12-27 | 频道检索不可用。话题搜索只提供相关内容。 |
| `user.DYNAMIC` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 dynamic().space_feed(...) 及新版游标查空间动态。 |
| `user.EVENTS` | 未通过 · HTTP 404 | 2026-12-27 | 稿件列表可提供创建和预约时间，不能确认实际公开时间。 |
| `user.UPOWER_QA_DETAIL` | 缺前提 | 2026-12-27 | 缺少有权读取的问题编号，未验证问答详情。 |
| `video.PBP` | 未通过 · HTTP 404 | 2026-12-27 | 弹幕分段可计算密度，无法还原官方高能曲线。 |
| `video.STAT` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 video().stats(...) 从视频详情读取统计。 |
| `video.VIDEO_SNAPSHOT_PVIDEO` | 未通过 · HTTP 404 | 2026-12-27 | 旧地址不可用。用 video().snapshot(...) 查询播放器分镜。 |
| `video_tag.GET_HISTORY_LIST` | 未通过 · HTTP 404 | 2026-12-27 | 旧历史列表不可用。按话题编号和新游标查询当前内容。 |
| `video_tag.GET_LIST` | 未通过 · HTTP 404 | 2026-12-27 | 旧标签列表不可用。按话题编号查询当前内容。 |
| `video_zone.NEW` | 未通过 · API -404 | 2026-12-27 | 旧分区新稿协议未通过。现行 video_ranking().region_dynamic(...) 已单独验证。 |
| `watchroom.INFO` | 缺前提 | 2026-12-27 | 缺少已授权的一起看房间编号，未验证房间详情。 |
| `watchroom.SEASON` | 缺前提 | 2026-12-27 | 缺少已授权房间返回的片集信息，未验证房间片集。 |
