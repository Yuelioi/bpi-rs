# 开发和验证

这份文档记录本仓库的本地开发、验证、API 索引和 Probe 工作流。面向维护者和协作开发者；普通使用者优先看 `README.md` 和 `docs/api-index.md`。

## 工作区结构

仓库根包 `bpi-rs` 供应用依赖。`crates/bpi-probe` 是只供仓库维护使用的独立 Cargo 包，依赖完整 SDK。SDK 的普通构建不依赖 Probe。`tests/support` 提供共用的契约格式，SDK 仅在单元测试时加载它。

| 修改内容 | 入口 |
| --- | --- |
| 客户端选项和领域入口 | `src/client/builder.rs`、`src/client/domains.rs` |
| 账号、Cookie 与 CSRF | `src/session/state.rs`，账号和请求头从同一份不可变快照读取 |
| HTTP | `src/transport/reqwest.rs` 检查 HTTP 状态并通过统一的错误转换去掉请求地址 |
| 业务回执 | `src/protocol.rs` 先校验业务码，再解析成功模型。非标准协议由各自模块明确处理 |
| 模型与脱敏 | `crates/bpi-probe/src/model/registry.rs`、`crates/bpi-probe/src/sanitize.rs` |
| 自动化验证 | `crates/bpi-probe/tests/contract_runner.rs`、`crates/bpi-probe/tests/numeric_boundaries.rs`、`tests/transport_offline.rs`、`scripts/check-features.py` |

业务模块优先调用 `send_bpi_payload`。仅当接口确实允许空数据时使用 `send_bpi_optional_payload`。客户端已设置默认头，业务层不应重复添加。多步写入保存 `client.session()` 的结果，复用它读取账号、CSRF 和构造请求，写入前调用 `ensure_current()`。不要跨网络等待持有锁。上传存储连接必须与业务连接隔离。

## 协议表与只读回归

固定地址、参数分配与调用权限在 `src/api/endpoints.rs`，账户信息始终来自当前会话。维护时先用 `python3 scripts/check-api-coverage.py --wheel <本地发布包.whl>` 对比定义名、方法和完整 URL，逐项复核风险、签名和正文编码。运行 `task api_doc` 后检查两个索引的差异。新增上游版本时同步基准摘要和离线用例。

在 `src/api/typed/bindings.rs` 为每组请求指定一种返回类型、一个访问权限和一个解码器。已有模型优先从业务模块导入，按功能加上对应的 `cfg`。协议层独有类型放在 `src/api/models/`。仅业务码成功就能确认的操作可返回 `Acknowledged`。可空的业务数据用 `Option<T>`，必需字段缺失和类型不符必须报错。业务码、URL 和功能裁剪分别由协议测试、覆盖脚本与编译矩阵校验。

同地址契约在回放时同时验证已有业务模型和协议模型。扩展探针用 `Endpoint::response_model()` 检查完整响应。新增依赖列表结果的接口时，在 `crates/bpi-probe/src/bin/verify/extended.rs` 声明依赖，并从已检查的响应提取编号。没有可用编号时跳过。旧地址的线上状态与当前业务方法分开保留，后者在 `verify/current.rs` 检查实际内容。

`task ci` 校验协议清单、独立功能编译和离线测试。更新只读实测标记时，只在 `src/verification.rs` 记录规范名、核对日期、结果和不含用户数据的说明。复测成功后使用 `PassedOnRecheck`，缺少查询前提时使用 `MissingPrerequisite`。运行 `python3 scripts/check-api-coverage.py --write` 同步协议索引和复查清单。经账号所有者许可后，可在本机单独运行 `task verify_readonly`。探针在本机核对 `vip`。第三方 CID 查询单独使用匿名客户端。输出限定为方法名、状态、错误码、页数、缺失的模型字段名和汇总，禁止记录回执与账号内容。范围与退出码见[协议调用与验证](api-coverage.md)。不将账号交给 GitHub Actions。

