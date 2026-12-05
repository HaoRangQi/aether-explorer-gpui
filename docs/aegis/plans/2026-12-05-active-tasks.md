# 进行中任务与磁盘恢复

Goal：工具栏提供可滚动的小型任务面板，显示排队、执行和停止状态；可以停止任务，磁盘阻塞时提供独立的恢复入口。设置页返回按钮降低视觉权重。
Architecture：TransferManager 继续唯一拥有任务事实和终态；AppServices 拥有执行资源；平台层处理系统 I/O 中断和弹出；GPUI 仅呈现状态。
Tech Stack：Rust、Tokio、GPUI Popover、macOS diskutil、Windows CancelSynchronousIo。
Baseline/Authority Refs：用户最新任务面板要求；DESIGN.md；core transfer/domain task；services/task_execution；operations/volume_eject；Apple SDK diskutil.8。
Compatibility Boundary：保留历史、原操作确认/日志/清理、用户配置和预览；不把超时或取消请求当成工作线程结束；不对真实磁盘执行验收；旧 Windows 全量审查继续暂停。
Verification：队列取消、运行中清理、路径关联和重复取消合同；弹出目标身份、系统盘排除、命令超时；实际窗口开关、进度、取消、滚动和恢复确认；宿主测试/Clippy、两平台构建。

<spec-entry category="arch" keywords="tasks,cancellation,volume-recovery" date="2026-12-05" source="用户任务面板要求；crates/aether-core/src/transfer.rs；crates/aether-gpui/src/services/task_execution.rs">

## 选择与边界

任务按钮改用列表图标与活动数量，弹出约 400 px 宽、限高可滚动的面板，保留文件浏览上下文。完成任务退出活动列表，历史仍从左下角进入。返回文件改 Tonal。

保留现有协作取消并修正排队取消：CancelToken 加异步通知，获取槽位与取消竞争；Queued 取消直接进入 Cancelled，无文件操作；Running 进入 Cancelling，清理返回才允许终态。Windows 使用任务专属线程句柄请求 CancelSynchronousIo，不能取消其他线程；无待取消 I/O 时每 250 ms 重试，首次接受后停止重试并等待清理。每个读取与下一次写入之间复查 token，取消后不继续新写入。

放弃强杀应用/复用线程池线程的方案：它们会破坏其他任务、历史和清理，且仍不能保证停止内核 I/O。macOS 提供明确确认的强制弹出。使用已知外置卷信息，不在 UI 线程 stat 卡住的磁盘；弹出前经有时间上限的系统查询核对卷 UUID、挂载点、设备和外置属性，再执行 diskutil eject force。命令失败或超时保留任务停止中，不声称磁盘已安全移除。Windows 原生取消能力与设备级弹出分开，不伪造已有的设备拓扑支持。

## 实施与验证

1. core tests/tasks.rs 加排队取消、重复取消/时间戳、通知及路径关联回归，运行 `cargo test -p aether-core --test tasks --locked` 取得 RED；在现有 owner 实现并取得 GREEN。
2. services/task_execution.rs 使用可唤醒排队及专属工作线程；Windows 平台封装线程 I/O 取消。对阻塞槽位、取消后恢复和线程返回前保持 Cancelling 做真实服务测试。
3. 新 views/tasks.rs 及小型辅助模块拥有面板；toolbar、status 和 app 仅接线。文件/AI/撤销生产者向现有 registry 提供涉及路径；复用缓存卷信息匹配恢复入口。新增 ui_test/runner/active_tasks.rs 驱动实际窗口输入，覆盖空列表、多个任务、排队取消、运行中停止、20 项滚动、关闭/Escape、保留文件页。
4. macOS volumes/recovery.rs 负责身份核对及有界系统命令，测试假进程超时、失败和磁盘替换；复用 EjectVolume 确认框显示强制模式和未写入数据风险，确认后先请求停止所有文件操作，再独立请求强制弹出。平台 capture 保证 UI 验收零真实弹盘。
5. 运行相关 core/platform/service 测试、宿主 Clippy、宿主/Windows build、窗口场景和 fmt/docs/diff 检查，检查实际截图。保存证据并刷新用户原 profile 的预览，精确本地提交，不 push。

复杂度：AppServices 和 TransferManager 保持单 owner；app.rs 不容纳面板实现，恢复过程放平台独立小模块；不增加数据库或第二套任务队列。实施后同步 DESIGN 和验收记录。

## 追加：用户主动删除历史

历史工具栏新增“删除记录…”，按当前筛选跨页选择；无筛选选择全部。Store 准备不可变的 id/payload 快照，确认框显示范围、数量和撤销能力损失。确认删除持有原 undo 锁并用事务核对旧 payload；活动撤销和变更整批拒绝，确认后新记录保留，文件不变。既有单条删除不变。验证包括筛选／跨页／新记录／撤销竞争、取消确认、窄窗按钮和真实文件保留。

</spec-entry>
