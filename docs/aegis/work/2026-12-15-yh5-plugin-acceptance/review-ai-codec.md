# API 0.5 AI codec 独立只读审查

审查对象：`feature/plugin-platform`，`a92088f` 加本轮有意未提交的 AI codec 改动。审查基准为 `docs/aegis/plans/2026-12-15-ai-codec-plugin.md`、`docs/plugins/surface-and-behavior.md` 及 yh-5 原始六项目标。本报告只评价 AI codec 切片，不重审已闭环的渲染接口。

后续定向复核已读取实际修复、公开文档和新候选日志。**R1、R2 已关闭；独立公共类型与 API 文档已补齐。** 真实 API 0.5 Wasm 安装、调用、撤销和 mock HTTP 消费已有有效证据。SDK 成品、正常应用、native 场景和清理仍由 `/root` 完成交付验收，不阻塞已关闭的源码 findings。

## Findings First

### R1 · 已关闭：同步上传原先不受 2 秒截止或撤销监督

- **原缺陷位置**：`crates/aether-plugin-runtime/src/session.rs::Session::codec`；`lib.rs::PluginProcess::send`；撤销路径 `PluginService::revoke_sessions`。
- **原复现条件与影响**：helper 完成 Ready 后停止读取 stdin，较大 JSON 数据帧填满管道。同步 `write_frame` 阻塞时 codec 持有 mutex，帧间截止检查及撤销 `try_lock` 均无法终止上传。
- **实际修复**：原 `PluginProcess` owner 以单一写入线程持有 stdin，队列容量为 1，完成回复容量为 1。`send_until` 使用非阻塞入队及最多 10 ms 的有界等待，codec Begin/Chunk/Finish 与接收共用 2 秒 deadline、调用取消和 session revoked。错误路径不恢复进程，`PluginProcess::drop` kill/wait 关闭管道并释放写入线程。没有第二个 IPC/会话 owner。
- **兼容读回**：原 `send` 仍等待实际写入完成才返回；编码失败不前进序号，写入线程继续接受有效重试。原 1 MiB 单帧上限未改。截止后的 codec 进程不再重试，所以不存在将未确认旧帧复用到下一次事务的路径。
- **关闭证据**：`ai-codec-upload-red.log` 中 Ready 后不读取 128 KiB 上传的回归按预期超时失败；`ai-codec-ui-green.log` 同一回归通过，覆盖 2 秒截止与 50 ms 后取消，连同原握手、编码错误后重试、关闭和 startup 回归共 5 项 Runtime 测试通过。`ai-codec-real-wasm.log` 的正常多帧调用与公共禁用/更新/撤权也通过。
- **结论**：原阻塞点已受监督，R1 关闭。公共撤销通过同一个 stopped 条件进入该中止路径；真实 Wasm 证据另覆盖公共撤销，不把 fake helper 当成真实组件。

### R2 · 已关闭：宿主审阅原先没有解释 AI 数据访问和全局启用影响

- **位置**：`crates/aether-gpui/src/views/plugins/reviewed.rs::{review_details,enable_conflicts}`；`views/plugins/runtime.rs` 的功能插件说明和包行提示。
- **实际修复**：宿主自身提供中文/英文文案，说明模型、提示词、成功响应的数据访问；不接收密钥或 endpoint；启用后用于全部 AI 操作；全局仅一个 codec；停用/换包终止旧会话；失败无 fallback。安装 action 或 before/after grants 触发说明，不依赖第三方 description。包行也显示 AI 数据权限与独占提示。
- **实际交互**：`enable_conflicts` 将已启用的其他 codec 纳入待停用列表，由既有审阅执行，避免只能收到抽象冲突错误。registry 的原子独占校验仍保留。
- **关闭证据**：`codec_review_discloses_host_owned_data_access_and_global_exclusivity` 检查宿主文案及 codec 冲突识别，包含在 `ai-codec-ui-green.log` 的 333 项 GPUI passing 回归内。
- **结论**：计划要求的数据访问与启用影响已落地，R2 关闭。native UI 场景仍由 `/root` 验收，不把本次函数回归称为桌面点击验收。

