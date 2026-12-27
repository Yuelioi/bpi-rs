# 接收直播间实时事件

启用 `live` 后，使用已有完整登录态和真实直播间长号调用 `client.live().connect_danmaku(room)`。这会向平台发送入场认证，持续读取时发送 WebSocket 保活心跳，可能留下在线记录。只想查询直播状态时，调用 `room_info` 即可。

连接成功代表服务器已明确接受认证。下面的示例仅统计文字弹幕条数，收到第二次心跳回复时主动关闭，不输出弹幕正文和账号信息。

```no_run
use bpi_rs::{BpiClient, BpiResult, ids::RoomId, live::LiveEvent};

async fn count_messages(client: &BpiClient, room: RoomId) -> BpiResult<u64> {
    let mut socket = client.live().connect_danmaku(room).await?;
    let mut messages = 0;
    let mut replies = 0;
    while let Some(event) = socket.next_event().await? {
        match event {
            LiveEvent::Command(command) => {
                if command.danmaku()?.is_some() {
                    messages += 1;
                }
            }
            LiveEvent::Popularity(_) => {
                replies += 1;
                if replies == 2 {
                    break;
                }
            }
            _ => {}
        }
    }
    socket.close().await?;
    Ok(messages)
}
```

- `next_event()` 返回 `Ok(None)` 表示连接已正常关闭。认证失败、协议错误、超时、网络中断或登录态变化会终止连接并返回错误。SDK 不会自行重连或切换账号。
- `LiveEvent::Popularity` 是服务端心跳回复中的人气值。它不能用来计算实际观看人数。
- `LiveEvent::Command` 保留平台命令。`name()` 返回去除冒号后缀的主名，`body()` 保留完整 JSON。`danmaku()` 只解析 `DANMU_MSG`，可借用 `text`、`uid`、`username`。其他命令返回 `Ok(None)`，文字弹幕字段损坏返回错误。
- 可用 `into_stream()` 消费 `Stream<Item = BpiResult<LiveEvent>>`。读取时驱动心跳，首次读取即发送，此后每 30 秒一次。若 75 秒未收到心跳回复则超时。处理耗时任务时请把接收循环和业务处理分开，释放连接后不会有后台任务。
- 接入点通过 `danmu_info` 获取。只连接平台提供的首个受信任 `*.chat.bilibili.com` 节点，端口为 443 或 2245。WSS 直连不继承 HTTP 代理，也不转发 Cookie。请勿记录认证包、WebSocket 凭据或完整事件。
- `decode_live_events(&bytes)` 可离线解析一条完整的二进制消息，包括多包、zlib 和 Brotli 嵌套。单条消息上限 2 MiB，最多 2048 个包、3 层压缩，所有层累计解压上限 8 MiB。任何损坏或超限都使该条消息整体失败。

## 验证范围

使用内存双工流模拟客户端和服务端，验证 WebSocket 认证、保活、关闭和账号切换。另有压缩、分包及长度边界测试。未用真实账号进入直播间，也未验证真实网络和 TLS 握手。

## 协议参考

- [社区整理的直播间消息协议](https://bilibili.apifox.cn/doc-7499638)
- [B 站 Web 长连接的认证与事件格式](https://3810220770.github.io/bili-open-mcp-bilibili-mcp-server/web/live-ws.html)
- [bilibili-api-python 17.4.2 的直播模块](https://pypi.org/project/bilibili-api-python/17.4.2/)
