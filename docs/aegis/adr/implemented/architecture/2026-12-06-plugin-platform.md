# 代码插件使用受监督的 Component 宿主与 Core 持久状态

Status: implemented

<spec-entry category="arch" keywords="plugins,wasmtime,wit,permissions,workbench,store,migration" date="2026-12-06" source="docs/aegis/specs/2026-12-06-plugin-platform-design.md；crates/aether-plugin-runtime/src/installation.rs；crates/aether-plugin-host/src/main.rs；crates/aether-core/src/storage/plugin_platform.rs；examples/DEVELOPMENT.md">

## Problem

用户需要像积木一样安装、关闭和组合官方及第三方功能，外部开发者需要能独立编写算法和交互式预览。原侧栏 JSON 合同能表达布局，却不能承担代码执行、文件授权、任务取消和版本恢复。把算法继续留在主程序、只让插件声明一个按钮，不能验证公开 SDK 是否足够使用。

## Decision

公开 API 0.1 由 `aether-plugin-protocol` 的 manifest／IPC／WIT 定义，独立 `aether-plugin-sdk` 仅依赖公开 bindings。CLI 统一验证并生成包含 root manifest 和 Component 的 `.aether-plugin`。SHA-256 与 CSV／JSON 的算法都在独立 guest，官方与第三方走同一安装、授权和 broker 通路；官方来源标签没有隐式权限。

Core Store schema v5 将侧栏 Registry 一次性迁出通用 settings payload，public Settings 导入导出保持兼容映射。schema v6 增加独立的代码插件 Registry 与工作台 profiles，保留 CAS。方案以双 revision 在单事务中更新 Settings、侧栏和活动方案，不携带权限或代码。文件身份、操作、任务、历史和 Store 继续各有原 owner；插件任务是 TransferManager 的 additive typed result。

迁移事务在移除旧字段后建立数据库 INSERT／UPDATE 写屏障，拒绝已打开的旧连接写回顶层 `settings.plugins`，包括 JSON null 和 REPLACE。已有 v6 profile 初始化时幂等安装同一屏障；公开 Settings 逻辑字段仍由唯一存储映射拆分保存。方案增加向后兼容的 `sidebarLayout` 实际布局快照，在原 Registry configure 和双 CAS 事务恢复，不只保存包 ID。

运行层按需创建独立 helper，Wasmtime 51.0.1 执行 WIT Component。主程序只向 guest 公开当前选择的本地普通文件 token；每次读取上限 64 KiB，并复核路径和 open handle 的身份。guest 无预开目录、网络、shell 和凭据。进程监督、内存／fuel／IPC 配额及截止时间限制异常；取消的终态以实际 worker 和 helper 清理为准。GPUI 负责虚拟结果表、输入与权限／恢复 UI，不接受任意 GPUI 节点注入。

包按内容地址保存，安装先验证真实激活再 CAS 提交；运行前验证存储内容，阻止替换字节继承旧授权。更新和回退均停用、清除授权，保存一个前版本；激活失败保留旧 Registry。卸载撤入口、取消运行、删除不再引用的可执行包。工作台始终保留不可删除的内置默认，缺失贡献可诊断。

GPUI 仅记录本窗口所属任务 ID 以回选结果和关闭清理，任务事实仍来自 TransferManager。目录、标签和首页导航撤下结果投影，迟到事件不重新打开页面。跨窗口方案广播沿用 Settings 的 pending 编辑机制和单调 revision，异步 Registry 重载用 generation 拒绝旧回调。“插件工作台”加入原快捷键目录且默认无键，避免占用旧合法覆盖；“数据预览”实际消费按扩展名保存的提供方偏好，无可用提供方时回到内置文件信息。

## Alternatives considered

仅保留 JSON／静态内置分支最轻量，但无法承载独立算法或暴露开发者 API 缺口。动态库和进程内 Wasmtime 的调用路径较短，却把第三方资源／崩溃边界放进 UI 进程，难以证明停用后资源退出。独立受监督 Component 增加 IPC、打包和签名成本，换取可终止的运行边界与可独立交付的插件。

任意原生 UI DSL 表达力更广，但需要先稳定输入、焦点、样式和资源 owner。首版选择 typed table／preview provider，实际覆盖两款功能；需要新贡献点时扩展版本化合同，不暴露内部 Entity。

## Consequences

公开 SDK 和独立工程构建已由外部副本验证；开发中暴露的 native export 链接错误、typed I/O 错误丢失、fuel 不足、帧大小与结果序列化配额不一致均在对应 owner 修复。安装和运行仍有真实编译成本，代码包默认可选；静态布局与基础浏览不启动 Wasmtime。

macOS 将 helper 单独签名并授予 JIT entitlement，应用包外置分发官方插件；Windows 将 helper.exe 与两包一起发布。签名、包内执行、跨目标构建和原生窗口是不同证据，具体已覆盖与未覆盖范围由[本轮验收记录](../../../work/2026-12-06-plugin-platform/90-evidence.md)维护。

旧 settings.plugins 作为可写存储已经退役，v1 parser 和 public JSON 映射继续服务已有用户包，删除需另有兼容窗口与迁移证据。原导航 catalog 和普通文件预览保留为内置默认。旧侧栏决定仍解释数据包为何无需宿主，存储升级以本决定为准；`DESIGN.md`、开发指南与 API 参考同步当前状态。

</spec-entry>
