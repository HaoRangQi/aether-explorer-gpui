# Agent Note: 全局类型查找与独立设置页

Status: implemented

<spec-entry category="arch" keywords="global-types,category-scan,grouped-grid,settings,typography,Home" date="2026-12-03" source="crates/aether-gpui/src/app/categories.rs:8;crates/aether-gpui/src/views/settings/appearance.rs:4;crates/aether-gpui/src/state/mod.rs:49">

## Problem

用户需要比文件扩展名更实用的分类，并要求设置页恢复层叠卡片、统一圆角与清楚导航。查询与流式加载共用文件投影，分类若自行过滤会造成计数、自身选择和迟到结果不一致。

## Decision

`state/categories.rs` 拥有 5 个父组 18 个子类、文件标签和符号图标的唯一映射。2026-12-03 按用户要求将“当前范围 · 类型”替换为“类型”：点击父组会自动展开，并从文件系统根目录后台递归查找；结果按所在目录分组，列表与网格都保留目录边界。Pane 持有类型范围、取消令牌、扫描进度和投影，随标签窗口转移保留；导航退出、停止及刷新沿用同一 generation 生命周期。扫描不跟随符号链接，以目录身份避免挂载别名重复，尊重隐藏文件设置，无法访问的位置显式计数。已扫描数量只表示当前进度。

`app/categories.rs` 负责受限通道的分批交付，`state/categories/scan.rs` 负责后台枚举，分类不建立独立持久索引。ProjectionMetadata 将筛选纳入迟到结果校验；同 generation 流式输入 Arc 变化时拒绝旧索引并重试当前快照。键盘导航借用 RevealFocus 揭示滚动外的分类；分组网格的短目录标题、卡片、键盘移动、框选和缩放共用 `GridLayout` 几何，标题不冒充文件条目。目录标题优先显示末级名称，父路径作为可省略的辅助文字，完整路径通过悬停提示查看。媒体卡与普通目录中的 Grid 使用相同实现，双栏每侧独立计算可用宽度。

权限失败在当前文件区提供选择目录、系统授权和返回重试入口；真实目录访问结果决定是否恢复。分类与权限状态保留部分结果含义，不要求先授予完整磁盘权限才能打开应用。颜色标签同时驱动 Material／系统标签菜单和目录图标，多个标签按稳定的七色优先级取色。

设置沿用原有键值和事件：单 210dp 导航、filled 返回文件、1280dp 限宽正文。外观大类使用独立标题和 tonal 表面，22dp 圆角、16dp 内边距、20dp 组间隔；组内数值控件宽窗三列、窄窗两列，字体选择固定三列。15 项高级颜色同时只展开当前编辑项。导航图标统一包裹底形，滚动视口保留选中胶囊的阴影空间。文件主侧栏不与设置导航重复。

首轮 2026-12-03 MD3 修订以外观和文件行为为样例，普通开关采用 24dp 外轮廓连续行，设置主题预览置顶。当前设置主题预览仍只读活动 Pane 已加载投影及现有缩略图缓存，不生成图片、不改变选区；它与会请求后台媒体的文件信息预览职责不同。分类过渡使用窗口局部 Material token 状态，连续改选沿用进度，只挂载当前表单。设置、输入草稿、持久化与文件状态沿用原 owner 和保存链。首轮的范围及证据保留在[MD3 计划](../../../plans/2026-12-03-md3-settings.md)。

同日控件修订替换常驻文本输入：13 项数值共用 `settings/numeric.rs` 的 MaterialSlider；`settings/colors.rs` 以 ColorPickerState 和 HSL 滑块承接强调色及 15 项覆盖；字体、首页和本地壁纸使用选择器。控件持有窗口局部交互值，拖动不写设置，Release 才调用原 `set_setting`，键盘与辅助技术使用同一提交事件。非交互状态按 Settings 同步，保留导入、重载、外部入口和原数值范围。历史清理继续由已有设置副作用触发，不随每次 MouseMove 执行。