### E1 · 已补主要执行证据；剩余交付验收由主代理负责

- **已读新证据**：`target/plugin-platform-fjW6X1wP/ai-codec-real-wasm.log` 的 3 项 ignored 用例实际执行并通过，覆盖真实安装/激活、三个 provider 的三种操作、多帧数据、公共禁用/重新启用/撤权/更新/卸载、原子独占冲突，以及真实 Wasm → mock HTTP → `AiService::generate_settings/models` 消费。
- **Core 合同**：`ai-codec-ui-green.log` 的新增 Core 2 项测试通过，覆盖文件和 settings 生成共用一次打开的 codec、凭据只在 HTTP、models 消费以及 codec 失败不 fallback。初审读取的 `SecretId::as_str` 编译失败已被有效 GREEN 覆盖，不再作为开放问题。
- **预算与旧接口**：同一 GREEN 日志中 Protocol 2 项检查准确累计 4 MiB、错 offset、超块/超总量、错误信息和原帧上限；Runtime 5 项包含 R1 回归与既有单帧握手/重试。
- **边界表述更正**：真实 Wasm 用例的 Response 输入恰好 4 MiB，输出是 `4 MiB − 26 B`，两者均完整多帧。不能把该用例描述为“输入、输出都恰好 4 MiB”。Protocol Buffer 已覆盖准确累计边界；若最终验收要求真实组件准确输出边界，主代理可用 Request 的输出 overhead 反推合法 user 长度补该边界，而不重做现有有效检查。
- **尚未从本次日志读到的检查**：新加入的 `codec_rejects_wrong_request_offsets_and_partial_output_and_revokes_session` 没有出现在已读 5 项 Runtime GREEN 内。其源码检查路径与原 finding 无冲突；主代理后续新候选回归应按实际执行结果记证据，不借用这份旧计数。
- **继续责任**：SDK-only 外部构建/SDK 成品、更新后的正常应用、正在构建的 native 场景和清理，由 `/root` 完成并记录。上述交付工作不重新打开 R1/R2，也不代表六项整体目标已完成。

### E2 · 已关闭：公开 API 0.5 指南和 durable 决策已补齐

- **实际材料**：`docs/plugins/ai-codecs.md` 说明安装/独占、三 operation 的 JSON/UTF-8、数据权限、4 MiB/64 KiB、30 秒启动/2 秒上传到输出、撤销、无 fallback、独立构建与测试入口。`surface-and-behavior.md` 已链接此指南。
- **durable 决策**：`docs/aegis/adr/implemented/architecture/2026-12-15-ai-codec-components.md` 固定单一 HTTP/凭据/计划 owner、共享 Session、写入监督、旧入口保留和退役条件，并关联现有插件平台与行为组件决定。
- **构建边界**：官方构建脚本从 `plugins/official.json` 动态发现新包；Windows 打包 fixture 已增加 `ai-codec.aether-plugin`。源码路径一致，不需另建平台特例 owner；实际构建和成品仍由主代理验收。

## 已确认成立的架构与正确性边界

