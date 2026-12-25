# Agent Note: 应用壁纸玻璃与源研究保全

Status: implemented

<spec-entry category="arch" keywords="liquid-glass,wallpaper,platform,archive,ownership" date="2026-12-05" source="用户选择性吸收 lgp 与保全研究要求；crates/aether-gpui/src/views/glass；docs/research/liquid-glass/archive/inventory.json">

## 问题

研究分支 `lgp` 同时包含可移植的壁纸光学算法、macOS 窗口改造和实验记录。目标是让共享 UI 使用应用内壁纸折射，保留现有平台边界，并让未接入的研究在删除源分支后仍能恢复。

## 决定

共享 UI 的每个窗口只有一个 `GlassState`，统一负责 latest-only 调度、CPU 账本、当前及退休纹理组。后台 `Work` 负责受限 PNG 解码、同源背景合成、折射计算和前景对比度扫描；UI 线程只创建、绘制和撤下 `TextureGroup`。整组成功后才展示，过期几何立即使用原 Material 底。每窗 CPU 预算为 128 MiB，后台软截止为 250 ms，最多一个运行任务和一个最新待办。

2026-12-15 起，位移与高光由[API 0.3 独立组件](2026-12-15-behavior-components.md)提供；`Work` 保留受限解码、网格插值、壁纸采样、合成与对比度检查。缺少有效会话时生产路径停止形变，不执行测试用透镜参考模型。原调度、窗口和纹理 owner 及预算不变。

壁纸只来自应用已有的受限缓存 PNG，不抓取桌面或 GPUI 前景。三个槽为侧边栏、中部面板和活动标签；中部在有效面板不透明度小于 100% 时覆盖整个文件面板，否则只绘制工具栏。`Settings` 是来源、范围和不透明度的唯一持久状态；原生模式的 `transparency` 继续保持 100 表示不透明，0 不额外着色；壁纸模式将其作为底色上限，实际强度随模糊度增加。macOS 缺省来源为 native，Windows 为 wallpaper，功能默认关闭。系统减少透明度或高对比度优先于用户开关。

系统句柄、偏好和原生材质仍通过 `aether-platform`；保留当前 `WindowEffects` owner，不将源分支 AppKit 重写覆盖到生产。macOS 使用 Clear 样式，去掉 Regular 的固定底色；Windows 通过 SPI 读取偏好且失败时保守回退。Windows native 明确 unsupported，Acrylic 不算原生 Liquid Glass。后台 CPU 光学在未优化 debug 超过预算后，应用包的 dev profile 使用 opt-level=2；不提高截止或改变预算。

用户后续要求精确控制透明度：高级颜色保存为兼容的 #RRGGBBAA，原 #RRGGBB 继续有效；强调色仍为不透明 seed。透明度只附着在原颜色字段，配色、恢复和导出不另建状态。原来自动提高底色以满足 4.5 对比度会覆盖用户的 0% 设置，现通过 `liquidGlassAutoContrast` 显式启用，默认关闭；启用时保留原对比度搜索与失败回退。文件底色只绘制一次，避免多层 alpha 叠加变灰。这是在准确遵守用户颜色与自动可读性之间的明确选择，系统辅助功能仍优先。

源 `28126b5` 相对 `f3848ef` 的 108 项差异全部[登记去向](../../../../research/liquid-glass/archive/inventory.json)，63 个研究附件按原路径逐字节保留。7 个原始提交及未接入生产的实现保存在本仓库的[增量 Git bundle](../../../../research/liquid-glass/archive/README.md)；共同基线在当前分支祖先中保留。

## 备选方案

- 整体合并可原样带入研究实现，但当时的 Windows 分支已有平台门面、UTF-16 路径和审查修复，直接移入另一套窗口管理会与之冲突。
- 修改渲染器或抓取桌面能访问更多背景，但壁纸来自现有 PNG 缓存，不值得为此增加捕获权限或长期维护渲染器分支。后续[工具栏同帧折射](2026-12-17-toolbar-backdrop.md)采样的是应用 Scene，不改变壁纸流程。

## 后果与边界

停用、隐藏、失败后撤下纹理及图像预留；存活窗口保留固定 64 KiB 状态开销，关闭时全部归零。[移植验收](../../../../evidence/windows-liquid-glass.md)记录了 macOS 宿主的 GPUI 场景及 Windows 交叉构建；[独立恢复](../../../../evidence/windows-liquid-glass/archive-check.json)从仅有共同基线的临时仓库恢复了 7 个提交，核对了 108 项差异和 63 个原始附件。

基线已同步至 [DESIGN](../../../../../DESIGN.md)，现有[平台隔离决定](2026-12-05-windows-platform-isolation.md)继续有效。旧壁纸叠加在壁纸玻璃模式下互斥，未创建第二个壁纸源、设置 owner 或文件操作引擎。历史原生 owner 仅存于归档；将来若替换生产 owner，应同时移除旧实现并重跑原生可见性、输入与恢复验收。Windows 桌面、多屏 DPI 和 GPU 生命周期仍需目标机器实测。

</spec-entry>

<spec-entry category="arch" keywords="wallpaper,toggle,settings,compatibility" date="2026-12-07" source="用户壁纸独立开关要求；crates/aether-core/src/settings.rs；crates/aether-gpui/src/views/appearance.rs::load_wallpaper">
Settings 的 `wallpaperEnabled` 默认 true，旧 profile、设置导入与旧工作台继续显示原壁纸。关闭只撤销运行时 source 和壁纸折射、递增已有 generation 丢弃过期完成结果；`wallpaperUrl`、`wallpaperBlur`、材质插件及玻璃参数保持。重新开启复用已有图片缓存，关闭期间选择图片不隐式开启。原生玻璃不受此开关约束。开关沿既有 Settings CAS、工作台安全字段及窗口广播保存；没有第二份图片地址或启用状态。相比清空 URL 再备份，独立布尔值避免破坏图片引用与撤回语义，SQLite schema 不变。
</spec-entry>

<spec-entry category="arch" keywords="wallpaper,panel,opacity,glass" date="2026-12-07" source="用户文件区壁纸截图；crates/aether-gpui/src/views/appearance.rs::panel_background；docs/aegis/plans/2026-12-07-wallpaper-file-panel.md">
默认文件底色曾完全覆盖普通壁纸，壁纸玻璃的全局不透明度也未传入文件区。现由原 `panel_background` 解析运行时有效颜色：已加载普通壁纸且无显式面板色时 alpha 为 0；显式六位／八位颜色继续优先，原生玻璃、无壁纸及系统辅助功能保持原合同。Glass Palette、中部槽几何、阅读区与行底色消费同一有效 alpha，不写入派生设置、不增加背景层或调度器。

用户追加要求模糊 0 无默认主题底色。根背景图像强度改为 `1 − 0.82 × blur/100`，普通图片与现有 BackdropSpec 共用；强度参与现有请求和缓存相等判断。壁纸玻璃默认表面 alpha 为 `surfaceOpacity/100 × blur/100`，表面不透明度作为上限；显式颜色 alpha 独立，自动对比度显式选项和系统偏好仍优先。2048 缓存与 1× 折射限制保留，操作指南同步公式和使用顺序。
</spec-entry>
