# 怎样找到并验证一个接口

默认功能已包含 `api`。关闭默认功能时，在依赖中启用 `features = ["api"]`。上传和直播长连接分别启用 `creativecenter` 和 `live`。

- 已知业务名称，可以先搜[类型化 API 索引](api-index.md)。例如视频投稿从[上传和投稿指南](creator-publishing.md)开始，接收实时弹幕见[直播连接指南](live-socket.md)。
- 已知 Python 协议名，可以搜[协议入口速查](api-routes.md)或调用 `Endpoint::from_reference`。多个原名可能指向同一入口。
- 协议层允许指定自己的 serde 响应类型。直接使用 `serde_json::Value` 时只验证业务码及数据是否存在，不检查各字段类型。

## 用法

```rust,no_run
use bpi_rs::{BpiClient, BpiResult, api::{self, Endpoint, services::{GameRank, Page}}};
use serde_json::{Value, json};

async fn example() -> BpiResult<()> {
    let client = BpiClient::new()?;
    let game = client.game(94)?;
    let _detail = game.info().await?;
    let _popular = client.game_rank(GameRank::Popular, Page::new(1, 10)?).await?;

    let ep = Endpoint::from_reference("game.info.info").unwrap();
    assert_eq!(ep, api::game::INFO);
    let _data: Value = client.api(ep)
        .params(&json!({"game_base_id": 94}))?
        .read().await?;
    Ok(())
}
```

| 需要做的事 | 调用方式 |
| --- | --- |
| 游戏资料、排行榜与开测列表 | `client.game(id)?`、`game_rank`、`game_tests` |
| 小黑屋和风纪委员会 | `client.jury().blocked(...)` 查公示，`cases` 查已有案件。`claim_case` 会领取任务。 |
| 查询、创建和编辑投票 | `client.votes().info(id)`，创建与修改传 `Poll`。图片投票每个选项都需要图片。 |
| 一起看 | `client.watch_room(id)?.info()` 查询，`create_watch_room` 和 `match_watch_room` 会改变房间状态。 |
| 展出与票档 | `client.show_project(id)` 只查项目。订单准备和下单按消费类操作处理。 |
| 其他协议 | `api::ALL` 枚举，`Endpoint::find("game.INFO")` 按 SDK 名称查找。固定地址、请求方法和风险不可由输入替换。 |

`params` 根据已知字段把值放入 URL 或正文，遇到未知字段会在本地拒绝。动态键、嵌套 JSON、分场景参数可显式传给 `query` 或 `body`。表单与 URL 仅接受标量，二进制文件通过 `file(reqwest::multipart::Part)` 指定。上传视频请使用专用的 UPOS 客户端。

`read::<T>()` 要求只读、业务成功且有 payload。部分校验操作成功时不含 data，可对已知场景用 `execute::<T>(Risk::Private)` 区分 `Ok(None)` 和错误。二进制回执用 `read_bytes()`。特殊回执可调用 `response(expected_risk)`，需自行核对业务码。

`Risk::Public` 和 `Private` 为只读。会话、变更与消费操作分别要求 `Session`、`Action`、`Spending`，人工核对后显式调用。不要把任意外部字符串映射到 `execute(ep.risk())`。HTTP GET 也可能领取任务或发送心跳。应用签名接口需要调用方拥有合法的应用参数和签名，SDK 不提供应用密钥。

## 覆盖范围

比对基准是 [bilibili-api-python 17.4.2 发布包](https://pypi.org/project/bilibili-api-python/17.4.2/) 中的 43 份协议 JSON。468 个定义合并为 451 组方法与完整 URL，保留地址中原有的查询参数。每组有可构造的 Rust 请求、风险分类、登录要求和编解码方式。194 组公开读取，106 组登录读取，116 组变更，10 组消费，25 组会话。风险以 SDK 的业务判断为准。

**接口收录、离线通过和在线成功分别统计。** 索引显示同方法同地址的独立契约。缺少契约的入口允许调用方提供响应模型。未逐一验证所有参数组合、上游旧路径及写入结果。原定义中包含已返回 404 的相册等地址，也有与现用协议不同的声明。例如撤回弹幕在该版本清单中登记成 GET，实际操作请用 `danmaku` 模块的 POST 方法。投稿标签检查使用当前 Web 端的 `tag` 字段。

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
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 creator
BPI_PROBE=1 cargo run --locked -p bpi-probe --bin bpi-verify -- --vip account.toml 1 extended --only game.INFO,vote.VOTE_INFO
```

`contracts` 用已有模型解析响应。按名称筛选契约时，身份检查会自动运行，使用列表返回值的详情接口应把前置列表一起列入。`creator` 补验投稿预检、线路、稿件等只读方法。`extended` 仅查没有同方法同地址 VIP 契约的协议入口，一项一次，先按需查前置资料。`all` 合并三者。部分业务客户端和协议入口指向同一服务，因此方法检查数不能当作独立 URL 数。

验证器首先核对当前账号和 VIP 状态。缺少自有稿件、已有案件、房间或必要权限时跳过，不为验证而创建资源。遇到 429 立即停止，遇到 412 或指定业务限制码先暂停，第二次停止，不自动重试。恢复前先确认限制解除；`extended --after <协议名>` 仅检查给定入口之后的项目。不要重复请求已受限的接口。

输出只有方法、分类、页数或错误码，不保存响应。结果为 `OK`、`SKIP`、`API`、`HTTP`、`EMPTY`、`DECODE`、`NETWORK` 或 `INVALID`。缺少必需数据记为 `EMPTY`，不会计入通过。`DONE` 表示跑到末尾，退出码 0 表示无失败项，1 表示完成但有失败，2 表示中止。跳过数单独报告。
