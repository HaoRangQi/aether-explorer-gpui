# Agent Note: Windows 平台隔离与文件系统路径交接

Status: implemented

<spec-entry category="arch" keywords="windows,facade,atomicfs,symlink,watcher" date="2026-12-28" source="fc05f73；用户平台隔离要求；crates/aether-platform/src/lib.rs；crates/aether-core/src/fs/windows.rs；crates/aether-core/src/operations/staging.rs；crates/aether-platform-windows/src/watcher.rs">

## Problem

两端共用文件操作、撤销和历史记录，但 Windows 的目录句柄共享规则、链接类型及系统回收站接口不同。目录需要能移动，系统按路径接收项目时又必须保持目录位置稳定。

## Decision

共享 GPUI UI 通过 `aether-platform` 在编译期选择系统服务。Windows 原生实现放在独立 crate，core 的 Windows 路径和句柄代码放在独立文件；业务任务、确认、撤销与持久化仍由 core 持有。UI 对旧 macOS crate 的直接依赖由门面替代，macOS 平台实现不变。这样新增平台不需要复制界面或另建操作引擎。

Windows 长持目录句柄允许 `FILE_SHARE_DELETE`，以支持移动目录和清理空的私有 stage。只有依赖路径的操作需要临时禁止重命名或删除。先记录原句柄标识，再从句柄获取当前位置，以 `FILE_FLAG_OPEN_REPARSE_POINT` 和不共享删除的模式打开临时句柄。锁定后核对目录类型、卷和文件 ID，避免误用同一路径上后来出现的目录。取锁失败或对象不符时停止操作。

Shell 回收站接受路径而不是目录句柄。共享 `AtomicFs::directory_path_guard` 默认克隆目录句柄，Windows 实现额外锁定目录位置；guard 覆盖 stage 身份核对、取路径和完整 `TrashService::trash_verified` 调用（Windows 使用默认转交）。保持原有调用链，不引入第二个清理或回收站 owner。

Windows 文件链接与目录链接具有不同语义。复制通过 no-follow 源句柄读取类型，并使用 `create_new_symlink_with_kind` 传递；其默认实现沿用既有 Unix 链接原语。读取使用原始链接内容，创建允许绝对目标；不能以目标当前是否存在推断 dangling 目录链接的类型。

Windows watcher 回调只访问 roots 锁；订阅在持 Shared 串行锁时先登记 listener，释放 roots 锁后调用同步后端，失败时回滚。这样后端等待回调确认时不会相互等锁，且后端返回前的首个事件也能送达。

## Alternatives considered

长持禁止删除的目录句柄能固定目录位置，却会阻止合法移动及 stage 自清理。全量重写 NT 文件系统原语会增加维护成本；在 UI 散布系统分支则需要每个入口自行处理平台差异。 早期使用 `ReOpenFile` 从原句柄取锁，但在 Windows 原生测试中普通目录也会返回拒绝访问（错误 5），因此在 `fc05f73` 改为获取当前位置并在锁定后复核身份。

## Consequences

目录锁只覆盖依赖路径的操作，平台实现必须正确处理取锁失败。[Windows 原生作业](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/52138138098)通过了 core 和 Windows 库测试及目录锁专项回归。桌面实机尚未验收。

基线已同步至 `DESIGN.md`；构建、原生 CI 和 GUI 验收入口见 [Windows 开发说明](../../../../windows.md)。Windows 目标编译、链接或跨平台合同测试不能代替 Windows 原生执行。后续若替换 cap-std 路径原语，必须同时复核并删除不再需要的临时路径锁；若增加新的 Shell 路径交接，必须沿用该 guard 合同。

</spec-entry>

<spec-entry category="arch" keywords="windows,sidebar,drives,icons,packaging" date="2026-12-25" source="35447fc；scripts/build-windows.ps1；docs/releases/0.0.1-draft.md">

位置名称按平台提供。Windows 以盘符标记设备、路径标题和标签；系统回收站是 Shell 动作，不能拼接 macOS 的废纸篓路径。“应用程序”与 iCloud 云盘只属于 macOS。Windows 资源图标嵌入主程序，托盘复用同一资源。原生包静态核对与桌面实测分别记录；打包成功不能关闭目录句柄权限用例。见[双平台发行说明](../../../../releases/0.0.1-draft.md)。

</spec-entry>
