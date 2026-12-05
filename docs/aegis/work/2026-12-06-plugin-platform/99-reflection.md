# 插件平台基座、框架与独立开发闭环 - Reflection

本轮已从配置包走到真正的代码插件平台：两个 guest 的算法与列 schema 都由公开 SDK 工程拥有，主程序只提供显式选区读取、任务事实与原生投影。外部 cleanroom 工程修改后的行为通过 CLI 包、安装、运行和独立进程重启链路消费，开发流程中暴露的问题已经回修到各自 owner。

最有价值的反例来自完整消费者路径：保存了预览偏好却没有动作使用、只保存侧栏 ID 却丢实际覆盖、保存中丢广播、旧 SQLite 连接绕过迁移、导航之后迟到 helper 重开结果。只检查字段 roundtrip 或编译无法发现这些问题。最终将反例纳入真实 GPUI 场景，同时保留 Core／runtime 的受控故障测试，8 项首次独立审查问题已限定复审闭口。

架构对齐为 aligned：Core Store／TransferManager／原快捷键 registry 保持唯一事实 owner，protocol／runtime／SDK／GPUI 分别持有公开边界、执行监督、开发接口和投影。已实施 ADR 与 DESIGN／开发指南同步；旧物理插件 Settings 写入路径退役，v1 JSON 兼容映射保留。没有为首版添加商店、后台 daemon 或任意 UI 注入。

验证支持 macOS build 21 开发预览：workspace 636 passed／4 ignored，最终 Clippy、真实交互／重启、release 包签名、包内 helper 和隔离启动通过。Windows MSVC 与跨平台包合同通过，原生 PowerShell／release ZIP／GUI 需目标系统；锁屏仅影响系统窗口观察和外部交互。最终证据和明确依赖以 `docs/evidence/plugin-platform.md` 为入口，不能将交叉编译或应用自有渲染扩写成系统桌面验收。

复杂度增量用于版本化协议、监督边界和稳定数据模型；新增手写生产文件均少于 800 行，既有 app 仅保留适配。建议后续新贡献点继续先用独立 guest 验证公开合同，再增加最窄的 typed provider，而不是为潜在功能扩成通用 UI 平台。

Method Pack output does not grant completion authority.
