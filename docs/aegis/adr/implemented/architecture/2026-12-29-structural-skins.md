# Agent Note: 皮肤拥有结构合同，主题拥有颜色

Status: implemented

<spec-entry category="arch" keywords="skins,shell,theme,ownership,compatibility" date="2026-12-29" source="用户最新皮肤定义与实施授权；docs/aegis/plans/2026-12-29-structural-skins.md；crates/aether-core/src/skin_plugins.rs；crates/aether-gpui/src/views/shell.rs">

## 问题与决定

首轮皮肤只有样式与左侧槽位组合，保留全宽顶栏，不能还原暮岚的完整结构；同时皮肤覆盖主题，导致颜色选项对用户看起来失效。

新增两种显式 Shell 合同：`classic` 保留原版，`sidebar` 提供全高左栏和独立右侧两行工具区。旧 JSON 省略 `layout.shell` 时默认为 classic；未知值拒绝。原版与暮岚为产品的两套，任意第三方 ID 仍可选择合同。`views/shell.rs` 只组合已有组件，不复制 root 事件或 Explorer。文件、选区、标签、任务和拖动仍由原 owner 管理。

`skinPlugins.followTheme` 只存颜色优先级。用户显式选主题或调颜色后为 true，工作区使用既有主题绑定与手调色；静态山景上的品牌字和菜单图标保留作者的 navigation 前景色，避免主题换色破坏固定图形的对比度。山景隐藏后品牌跟随主题。2026-12-31 修订：切换到不同皮肤或恢复皮肤默认色时改回 false，不删除主题数据。重复选择、更新和重启保留优先级，应用外观方案则还原方案中的优先级。sidebar 固定竖标签，不改写 classic 的方向／宽度偏好，也不显示可点但无效的方向开关。

目录树只保存展开、取消令牌和展示快照，复用 Core 文件扫描、FileEntry 与 ObjectIdentity；后台读取，拒绝过期代际和对象替换。进入标签等非本地集合时保留上次本地根及展开状态，首次无根才用个人目录。折叠取消后代；刷新、隐藏项变化与失败重试重新读取。目录树导航不复制文件选区或执行逻辑。

暮岚导航提供目录／设备／标签三个直接入口，更多菜单提供其余原分组。SidebarState 只持有当前分组和菜单开关；`sidebar/sections.rs` 统一滚动、选中指示和标签加载状态，继续调用原 catalog、projection 与 activate_sidebar，保留侧栏插件排序和隐藏规则。搜索框由已有焦点和 query 派生展开；关闭和 Esc 清除筛选并退出，不额外保存查询或展开状态。竖标签仅在 sidebar 合同中增加横向留白。

## 取舍与兼容

- 自由布局树会引入组件生命周期、焦点和行为权限的新接口，超出两套明确结构需要；选两个稳定合同。
- 按暮岚的包 ID 硬编码最直接，但使外部包无法复用结构；选协议字段分派。
- 为每套皮肤复制主题会产生第二个颜色 owner；只存优先级，实际颜色继续走现有主题。
- classic 作为持续产品能力保留，不是过渡 fallback；旧 stack／navigation 只在 classic 中控制组合。旧简约包移为测试夹具，已安装用户包不做自动删除或改名。

## 基线同步与证据

当前事实同步到 `DESIGN.md`“界面皮肤”、`docs/STATUS.md` 与 `docs/plugins/skin-plugins.md`。原有平台和文件权限 owner 不变。验收及实际缺口见 `docs/aegis/work/2026-12-29-skin-plugins/90-evidence.md`。

最新的完整导航、按需搜索、真实点击时序和双栏高亮验收见 `docs/aegis/plans/2026-12-29-mulan-usability.md`；统一 root 的鼠标侧键输入复用既有 Browser 历史，证据见 `docs/aegis/plans/2026-12-29-mouse-history.md`。

协议和 Appearance 反例已确认旧实现失败，再修复通过。完整原生结构反例也确认旧实现缺少全高 Shell。所有自动 GUI 验收仅独立隐藏内屏，Windows 仍暂缓。

## 2026-12-30 增补：由皮肤排版真实数据项

P4 已提供通用工作区组件树。在此基础上，P5.1 增加可选 `templates.tab`、`templates.listName`、`templates.grid`，原版显式声明，外部 JSON 走同一绘制器。字段来自真实标签和 FileEntry，模板只处理布局与条件展示。选择受限字段而非任意渲染脚本，是为了沿用原有文件身份、权限、虚拟化、关闭与拖放流程，不给每套皮肤复制业务 owner。

文件项外框、命中和无障碍继续由宿主提供；启用网格勾选时，内容区避让固定控件。未声明模板的旧文件视图仍在使用，须保留，待 P5.4 覆盖完整文件视图且有旧包迁移证据再删除。P5.5 负责全窗口原版 JSON 迁移和旧 Shell 分支退休；本切片没有完成通用集合节点或完整画布。