## 默认检查

默认检查应保持离线、稳定，不依赖账号，也不能触发有副作用接口。

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo check --workspace --all-features --locked
cargo test --workspace --all-features --locked
cargo test --workspace --doc --locked
cargo check --examples --all-features
python3 scripts/check-features.py
```

常用 Taskfile 入口：

```powershell
task fmt_check
task test_offline
task contract_test
task probe_contract_audit
task probe_sanitize_audit
task check_feature_matrix
```

## 数值字段与边界验证

字段类型按业务语义决定。观测范围只说明样本中出现过哪些数，脱敏后的 ID 和只出现过零的字段尤其不能用来推断位宽。

| 字段语义 | 建模与验证 |
| --- | --- |
| 非零数字 ID | 显式使用 `Aid`、`Mid`、`Cid` 等类型时测试 0、负数、超过 32 位的正数和 `u64::MAX`。原始响应中可能表示匿名或未关联的 0 须保留。 |
| 有负值约定的进度、状态、统计 | 根据接口约定保留有符号值，测试正常值、零和对应特殊值。合集审核中可为 `-6`，已播完进度为 `-1`。 |
| 空值与缺失 | 只有协议允许时才用 `Option<T>`，分别测试缺失、显式 `null` 和正常值。数值解析失败不能变成 0 或 `None`。 |
| 整数字符串、特殊标记 | 在字段层限定已证实的表示形式。数值、字符串和小数分开验证。保留满级 `"--"` 和无杜比轨道 `"NONE"` 各自的含义。 |
| 位宽及符号转换 | 使用 `TryFrom` 和有检查的运算。SDK、探针、示例及测试均通过 Clippy 检查可能的截断、回绕和符号丢失。 |

执行 `task probe_fields` 按接口、响应模型和路径查看统计。也可用 `cargo run --locked -p bpi-probe -- fields tests/contracts/video/collection-read` 限定目录。目录模式只遍历契约引用的响应，按契约、模型及样本文件去重。指定单个响应 JSON 文件可单独检查。相同数组下标归并为 `[]`，卡片和数字键按类别归并。缺失次数只统计父对象确实出现且未提供该键的次数。空数组不会虚构元素，缺失的父对象也不计入子字段的缺失次数。

`negative`、`zero`、`positive` 和 `min`、`max` 仅针对整数。小数和十进制整数字符串单列。精确整数范围仅在内存中统计，命令行除公开业务码外以区间表示。例如 `i64+` 表示超过 `u32::MAX`、仍能用 `i64` 表示的正数，`u64+` 表示超过 `i64::MAX`。不要将原始响应、私有字段值或运行日志写进仓库。

执行 `task contract_test` 时，先用注册的 SDK 解码器验证原始脱敏样本，再在内存副本逐字段注入合成边界。对已选数值字段还会注入空对象，整数另测非法小数，有负数约定的字段再测无符号上限，防止漏建模、宽泛的 JSON 字段或未知分支使校验误通过。测试由工作区 CI 自动运行。新增带特殊语义的字段时，在 `crates/bpi-probe/tests/numeric_boundaries.rs` 的 `boundaries` 中按模型和路径添加规则，关键字段还要检查样本确实命中。空列表或无样本的分支由模块单测补齐，断言解码后的具体取值。

## API 索引

API 索引用契约和源码自动生成：

```powershell
task api_doc
```

生成结果写入 `docs/api-index.md`，包含模块、API 名称、风险分类、profiles、方法、URL、Rust 模型、契约路径和匹配到的 `pub async fn` 源码路径。函数匹配按模块优先；匹配不到时显示 `-`，后续可以通过统一契约名和函数名继续补齐。

## Probe 工作流

请在仓库根目录运行 `cargo run -p bpi-probe -- --help`。单条、流程和批量探针都需要声明风险等级并显式启用网络访问。输出前会清理凭据和受保护的账号字段。自由文本或二进制内容仍可能包含私人数据，探针结果仅存本地，禁止直接提交。

相关目录如下

```text
target/bpi-contract-drafts/...
target/bpi-probe-runs/...
target/bpi-probe-notes/...
```

不要提交 `account.toml`、Cookie、`SESSDATA`、`bili_jct`、`buvid3`、原始 Probe 输出或账号相关响应数据。

批量运行已提交契约：

```powershell
$env:BPI_PROBE = "1"
cargo run -p bpi-probe --bin bpi-probe -- batch-run tests/contracts/video/info-read `
  --account account.toml `
  --profiles anonymous,normal,vip `
  --pages 10 `
  --output target/bpi-probe-runs
