# 任务面板、停止与历史删除验收

<spec-entry category="quality" keywords="tasks,cancellation,volume-recovery,history-deletion,verification" date="2026-12-05" source="docs/aegis/plans/2026-12-05-active-tasks.md；core/platform/services 回归；隔离 profile 的真实窗口事件">

工具栏的列表图标打开任务小面板，显示活动数量、进度、路径及停止按钮。面板宽 400dp，列表最高 340dp；20 项时内部滚动，末项仍可停止。完成任务退出列表，左下操作历史入口保留。设置的“返回文件”改为淡色 Tonal。

操作历史顶部新增“删除记录…”，按当前筛选选择全部匹配页，无筛选则选择全部记录。确认显示数量和删除后无法通过这些记录撤销；取消不改变数据。删除只修改历史数据库，保留文件。确认快照不包含后来新增的记录；撤销中或已变化的记录使事务整体拒绝。

## 真实窗口

- [任务报告](active-tasks-history/tasks-report.json)：最终构建 passed=true，4 组检查，15135 ms；空态、按钮与 Escape、排队取消、运行中保留停止状态、确认恢复／取消／换盘拒绝、工作线程清理返回、20 项深色窄窗滚动及返回文件。
- [历史删除报告](active-tasks-history/history-report.json)：3 组检查，6196 ms；真实创建 3 个临时文件，筛选 2 条且每页 1 条，取消后保留、确认后跨页删除并保留另一来源；无筛选清空及 900px 窄窗。
- 已检查[任务进度](active-tasks-history/tasks-running.png)、[20 项滚动](active-tasks-history/tasks-many-dark.png)、[恢复确认](active-tasks-history/tasks-recovery-confirm.png)、[淡色返回](active-tasks-history/settings-muted-back.png)、[历史确认](active-tasks-history/history-delete-confirm.png)及[窄窗工具栏](active-tasks-history/history-delete-narrow.png)。

场景通过实际 GPUI 窗口的 MouseDown/MouseUp 与按键事件运行；测试帧推进不等同于原生 VSync 性能测量。恢复场景使用平台 capture 和假卷，不向真实磁盘发送弹出命令。

复现时使用新的隔离目录：

```sh
env AETHER_GPUI_DATA_DIR=/tmp/aether-tasks-review-profile \
    GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=active-tasks \
    AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-tasks-review-ui \
    target/debug/aether-gpui --ui-smoke /tmp/aether-tasks-review-ui/report.json
```

历史场景使用 `AETHER_UI_SCENARIO=history-delete` 和独立目录。

## 取消与恢复证据

Queued 取消直接进入终态且不执行工作；Running 取消保留槽位和 Cancelling，只有读写及清理实际返回才完成。新增读后检查防止取消发生在阻塞读取期间、返回后仍继续写入。任务事件接收遇到 Lagged 后从快照恢复，不再永久结束订阅。

Windows 专属工作线程使用 CancelSynchronousIo。无待取消 I/O 时每 250 ms 重试，首次接受后停止重试并等待清理。回归先重现“清理期间又请求了 8 次中断”，修复后仅尝试 2 次（第一次没有待取消 I/O，第二次接受）；失败请求也只保留诊断，仍等待工作线程。系统调用和驱动可能拒绝中断，不能保证任意设备立即停止；Windows 设备级弹出尚不支持。

macOS 恢复确认先请求停止所有文件操作，再独立执行 diskutil 强制弹出整盘。只接受缓存的非系统物理外置卷，先用最长 10 秒的查询核对 UUID、设备、挂载点、Mounted 和 Internal，再用最长 20 秒的命令请求弹出；不再次 stat 无响应卷。超时杀掉 CLI 并回收进程，但不据此宣称系统请求已撤销或弹出成功。3 项平台回归覆盖身份变化／系统盘／不完整元数据、错误 XML、假命令成功／失败／超时。

## 检查结果

| 检查 | 结果 |
| --- | --- |
| `cargo test -p aether-core -p aether-gpui -p aether-platform-macos --locked` | exit 0；527 passed、4 ignored；含复制取消、任务服务、历史查询和撤销并发 |
| `cargo clippy --workspace --all-targets --features aether-gpui/ui-profiler --locked -- -D warnings` | exit 0 |
| `cargo build -p aether-gpui --features ui-profiler --locked` | exit 0 |
| `cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked` | exit 0，Windows x64 链接成功 |
| `cargo fmt --all -- --check`、`git diff --check`、Aegis workspace check | exit 0 |

目录枚举和详情统计仍由 Pane 请求管理，未接入文件操作任务面板。Windows 只有交叉编译证据；真实 Windows 设备中断与 macOS 故障硬盘弹出没有实机证据。强制弹出可能丢失未写入数据，确认文案明确提示系统确认前勿拔盘。

架构对齐：TransferManager 继续拥有任务事实，AppServices 拥有执行资源，平台层拥有系统中断／恢复，Store 拥有历史事务；沿用原双槽限制、日志与清理，没有第二套队列或 schema。DESIGN 与计划同步，独立 ADR 不新增。旧工具栏跳转历史处理和通用 blocking-pool 文件执行已替换；原单条删除、普通弹出和 Pane 扫描合同继续使用。

复杂度增加集中于独立任务面板（313 行）、执行等待（148 行）、卷恢复（194 行）及历史删除（50 行）模块；app.rs 1391→1406 行，仅增加状态和事件接线，runner.rs 861→865 行，仅增加场景路由。history.rs 复用过滤与撤销锁。没有新增超 800 行源文件；面板渲染块较长但只负责呈现，后续保持模块边界。维护建议：monitor。证据置信度 B，平台实机边界如上。

</spec-entry>
