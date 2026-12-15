# 把 AI 请求格式与响应解析迁入独立插件

<spec-entry category="arch" keywords="ai,codec,plugins,migration,credentials,compatibility" date="2026-12-15" source="yh-5 原始目标第 5、6 项；a92088f；crates/aether-core/src/ai/provider.rs；docs/aegis/adr/implemented/architecture/2026-12-15-behavior-components.md">

## Goal / Architecture

新增 API 0.5 独立 AI codec，让同一应用的模型列表解析、请求 JSON 和完成响应解析由可安装组件实现。不是给宿主现有算法套一个开关。继续复用原安装、Store、独立 helper、会话撤销和限额。

宿主继续校验 endpoint、同源重定向、认证、HTTP 状态、取消与响应上限；SecretStore 不向插件公开。AI 文件计划仍由 Core 的选择绑定、身份、确认和操作引擎负责。插件只收到 ProviderKind、已审阅的模型 / 提示词或成功 HTTP 响应，不收到 URL、secret ID、密钥或窗口 / 文件句柄。安装时明确审阅 `ai.requests.adapt` 数据访问权限。

## Tech Stack / Baseline

Rust 1.99.1、cargo-component 0.21.1、公开 SDK 和独立 Wasmtime helper。复用 API 0.3 会话、API 0.4 执行顺序、API 0.1 有界消息三个模式。只使用 `target/plugin-platform-fjW6X1wP/build`，构建前恢复本任务回收站中的同一缓存，成品更新后再次移入回收站。

## Public Contract

- 清单 v2：API `0.5.0`，唯一 `contributes.aiCodec`，权限恰为 `ai.requests.adapt`，不混入文件 / 行为 / 几何贡献。全 registry 最多启用一个 codec，冲突原子拒绝。
- WIT `ai-codec`：`transform(provider, operation, input: list<u8>) -> result<list<u8>, string>`；operation 为 `request`、`response`、`models`。
- 请求输入 JSON 为 `model/system/user`，输出必须是 JSON object；完成响应输入为原成功响应 JSON，输出 UTF-8 文本；models 输出为 JSON 字符串数组，Core 仍验证数量、排序与去重。
- 输入 / 输出各不超过 4 MiB，IPC 分块不超过 64 KiB，累计 offset 和 request identity 校验。沿原 1 MiB 单帧限制，不放大其他接口。一次转换 2 秒截止，启动 30 秒；Wasm 内存与 fuel 沿原限额。
- 一次 AI 操作打开并固定 codec session，prepare 与 decode 使用同一包内容。更新 / 停用 / 撤权使旧 session 失效，失败不转到旧实现。

## Compatibility / Retirement

原 `AiService::new` 及未启用 codec 时保持旧用法和配置。新增 factory 注入只用于可选插件路径；没有第二份 provider、凭据或设置 owner。已启用时不静默 fallback。旧 Core 格式适配仅为未选择插件的现有使用保留，待所有适配包与旧 profile 迁移完成后再退役，不能将本切片称为整个 AI / Remote 已迁出。

## Tasks / Verification

1. 先写清单失败回归，再实现版本、权限与独占校验；原 0.1–0.4 合同继续通过。
2. 添加 4 MiB / 64 KiB 输入输出分块与 WIT，在公共 session 扩展一个有界多帧事务，旧单帧方法不变。
3. SDK-only `plugin-ai-codec` 实现三类 provider 的三个操作；测试准确 JSON、多个 Claude 文本块、空 / 错误模型与大小上限。
4. Core 定义 factory / frozen codec trait，`AiService` 及其生成 / models / draft 调用实际使用；HTTP / 认证 / 输入计划测试保持。
5. 原生插件页展示数据访问与启用提示，AppServices 注入同一插件 service，官方目录新增一个可选包；Windows 构建合同同步。
6. 真实 helper 安装、4 MiB 分块、转换、禁用 / 更新 / 错误、mock HTTP 生成和模型发现验证，不使用真实凭据或付费调用。构建 / Clippy / 文档、SDK 独立构建与最新正常包完成后清理缓存。

## Pressure / Risks

`provider.rs` 已有唯一 HTTP owner；只把格式策略的可选分支交给 frozen codec，认证和 endpoint 不变。分块是 IPC 大小合同所需，不创建通用 RPC 或网络插件平台。AI 计划、文件、Store 和凭据机制不改。运行失败必须显式返回，不能用延迟或空值遮盖。

</spec-entry>
