# Agent Note: 已知目录与标签快速跳转

Status: implemented

## Problem

Rustyfiles把目录、命令和标签作为有边界的跳转入口；Aether已有收藏、最近位置和多窗口标签，却需要用户逐层点击或逐窗寻找。直接做全盘索引会引入新的持久源、扫描成本和过期责任，不符合本阶段的文件工作台边界。

## Decision

新增独立的 Quick Jump 状态与视图模块。`⌘K`和工具栏入口打开Material弹层；候选只在弹层生命周期内从以下事实源派生：

- `Store::favorites()`收藏；
- `Store::recents()`最多500条最近位置；
- `Windows`登记表中的所有已开标签。

收藏和最近位置按无损`Location::stable_key`合并，不做大小写折叠；同名目录用标题、父路径和来源区分。已开标签保持窗口句柄和稳定`tab_id`，同一路径的目录候选合并到标签来源而不另列一次。当前不可达的收藏保留在列表并显示状态；失效最近目录跳过；激活前重新解析窗口和`tab_id`，关闭中的标签不会按旧路径重建。

输入变化只更新本地可见索引；方向键循环选择，Enter导航或激活精确标签，Escape关闭。收藏/最近读取和本地目录检查不持有UI锁；dialog generation阻止迟到任务写入已关闭或重开的弹层。900×600窗口只显示5行，较高窗口显示8行，操作提示和取消按钮始终可见。没有新增schema、依赖、全盘索引或文件执行入口。

Rustyfiles的命令/目录/标签分域搜索经验因此被吸收为Aether已有服务之上的短生命周期投影，而不是复制其平台或历史实现。参考来源为MIT项目固定快照[7bf2a7c2](https://github.com/gelenmedya/rustyfiles/tree/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13)；本实现使用Aether自身代码，未嵌入第三方源码。

## Alternatives considered

- **全盘或多根索引**：取消。需要用户选定根目录、后台构建、过期/取消和新的索引事实源；当前已知位置足以解决高频跳转。
- **只显示路径候选并按路径激活标签**：取消。同一路径可有多个窗口标签，路径无法表达会话身份；使用`tab_id`和窗口登记表才能准确恢复。
- **把不可达项目静默删除**：取消。收藏是用户保存的意图，应保留并解释不可达；最近记录则遵循既有清理语义跳过失效目录。
- **建立通用命令面板**：暂缓。删除、移动和AI仍由现有预检/执行链拥有，快速跳转只负责导航。

## Consequences

用户可在一个键盘路径中抵达已知目录和跨窗口标签，不需要扫描未知磁盘区域。候选构建是有界的，目录去重与标签精确激活均保持原始身份语义。代价是弹层只知道已保存或已打开的位置；新位置必须先正常导航，远程连接不从第二个注册表猜测。

## Testing

`cargo test -p aether-gpui --lib quick_jump --locked`覆盖候选去重、离线收藏和过期最近目录；`cargo test -p aether-gpui --test quick_jump --test ui_state --locked`覆盖匹配、同名路径和循环选择。隔离 visual-test 原生场景覆盖当前/跨窗口精确标签激活、过滤、方向键、Enter、Escape、不可达状态及`900×600`浅深色渲染。完整结果见[快速跳转证据](../../../../evidence/rustyfiles-quick-jump.json)。

## Retirement / revisit trigger

保留收藏、最近和`Windows`/`Tab`作为唯一事实源；不引入第二份历史或命令注册表。只有当用户明确需要子目录/多根搜索且真实遍历成为瓶颈时，才另行设计有界索引、过期标记和迁移；届时应退休本弹层对全盘搜索的非目标，而不是在当前模块中偷偷扩展扫描范围。

## Baseline sync

该决定与`DESIGN.md`的Tab/Pane会话所有权、`docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md`的窗口登记规则及现有Store事实源对齐。`docs/STATUS.md`、Rustyfiles研究报告和接入规格已同步“快速跳转已实施、局部刷新/安全重试/暂存篮仍待后续切片”。
