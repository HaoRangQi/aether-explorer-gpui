# Agent Note: 最近关闭的标签

Status: implemented

## Problem

关闭标签会丢失该标签的浏览位置与视图状态，用户只能重新逐层导航。已确认的最小需求是：每次用户关闭标签时记录一条，保留最近若干条，并可从原生菜单或快捷键恢复到对应的标签页。不需要额外视觉方案、设置页、搜索/导出或跨重启持久化。

## Decision

新增独立的`state/closed_tabs.rs`，在进程内按profile数据目录隔离`ClosedTabHistory`。每条记录只保存可恢复的浏览意图：

- 主标签与Miller各列的`Location`；
- `ViewMode`、query、sort、group、descending；
- 各列的选择集合、选择锚点、当前焦点与滚动锚点；
- 各列的分类筛选，以及标签自身的目录前进/后退栈。

不保存`FileEntry`快照、`Projection`、任务、watcher、滚动句柄、原生窗口句柄或普通`Tab/Pane`身份。每profile最多保留49条，最新的在前；同一位置重复关闭会保留多条独立记录。

`close_tab`是用户关闭的唯一记录owner。`request_close_tab`、标签栏关闭按钮与原生“关闭标签”命令全部汇合到它；关闭最后一个标签时先记录再移除窗口。标签转移、跨窗拆合、空源窗口的`remove_window`和`Drop`都不经过该路径，因此不会被误记为关闭。原生窗口X的批量关闭不在本切片内。

恢复时由记录构造全新的`Tab`与`Pane`：新`tab_id`、新取消令牌、generation归零，目录读取沿用`resume_tab`重新加载每个pane。旧`RequestKey`因tab身份不同被拒绝，旧任务/监听不会被复活。路径失效时保留原位置并交给现有读取错误展示，不推测替代目录。恢复后的标签被再次关闭时会作为新记录重新入栈。

原生“标签与窗口”菜单新增“重新打开关闭的标签”和“最近关闭的标签”子菜单；子菜单项使用稳定记录ID经菜单动作区间换算，不依赖打开菜单时的下标，空列表时禁用。另增应用“文件”菜单命令与`Cmd-Shift-T`，一次恢复最新一条。菜单取消不消费记录；弹窗、路径草稿或待保存设置期间按现有转移/快捷键边界拒绝恢复。选择恢复后该条从历史移出。

## Alternatives considered

- **持久化到SQLite/schema或设置页**：取消。用户明确只要本次运行中的闭环；新增持久源会带来迁移、清理和跨重启语义。
- **保存完整`Tab`或目录entries表**：取消。49份大目录快照会显著占用内存，且会把任务、监听和原生句柄带入历史。
- **在`Drop`、窗口关闭或转移代码中自动记录**：取消。转移/拆合不是关闭，Drop也可能来自退出与测试清理；只允许显式用户关闭入口。
- **菜单按旧下标恢复**：取消。菜单跟踪期间历史可能变化，下标会指向错误记录；使用稳定ID并在查找失败时不猜。
- **恢复走`insert_tab`**：取消。该路径会清空搜索输入并只加载当前列，丢失query和Miller链；使用`resume_tab`重载全部列。

## Consequences

历史仅存在于当前进程和当前profile；重启后为空，符合本切片范围。每个profile的49条记录只包含轻量路径与选择状态，不延长目录快照或任务生命周期。无效路径会显示现有读取错误而不是被静默替换。目录前进/后退与`maxHistorySessions`设置保持不变；原生窗口批量关闭仍无关闭历史。

## Testing

`cargo test -p aether-gpui --lib closed_tabs`覆盖49条上限、最新顺序、重复关闭、稳定ID取用并移除、fresh身份/新取消令牌/世代、旧`RequestKey`拒绝、完整浏览状态、失效路径原样保留、跨profile隔离和菜单动作区间。

`cargo test -p aether-gpui --test ui_state --features ui-profiler`保持既有状态回归。隔离原生场景 `AETHER_UI_SCENARIO=closed-tabs` 通过 5 项：转移不记录与菜单空态、关闭按钮记录、原生菜单取消与完整恢复、`Cmd-Shift-T`，以及最后标签关窗后在新窗口恢复。分阶段结果见[关闭标签证据](../../../work/2026-12-03-recently-closed-tabs/90-evidence.md)。

## Retirement / revisit trigger

保留`close_tab`作为唯一记录入口和`ClosedTabs`独立Global；不把记录职责扩散到转移、Drop或原生窗口关闭。只有当用户明确要求跨重启恢复时，才另立持久化决定并设计schema/迁移；届时应复用本快照结构，而不是在菜单或视图层增加第二份历史。
