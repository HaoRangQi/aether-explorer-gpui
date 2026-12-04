# Windows 平台隔离与文件系统路径交接

Status: implemented; Windows native runtime verification pending

<spec-entry category="arch" keywords="windows,facade,atomicfs,symlink,watcher" date="2026-12-05" source="用户平台隔离要求；crates/aether-platform/src/lib.rs；crates/aether-core/src/fs/windows.rs；crates/aether-core/src/operations/staging.rs；crates/aether-platform-windows/src/watcher.rs">

共享 GPUI UI 通过 `aether-platform` 在编译期选择系统服务。Windows 原生实现放在独立 crate，core 的 Windows 路径和句柄代码放在独立文件；业务任务、确认、撤销与持久化仍由 core 持有。UI 对旧 macOS crate 的直接依赖由门面替代，macOS 平台实现不变。这样新增平台不需要复制界面或另建操作引擎。

Windows 长持目录句柄允许 `FILE_SHARE_DELETE`，以支持移动目录和清理空的私有 stage。cap-std 的部分 Windows 原语以句柄取得的路径执行操作，因此仅在进入这些原语时，用 `ReOpenFile` 从原句柄重开不共享删除的临时句柄。不能把它替换为按记录路径重开，也不能只删除 cap-std 原先的锁而不给路径调用补锁。临时锁失败时直接报告错误。

Shell 回收站接受路径而不是目录句柄。共享 `AtomicFs::directory_path_guard` 默认克隆目录句柄，Windows 实现额外锁定目录位置；guard 覆盖 stage 身份核对、取路径和完整 `TrashService::trash` 调用。保持原有调用链，不引入第二个清理或回收站 owner。

Windows 文件链接与目录链接具有不同语义。复制通过 no-follow 源句柄读取类型，并使用 `create_new_symlink_with_kind` 传递；其默认实现沿用既有 Unix 链接原语。读取使用原始链接内容，创建允许绝对目标；不能以目标当前是否存在推断 dangling 目录链接的类型。

Windows watcher 回调只访问 roots 锁；订阅在持 Shared 串行锁时先登记 listener，释放 roots 锁后调用同步后端，失败时回滚。这样后端等待回调确认时不会相互等锁，且后端返回前的首个事件也能送达。

备选方案中，长持禁止删除的目录句柄会阻止合法移动及 stage 自清理；全量重写 NT 文件系统原语增加了本轮不必要的维护面；在 UI 散布系统分支则违反平台边界。当前方案把这些差异留在平台原语和最小共享合同中。

基线已同步至 `DESIGN.md`；构建、原生 CI 和 GUI 验收入口见 [Windows 开发说明](../../../../windows.md)。Windows 目标编译、链接或跨平台合同测试不能代替 Windows 原生执行。后续若替换 cap-std 路径原语，必须同时复核并删除不再需要的临时路径锁；若增加新的 Shell 路径交接，必须沿用该 guard 合同。

</spec-entry>
