# Agent Note: 标签与窗口使用同一浏览会话转移

Status: implemented

## Problem

原标签栏只能在已存在的窗口之间接收 GPUI drop，拖出没有原生终止事件，空源窗口会补一个收藏标签。跨窗后目录回调仍捕获源 Explorer，普通激活重载又丢失可见列表和分栏监听。关闭源窗口不能等同于取消应用级文件任务。

## Decision

`Explorer/Tab` 保持浏览状态所有权；`Windows` 保持唯一窗口登记，并持有一段活动 `DragSession`。`views/tabs` 用稳定 ID 提取和插入原 Tab，先创建和验证目标，再在主线程内转移。空源窗口只做转移关闭，`AppServices` 的任务 ID 与取消状态保持。

`strip`在起拖处确定单页或整组意图：48dp高的标签整格包含34dp卡片上下留白，只产生该页ID；品牌区与明确空白抓手才产生整组ID。顶部整行不接管标签边缘的冒泡事件，避免两窗多标签时误合并全部页面。转移层按已确定的ID消费，不按标签数量反推意图。

平台 `window_drag` 仅提供本应用活动手势的 local monitor、逻辑屏幕坐标和窗口几何，不持有 Tab，也不装常驻全局输入监控。 `gestures::sample`以真实标签栏几何和可接收状态分类落点；整窗在其他窗口非标签区松手是普通移动，不能复用单标签的无效落点取消。非标签区仍阻挡命中更底层窗口，单标签落在本应用内容区仍不隐式拆窗。应用接管标题栏拖动，单页拖出与整窗合并使用同一提交入口；重复终止事件在已消费的会话上无作用。原生实鼠标验收受本机辅助功能权限限制，自动派发检查不替代这项证据。

转移取消旧 loader/watcher 并增加 generation；接收端保留已有内容，激活时恢复所有分栏的目录与监听。`app/directory.rs` 在后台生成替换目录的投影，再原子提交 entries/projection/metadata/selection；筛选改变时使用新条件重算，旧列表的排序工作只能提交到同一个 Arc 快照。

## Alternatives considered

macOS 原生窗口标签可复用系统分离与合并，但单位是 NSWindow，而现有一个 Explorer 持有多 Tab；改用它需要重组状态并替换 Material 标签栏。保留 GPUI 标签栏可直接移动现有会话，代价是需要窄 AppKit 桥接和原生验收。

超时等待“未接收”再拆窗容易写出迟到确认与重复标签，因此使用主线程内的一次转移。按路径重建目标窗口容易实现，但丢失选区、历史和分栏，也会错误合并同路径的独立标签。

在每个渲染消费者对越界索引做跳过可以避免部分崩溃，却仍显示错误行身份；目录提交处保证数据和投影成对，保留后台计算。

垂直标签采用独立左栏，而不混入目录收藏侧栏：前者保持标签与目录的不同导航职责，也能在隐藏收藏侧栏时使用。横竖布局共享 Tab 和当前布局唯一的 ScrollHandle，避免两个同时绘制的元素相互覆盖滚动轴。分组成员直接由 Tab 引用派生，优于另一份成员列表或打开会话数据库，保留现有进程内生命周期和原 Tab 转移合同。

## Consequences

浏览状态、平台对象和共享任务各有一个所有者；旧 `TabDrag`/`receive_tab_drop` 与 chrome 内标签实现退休。新的手势协调和平台模块是实现跨窗原生交互的代价。对话框、路径草稿、设置待保存时阻止转移；普通新建仍遵循 enableMultiWindow，显式拆窗不受该偏好限制。

数据格式保持，回退只需旧 bundle；配对数据库快照随本地打包保存。双屏缩放、真实窗口遮挡、后台悬停置前、跨出窗口的原生松手与全屏目标仍需实际系统输入验收。已有自动回归见工作记录 `docs/aegis/work/2026-11-28-tab-window-drag/90-evidence.md`，不得从模块已实现推导这些环境项已通过。