源码与安装合同见 `crates/aether-skin/src/templates.rs`、`crates/aether-gpui/src/views/skin_templates.rs`、`examples/skins/items.json`。当前基线已同步到 `DESIGN.md`、`docs/STATUS.md` 和皮肤指南；验证与尚未覆盖的边界见 `docs/aegis/work/2026-12-30-skin-item-templates/90-evidence.md`。

## 2026-12-30 增补：只读导航集合

P5.2 的 `repeat/source/template` 首先开放收藏、设备和标签投影。模板共用数据项行列绘制，只允许 `title/icon` 与选择条件；集合来源由显式枚举决定，不接受路径、脚本或重写点击。横竖集合由皮肤选择，逐项业务仍通过原 SidebarRow/MaterialButton 和激活入口执行。

直接调用预绘侧栏无法让作者自定每项；复制导航数据/点击逻辑则形成第二个 owner。本实现从 `sidebar_groups` 读取既有设置投影，保留原标签异步读取与空/错反馈，仅添加集合滚动状态。为复用原有稳定身份，同棵 UI 的 source 唯一，且不与 sidebar 槽位同时出现。比重复生成新身份更易维护，也保留窗口标签/文件容器后续迁移空间。

旧槽位和旧数据项模板仍有消费者，本轮不删除。源码见 `aether-skin/src/collections.rs` 与 `chrome/sidebar/collections.rs`；指南和 DESIGN/STATUS 同步，证据见 `docs/aegis/work/2026-12-30-skin-navigation-collections/90-evidence.md`。

## 2026-12-30 增补：完整画布与单一解释器

P5 将前述“五种 Shell 作为持续绘制能力”的决定收敛为兼容输入合同。原版显式声明完整 `ui.canvas` 和全部文件视图模板。旧 `shell/composition`、非画布树通过 `aether-skin::compatibility` 纯投影为相同 Ui；`views/shell.rs` 只保留消息生命周期包装，Composition 不再绘制。窗口、选择器缩略图、外部包共用 Canvas，不按包 ID 选择渲染器。

选择受限的 Flex/Grid/Stack、样式/组件复用、SVG/文字、滚动、局部布尔事件和面板 resize，而非脚本环境。新画布有独立 256 节点/16 层预算，旧 64 节点/8 层限制不放宽。局部状态、滚动和尺寸只归运行时，换包/换定义重置；目录、选区、历史、查询、权限、文件执行和任务中心仍只有原 owner。

`repeat` 现覆盖六类导航、目录树、标签、历史、文件和任务；只读绑定进入现有稳定身份容器。文件 `views` 覆盖行/表头/列/树/Miller/详情/空载错与 metrics，原容器保留虚拟化、排序/列宽、勾选、拖放和异步。旧文件项专用绘制删除，缺省也消费 default.json 模板，不新增永久 fallback 渲染器。

另一条路线是继续为每种风格扩展 Shell：改动较少，但无法由 JSON 实现新结构，且每种结构重复修复焦点、缩略图和行为。完全复制浏览器控件会转移业务身份和状态。选单一解释器加受限语义叶子，允许作者从空白画布构造外观，同时复用原执行边界。

旧 JSON 数据入口保留至明确的未来协议迁移，不是待删除的重复绘制器。全窗口验证使用编译后只改 ID/名称的原版副本，比较明暗、宽窄、标签方向几何并执行真实操作；Arc/访达/资源管理器式样包由同一二进制安装。当前源码、验收证据和兼容边界以 `docs/aegis/work/2026-12-30-skin-runtime-completion/` 为准。DESIGN、STATUS、作者指南和插件索引同步本决定。

</spec-entry>

<spec-entry category="arch" keywords="skins,canvas,material,glass,compatibility" date="2026-12-31" source="crates/aether-skin/src/canvas.rs；crates/aether-gpui/src/views/glass/integration/component.rs；crates/aether-gpui/src/ui_test/runner/finder_material.rs">

## 材质由元素声明，资源由窗口管理

为侧栏、工具栏等区域逐个增加单例槽，无法表达两个浮动面板或重新组合的控件。改由 `element.style.material` 声明 `solid/surface/glass/controlGlass`，内联优先于样式类。原背景槽只作为兼容入口。真实文件与按钮仍归原容器，材质不接收事件。重复项模板和交互态不能分配材质。

按展开路径区分实例，布局阶段记录实际边界、裁剪和圆角，在组件自身层级合成。自绘透镜共用窗口已有调度器、壁纸缓存和整组采样上限；小控件按次数和设备像素限制同帧 GPU 采样。用户选择与系统可读性策略优先，皮肤不能访问源图。接入示例见 `examples/skins/finder-classic.json` 与 `examples/skins/lagoon.json`，边界见皮肤作者指南。

</spec-entry>
