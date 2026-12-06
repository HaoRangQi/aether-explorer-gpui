# 插件平台基座、框架与独立开发闭环 - Reflection

本轮已从配置包走到真正的代码插件平台：两个 guest 的算法与列 schema 都由公开 SDK 工程拥有，主程序只提供显式选区读取、任务事实与原生投影。外部 cleanroom 工程修改后的行为通过 CLI 包、安装、运行和独立进程重启链路消费，开发流程中暴露的问题已经回修到各自 owner。

最有价值的反例来自完整消费者路径：保存了预览偏好却没有动作使用、只保存侧栏 ID 却丢实际覆盖、保存中丢广播、旧 SQLite 连接绕过迁移、导航之后迟到 helper 重开结果。只检查字段 roundtrip 或编译无法发现这些问题。最终将反例纳入真实 GPUI 场景，同时保留 Core／runtime 的受控故障测试，8 项首次独立审查问题已限定复审闭口。

架构对齐为 aligned：Core Store／TransferManager／原快捷键 registry 保持唯一事实 owner，protocol／runtime／SDK／GPUI 分别持有公开边界、执行监督、开发接口和投影。已实施 ADR 与 DESIGN／开发指南同步；旧物理插件 Settings 写入路径退役，v1 JSON 兼容映射保留。没有为首版添加商店、后台 daemon 或任意 UI 注入。

首版后从独立 SDK 工程开发第三款 `capabilities: []` 元数据组件，真实 helper／broker 和 GPUI 均证明：选区名称与大小可以返回，读取内容仍得到 typed `PermissionDenied`。实际开发修正了停用状态误报等待授权、安装提示一律要求授权，以及侧栏布局空态误称没有任何插件。权限模型与公开 API 沿用原合同。

验证已推进至 macOS build 22 开发预览：首版 workspace 636 passed／4 ignored，增量 Clippy／fmt、metadata 实际应用 4 markers、平台 2 项和外部预览 3 项包内 helper 测试、release 签名与隔离启动通过。Windows 原生 PowerShell 17 项合同和 Rust 78 项测试均已通过；初始缺少 VC++ runtime 导致的 6 项真实 guest 失败在安装官方运行库后定向复验闭口。Windows release 主程序／ZIP／GUI 仍未验收；macOS 最新系统观察错误为 Accessibility `permission_denied`。最终证据与依赖以 `docs/evidence/plugin-platform.md` 为入口。

用户随后要求清除本任务 Windows VM。它实际是 arm64 宿主上的 x86-64 TCG 模拟，已停止并清除实例／专属缓存，保留导出证据；不再自动重建。最终按各用途最新成功 Cargo 图精确清理 5,124 个过期文件，target 27.575 → 24.559 GiB，8,777 个保留文件及 7,629 个目录未变。依赖的时间戳较早不代表过期；根二进制与 deps 副本也可能内容相同而 inode 不同，清理必须保护这两种情况。

复杂度增量用于版本化协议、监督边界和稳定数据模型；新增手写生产文件均少于 800 行，既有 app 仅保留适配。建议后续新贡献点继续先用独立 guest 验证公开合同，再增加最窄的 typed provider，而不是为潜在功能扩成通用 UI 平台。

## build 23 补齐与实际使用回修

官方功能现为六个独立 SDK-only 工程，新增四个 guest 的 39 项算法测试和仓库外全新文本组件开发闭环通过。中国色以可安装、启停、恢复和分享工作台引用的 32 色 JSON 包交付；静态颜色不启动 Wasmtime，仍沿 Settings CAS，没有增加事实 owner。

真实开发又暴露三个生产缺陷：本地输出拒绝也递增 IPC 序号、目录刷新失败保留旧可安装投影、固定初始列宽藏起比较结果。分别在发送、目录投影和结果布局的原 owner 修复，保留实际反例；测试等待也从普通控件 6 秒对齐插件激活 30 秒合同。没有增加插件私有读取捷径、隐式授权或损坏连接重试。

最终 workspace 660 项通过；显式组件夹具与外部新组件用签名包内 helper 共 12 项通过，guest 39 项通过。官方 UI 4 个完整流程（包含横向滚动末列）、主题 7 项与另进程恢复、英文 900×600 浅深布局 2 项均通过并实际查看。build 23 默认 features release、ad-hoc／JIT 签名、归档和隔离进程重启完成；外部 AX／系统合成／真实 picker 仍为明确权限依赖，Windows 依用户决定全部暂缓。

构建后按四份当前成功图和活动文件身份，精确清理 11,773 个过期文件，target 24.407→14.186 GiB；5,644 个保留文件身份和 5,886 个目录结构不变。对历史图取并集会让过期文件永久保留，所以清理仅保护每个当前用途的最新图；根二进制的独立 deps 副本仍按完整内容保护。

架构对齐与 ADR／DESIGN 基线同步完成；新增 owner 均小于 800 行，Settings 既有大文件只增注册／验证接线，app 净减 1 行，长渲染函数继续监控。交付标准是已实现的这一版与明确证据边界，不能宣称所有可能的插件问题都已穷尽。

Method Pack output does not grant completion authority.