基线同步到 `DESIGN.md`、README 与 F115/F116 覆盖表。与文件视图独立缩放决定职责互补：缩放仍是共享 Settings，移动 Tab 不改写三个比例。

<spec-entry category="arch" keywords="tabs,vertical,groups,transfer,closed-tabs" date="2026-12-11" source="主人追加垂直标签与分组；state/tab_groups.rs；views/tabs/{item,vertical,groups,transfer,gestures}.rs；vertical-tabs真实场景">

## 垂直标签与一层分组修订

水平与垂直布局共用原 Tab；`verticalTabs`／`verticalTabsCollapsed` 是 Settings 的布尔布局偏好，默认 false，`verticalTabsWidth` 是 120—300 dp、默认 180 dp 的数值布局偏好，三者参与既有导出、导入和工作台白名单。垂直栏按此设置展开，收起 88 dp 并保留目录名和组名首字；悬停显示完整名称，顶部仍保留品牌抓手、新建和菜单；目录侧栏与标签栏独立。单标签卡片从 strip 提取到 `tabs/item.rs`，点击、关闭、文件drop与玻璃前景走同一实现，旧重复绘制路径退役。

Tab 的 `group` 引用轻量 `Rc<RefCell<TabGroup>>`，组只有稳定 ID、名称与颜色，没有第二份成员列表、目录快照或任务。`state/tab_groups.rs` 由实际 Tab 顺序生成组头／成员投影，并在归组或批次插入后规范连续成员，保持活动 Tab 身份。当前进程跨窗转移、部分成员分离和 ClosedTab 轻量恢复保留同一组引用；同名不同身份的组不隐式合并。组头折叠集合只属于当前窗口，不随组在其他窗强制折叠；激活成员自动展开。组名 1–80 字符，无控制字符，解散只移除当前窗成员关系，不删除文件或记录为关闭。

当前布局只有一个标签滚动元素绑定 TabUi 的 ScrollHandle；垂直模式的顶栏保留新建与菜单，但不再追踪横向标签滚动。切换布局由 render_tabs 的 prepare_layout 统一清除旧轴几何和偏移，覆盖顶栏、设置与工作台入口。任意弹窗取消后，Files 返回文件列表焦点，其他页面返回持续存在的 workspace 焦点，避免 Home／Settings 聚焦未渲染的文件列表而失去标签快捷键。

垂直行记录对应原 Tab 的 before／after 插入边界和明确目标组，不能把可见行序号当原数组下标。拖动单标签可明确移入／移出组；组头先确定 `group_drag` 意图，整组含一页时也保留原组。水平 At 插入仍按原合同保持组归属；跨窗同样先验证目标后提取原会话。边缘滚动按栏方向计算，文件drop继续沿原 FileDrag。编辑菜单与 MaterialDialog 复用原取消、输入和任务／草稿保护；Ctrl+Tab／Ctrl+Shift+Tab 在 `Explorer && !Input` 上下文激活真实 Tab 顺序，重绑快捷键后仍排除搜索、路径及设置文本输入。组名称 Enter 沿既有 name 输入提交，非法名称保留编辑错误，Escape 取消；不新增键盘或弹窗状态 owner。`tab-keyboard` 4 项、`tab-group-enter` 2 项和 keymap 回归覆盖这些合同。

分组和打开标签继续当前进程会话；布局偏好跨重启，组成员不写入普通 Settings 或数据库。若以后要求跨重启恢复整个打开会话，应另行定义会话持久化，并复用当前轻量关闭快照，不能保存空组标题来冒充恢复。原最近关闭记录49项及新fresh Tab/Pane ID合同保持。

实际 `vertical-tabs` 场景验证横竖切换、编辑取消与非法名、组名/颜色、折叠/键盘、单成员与整组/跨组拖动、Escape取消、关闭恢复、组内新建、220／56dp、浅深窄窗以及整组拆窗／并回。原标签窗口场景补正 Home 夹具后继续覆盖原消费者；编译/原生事件派发与外部鼠标/全屏/跨屏系统输入边界分别报告。此修订无新依赖、没有第二浏览模型；DESIGN、README、指南和四语言同步。

</spec-entry>
