# Agent Note: 用可撤销的独立组件适配 AI 格式

Status: implemented

<spec-entry category="arch" keywords="ai,codec,migration,ipc,credentials" date="2026-12-15" source="a92088f；docs/aegis/plans/2026-12-15-ai-codec-plugin.md；crates/aether-plugin-host/tests/ai_codec.rs">

## Problem

AI 请求格式和响应解析原先只能随宿主更新，插件平台的几何与行为能力不能覆盖这类实际增强功能。继续沿用[原插件平台](2026-12-06-plugin-platform.md)和[组件会话](2026-12-15-behavior-components.md)，迁移格式策略而不扩散网络、凭据和文件操作责任。

## Decision

API 0.5 提供独立 `ai-codec` world。Core 用可选 factory 冻结一次操作的 codec，Runtime 复用安装审阅、内容身份和撤销的 Session。宿主保留 HTTP、SecretStore、同源重定向、计划验证与确认；组件只处理数据。原生审阅由宿主明确披露提示词/成功响应访问及全局独占，不依赖第三方 description。

4 MiB 数据采用 64 KiB 有序分块，旧 IPC 单帧预算不变。PluginProcess 的唯一写入线程有界持有一帧；codec 上传和接收共享 2 秒截止及取消检查。截止失败丢弃进程，kill/reap 释放阻塞的管道写入。原单帧 `send` 语义保留，包括编码错误后序号不前进、有效请求仍可重试。

详细版本、数据和错误合同见[AI codec 指南](../../../../plugins/ai-codecs.md)。SDK-only 官方包提供 Claude、OpenAI、Ollama 的三个操作；应用设置建议、文件计划和模型刷新是真实消费者。

## Alternatives considered

把整个 AI 服务或任意 HTTP 权限交给插件能扩展更多 provider，但也会移交认证、重定向和计划提交责任，本切片没有这样的授权需求。直接扩大 IPC 单帧会改变所有接口的内存合同；有界分块只增加此次数据事务。只在同步写入前后检查取消无法中断满管道，非读取 helper 的 RED 回归已证明这一点。

## Consequences

未启用组件的 `AiService::new` 和旧配置保持原用法；注入 factory 仅开启可选路径。启用后的失败不回退。旧宿主格式代码只为未选择插件的既有使用保留，所有旧 profile 与替代包迁移后才可退役。HTTP 和计划 owner 不退役。独立的[远程目录筛选](../../../plans/2026-12-15-remote-visibility.md)复用会话机制，不共享数据权限。

相关活跃决策分类：插件平台和行为组件部分重叠，以上互链并保留各自合同；现行壁纸算法迁移决定独立，无需改写。没有被本决定完全吸收的活跃提案。

</spec-entry>
