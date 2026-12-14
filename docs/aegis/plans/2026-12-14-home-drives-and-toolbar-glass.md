# 首页驱动器网格与玻璃工具栏插件计划

## Plan Basis

从工作区 `4adfddf` 开始。在本地 MD3 功能分支增加首页每行两张完整卡片、可替换的工具栏样式和依赖窗口材质的独立色卡。沿用现有权限和代码执行边界，不修改正式版或旧预览进程。

## Files

- `crates/aether-gpui/src/views/home.rs`、`ui_test/runner/home.rs`：两列网格、窄窗口纵向访问及三驱动器原生断言。
- `crates/aether-core/src/material_plugins.rs`、`tests/material_plugins.rs`：独立工具栏材质来源和原子启停测试。
- `plugins/materials/toolbar-glass.json`、`views/plugins/materials.rs`、`scripts/build-app.sh`：官方声明式材质、插件目录和 macOS 包内资源。
- `examples/glass-swatches.json`、`views/settings/colors/presets.rs`、`views/settings/search_catalog.rs` 共同验证色卡、搜索和启停。`scripts/build-windows.ps1` 同步打包材质目录。
- `crates/aether-gpui/src/views/chrome/toolbar/{material.rs,actions.rs,view_switcher.rs}`、`toolbar.rs`、`toolbar_layout.rs`：解释插件提供的表面样式，保留工具顺序、尺寸和交互。
- `crates/aether-gpui/src/ui_test/runner/{material_plugins.rs,toolbar_layout.rs}`：安装、禁用、无权限偏好改写的回归，以及浅深主题和窄屏实机视觉验收。
- `DESIGN.md`、插件材质文档、Aegis 索引。

## Compatibility

12 月 15 日补充。`toolbar` 必须携带浅深色、背景与选中层绘制数据。用同一程序导入 `examples/toolbar-ice.json` 证明第三方可以替换玻璃样式。macOS 和 Windows 均从随包材质目录加载。窗口材质全部停用后，外观页和搜索不显示相应设置。所选来源停用时保留用户偏好，隐藏背景透明度及快捷操作。相关回归覆盖 `appearance-color-editor` 与 `plugin-materials`。

插件是纯声明式 JSON，重用原 `MaterialRegistry`、Settings CAS 和启停界面；它与 native/wallpaper provider 分开，不抢占玻璃源。启用 Liquid Glass 现有系统安全策略仍控制原生窗口透明度；辅助功能要求减少透明度／提高对比度时沿用不透明原样。工具栏渐变、描边和选中层表达玻璃表面；实际壁纸折射仍严格依赖现有 wallpaper glass 设置，不谎称本地渐变本身能做 backdrop blur。驱动器磁贴点击、空间值和最近使用能力不变。

## Plan Pressure Test

有架构影响：添加一种独立 material source、官方随包目录、GPUI surface renderer、有效安全回退及首页滚动区域。锁定单一 toolbar source，不碰实际 wallpaper provider，不另造插件执行能力或重叠开关。

## 12 月 15 日扩展验证

<spec-entry category="arch" keywords="plugins,materials,slots,settings" date="2026-12-15" source="docs/research/2026-12-15-deepseek-harness.md；crates/aether-core/src/material_plugins.rs">
沿用 Settings 中的安装记录。窗口材质和工具栏各来源独占，所选窗口来源启用时才有背景预设列表。当前来源先贡献自己的预设，独立 `backgroundPresets` 包按包 ID 排序追加，包内按声明顺序。每项由包 ID 和预设 ID 定位。颜色、透明度、可选的窗口玻璃参数均由包声明。宿主限定可写字段，验证后才响应用户点击。设置界面、搜索、插件状态取同一有效列表。父插件离开即撤下子项，保留独立包的安装状态及用户上次应用的颜色。

先让 Core 测试复现预设无法注册，再验证互斥、重复、非法参数和依赖。用原生安装入口导入独立色卡包，切换父插件、点击预设、重启并卸载，检查搜索与实际 RGBA。打包提供同一份可编辑示例。保留窗口渲染后端和现有 Wasm 运行时，不增加动态代码入口。
</spec-entry>

## Tasks

1. 先加入 Core source 安装／禁用／冲突和 Home 的三卡排列／窄屏可达断言；在当前独立 Cargo 缓存中确认有意义的 RED，保留构建上限 2 jobs。
2. 实现 Home 两列网格及外层纵向滚动。安装 `official.toolbar-glass` JSON，连接官方材质目录、管理视图和资源打包路径；原生 GlassDecision 只读 Native／Wallpaper。
3. 添加共享工具栏玻璃视觉适配；14 个常用按钮、视图切换和双栏入口布局与键盘路由不变。插件禁用或系统不允许透明时无玻璃覆盖。
4. 更新完整设计与插件文档；运行 fmt、Clippy、GPUI 单测，以及独立 `home`、`toolbar-layout`、`plugin-materials` 原生验收。核查浅深主题、短窗口三驱动器、按钮回退和截图。
5. 本地提交，基于隔离启动器打一个不同名称的新 DMG；签名、验证、挂载启动并实看截图。仅移除本轮独立缓存和 DMG 暂存目录，保留预览证据及用户原运行状态。

## Risks

- Home 固定最小区段使 900×600 变成纵向滚动；测试必须实际滚到第三张和最近记录，避免屏内裁切伪装成完整展示。
- 增加 official material source 后，无测试可假定初次安装目录还是两项；升级/重装和启用状态检查须同步。
- 视觉透明度和前景色经过浅深窗口实像验证。减少透明度和高对比模式必须得到未修改的普通工具栏。

## Retirement

停用工具栏包恢复原有表面，窗口来源和偏好保持不变。停用窗口来源撤下对应控件和色卡，释放相关渲染资源。卸载独立色卡只撤回该包的贡献，保留已应用的颜色。旧预览仍由原进程运行，新预览使用独立卷和配置目录。