1. **数据隔离**：`crates/aether-core/src/ai/provider.rs::{request,decode_models}` 只序列化 `CompletionInput { model, system, user }`，provider 枚举独立传递；Response/Models 路径只交付 `send` 返回的成功 JSON。URL、headers、SecretStore、secret ID 和文件句柄没有进入 codec 输入。宿主继续持有 endpoint 校验、同源重定向、认证、HTTP 状态、取消、响应大小及 AI 计划验证。
2. **执行权限**：API 0.5 清单要求唯一 `aiCodec` 和恰好 `ai.requests.adapt`，禁止混入文件、行为、几何贡献。Host 不继承环境，WASI 不配置 preopens，TCP/UDP 禁止；API 0.5 没有文件/网络句柄参数或宿主网络导入。
3. **授权与独占**：Store 读取会调用 `CodePluginRegistry::validate`；它复验清单、grants、启用权限和最多一个 codec。安装/变更保持既有事务路径与公共 `stop_disabled` 撤销 owner，没有第二份权限或配置 owner。公开 raw Store 不是本切片新建的安装入口。
4. **同一会话**：`AiService` 在一次生成、settings 生成或 models 操作中只打开一个 Box；Request 和 Response 使用该 Box。Runtime 以 package hash/API 打开并登记弱引用，会话冻结已审阅包内容；更新/停用使旧会话 revoked，不选择新包来解码旧请求。
5. **错误与兼容**：`AiService::new` 保留原入口；没有 codec 时保持既有 provider 格式逻辑。选择 codec 后，启动、transform、JSON object、UTF-8 或 models 解析错误直接返回，无运行失败 fallback。`models` 继续由 Core 限制 10,000 项并排序、去重。
6. **协议结构**：原 1 MiB 单帧上限保持；AI bytes 分块上限 64 KiB，Buffer 检查连续 offset 与累计 4 MiB。Host 检查 Begin/Chunk/Finish 事务身份，Runtime 检查输出 request ID、offset、complete，Envelope 保留 instance/epoch/sequence 校验。错误使 session 失效并释放进程；R1 修复后阻塞上传也受同一截止与取消监督。

## 公共类型建议已采纳

`Contributions.ai_codec` 现使用独立 `Option<Box<ai_codec::Contribution>>`，不再复用渲染领域的 SurfaceField 类型。Wire shape 仍为 `{id}`，旧 SurfaceField 与 0.3/0.4 合同保持。该修复保持了领域语义，没有把 codec 塞入不适用的 command/preview `ContributionKind`。

## 迁移与六项目标判断

- 本轮确实把请求 JSON、完成文本解析与 models 格式策略交给可安装独立组件；AppServices 注入同一个 PluginService，真实宿主消费端已接线。不是只增加开关或 sample ID 分支。
- Core 的 HTTP、凭据、输入身份、计划确认和操作执行应继续保留；它们是宿主安全责任，不是本轮应迁出的格式算法。
- 旧格式策略只在未选择 codec 时保留，兼容原 `AiService::new` 和旧 profile。退役条件是适配包覆盖及旧 profile 迁移完成；不能在启用失败时调用旧分支，也不能现在删除旧入口。
- 六项整体目标继续开放。AI codec 是第 5 项的一段真实迁移与第 6 项的一段框架消费证据，不等于整个 AI/Remote 或完整平台已迁出。无真实 Windows 或当前屏幕锁定，不构成本切片源码结论的阻塞条件；平台桌面验收仍由原目标的 owner 单列完成。
- 该 durable API 与 owner 边界已记录独立 ADR，并互链现有决定；最终交付时主代理继续同步迁移台账与新候选成品证据，本审查不新建第二套架构记录。

## 审查结论与下一动作

**源码定向复核结论：R1/R2 关闭，可继续主代理的 SDK/正常成品交付。** 修复落在原 owner，公开合同与隔离、冻结、无 fallback、兼容方向对齐；新真实 helper/mock HTTP 证据补齐了主要执行缺口。未发现本次修复引入新的阻塞源码问题。保留 E1 的准确边界表述与尚未交付事项，整段产品交付和原始六项目标不在本次复核中宣称完成。

本审查使用当前源码、定向 diff、新公开文档与上述实际日志；未把其他渲染、macOS 或 Windows 测试结果借作 AI codec 证据。未运行 Cargo/GUI、未清理、未提交；唯一文件写入为本报告。R1/R2 关闭结论置信度：B（源码、RED→GREEN 和真实组件证据直接核对；SDK/桌面/成品验收由原 owner 继续）。
