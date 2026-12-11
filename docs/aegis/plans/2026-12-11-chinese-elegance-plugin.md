# 国风雅色独立配色插件

<spec-entry category="arch" keywords="themes,three-colors,chinese-elegance,bundled-catalog" date="2026-12-11" source="用户追加新配色插件与10组三色参考图；plugins/themes/chinese-colors.json；crates/aether-core/src/theme_plugins/colors.rs；crates/aether-gpui/src/views/plugins/themes.rs">
目的：把用户参考图从左到右、从上到下的 10 组三色作为独立“国风雅色”插件，沿原主题安装、启停、显式选择、保存／恢复入口使用。原中国色包的内容、版本、选择及用户偏好继续有效。

方案：`plugins/themes/chinese-elegance.json`，schema 1、版本 1.1.0、ID `official.chinese-elegance`。按用户对 build 56 的纠正，明暗模式都以每组第一色作为全部常驻背景，另两色只用于选中、控件、图标和强调；不派生新的明度、混色或色相。正文优先使用有对比度的原色，必要时使用纯黑或纯白。参考图截图会受颜色管理与缩放影响，色样以印刷色号为准，RGB 与 HEX 冲突处按 RGB 对应值解释。原始图片仅存私有恢复集，不分发图片。

归属：`ThemeColors` 将固定 5 个色样放宽为有界 3—5 个，原五色包及 JSON round-trip 兼容，拒绝少于 3 或多于 5 个。`PluginWorkbench.available_themes` 取代单包字段，后台 catalog、官方列表与批量安装共用 Vec；不加第二个目录或 Registry。已安装内容仍归 Settings CAS，失效重载撤回可安装投影。随包读取仍经公开 parser。

备选：追加到中国色包可以少改目录，但不符合“新加一套配色插件”的独立生命周期；复制三色为五色可回避类型修改，但会展示重复伪色样；为新包加独立宿主分支会复制安装和批量逻辑。因此扩展现有有界色样与多包投影。

执行：先验证三色解析 RED，修 Core 有界类型；新增数据和 parser／保存恢复／可读性测试；迁移 catalog 及所有 runner 消费者；macOS／Windows 打包携带两包；新增隔离 GUI 验证实际安装、全部 20 种明暗选择和三色色样、保存恢复／停用；同步指南／README／既有 ADR，随 build 56 一起交付。

验收：`cargo test -p aether-core --test inspiration_themes`、GPUI 主题与目录测试、最终 workspace／Clippy／MSVC 静态检查，真实 GUI 的新旧包独立安装及选择、20 组明暗渲染，正文与选中态对比度至少 4.5。原 profile 不自动安装或切换；最终正常包中的 JSON 与源码一致。
</spec-entry>

<spec-entry category="decision" keywords="theme,allowlist,legacy-compatibility,chinese-elegance" date="2026-12-12" source="用户明确要求只保留国风雅色插件与配色；crates/aether-gpui/src/theme/plugin.rs；crates/aether-gpui/src/views/plugins/themes.rs；scripts/build-app.sh；scripts/build-windows.ps1">
后续用户决定 supersede 本计划原“两包独立安装”的交付范围：应用运行时和 UI 只支持 `official.chinese-elegance`；国风雅色 1.1.0 以首色作浅深模式相同的全部主背景，其余两色仅点缀，角色映射不派生新的色相。中国色包不随包分发，安装入口拒绝该包及其他不支持 ID，主题目录、选择器与运行时不展示或应用旧选择。为兼容已存用户数据，Core parser、Settings import/export 与 Registry 继续读写旧包记录，不删除、不重写旧用户偏好。默认显示配色库，空状态提示开启主题插件。后续验收按新范围执行。
</spec-entry>

<spec-entry category="feature" keywords="vertical-tabs,width,compact,first-character" date="2026-12-11" source="用户追加垂直标签栏过宽/窄栏辨认反馈；views/tabs/vertical.rs；views/tabs/item.rs；settings/appearance.rs">
垂直标签展开宽度沿 Settings 新增 `verticalTabsWidth`，范围 120—300 dp，默认 180 dp；沿现有数值滑杆、公开设置导入、工作台快照和恢复默认路径。收起态固定 88 dp，不再退化为只有图标：文件标签保留目录名首字，分组保留组名首字，同时维持完整 accessibility label 和悬停 tooltip。水平标签、标签身份、分组顺序、拖放和窗口转移合同不变。Core 默认/边界/导出/工作台测试，隔离 UI 展开宽度实时修改、收起宽度、首字符元素存在和原跨窗场景。原 56/220 dp 宽度及图标-only收起实现由本版本替换，Settings slider 成为唯一可变宽度 owner。
</spec-entry>

<spec-entry category="arch" keywords="exact-colors,surface,empty-state,default" date="2026-12-11" source="用户2026-12-11三图反馈；theme/plugin.rs；settings/palettes.rs；palette_visibility.rs">
build 57 实施增量：保留原 ThemeRegistry 和 Settings CAS。ThemeColors 增加可选 exact 布尔属性，缺省 false；只有明确启用的包沿 theme/exact.rs 将整套 Material 角色映射到已声明的实际颜色。Settings 的 exactPaletteColors 随当前颜色快照保存，基础色／整套选色清除旧策略，自定义配色保存、导入和工作台恢复携带该属性；旧包与旧快照继续原算法，不根据包 ID、色样数量或颜色值猜策略。exact 包必须提供全部 15 个角色，颜色限于自身色样及黑白，背景角色均取第一色。新增行为属于既有主题 owner 的显式完整映射，不在列表、工具栏或控件分别打补丁。

任务和验证顺序：先扩充 inspiration_themes 与 theme/inspiration_tests，证明旧雅色有色样外背景、主色在深色丢失；更新 palette_visibility 默认 true，保持显式 false 往返。最小实现后运行 Core 主题／设置／Workbench 和 GPUI 主题／保存恢复测试。外观配色入口在开关打开时始终可见；没有已启用包时展示“开启相关主题插件可展示内容”，搜索仍能跳到该入口。迁移原隔离 UI 场景以检查默认空态、安装、显式关闭／重启、雅色全部 20 组实际背景像素和新旧主题保存恢复。新增文案同步英文和四个语言包。最后构建正常 build 57，沿已有安全切换／备份／清理／源码交付流程收口。

取舍：只改 JSON 无法覆盖 Material 的剩余角色；无条件改所有主题会破坏旧中国色和已有快照；按三色色样数量推断策略使旧保存项无法重建。因此采用包和快照均显式携带的 exact 策略，退役雅色的种子派生背景。现有 plugin.rs 约 240 行，新完整角色映射独立归 theme/exact.rs，避免扩充近 800 行 mod.rs。TDD Route strict；ArchitectureReviewRequired yes。验收证据必须覆盖生产者、保存消费者和真实渲染，既有拼音证据继续有效，不重复未变化的拼音测试。
</spec-entry>