```

只跑全量只读契约：

```powershell
task probe_read_only
```

`probe_read_only` 会覆盖 `anonymous`、`normal`、`vip` 三个 profile，并跳过 `mutating`、`spending`、`login-session` 风险分类。运行前必须确认本地 `account.toml` 里有 `[normal]` 和 `[vip]`，否则登录态用例会失败。

`batch-run` 默认不会运行网络请求，必须设置 `BPI_PROBE=1`。`mutating`、`spending`、`login-session` 还需要额外环境变量门控，避免误触发有副作用接口。`--pages` 默认为 `10`，会展开本身带 `page`、`pn` 或 `pageNum` 的普通分页契约；`historytoview.history_list` 使用响应里的 `data.cursor.max/view_at/business` 继续翻页；非分页契约仍只运行一次。

## 巡检连接与账号

`bpi-verify` 在一轮契约巡检中按登录配置和解压方式分别复用连接池与导航缓存。匿名请求不会命中已登录客户端。启用每日奖励检查时，先核对登录和 VIP 身份，再查当天状态，最后运行分页。`--only` 只执行选中项及其前置检查。

每日奖励巡检读取 VIP 契约，通过 `ContractSession` 构造请求，并使用 `LoginDailyReward` 解码。历史样本里的 412 不算实测通过。巡检在每次请求前等待 700 毫秒，业务方法 `client.login().daily_reward()` 只发出所请求的那一次查询。`daily_reward_probe_matches_the_signed_in_session_request` 用合成账号对照契约和业务会话生成的 URL、方法和请求头，不访问平台。

`client.user().today_experience()` 单独使用 `user.EXP_LOG`。聚合规则和北京时间边界测试在[经验服务](../src/api/services/experience.rs)。条数不符时不假定其他页都属于过去，也不追加查询。

业务、原始弹幕和上传连接使用相同的网络选择，各自保留请求头和超时边界。传入外部 `reqwest_client` 时，业务请求使用该客户端自身的代理与重试策略。[网络配置示例](../README.md#选择网络)涵盖 SDK 自建客户端。

## 账号配置

本地 `account.toml` 只支持结构化 profile：

```toml
[normal]
bili_jct = "..."
dede_user_id = "123"
sessdata = "..."
buvid3 = "..."

[vip]
bili_jct = "..."
dede_user_id = "456"
sessdata = "..."
buvid3 = "..."
```

旧格式 `bili_jct_vip`、`dede_user_id_vip`、`*_normal` 不再支持。`normal` 表示普通登录账号，`vip` 表示 VIP 登录账号，`anonymous` 表示不带账号。

## 风险门控

变更类接口包括点赞、投币、收藏、关注、评论、发弹幕、开播/关播、发布/删除内容、支付或兑换等。相关示例和 live 测试默认不运行；确需执行时必须确认账号和目标资源，并显式设置对应环境变量。

风险分类和门控规则见 `docs/api-risk-classification.md`。

## 新接口开发

新增或迁移接口前，先阅读：

- `docs/api-probe-development.md`
- `docs/api-risk-classification.md`
- `docs/api-index.md`

新接口应先用真实 Probe 结果确认请求和响应，再把稳定证据落到代码、契约和测试里。