后续追加字号 12–20px 与字重 300–700 滑块，两者经主题 token 实际影响组件、文件主值及行高，复位使用同一链路。文件行为设置新增 8 列的显示／顺序、默认勾选框和永久删除开关，名称列可移动但不可隐藏；原数值的保存语义不变。永久删除默认关闭，启用后仍单独确认冻结对象，普通 Enter 不执行删除；历史和迁移归[永久删除决定](2026-12-03-permanent-delete-history.md)维护。

默认首页为 `aether://home`，依次展示单行七色标签、驱动器和最近文件／目录；保留显式目录与收藏偏好。最近使用沿用 Store 记录，勾选、移除所选和清空只修改最近记录，保留文件、收藏及标签。文件信息面板按比例贴合内容宽度，长图顶部裁切并可点击打开 Quick Look；紧凑键值行承载可复制名称、路径、大小和日期。这些交互继续读取活动 Pane。

真正的文字内容通过 `Dialog::Preference` 编辑，`settings/text_edit.rs` 持有视图与提交验证，输入沿用现有 `form` 和 Dialog 生命周期。取消不写配置；配色默认给出可用名称，同名更新保留 ID；编辑既有禁用脚本保留禁用状态，待审核脚本经保存后启用。删除旧 `setting_inputs`／`setting_subscriptions` 与 Enter 保存 helper，避免新旧输入状态并存。设置底布统一 surface-container，连续行和分组使用 surface-container-lowest。首轮控件的检查与截图见[控件验收](../../../../evidence/settings-controls.md)。普通重命名与新建文件则共用名称操作的预检／任务路径，Enter 和主按钮直接执行，冲突与失败保留实际反馈。

新窗口默认展开个人收藏、设备、远程访问，收起类型、位置、标签；手动展开继续保留在当前窗口。主题同步与默认初态的修复见[侧栏与主题一致性](../bug-fix/2026-11-30-sidebar-theme-coherence.md)。

## Alternatives considered

早期选择当前位置筛选以避免隐含全盘扫描；2026-12-03 用户明确要求从根目录查找后，改为可停止的按需枚举，显示权限与进度，避免引入持久索引。把筛选保存在 Tab 会使 Miller 各列互相污染，因此仍由 Pane 持有。为设置新建第二套 draft 状态会丢失既有保存与选择流程，本轮保留实际状态与控件。

## Consequences

分类 taxonomy 和表现层各有明确 owner，本决定不增加持久索引或数据库表。根目录查找的完整性受权限和扫描状态限制，部分／停止状态不会显示为全部完成。2026-11-29 当前位置版本的分类 7 项测试与 category-settings 8 项原生场景仍属于历史证据；2026-12-03 首轮设置控件的通过记录也保留原候选身份。

全局扫描、分组网格、字号字重、多列设置及导航留白由 `global-types` 和 `settings-density` 验证；`home`、`grid-media`、`preview`、`native-experience` 与 `dialog-history` 分别覆盖新增消费路径。`round4` 的 `dialog-history` 13 项通过；修订后的 `round5` 已通过 `global-types` 6 项、`home` 6 项、`grid-media` 6 项、`settings-density` 7 项和 `settings-controls` 8 项。新分组及默认／大字号工具栏三张画面已查看。`round8 preview` 6 项全部通过，覆盖全宽自然比例顶裁、两种 Quick Look 入口、完整复制、真实滚动、20px／700 及滚动后关闭；大字号和窄窗深色长图画面已查看接受。Mac 解锁后，`round9 native-experience` 9 项全部通过，完成真实窗口激活／失焦及权限完整场景。报告和截图见[本轮工作台验收](../../../../evidence/ui-feedback.md)。

## Baseline sync

`DESIGN.md` 与 `docs/STATUS.md` 已同步当前范围、生命周期、视觉层次和各轮验收边界。三种视图缩放保留原比例合同；双栏与展示方式的独立归属由[双栏决定](2026-12-03-dual-pane.md)维护。返回文件保留原目录和视图，标签转移保留 Pane 的分类范围，原生 picker 异步合同保持。当前 schema v3 属于删除历史迁移，不为设置或分类另建 owner。

</spec-entry>
