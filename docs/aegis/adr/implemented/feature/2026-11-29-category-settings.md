# Agent Note: 当前范围类型筛选与独立设置页

Status: implemented

## Problem
用户需要比文件扩展名更实用的分类，并要求设置页恢复层叠卡片、统一圆角与清楚导航。查询与流式加载共用文件投影，分类若自行过滤会造成计数、自身选择和迟到结果不一致。

## Decision
`state/categories.rs`拥有5个父组18个子类、文件标签和符号图标的唯一映射。分类按当前位置已加载条目计数，搜索与类型只决定可见投影。筛选属于Pane，随标签窗口转移保留，进入新位置清空，刷新保留。ProjectionMetadata把筛选纳入迟到结果校验；同generation流式输入Arc变化时拒绝旧索引并重试当前快照。键盘导航借用RevealFocus揭示滚动外的分类。

设置保留原有键值与事件，只替换presentation：单210dp导航、返回文件、920dp正文、24/14/12dp分组/控件行/输入圆角；外观信息按使用频率排列，高级颜色按需展开。文件主侧栏不与设置导航重复。

2026-12-03 表现层修订：外观和文件行为作为首轮 MD3 样例，主题预览置顶，普通开关采用 24dp 外轮廓的连续行，组标题移到表面之外，其他设置暂沿用原结构。预览只读活动 Pane 已加载投影和现有主题。分类过渡使用窗口局部 Material token 状态；连续改选沿用进度，只挂载当前表单。设置、输入草稿、持久化与文件状态仍归原 owner，不创建配置副本或第二套保存链。具体布局与动效约定同步至 `DESIGN.md`，验证入口见[首轮计划](../../../plans/2026-12-03-md3-settings.md)。

同日控件修订替换常驻文本输入：13 项数值共用 `settings/numeric.rs` 的 MaterialSlider；`settings/colors.rs` 以 ColorPickerState 和 HSL 滑块承接强调色及 15 项覆盖；字体、首页和本地壁纸使用选择器。控件持有窗口局部交互值，拖动不写设置，Release 才调用原 `set_setting`，键盘与辅助技术使用同一提交事件。非交互状态按 Settings 同步，保留导入、重载、外部入口和原数值范围。历史清理继续由已有设置副作用触发，不随每次 MouseMove 执行。

真正的文字内容通过 `Dialog::Preference` 编辑，`settings/text_edit.rs` 持有视图与提交验证，输入沿用现有 `form` 和 Dialog 生命周期。取消不写配置；配色默认给出可用名称，同名更新保留 ID；编辑既有禁用脚本保留禁用状态，待审核脚本经保存后启用。删除旧 `setting_inputs`／`setting_subscriptions` 与 Enter 保存 helper，避免新旧输入状态并存。设置底布统一 surface-container，连续行和分组使用 surface-container-lowest。当前检查与截图见[控件验收](../../../../evidence/settings-controls.md)。

新窗口默认展开个人收藏、设备、远程访问，收起类型、位置、标签；手动展开继续保留在当前窗口。主题同步与默认初态的修复见[侧栏与主题一致性](../bug-fix/2026-11-30-sidebar-theme-coherence.md)。

## Alternatives considered
全盘分类更像智能目录，能跨位置查找，但需要独立索引、权限与范围约定，本轮采用当前范围真实数据。把筛选保存在Tab可少一个字段，但Miller各列会互相污染，因此下沉Pane。为设置新建第二套draft状态可以隔离页面，却会丢失既有保存与选择流程，本轮保留实际状态与控件。

## Consequences
新增taxonomy和presentation owner，删除旧kind_label/icon_name的扩展名判断；无数据库schema变更。计数反映已加载范围，不能解释为全盘或递归总数。分类7项测试、category-settings原生8场景覆盖搜索交集、稳定计数、stream竞态、刷新/导航和窄侧栏焦点。设置截图覆盖深浅色、900/1200宽度与现有三个主要页面，52键/23动作保留。

## Baseline sync
`DESIGN.md`同步当前owner、范围、生命周期和视觉层次。检索现有ADR：三模式缩放只部分重叠（控件位置改变，比例契约保留）；标签窗口转移的Pane状态所有权继续复用；原生picker异步契约保持。不新增重复设置owner。

首轮 MD3 修订更新同一约定及 `DESIGN.md`，不另建相同设置 owner 的 ADR；双栏基线下预览跟随活动 Pane，返回文件保留原目录和视图。后续工作台与其余设置的视觉优化仍是独立轮次。
