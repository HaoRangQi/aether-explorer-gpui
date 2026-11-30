# Agent Note: 标签与窗口使用同一浏览会话转移

Status: implemented

## Problem

原标签栏只能在已存在的窗口之间接收 GPUI drop，拖出没有原生终止事件，空源窗口会补一个收藏标签。跨窗后目录回调仍捕获源 Explorer，普通激活重载又丢失可见列表和分栏监听。关闭源窗口不能等同于取消应用级文件任务。

## Decision

`Explorer/Tab` 保持浏览状态所有权；`Windows` 保持唯一窗口登记，并持有一段活动 `DragSession`。`views/tabs` 用稳定 ID 提取和插入原 Tab，先创建和验证目标，再在主线程内转移。空源窗口只做转移关闭，`AppServices` 的任务 ID 与取消状态保持。

平台 `window_drag` 仅提供本应用活动手势的 local monitor、逻辑屏幕坐标和窗口几何，不持有 Tab，也不装常驻全局输入监控。应用接管标题栏拖动，单页拖出与整窗合并使用同一提交入口；重复终止事件在已消费的会话上无作用。原生实鼠标验收受本机辅助功能权限限制，自动派发检查不替代这项证据。

转移取消旧 loader/watcher 并增加 generation；接收端保留已有内容，激活时恢复所有分栏的目录与监听。`app/directory.rs` 在后台生成替换目录的投影，再原子提交 entries/projection/metadata/selection；筛选改变时使用新条件重算，旧列表的排序工作只能提交到同一个 Arc 快照。

## Alternatives considered

macOS 原生窗口标签可复用系统分离与合并，但单位是 NSWindow，而现有一个 Explorer 持有多 Tab；改用它需要重组状态并替换 Material 标签栏。保留 GPUI 标签栏可直接移动现有会话，代价是需要窄 AppKit 桥接和原生验收。

超时等待“未接收”再拆窗容易写出迟到确认与重复标签，因此使用主线程内的一次转移。按路径重建目标窗口容易实现，但丢失选区、历史和分栏，也会错误合并同路径的独立标签。

在每个渲染消费者对越界索引做跳过可以避免部分崩溃，却仍显示错误行身份；目录提交处保证数据和投影成对，保留后台计算。

## Consequences

浏览状态、平台对象和共享任务各有一个所有者；旧 `TabDrag`/`receive_tab_drop` 与 chrome 内标签实现退休。新的手势协调和平台模块是实现跨窗原生交互的代价。对话框、路径草稿、设置待保存时阻止转移；普通新建仍遵循 enableMultiWindow，显式拆窗不受该偏好限制。

数据格式保持，回退只需旧 bundle；配对数据库快照随本地打包保存。双屏缩放、真实窗口遮挡、后台悬停置前、跨出窗口的原生松手与全屏目标仍需实际系统输入验收。已有自动回归见工作记录 `docs/aegis/work/2026-11-28-tab-window-drag/90-evidence.md`，不得从模块已实现推导这些环境项已通过。

基线同步到 `DESIGN.md`、README 与 F115/F116 覆盖表。与文件视图独立缩放决定职责互补：缩放仍是共享 Settings，移动 Tab 不改写三个比例。
