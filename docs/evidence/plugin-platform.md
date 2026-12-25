# 插件平台首版与真实开发闭环

> 历史开发包记录。下文的 `plugins` 分支、包数量和主题只对应当时的版本。现行接口见[插件开发指南](../plugins/README.md)，可下载的包见[发行说明](../releases/0.0.1-draft.md)。

<spec-entry category="quality" keywords="plugins,sdk,component,workbench,verification,packaging" date="2026-12-09" source="docs/aegis/plans/2026-12-06-plugin-platform.md；examples/DEVELOPMENT.md；plugin-platform/lifecycle.json；plugin-platform/reload.json；plugin-platform/build39-checks.json；本轮构建与签名命令">

`plugins` 分支从 `0a954ae` 继续完成基座、框架、SDK／CLI、真实插件与应用闭环。当前 macOS 交付物为 `dist/Aether Explorer GPUI.app`，**0.1.0 build 39、默认 features、arm64 release、ad-hoc 签名**；包内 `Contents/Resources/Plugins` 分发八款代码插件、中国色传统／撞色各 12 款与灵感配色 6 款、两款材质、系统菜单、法文／俄文及轻彩图标插件。默认图标已转为 Core 内置资源，不再作为可安装插件。Windows 全部构建、打包和验收继续暂缓。当前交付对应 `origin/plugins`，不合并其他分支；用户默认 profile 已启动新版，完整偏好、代码插件与工作台记录不变。

可直接取用的 ZIP 为 `dist/Aether Explorer GPUI-plugins-build39.zip`，50,710,338 字节，使用 macOS `ditto --sequesterRsrc --keepParent` 保存应用包。签名、ZIP CRC 及归档内 111 个普通文件的逐字节比对通过，详见[build 39 包清单](plugin-platform/build39-macos-package.json)。首版功能提交为 `e73d451`，metadata 增量为 `4d43672`，build 23 为 `a989e68`，build 24 为 `237e33b`，build 25 为 `6e1e37a`，build 28 为 `45a70e4`，build 29 为 `d9829f8`，build 31 为 `6ad5669`，build 32 为 `44f8eab`，build 33 为 `5a799d7`，build 34 为 `8a5d6a3`，build 35／36 为 `437752b`，build 37 为 `e388ef5`，build 38 为 `d7f073a`；build 39 的源码提交见 Git 当前历史。

## 可以实际使用的版本

- 设置 → 外观 → 右键菜单：明确选择 MD（默认）或系统菜单，插件安装／启用不再自动改样式；选择 MD 保留提供方状态。设置侧栏底部的“还原初始设置…”先确认范围，再沿 Store CAS 恢复软件偏好，多窗同步；真实文件和用户记录保留。
- 设置 → 搜索设置：中英文、多词、当前语言与快捷键匹配；点击或上下键选择后 Enter 跳到真实设置，自动展开、滚动和短暂高亮。Escape 清空，设置页 `⌘F` 聚焦；查询和跳转不保存配置。
- 设置 → 功能与快捷键 → 工具栏：14 项入口可排序，其余 13 项关闭后按顺序收进“更多文件操作”；More 始终显示且不可关闭。原功能、快捷键、权限、重启与工作台方案保持。
- 设置 → 插件：七类包统一横向条目，安装后默认启用；默认空选，“启用所选／禁用所选”只处理勾选包，支持从目录安装缺失项及已安装第三方。统一审阅和双 CAS 保留；禁用撤回代码权限。本地包另可卸载。
- 设置 → 外观 → 图标：默认图标始终可选；安装并启用轻彩后增加“图标－轻彩”，由用户显式选择。插件页只管理安装、启停和卸载；禁用或卸载活动包恢复默认图标。默认 SVG 作为 Core 资源编译，只有轻彩 JSON 随应用作为插件分发。完整 19 类静态 SVG 合同与第三方导入保持；缩略图与颜色标签保持。见[图标插件指南](../plugins/icon-plugins.md)。
- 插件工作台：运行独立 SHA-256、CSV／JSON、选区报告、文本统计、两文件比较、ZIP 目录和图像信息 guest；任务进入原 TransferManager，表格支持虚拟滚动、筛选、排序、列宽、横向滚动、键盘选择和复制；本窗口的旧结果可以回选。
- 文件颜色标签：列表和 Miller 在名称后显示圆点，网格在图像边缘显示，首页最近文件复用；多色同时排列，无颜色标签不占位，文字标签保持原名。
- 中国色主题：`0.4.1` 保留传统色／传统色撞色各 12 款，独立“灵感配色”6 款按参考图底色分配浅深背景、内容面与强调色。更多配色默认隐藏，在插件页打开“显示更多配色”后可到“外观 → 更多配色 → 灵感配色”选择；旧版需先明确“安装随附版本”，更新不替用户切色。关闭显示开关保留当前主题、覆盖和包。明确选主题或基础色清旧细节覆盖，后续细调继续优先，模式切换与工作台恢复保留。保存配色保留背景种子与完整 Scheme。
- 语言与菜单：中文、英文内置；法文、俄文各 1,159 条消息，安装后在外观中选择，禁用当前语言回英文。系统右键菜单独立安装和启停，旧布尔设置兼容。说明见[语言与菜单插件](../plugins/language-and-menu-plugins.md)。
- 表面材质：原生玻璃和壁纸折射分别安装／启停，同源提供方冲突明确拒绝。禁用撤销实际效果和资源，安装记录与外观参数保留；第三方 JSON 可沿相同入口安装和卸载。
- 文件区壁纸：“启用壁纸”关闭保留图片与模糊参数，重新开启恢复，原生玻璃独立。模糊 0 无默认主题底色，随模糊增加逐渐显色；壁纸玻璃的表面不透明度作为底色上限，显式背景 alpha 优先。操作指南说明开关、调节顺序与清晰度限制。
- 数据预览：在文件信息页或文件动作中按扩展名消费已保存的提供方；提供方不可用时回到内置文件信息，系统 Quick Look 继续使用原入口。
- 工作台方案：保存外观、文件区域、命令顺序／快捷键、侧栏包与实际布局快照、预览偏好；可导入／导出、切换和恢复内置默认。方案不携带权限或可执行包。
- 独立开发：只用公共 SDK 与 WIT 编写 Component，经 CLI `validate → pack → inspect` 后本地安装。入口与限制见[插件指南](../plugins/README.md)和[API 0.1](../plugins/code-plugins.md)。
- ZIP 压缩：第八款官方插件使用 API 0.2 归档流，真正编码 ZIP／Deflate／ZIP64。安装、授权、启用后明确“用于 ZIP 压缩”；手工和 AI 审阅冻结实际提供方，文件任务与历史显示来源。缺失或变更提供方要求重新选择／审阅，没有 native fallback。
- 准确替代和互斥：清单 v2 声明 `replaces`／`conflicts`；用户审阅准确贡献、权限、失效关系和需停用的包后确认。取消零写入，陈旧确认拒绝；更新／回退不继承旧绑定。见[开发与使用指南](../plugins/archive-and-overrides.md)。

## build 38 文件图标插件与轻彩

图标包由完整静态 SVG 数据提供，Settings 的 `iconPlugins` 持久化安装、启停与唯一活动 ID。安装和启用不改变选择，缺字段默认原版；Workbench 只保存 ID，缺失或禁用依赖回原版并报告。Core 校验完整 19 角色、静态几何白名单与大小上限；不新增依赖或数据库 schema。每窗 `FileIconSet` 在设置同步点刷新，同版本内容变化也替换缓存；文件行不解析注册表或读取磁盘。原 SVG 字节、扩展名映射和徽标、真实缩略图与七色标签继续使用原合同。

[检查汇总](plugin-platform/build38-checks.json)记录 Core **379 项**、runtime 官方合同 **3 项**、GPUI 库 **272 项**、Clippy／fmt／资源检查及默认 release 通过。[8 个实际 Window 场景、40 个 markers](plugin-platform/build38-ui.json)覆盖默认原版、安装不切换、显式使用、浅深三视图、媒体与标签像素、多窗、第三方导入、非法 SVG 零写入、卸载恢复、七类批量操作和独立重启。设置搜索遍历 **114 个入口**，并从空“我的插件”分类跳到官方图标包。已实看[浅色网格](plugin-platform/build38-icons-soft-grid-light.png)、[深色列表](plugin-platform/build38-icons-soft-list-dark.png)、[Miller](plugin-platform/build38-icons-soft-columns-dark.png)、[窄窗插件页](plugin-platform/build38-icons-plugin-manager-narrow.png)和[标签圆点](plugin-platform/build38-tag-marks-grid-dark-50.png)。

[Settings RED](plugin-platform/build38-core-red.log)与[JSON 对象形状 RED](plugin-platform/build38-svg-shape-red.log)保留首次反例。三视图测试改走真实按钮并断言视图模式；批量预检测试由整批固定 40 秒改为按包数累计既有启动／关闭上限。另一次[批量状态失败](plugin-platform/build38-plugin-rows-second-pass.json)未捕获底层原因，补充诊断后完整批量与重启通过，没有据此更改生产逻辑。[搜索焦点 RED](plugin-platform/build38-settings-search-focus-red.json)则确认真实缺陷：有界等待后输入框已聚焦，快捷键录制仍未退出。搜索框左键按下现在立即取消录制，键盘 Focus 处理保留；最终真实输入与零设置写入检查通过。

[最终签名与 ZIP](plugin-platform/build38-macos-package.json)包含 455 项，112 个普通文件逐字节一致；[隔离副本两次启动](plugin-platform/build38-package-startup.json)通过。**2026-12-08 22:05** 沿默认 profile [启动 build 38](plugin-platform/build38-user-startup.json)，PID **98585**，下载文件区打开，完整 Settings、代码 Registry 和工作台保持。恢复包为 `/tmp/aether-build37-before-build38.app`。架构决定与复杂度记录见[本轮反思](../aegis/work/2026-12-08-icon-plugins/99-reflection.md)。外部系统权限依赖、Windows 与第二组参考图暂缓范围保持。

## build 39 默认图标内置与设置选择

build 39 将原版图标迁入 `aether-core` 内置资源；旧 `official.icons-original` 注册项读取时被投影移除，活动引用及旧 Workbench ID 映射为默认，不在读取时回写 profile。设置 → 外观 → 图标总是显示默认选择；只有启用的图标插件提供额外选项。安装／启用轻彩不改变选择，插件页不再提供图标选择或恢复动作。

[build 39 UI 证据](plugin-platform/build39-ui.json)记录 7 个真实 Window 场景、36 个通过标记；设置搜索遍历 115 个可用目录目标。Core 381、runtime 3、GPUI library 272 项测试通过，Clippy、fmt、资源一致性和 release 构建通过。设置选择浅色、窄深色、默认独占及轻彩选中截图均已归档。

[build 39 包清单](plugin-platform/build39-macos-package.json)记录 453 项、111 个普通文件逐字节一致，arm64 双二进制与 ad-hoc 深层签名验证通过；候选隔离启动两次成功。**2026-12-09 11:27** 沿原 profile 启动 build 39，PID **14428**，下载文件区打开，Settings、代码插件 Registry 与 Workbench 状态不变；build 38 恢复包保存在 `/tmp/aether-build38-before-build39.app`。所有构建与运行证据见[build 39 checks](plugin-platform/build39-checks.json)和[启动记录](plugin-platform/build39-user-startup.json)。

## build 37 文件标签圆点与配色入口开关（历史）

共享文件标记消费原 Store 标签投影和 `TAG_COLORS`，无新持久状态或渲染期磁盘读取；列表、Miller、网格与首页共用。深色 50% 网格的七色标记完整可见，并避开勾选框。`showMorePalettes` 为默认 false 的布尔偏好，插件页常驻开关，外观库与搜索目标按相同条件显示；关闭不影响主题解析。旧 profile／旧工作台缺字段默认关闭，导入导出、多窗广播和原 CAS 合同保持。

[检查汇总](plugin-platform/build37-checks.json)：定向 Core **38 项**、GPUI 库 **270 项**，最终 Clippy、fmt、visual 构建与默认 release 通过。[5 个实际 Window 场景、31 个 markers](plugin-platform/build37-ui.json)覆盖增删标签、多色／文字标签、List／Grid／Miller／Home、最小网格、真实开关、多窗、独立重启、设置搜索 **113 个入口** 与配色编辑保存恢复。已实看[列表](plugin-platform/build37-tag-marks-list-light.png)、[Miller](plugin-platform/build37-tag-marks-columns-light.png)、[50% 深色网格](plugin-platform/build37-tag-marks-grid-dark-50.png)、[首页](plugin-platform/build37-tag-marks-home-dark.png)、[窄窗开关](plugin-platform/build37-palettes-switch-off-narrow.png)及[隐藏后保留主题](plugin-platform/build37-palettes-hidden-selected-theme.png)。

首次检查发现[最小网格圆点越界](plugin-platform/build37-file-tag-marks-first-pass.json)，已调整标记位置与紧凑网格副标题。两项既有测试按新默认值适配：[搜索测试](plugin-platform/build37-settings-search-first-pass.json)等待输入聚焦和退出快捷键录制，再发送文本；[MD3 测试](plugin-platform/build37-md3-settings-first-pass.json)在初始 fixture 打开配色库，避免中途切页使已展开的颜色控件失效。对应生产搜索与颜色编辑逻辑未改，修正后的完整回归通过。

新构建 arm64 主程序与 helper，包内 30 款主题数据不变。[签名与 ZIP](plugin-platform/build37-macos-package.json)、[隔离副本两次启动](plugin-platform/build37-package-startup.json)通过。**2026-12-08 20:35** 沿默认 profile [启动 build 37](plugin-platform/build37-user-startup.json)，PID **26220**，下载文件区打开，完整 Settings、代码 Registry 与工作台记录不变。恢复包为 `/tmp/aether-build36-before-build37.app`。外部 AX／系统合成／真实 picker 仍保留既有权限依赖；Windows 和第二组参考图继续暂缓。

架构与既有 owner 对齐：仅新增显示偏好和共享 renderer，无 schema、依赖或第二份标签状态；DESIGN 与插件指南已同步，可逆局部变更不新增 ADR。完整合同与复杂度记录见[本轮反思](../aegis/work/2026-12-08-tag-dots-palette-visibility/99-reflection.md)。

## build 36 按参考图底色重新分配六组配色（历史）

用户实看后否定 build 35 的颜色放置，要求先辨认每组主底色。重新直接查看原图后，六组按青蓝／骨白、暖银灰／麦金、森林绿／紫金、鼠尾草绿／象牙白与灰粉、葡萄紫／兰紫、苔绿／银灰与鸢尾蓝分工。`surfaceSeed` 与主底色同色系，避免根背景虽然已改色，工具栏和设置容器仍从另一种底色派生。藏紫森金的普通正文回到柔和中性色，金色留给强调和紫色选中面；完整分配见[主题指南](../plugins/theme-plugins.md)。本次只修新增 6 款 JSON，不改变主题算法、原 24 款或 30 个源色样，第二组仍暂缓。

[海盐冷色表面 RED](plugin-platform/build36-base-tone-red.log)确认旧方案的 SURFACE 为米色；新增浅深 8 种容器角色的冷色回归后通过。[检查汇总](plugin-platform/build36-checks.json)记录 Core **368 passed／0 failed／0 ignored**、GPUI lib **272 passed／0 failed／0 ignored**，完整输出见 [Core](plugin-platform/build36-core-tests.log)和 [GPUI](plugin-platform/build36-lib-tests.log)。本轮重新执行主题相关 5 个真实 Window 场景、20 个 markers，覆盖六款浅深、60 个色样像素、保存与另进程恢复。工具栏、tooltip 和原生菜单生产代码未变，沿用 build 35 的 4 场景、28 个 markers；[合并报告](plugin-platform/build36-ui.json)逐项标明证据来源，共 9 场景、48 个有效检查。

已对照原图实看[浅色文件区](plugin-platform/build36-inspiration-light-contact.png)、[深色文件区](plugin-platform/build36-inspiration-dark-contact.png)与[浅色卡片](plugin-platform/build36-inspiration-light-cards.png)、[深色卡片](plugin-platform/build36-inspiration-dark-cards.png)，检查背景色系、内容面、正文和强调位置。截图选择文件后移开鼠标，避免悬停色遮住选中背景。build 35 的数据与可读性测试通过仍是历史事实，其视觉结论已被用户否定，不作为本轮颜色分配的验收依据。

Clippy `-D warnings`、fmt 与 visual 构建通过。生产 Rust 未变，复用 build 35 已验证的默认 release 主程序和 helper，更新包内中国色 `0.4.1`、bundle 版本并重新签名。[448 项 ZIP CRC 与 110 个普通文件比对](plugin-platform/build36-macos-package.json)、[签名候选双启动](plugin-platform/build36-package-startup.json)通过。**2026-12-08 12:44** 沿默认 profile [启动 build 36](plugin-platform/build36-user-startup.json)，PID **42496**，完整 Settings、代码 Registry 和工作台记录不变；build 35 恢复副本位于 `/tmp/aether-build35-before-build36.app`。已安装中国色需显式“安装随附版本”更新到 `0.4.1` 后选择配色。

## build 35 的六组灵感配色与工具栏收纳（历史，配色视觉已撤回）

第一张参考图的海盐月石、银灰麦金、藏紫森金、橄榄玫瑰、暮紫兰影、苔绿鸢尾加入独立 `inspiration` 分类；第二组暂缓。原两类 24 款与 `0.3.0` fixture 逐字段相等，原生成算法不变。每款保留五个参考色样，浅深颜色映射只接受现有 15 个颜色角色和 `#RRGGBB`。主题默认颜色在解析时与用户细调合成，不写入新的 Settings 字段；预览、实际应用和保存恢复使用同一路径。源图部分 HEX／RGB 不一致的取值与全部 30 色列于[主题指南](../plugins/theme-plugins.md)。

工具栏关闭项由 Core `ToolbarLayout.overflow()` 按保存顺序投影到更多菜单，`visible()` 始终保留 More；旧 hidden 中的 more 可原样保存，但不再隐藏入口。收纳组复用原按钮、任务面板与排序菜单，同义文件动作去重。实用回归发现收纳的新建标签按钮消失后会丢焦点，已在原 `quick_create` 恢复文件区焦点，后续快捷键保持。设置文字明确说明收纳与常驻规则，见[设置画面](plugin-platform/build35-toolbar-settings.png)及[全部工具收纳](plugin-platform/build35-toolbar-more-all-tools.png)。

[检查汇总](plugin-platform/build35-checks.json)为 Core **368 passed／0 failed／0 ignored**、GPUI lib **272 passed／0 failed／0 ignored**；完整测试文本分别保留在 [Core](plugin-platform/build35-core-tests.log)与 [GPUI](plugin-platform/build35-lib-tests.log)。[9 个真实 Window 场景共 48 个 markers](plugin-platform/build35-ui.json)全部通过，包括六款浅深应用、60 个精确色样像素、完整快照恢复、独立进程重启、窄窗布局、原 24 款主题生命周期、工具栏双窗／重启、tooltip 与原生菜单。已实看[六款浅色文件区](plugin-platform/build35-inspiration-light-contact.png)、[六款深色文件区](plugin-platform/build35-inspiration-dark-contact.png)及[浅色卡片](plugin-platform/build35-inspiration-light-cards.png)、[深色卡片](plugin-platform/build35-inspiration-dark-cards.png)。

测试修正保持生产合同：原生标签场景直接调用菜单时补上 Selection 目标；配色页重新挂载后等待当前布局并重置当前滚动句柄，再揭示卡片。对应[原生目标 RED](plugin-platform/build35-native-target-red.json)与[滚动 RED](plugin-platform/build35-inspiration-scroll-red.json)保留。颜色对比检查曾发现银灰麦金深色次级文字不足 4.5，已调整为 `#C4BDB2`，原五色色样不变。最后移除测试中未使用的 import 后，Clippy 与 272 项库测试重新通过，未忽略警告或放宽断言。

默认 arm64 release、全目标 `visual-test,ui-profiler` Clippy `-D warnings`、fmt、deep strict 签名、[448 项 ZIP CRC 和 110 个普通文件比对](plugin-platform/build35-macos-package.json)通过。签名候选[隔离 profile 两次启动](plugin-platform/build35-package-startup.json)保持 schema 7 与数据库完整；**2026-12-08 12:24** 经 LaunchServices 沿用户默认 profile [启动 build 35](plugin-platform/build35-user-startup.json)，PID **12092**，完整设置、代码 Registry 与工作台记录逐字不变。build 34 应用保留为 `/tmp/aether-build34-before-build35.app` 恢复副本。

架构对齐：沿原 ThemeRegistry／Settings 和 ToolbarLayout owner，无新数据库 schema 或依赖。新颜色合同 33 行，收纳投影视图 37 行；生产文件无新增跨过 800 行。动作渲染器 131→203 行，增加两种呈现并共用回调，继续按具体动作维护。原 24 款路径按用户要求保留；“全部隐藏即移除整组”和 More 可关闭的有效语义已退役。设计、公开合同和原插件平台 ADR 同步。未改变的 helper 合同沿用 build 31；Finder Services 仅评估，Windows 暂缓，外部 AX／系统合成／真实 picker 的原权限依赖继续保留。

## build 34 的菜单选择与初始设置还原（历史）

菜单样式和提供方启用解耦：`useSystemContextMenu` 仍是唯一样式字段，安装／启用仅使提供方可用，明确选 MD 保留插件记录；提供方禁用或卸载回到 MD，再启用不改变样式。旧 profile 明确的系统选择和导入继续有效。外观首屏提供两种按钮，菜单与初始化均进入搜索目录，全部 **112 个搜索目标**实际可视且零设置写入。

设置侧栏常驻“还原初始设置…”，文件行为原入口共用同一个 Material 确认。Core Settings／Store CAS 仍拥有保存权，确认前复核 revision 和任务／草稿状态；取消与 Escape 零写入，其他窗口已改设置则拒绝旧确认。还原后通过既有 apply_workbench_settings 和广播更新字体、快捷键、预览和壁纸资源；真实文件、收藏、标签、历史、远程连接、工作台记录和代码 Registry 保留。交付时未替用户执行初始化。实际画面见[MD 选择](plugin-platform/build34-context-menu-md-choice.png)、[窄窗入口](plugin-platform/build34-context-menu-narrow.png)和[范围确认](plugin-platform/build34-restore-initial-confirm.png)。

[检查汇总](plugin-platform/build34-checks.json)记录 Core **362 passed／0 failed**、GPUI lib **268 passed／0 failed**及 [9 个实际 Window 场景、54 个 markers](plugin-platform/build34-ui.json)。新维护场景覆盖默认 MD、安装不改样式、显式切换保存、窄窗可见、取消／Escape、陈旧确认拒绝、多窗同步及壁纸释放；原生菜单、勾选批量、搜索、壁纸开关与独立重启和 MD3 布局继续回归。未改动的包内 helper 仍用 build 31 已有证据，不计为本轮重跑。

控件测试保留[拖动 RED](plugin-platform/build34-settings-controls-drag-red.json)和[分类导航 RED](plugin-platform/build34-settings-controls-navigation-red.json)：合成拖动中异步等待会混入宿主原生指针事件，现同一同步输入序列中读取并释放；窄窗分类被裁切时先滚动揭示、点击并确认选中，再等待分类动画稳定。[最终完整控件场景](plugin-platform/build34-settings-controls.json)的 8 个 markers 通过，生产 slider 未改。

签名默认 features arm64 release 的 [448 项 ZIP CRC 和普通文件比对](plugin-platform/build34-macos-package.json)通过；[隔离 profile 两次启动](plugin-platform/build34-package-startup.json)保持 schema 7 与数据库完整。**2026-12-08 00:21** 沿用户默认 profile [启动 build 34](plugin-platform/build34-user-startup.json)，PID **39128**，首帧、原生窗口与存活通过。按用户明确偏好，仅通过 Settings setter／Store CAS 将系统菜单切回 MD，revision **61→62**；完整其他偏好、代码插件与工作台不变。完整旧 profile 另有 SQLite backup，build 33 app 保留为恢复包。

架构对齐：修复原 Settings owner 的自动投影，菜单 UI 放在独立 41 行文件，原维护入口升级为明确确认；app.rs 仅加一个 Dialog 变体。未新增 schema、依赖、持久字段或第二个菜单样式 owner，退役“启用即选系统”和唯一隐藏还原入口。设计、实施计划和语言／菜单指南同步。Finder Services 仍只评估，Windows 继续暂停，外部系统权限边界保持。

[最终产物清理](plugin-platform/artifact-cleanup-build34.json)按五份最新成功 Cargo 图及占用审计，仅删除 758 个过期普通文件，回收约 **1.51 GiB 文件占用**；5,415 个当前文件及全部 7,550 个目录保留，`target` 13,355,052→11,771,420 KiB。当前 app、build 34 ZIP 和 build 33 恢复包保留。

## build 33 的设置搜索与跳转（历史）

查询、选择、滚动和高亮由窗口内 `SettingsSearch` 持有，静态目录按实际材质与控件可用性筛选；设置行和特殊区域共享生产布局锚点，沿原分类 0–8 定位，不读取 `ui_test::BOUNDS`，不新增 Settings 字段、数据库或网络。搜索聚焦会退出快捷键录制，避免将输入保存成快捷键；结果可自由滚轮滚动，新查询从顶部开始。隐藏颜色和主题库按需展开。

[最终检查](plugin-platform/build33-checks.json)为 GPUI lib **268 passed／0 failed**、[7 个真实 Window 场景共 62 个 markers](plugin-platform/build33-ui.json)、全目标 visual-test／ui-profiler Clippy `-D warnings`、fmt 和默认 release 通过。逐项遍历 **110 个可用入口**，确认真实目标可视、Settings revision 和完整值不变；覆盖中文、多词、英文大小写、跨分类、具体快捷键、录制退出、方向键回绕／Enter、滚轮、Escape、空结果、`⌘F`、高亮到期与深色窄窗。已实看[搜索结果](plugin-platform/build33-search-results.png)、[颜色展开](plugin-platform/build33-search-color-jump.png)和[窄窗跳转](plugin-platform/build33-search-narrow-jump.png)。

[首次回归记录](plugin-platform/build33-ui-first-pass.json)保留两项测试断言修正：回绕首项只需可视，不要求标题也回到 offset 0；旧主题测试仍期待保留细节色，与 build 29 明确选主题清旧覆盖的合同冲突，已更新断言并继续验证后续编辑和恢复。另一次滑块 43% 失败在完整控件回归中未复现，保留几何诊断，未据此修改生产滑块；最终控件 8 个 markers 全部通过。

签名 arm64 包通过 [448 项 ZIP CRC 和普通文件比对](plugin-platform/build33-macos-package.json)，[隔离 profile 两次启动](plugin-platform/build33-package-startup.json)保持 schema 7 和数据库完整性。**22:19** 经 LaunchServices 沿用户默认 profile [启动 build 33](plugin-platform/build33-user-startup.json)，PID 49792，首帧、原生窗口和持续存活通过，完整设置、代码插件及工作台不变，下载文件区打开。前版 build 32 包保留为本轮恢复副本。

架构对齐：目录和交互各自独立文件，既有 renderer 仅接锚点，Settings／Store 的保存权不变；无 schema、API、依赖或新持久 owner，因此不新增 ADR，设计与计划已同步。Finder Services 仍仅可行性评估，外部 AX／系统合成／真实 picker 和 Windows 暂缓边界保持。未改变的 Core／Workbench／helper 合同继续使用 build 32／31 的既有证据。

[当前产物清理](plugin-platform/artifact-cleanup-build33.json)按四份最新成功 Cargo 图及占用审计删除 4,610 个过期普通文件，回收约 **4.47 GiB 文件占用**；保留 5,140 个当前文件与全部 7,495 个目录。`target` 16,581,464→11,898,488 KiB。新版健康后仅退役[旧 build 32 ZIP](plugin-platform/build33-dist-cleanup.json)，当前 ZIP 和 build 32 恢复包保留。

## build 32 的壁纸独立开关（历史）

Settings 新增 `wallpaperEnabled`，默认 true 兼容旧 profile 和导入，工作台方案携带该状态。关闭仅清空运行时 source，沿原 generation 拒绝过期图片完成结果，并通过既有玻璃 owner 释放折射缓存；图片路径、模糊度、材质插件及玻璃参数保持。原生玻璃不依赖该开关。真实 MaterialSwitch 位于“壁纸与背景”顶部，中英法俄提示及中英操作指南已同步。

[检查汇总](plugin-platform/build32-checks.json)：Settings **18 项**、Workbench **16 项**、GPUI lib **263 项**、[7 个实际 Window 场景共 38 个 markers](plugin-platform/build32-ui.json)通过。覆盖真实点击、普通与壁纸折射关闭／恢复、保留图片与 50% 模糊、资源撤销、深色窄窗、独立进程关闭状态与重开恢复，继续验证前版模糊／颜色、材质和指南。实际画面见[关闭开关](plugin-platform/build32-wallpaper-switch-off.png)、[关闭后的文件区](plugin-platform/build32-wallpaper-disabled-files.png)和[独立重启后恢复](plugin-platform/build32-wallpaper-reload-on.png)。

全目标 visual-test／ui-profiler Clippy、fmt、默认 arm64 release、ad-hoc deep strict 签名、448 项 ZIP CRC 和普通文件逐字节检查通过。[隔离签名包两次启动](plugin-platform/build32-package-startup.json)保持完整设置与 schema 7；[20:26 用户默认 profile 重启](plugin-platform/build32-user-startup.json)为 PID 47065，下载文件区打开，设置、代码插件和工作台均不变。未重跑的 helper 合同沿用 build 31，Windows 与外部系统验收依赖继续保留。

## build 31 的壁纸与模糊度（历史）

文件面板原来完全覆盖壁纸，build 30 先在原 `panel_background` 和玻璃 Palette／probe 修正有效颜色，恢复连续背景。其后用户要求模糊 0 无默认底色：build 31 将普通根图和玻璃 Backdrop 的图像强度统一为 `1 − 0.82 × blur/100`，模糊 0／50／100 分别显示 100%／59%／18% 图像。壁纸玻璃的默认表面 alpha 为表面不透明度上限 × 模糊度；显式颜色、系统辅助功能和原生玻璃保持各自规则。派生强度参与现有请求相等判断，无新设置、图层或资源 owner。

[RED](plugin-platform/build31-wallpaper-panel-red.json)确认模糊 0 的原图 `[225,70,35]` 曾被混成 `[197,213,194]`。[最终检查](plugin-platform/build31-checks.json)为 GPUI 库 **263 passed／0 failed**、[6 个实际 Window 场景共 37 个 markers](plugin-platform/build31-ui.json)、Clippy、fmt 和默认 release 通过。像素断言覆盖 0→50→100→0、三视图、浅深色、显式 alpha、无壁纸恢复、玻璃底色上限与独立重启。辅助功能只检查有效颜色，不改用户系统偏好。

已实看当前用户壁纸的[模糊 0](plugin-platform/build31-wallpaper-files.png)与[模糊 50](plugin-platform/build31-wallpaper-files-blur50.png)，以及[零底色玻璃](plugin-platform/build31-wallpaper-glass-clear.png)和[半底色玻璃](plugin-platform/build31-wallpaper-glass-half.png)。首次固定时刻截图早于异步图片加载，最终截图在隔离副本缓存完成后获取。2048 像素缓存和 1× 折射分辨率未改，已在内置指南说明。

[签名包双启动及官方 helper 7 项](plugin-platform/build31-package-startup.json)通过；[17:50 用户默认 profile 启动](plugin-platform/build31-user-startup.json)保留设置、代码插件和工作台，当前 PID 67698，下载文件区打开。前序 workspace 791 与广泛 helper 29 项仍为 build 29 的证据。本轮最后的[构建产物审计](plugin-platform/artifact-cleanup-build31.json)无剩余过期候选，保留 5,927 个当前文件；[旧 ZIP 退役](plugin-platform/build31-dist-cleanup.json)保留 build 30 恢复包。外部 AX／系统合成依赖及 Windows 暂缓保持。

## build 30 的文件面板修复（历史）

[原始反例](plugin-platform/build30-wallpaper-panel-red.json)的左右文件区像素均为 `[206,255,241]`，表明不透明面板遮住了壁纸。修复后[262 项库测试、6 个场景 36 个 markers](plugin-platform/build30-checks.json)、包内官方 helper 7 项、签名和独立启动通过；17:11 曾沿用户 profile 启动，随后由 build 31 替换。该候选仍保留固定 18% 根图混色，用户追加要求后已退役。编译缓存[精确清理](plugin-platform/artifact-cleanup-build30.json)删除 1,577 个旧普通文件，回收 699,772,928 字节文件占用。

## build 29 的设置、语言和滚动体验（历史）

侧栏编辑移到外观，插件页保留生命周期操作；工作台名称使用 48dp 输入与保存同行，导入／恢复另成一行。字体默认收起，展开才显示名称搜索和三列字体，选后收起；搜索大小写不敏感，空结果与重开清查询均有真实输入验证。不可用最近记录去掉突出底色，名称、路径、提示和图标统一减淡。滚动条由组件统一持有悬停、滚动、拖动与淡出，删除外层瞬时透明度开关。

[检查汇总](plugin-platform/build29-checks.json)记录 workspace **791 passed／0 failed／25 ignored**，后续字体和翻译修复后 GPUI lib **262 passed／0 failed**；workspace all-targets Clippy 与最终 GPUI 检查通过。签名 helper [29 项](plugin-platform/build29-bundled-tests.json)覆盖现行包、旧 API、外部组件及流恢复。两批 Rust 测试有重叠，不合并为唯一用例数。[19 个真实 Window 场景、104 个 markers](plugin-platform/build29-ui.json)覆盖四语言、勾选子集／取消／第三方、主题完整切换、字体过滤、原生菜单、侧栏和工作台恢复，以及连续 12 帧滚动含鼠标移出。

实际输入发现字体搜索订阅错误地调用只能在绘制阶段使用的 `use_keyed_state`，已改为 Explorer 持有滚动状态。更新目录条目与已装条目使用不同元素作用域，消除同 ID 的 AX 节点崩溃。语言截图暴露缓存搜索提示和文件类型没有刷新、动态标题缺翻译的问题，已接入现有翻译消费者并补齐关键入口。[法文设置](plugin-platform/build29-french.png)、[俄文文件冲突](plugin-platform/build29-russian.png)、[字体搜索](plugin-platform/build29-font-search.png)和[窄窗工作台](plugin-platform/build29-workbench-narrow.png)记录实际呈现；缺项仍按原规则回退英文。

壁纸研究发现普通壁纸／折射背景先以 18% 混入主题，文件区默认不透明；全局表面透明度仅进入玻璃槽，显式背景 alpha 独立优先。缓存最长边 2048，折射 1×。操作指南已说明清晰度与可见度、调节顺序、`#F0F4FF80` 示例及当前限制，见[指南画面](plugin-platform/build29-wallpaper-guide.png)；合成引擎未改。全局设置搜索可沿设置索引、现有输入和 ScrollHandle 实现，推荐过滤列表与点击定位，当前仅完成研究。

[隔离 profile 双启动](plugin-platform/build29-package-startup.json)与[用户默认 profile 替换启动](plugin-platform/build29-user-startup.json)均通过，保留 schema 7、完整设置、代码库与工作台，用户应用由 LaunchServices 前台启动。编译文件按最新成功图及占用精确清理，移除 2,313 个过期普通文件，回收约 2.89 GiB，6,290 个当前文件与全部 7,495 个目录保留，见[清理记录](plugin-platform/artifact-cleanup-build29.json)；新包健康后退役[旧 ZIP 与恢复副本的普通文件](plugin-platform/build29-dist-cleanup.json)。外部 AX／系统合成／真实 picker 的旧权限依赖仍保留，Windows 全部暂停。

## build 28 的工具栏、批量启停与交付（历史）

`Settings.toolbarLayout` 保存顺序与显隐，复用现有 CAS、导入导出、工作台与多窗口投影。真实双窗口旅程发现普通手动保存缺少广播，已在原保存成功入口补齐；接收端仍遵守 revision 和编辑中 pending 规则。预览的文件名固定在信息面板顶部，大字号／矮窗口下图片和详情继续可达。

官方“全部开启”从可信目录准备缺失包，统一审阅安装、准确授权和启用，预检全部成功后双 CAS 原子提交；取消、陈旧状态或冲突零写入。第三方状态不变，主题色、玻璃总开关与 ZIP 提供方仍由用户选择。安装即启用和批量合同见[架构决定](../aegis/adr/implemented/feature/2026-12-07-plugin-activation.md)。

[检查汇总](plugin-platform/build28-checks.json)：工作区 **776 passed／0 failed／25 ignored**；最后预览调整后默认 GPUI 库 **260 passed**。21 项组件夹具已在签名 helper 中运行，另有旧 API 兼容 7 项及重复平台 1 项，共[29 项包内检查](plugin-platform/build28-bundled-tests.json)。其余 4 项环境／性能检查继续排除。最终 Clippy、fmt、默认 release 和签名通过。

[17 个真实 Window 场景共 85 个 markers](plugin-platform/build28-ui.json)覆盖工具栏、首次批量装启、取消／启停、独立重启、四类安装、压缩与多窗口。实际查看了[首次使用入口](plugin-platform/build28-first-run.png)、[统一审阅](plugin-platform/build28-bulk-review.png)、[工具栏设置](plugin-platform/build28-toolbar-settings.png)及[大字号窄视口预览](plugin-platform/build28-preview.png)。截图来自应用自有 render。

[隔离 profile 双启动](plugin-platform/build28-package-startup.json)保持 schema 7、revision 24 与完整设置；[用户默认 profile 启动](plugin-platform/build28-user-startup.json)确认调试版已退出，新包首帧和原生窗口完成，设置／插件／工作台记录未改变。包由 LaunchServices 启动，进程不依赖执行会话。

清理使用最新成功构建图和占用复核，只移除 3,503 个过期普通文件，`target` 从 23,638,924 KiB 降至 17,127,236 KiB，回收约 **6.21 GiB**；6,287 个当前文件及 7,478 个目录保留，见[清理记录](plugin-platform/artifact-cleanup-build28.json)。新包启动后退役[旧 build 27 ZIP](plugin-platform/build28-dist-cleanup.json)。外部 AX 仍为[permission_denied](plugin-platform/build28-native-state.json)，系统合成与真实 picker 留待权限恢复；Windows 继续暂停。

## build 27 的统一管理行与重启（历史）

真实 Window 先在旧 UI 观察到官方侧栏卸载入口的 RED，再用一个仅排版的 `row.rs` 迁移四类 renderer。仍由各自 Registry 决定生命周期，官方身份取自宿主来源，不按 ID 前缀推断；公共卸载 API、权限审阅、停用撤权、冲突审阅、回退、Settings CAS 和 schema 保持。插件管理页的重复整库色卡退役，外观页继续完整选择配色。

默认 GPUI 库 **260 passed／0 failed**，`ui-profiler` lib Clippy `-D warnings`、fmt 和差异空白检查通过。10 个实际 Window 场景共 **50 markers** 覆盖四类官方包无卸载、本地包真实卸载、宽窄浅深布局、侧栏／主题／材质和独立 reload、八官方功能的禁用撤权，以及仓库外压缩替代插件的安装、冲突、更新、回退、卸载和另进程执行。输入仍是实际 GPUI Window 事件，picker 使用测试夹具；见[本轮检查汇总](plugin-platform/build27-checks.json)和[界面场景](plugin-platform/build27-ui.json)。

新版沿原隔离 preview profile 两次独立启动，schema 7、数据库完整性、revision 8 与完整设置不变，原生窗口／首帧日志和空闲无 helper 通过。见[启动记录](plugin-platform/build27-package-startup.json)。内部实际渲染截图已检查[浅色统一条目](plugin-platform/build27-plugin-rows-light.png)与[深色窄窗](plugin-platform/build27-plugin-rows-dark.png)；未把这类截图计为外部系统合成验收。更详细的范围、退役和残余依赖见[任务证据](../aegis/work/2026-12-06-plugin-management-rows/90-evidence.md)。下文 build 25 数量继续按当时范围解释，不冒充本轮重新运行的检查。

## build 25 的独立开发、实际使用与验收

[完整开发记录](plugin-platform/build25-development.json)覆盖公开合同、Core／Store、Runtime／Host、SDK、CLI、GPUI／AI 和 macOS 包。清单 v2 提供准确贡献引用、显式 ZIP slot 选择与对称包互斥；schema 7 沿原 Registry 保存关系和授权，CAS、迁移前备份与旧 writer 屏障保持。旧 API 0.1 world 保留，API 0.2 使用独立 `archive-plugin` world；生产 Core ZIP 编码已移除，旧 Rust 压缩入口无 provider 时明确失败，其他文件操作保持。

仓库外开发者只复制公共 SDK／WIT，从空工程实现 Stored ZIP 与 FNV 校验替代，另做 0.1.1 探针更新包。11 项算法测试、三 Component release 构建、公开 CLI 四步、5 项真实 Host／Runtime／Core 事务流程通过；未依赖应用内部 crate。覆盖 Unicode、空文件／目录、链接、源内输出、准确替代及解除、双向互斥、更新／回退／卸载，以及非法 token 和未消费输入不得提交。详见[外部开发记录](plugin-platform/build25-external-developer.json)。

实际开发、审查和应用修复了以下问题：

1. Deflate 成员声明的压缩区可夹带未消费尾部字节。真实归档[反例失败](plugin-platform/build25-member-tail-red.log)后，Core 校验器验证解码实际消费边界；[修复后通过](plugin-platform/build25-member-tail-green.log)，同时保留逐成员名称、类型、大小、内容、偏移及完整区域校验。
2. 同一 encoder 被拒绝的重入调用，可能清除仍在执行的会话，使后续取消／撤权失去正确 owner。[反例](plugin-platform/build25-reentry-red.log)确认后，注册与清理由真实持有者配对，失败重入不释放活动 session；[真实组件回归](plugin-platform/build25-reentry-green.log)通过。
3. 公开 CLI `inspect` 原投影遗漏归档和替代关系。现输出完整已验证清单，5 项 CLI 测试覆盖贡献、slot、handler、目标和互斥；独立开发者无需查询应用内部状态才能看清包的声明。

[压缩主场景](plugin-platform/build25-archive-ui.json)的 9 组完整窗口流程通过，耗时 68.152 秒：安装审阅取消／陈旧确认、第三方真实 ZIP、手工和 AI 冻结提供方、取消等待清理、准确替代、正反互斥、解除／缺失选择、更新回退卸载及持久状态。[第二个进程](plugin-platform/build25-archive-reload.json)再次实际执行已选择 ZIP 和替代命令，耗时 16.511 秒。应用自有 render 已检查[名称与提供方](plugin-platform/build25-archive-name-provider.png)、[手工历史](plugin-platform/build25-archive-history-provider.png)、[浅色窄窗审阅](plugin-platform/build25-archive-narrow-light-impact-review.png)、[深色窄窗审阅](plugin-platform/build25-archive-narrow-dark-impact-review.png)及[准确替代入口](plugin-platform/build25-archive-exact-command-provider.png)。

旧能力的本轮 UI 回归为[七官方包 6 组流程](plugin-platform/build25-official-ui.json)、[平台 13 组](plugin-platform/build25-platform-ui.json)、[无读取权限 metadata 4 组](plugin-platform/build25-metadata-ui.json)、[IPC 恢复 5 组](plugin-platform/build25-recovery-ui.json)。合计 38 个 markers，均为真实 GPUI Window 事件及原生 IME 路径；picker 输入由夹具提供。首次安装等待／回退布局和完整导航场景的断言已修正，完整流程重新通过，没有放宽生产权限或超时。

workspace 最终主回归为 **95 suites，730 passed、0 failed、25 ignored**；末次 GPUI／SDK archive 补充为 **296 passed、0 failed、1 ignored**。25 项忽略中，21 项显式 Component 夹具已在签名包内 helper 上执行；其余 4 项环境／性能检查未计通过。签名 helper 的当前组件检查共 22 项，另以未经重建的 build 24 API 0.1 七包运行 7 项兼容检查，合计 [29 项全部通过](plugin-platform/build25-bundled-tests.json)。两批数字包含重叠检查，不作为 759 个唯一测试相加。workspace all-targets／all-features Clippy `-D warnings`、fmt、37 项 Python 夹具（28 passed／9 skipped）通过；[完整 plain-text 测试输出](plugin-platform/build25-workspace-tests.log)与[末次补充输出](plugin-platform/build25-final-library-tests.log)保留。

默认 release 编译耗时 11m03s，主程序与 helper 均为 arm64，deep strict ad-hoc 签名和 helper JIT entitlement 读回通过。新包在隔离 profile 启动并另起进程重启，schema 7、DB integrity、首帧／原生窗口和持续存活均通过，空闲无 helper 子进程，见[启动记录](plugin-platform/build25-package-startup.json)。该包的[实际外部 AX 调用](plugin-platform/build25-native-state.json)仍为 Accessibility `permission_denied`；系统合成和真实 picker 未计通过。Developer ID／notarization 属于正式发行阶段；Windows 全部继续暂缓。

架构对齐：Core 保留文件输入、事务、任务、历史和最终提交，guest 只持有 codec，Registry／Store 仍是唯一仲裁与持久 owner；[实施 ADR](../aegis/adr/implemented/architecture/2026-12-06-plugin-archive-overrides.md)、`DESIGN.md` 和公开指南已同步。新增生产 owner 均少于 800 行，最大为 `plugins/resolution.rs` 691 行和 `operations/archive.rs` 611 行；既有 `app.rs` 1467→1479 行仅加状态接线。净复杂度增长来自受限写入协议、完整性验证和明确关系模型，同时退役生产 native 编码与隐式压缩路径。继续监控仲裁、验证及长渲染函数，新增插件算法留在独立 guest。

## build 25 的编译产物与旧交付退役

先按用户明确范围[移除旧 release／guest 缓存](plugin-platform/artifact-cleanup-build25-explicit.json)，逐文件删除 12,605 项、约 4.44 GiB，目录与保护文件保留。随后读回[debug 精确清理](plugin-platform/artifact-cleanup-build25-debug.json)：删除 10,211 个过期文件、约 **12.93 GiB 文件占用**，debug 约 26.18→13.25 GiB；4,156 个当前文件和 5,493 个目录保持，release 构建不在该轮删除范围。

新 release、UI、工作区测试、SDK archive 补充与 all-features Clippy 全部完成后，取得 debug／release Cargo 锁，按每用途最新成功图重新保护传递产物、根二进制别名和在用 inode；[最终复核](plugin-platform/artifact-cleanup-build25-final.json)没有发现新的过期根产物。`target` **16.90 GiB**，6,207 个当前文件及 7,275 个目录保留，Data 可用约 **49.48 GiB**。不按 mtime 猜测仍被当前图复用的依赖。新 ZIP 验证后才[退役旧 build 24 ZIP](plugin-platform/build25-dist-cleanup.json)，只留 build 25；源码、证据和目录结构保留。

## build 24 的独立开发、实际使用与验收（历史）

新增[图像信息插件](../../examples/plugin-image-info/README.md)，使用公共 SDK 0.1 独立构建，按内容识别 PNG／JPEG／GIF／WebP／BMP，输出编码宽高、像素数与实际大小。11 项算法测试通过；每文件 32 MiB、每次 1024 文件，输出保持有界；坏输入逐行报告，取消／撤权终止调用。只解析头部，不解码像素，也不将尺寸解析成功当作全部图像内容完整。

仓库外 `/tmp/aether-build24-cleanroom` 从空目录只复制公开 SDK／WIT 和该插件源码，自主构建 Component，经 CLI 四步校验和打包，并把表标题改为 `Cleanroom image information`。当前签名包内 helper 确实返回修改后的标题，验证 Local 来源、明确授权、坏图片后再次运行、停用卸载与源文件保留。[开发与回归记录](plugin-platform/build24-development.json)保留命令、依赖和证据入口。

实际插件开发与使用修复了三个问题：

1. Excel 导出的起始 UTF-8 BOM 使严格 CSV 引号校验误拒绝带引号表头；仅放行校验仍会受下游 parser 首次读取分块影响。现统一在 CSV 入口移除完整起始 BOM，其他字节及原严格规则保留。CSV／JSON 升至 0.1.1；12 项 parser 与 4 项真实 Component 测试通过，原组件的 [RED](plugin-platform/build24-csv-component-red.log)保留。
2. 七列表头的调宽按钮挤压标题，真实 [RED](plugin-platform/build24-header-red.json)仅剩 23 px。现标题独占一行，原调宽按钮位于第二行；排序、用户列宽和横向滚动保留。实际场景逐列断言标题至少有 70dp 可用空间，并查看[图像结果](plugin-platform/official-image-information.png)。
3. 官方目录按已安装 ID 整项隐藏，导致 0.1.0 遮住随附的 0.1.1 补丁入口。现仅同 ID／同版本隐藏，异版本显示明确版本号及手动“安装随附版本”。Official／Local 四版本矩阵 RED→GREEN；真实 UI 将已启用的旧 Local 0.1.0 替换成 Official 0.1.1，确认停用、清授权和保留回退，再明确授权运行 BOM CSV。没有自动更新或继承权限。[安装入口](plugin-platform/official-bundled-version-offer.png)与 [BOM 结果](plugin-platform/official-bom-csv.png)均已实际查看。

最终[七条完整 GPUI 流程](plugin-platform/official-ui.json)通过，耗时 90.757 秒：七包安装与明确授权、旧本地包手动替换、七种单文件运行、好坏图像混合输入、错误后预览再次运行、双文件比较、全停用卸载后继续浏览。输入为真实 Window 事件，画面为应用自有 render；不将它们冒充外部 AX、系统合成或真实系统 picker。

最终 workspace 为 **87 suites，660 passed、0 failed、16 ignored**，其中 GPUI 244 项。12 项忽略是需显式组件夹具的 host 测试，已在当前签名 helper 上单独执行；其余 4 项仍为原环境／性能边界，未计通过。包内 helper 的七官方包 7、恢复 4、平台权限／安装 2、外部图像 1、CSV Component 4，合计 [18 项真实组件检查](plugin-platform/build24-bundled-tests.json)通过；另有 CSV native 12 项。图像 guest 的 11 项不属于 workspace 660 项。

全 workspace／all-targets／`ui-profiler` Clippy `-D warnings`、fmt、diff check 与 Python 36 项（27 通过、9 环境跳过）通过。默认 features release 增量构建 2m33s；主程序／helper arm64、deep strict 签名和 JIT entitlement 已读回。默认签名包全新隔离 profile 的首帧、原生窗口、独立进程重启、schema 6 与数据库 integrity 通过，空闲无 helper 子进程；[启动记录](plugin-platform/package-startup.json)保存当前预览信息。

架构对齐：API 0.1／WIT、文件／任务／权限／Store owner 均保持；图像算法在 guest，目录修复仍是纯安装投影。原 ADR、`DESIGN.md` 和公开指南已同步。新源文件均小于 800 行，图像生产代码分为 41／103／81 行；既有 runtime 621→661 行、结果视图 430→450 行，增量为纯投影、布局及回归，长渲染函数继续监控，不新增框架 owner、fallback 或 adapter。

## build 24 的编译产物清理（历史）

已读回上一后台任务的[中途清理结果](plugin-platform/artifact-cleanup-build24-mid.json)：4,893 个过期文件、约 7.21 GiB，`target` 21.01→13.80 GiB，5,639 个当前文件与 5,997 个目录保留。完成本轮所有构建后，2026-12-06 14:15 重新使用每用途最新成功 tests／Clippy／UI／release 四份 Cargo 图，并取得 Cargo 锁、复查文件身份与占用；只 unlink 过期 regular files，没有按 mtime 猜测或删除目录。

最终[清理结果已读回](plugin-platform/artifact-cleanup-build24.json)：再移除 **3,427 个文件、约 4.92 GiB**，`target` **18.79→13.87 GiB**；5,624 个当前文件身份与全部 6,050 个目录保留，清理后 Data 可用约 **44.05 GiB**。新签名包、ZIP 和在用预览保留。build 22 ZIP 先前已删；新包归档／包内测试／重启通过后才[退役 build 23 ZIP](plugin-platform/build24-dist-cleanup.json)，只保留 build 24 交付包。

最近一次外部 AX 原生调用仍只有 build 23 的 Accessibility `permission_denied` 证据；本轮没有获得外部 AX／系统合成／真实 picker 的新通过证据，也没有绕过 TCC。此依赖与 Windows 暂缓、正式发行的 Developer ID／notarization 分别保留，不把功能版完成解释为这些门槛已通过。

2026-12-06 14:41，按用户追加点名，另行退役 `/tmp/aether-native-continue-xrWkYy` 的 timer-control target、五个旧 cleanroom target 和七个示例插件 target 的已完成验证中间产物。取得现有 Cargo 锁、核对无编译进程及候选占用后，逐文件 unlink **41,770 项、11.047 GiB 文件占用**；保留全部 **6,231 个目录**、源码／日志／证据，以及七个与当前包内逐字节一致的 release Component。临时 native 目录从约 3.4 GiB 降至 21 MiB，Data 可用约 54.4 GiB；主工作区 target、当前应用／helper／代码包／ZIP 未动。[本次独立清理结果](plugin-platform/artifact-cleanup-build24-external.json)已读回。后续编译会重新产生必要缓存，不将这些已退役的中间文件当作待恢复产物。

## build 23 的开发、应用与包内验收（历史）

四款新增功能各为公共 SDK-only 独立工程；[39 项算法测试](plugin-platform/official-guest-tests.json)通过，覆盖未知大小、Unicode、流式边界、同异文件、首差异偏移、重复 ZIP 名称和只读中央目录。六款代码包都经过公开 CLI 构建、校验和打包。仓库外全新 text-analysis 工程只复制公开 SDK／WIT 和示例，没有 target 缓存或应用内部源码依赖，release Component 构建、CLI 四步和真实宿主测试通过，见[独立开发证据](plugin-platform/official-cleanroom.json)。

实际开发和应用修复了以下缺陷：

1. IPC 两个发送 owner 曾在编码／校验成功前消耗序号，插件修正被拒绝的批次后被判错序。真实 Component 的四项 RED 和 supervisor 反例确认原因；现在只在写帧成功后提交序号，真正 I/O 失败仍结束连接。[恢复证据](plugin-platform/recovery-component.json)记录 RED→38 项 GREEN，真实 GPUI recovery 的 5 项检查也通过。
2. catalog 成功后若刷新失败，旧可安装内容仍留在缓存。`update_catalog` 先撤下代码／主题安装投影，再接收当前结果；成功→失败→修复重载的回归已通过，已安装 Registry 保留。
3. 固定 240dp 列宽让文件比较结果和偏移藏在首屏外。新表首次按可用宽度分配，保留用户后续列宽；宽表有原生横条。真实场景断言比较末列首屏可见，并用横向滚轮把八列文本统计的 Status 移入视口。

当时的官方功能场景 4 项完整流程通过：六包安装不隐式授权、明确启用／授权；五种单文件计算；双文件比较；全停用卸载后继续浏览；当前同名 UI 报告已更新为上方 build 24 的七场景。中国色[7 项生命周期与组合检查](plugin-platform/themes.json)及[另一个进程恢复检查](plugin-platform/themes-reload.json)通过；本地 JSON 使用统一安装入口。原经典色库的[英文 900×600 浅深布局与真实背景像素检查](plugin-platform/classic-theme-layout.json)也通过。

已实际查看[中国色浅色](plugin-platform/chinese-colors-light.png)、[中国色深色](plugin-platform/chinese-colors-dark.png)、[文件比较](plugin-platform/official-file-comparison.png)和[文本末列](plugin-platform/official-text-statistics-last-column.png)。这些是应用自有 render，外部 AX／系统合成不是其覆盖范围。首轮主题场景遗漏展开配色库、首轮安装等待短于生产激活期限，均已修正测试流程并完整复跑；没有据此放宽生产权限或激活期限。

build 23 当时的 workspace 回归为 **660 passed、0 failed、15 ignored**，其中 GPUI lib 243 项、Core 主题 17 项。11 项忽略属于显式组件夹具，已使用当时签名包内 helper 单独运行：六官方包 6 项、恢复 4 项和 metadata 权限 1 项；另用包内 helper 运行外部 cleanroom 文本组件 1 项，合计[12 项真实包内测试](plugin-platform/build23-bundled-tests.json)全部通过。其余 4 项沿用原有环境／性能边界，不计为通过。四款 guest 的 39 项不包含在当时 workspace 660 项中。

当时最终 GPUI（`visual-test,ui-profiler`）、host／runtime／protocol／CLI all-targets Clippy `-D warnings`、workspace fmt、19 项 Python 构建／文档／平台边界夹具通过。生产 release 构建耗时 20m54s；[历史包清单](plugin-platform/build23-macos-package.json)、helper JIT entitlement、arm64 与 deep strict 签名均读回通过。默认 features 包在全新隔离 profile 首帧／原生窗口创建后启动并独立重启，schema 6 和 DB integrity 检查通过，空闲无 helper 子进程，见[历史启动证据](plugin-platform/build23-package-startup.json)。该预览已被 build 24 替换。

外部 AX 最新复验仍为 Accessibility `permission_denied`，但权限查询显示 granted；未绕过 TCC，未将其计为系统合成／真实 picker 通过，见[原始状态](plugin-platform/build23-native-state.json)。Developer ID／notarization 留在正式发行阶段。

架构对齐：代码算法由各 guest 持有，分发 catalog 只提供安装元数据；主题沿 Settings CAS，未增加数据库表／权限／任务 owner。ADR 与 `DESIGN.md` 已同步，旧两个官方包按钮、硬编码传统八色组和失败刷新后的旧安装缓存已退役。新增维护源文件均小于 800 行；既有 `settings.rs` 934→963 行、`app.rs` 1468→1467 行只改相关接线。主题 UI 297 行、runtime 621 行、结果视图 430 行；长渲染函数继续监控，新增功能应留在各自 owner。

## build 23 后的编译产物清理（历史）

2026-12-06 11:48，在全部 Cargo／rustc／Clippy 结束后取得现存 Cargo 锁，只消费本轮最新 workspace tests、Clippy、visual app、macOS release 四份成功图。按图保护传递产物、build out_dir、单元族、根二进制及其 inode／逐字节相同的 deps 副本；额外保护当前打开的路径和 device／inode。未合并历史图或 Windows 图，未按时间猜测复用依赖。

dry-run 后重新检查图、候选和保留文件的身份、目录集合及 lsof，占用变化即拒绝。仅 unlink 根 debug／release 的 deps、build、.fingerprint 中 11,773 个过期 regular files；incremental 为空，所有目录保留。`target` **24.407 → 14.186 GiB**，释放约 **10.221 GiB**；5,644 个受保护文件身份不变、5,886 个目录结构不变，系统可用约 43.0 GiB。当时 app／ZIP、debug 工具与测试、release 及在用预览保留。完整量值见[build 23 清理记录](plugin-platform/artifact-cleanup-build23.json)，最新状态以上方 build 24 为准。

## 首版与 build 22 的独立开发证据（历史）

外部工程 `/tmp/aether-plugin-preview-cleanroom.Y8n27R` 只复制公开 SDK 和 guest 工程，没有应用内部 crate。它把插件改为 `cleanroom.data-preview` v0.1.1，并把 JSON 第二列改为 `Cleanroom value`。独立构建、CLI 包生成和安装后，应用显示了新列名；第二个进程重启后还实际调用了该提供方，排除了宿主内置算法或只读偏好的假闭环。

开发过程中修复了 native guest 导出宏链接失败、解析器吞掉 typed I/O 错误、真实 10,000 行输入 fuel 不足、ResourceLimit 被降级，以及重复 WIT／生成 bindings 干扰工程等问题。各项反例与 SDK／guest 检查见[独立开发记录](../../examples/DEVELOPMENT.md)。随后 runtime 的撤权、启动／取消、迟到事件与包回收测试又修复了生命周期问题；最终该 crate 共 18 项测试通过。

首次独立代码审查发现的 8 项缺陷均已修复并限定复审闭口：旧连接复活 `settings.plugins`；SHA 命令误匹配；多个任务结果被覆盖／关闭漏取消；保存期间丢多窗口更新；导航被旧结果覆盖；快捷键占用旧 override；方案只保存侧栏 ID；默认预览偏好没有实际消费者。修复保持 Core Store、TransferManager 与原快捷键 registry 的唯一所有权。

首版之后，又从仓库外的独立 SDK 工程开发 `cleanroom.selection-metadata` v0.1.0。它声明 `capabilities: []`，只显示选区名称和大小；另一个命令故意尝试读取内容。公开 `build → validate → pack → inspect` 产出 39,385 字节的真实 Component 包；包内签名 helper 的两项平台集成测试确认：零授权可以安装、启用和计算元数据，读取内容则由真实 broker 返回 typed `PermissionDenied`。可复现源码和命令保留在[metadata 验收夹具](../../crates/aether-plugin-host/tests/fixtures/metadata-probe/README.md)。

这次实际开发发现并修复了三个界面问题：无 capability 插件停用时误报“等待授权”；所有安装通知都要求读取授权；已有代码插件时，侧栏布局空态仍误称没有任何自有插件。生产修复只调整既有状态投影和文案，未扩展权限模型或 API。

## 首版应用交互和重启直接证据（历史）

[lifecycle.json](plugin-platform/lifecycle.json) 为当前候选的实际 GPUI 窗口事件，13 个场景全部通过，耗时 33.725 秒；[reload.json](plugin-platform/reload.json) 来自另一个独立进程，耗时 2.793 秒。前者覆盖：

1. 两个真实包初装停用、拒绝未授权启用、明确授权后运行。
2. 新插件快捷键可配置，旧 refresh override 保持。
3. 多选 SHA-256 经真实 helper／broker／任务返回表格并复制。
4. 导航回文件、历史结果回选，以及 16 MiB 文件的迟到真实 helper 结果不抢导航。
5. CSV 10,000 行、末行 9999、键盘／虚拟滚动与筛选。
6. 外部独立包的修改后 schema 在应用中显示；切文件后实际数据预览动作消费默认提供方；恢复内置文件信息。
7. 两窗口广播、本地 saving pending、真实 Store Conflict 后 settle，以及侧栏 A → B → 默认 → 应用 A 的实际布局恢复。
8. 真实窗口释放时取消两个自有未完成任务，另一窗口的任务保留；撤权、组合方案和重启持久化。此项任务取消使用 Core 注册的受控任务夹具，其余命令／预览使用真实 guest。

已查看并保留的画面：

| 场景 | 应用自有渲染 |
| --- | --- |
| 管理与授权 | [插件管理](plugin-platform/plugin-management.png) |
| 多选校验与结果 | [校验结果](plugin-platform/plugin-checksum-result.png) |
| 大表末行／筛选 | [10,000 行](plugin-platform/plugin-preview-10000.png)、[筛选](plugin-platform/plugin-preview-filtered.png) |
| 外部开发修改后的列名 | [Cleanroom value](plugin-platform/plugin-cleanroom-result.png) |
| 深色紧凑方案 | [900 × 700 工作台](plugin-platform/plugin-workbench-dark.png) |

这些是 GPUI 实际窗口的应用自有渲染。09:50 的最新 [Orca 观察](plugin-platform/native-observation.json)返回 `permission_denied`，提示需要 Accessibility；此前的 `screen_locked` 已不再是最新错误。系统合成截图、外部 AX 和真实系统文件选择器操作尚无本轮通过证据。

本轮追加的 [metadata.json](plugin-platform/metadata.json) 使用同一个生产 runtime、真实 helper 和 broker，4 个 markers 全部通过，耗时 11.493 秒。覆盖无授权安装／启用、原生表显示 `alpha.txt`／14 bytes、越权读取拒绝，以及停用／卸载后原文件保留。已实际检查[停用状态](plugin-platform/plugin-metadata-disabled.png)、[元数据结果](plugin-platform/plugin-metadata-result.png)和[停用后的管理页](plugin-platform/plugin-metadata-stopped.png)。场景的 picker 输入由测试夹具提供，真实系统文件选择器仍单列验收。

## 首版与 build 22 的构建、测试与签名（历史）

以下检查均已执行且 exit 0。完整原始日志仍在本机 `/tmp/aether-plugin-platform-*.log`，不以其本地路径作为检出后的附件链接。

| 检查 | 结果与范围 |
| --- | --- |
| 首版 `cargo test --workspace --locked` | 83 suites，636 passed、0 failed、4 ignored；包含真实 checksum guest 以及包安装／坏更新／正常更新／回退／篡改拒绝／卸载。本轮新增 metadata 门控测试由下述定向命令执行。 |
| `cargo test -p aether-plugin-host --locked` | 最终 helper 结构清理后再次通过两个真实集成测试。 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过。 |
| `cargo clippy -p aether-gpui --features ui-profiler --all-targets --locked -- -D warnings` | 包括 `visual-test` 场景的 feature 组合通过。 |
| `cargo fmt --all -- --check` | 最后统一格式后通过。 |
| Python 边界／文档夹具 | `test_platform_boundaries.py` 3 passed；`test_check_docs.py` 12 passed；Git 索引级文档链接与 Aegis bundle／结构检查通过。 |
| SDK 与两个 guest | SDK 6 个 Reader tests＋1 doc-test，preview 10 个 parser tests，checksum 3 个 tests；三者 Clippy 和两个真实 release Component 构建通过。 |
| 正式包内 helper | 通过外部 cleanroom 工程的 3 个真实 Component tests，3.35 秒：CSV／JSON 各 10,000 行、超限 typed error 和修改后的 schema。 |
| build 22 包内 helper | 平台集成 2 passed，2.55 秒，含 metadata 无授权和越权读取反例；独立 cleanroom 预览 3 passed，1.90 秒。 |
| 本轮增量检查 | `cargo clippy -p aether-gpui --features ui-profiler -p aether-plugin-host --all-targets --locked -- -D warnings`、workspace fmt 和 diff check 通过；metadata fixture release Component、Clippy／fmt 通过。 |
| Windows 原生执行 | 真实 PowerShell 17 passed、Rust 78 passed；真实 checksum、独立预览和 metadata 权限测试在优化 helper 上运行；[完整记录](plugin-platform-windows.md)与[逐 suite 输出](plugin-platform/windows-native-tests.json)。 |

workspace 的 4 项忽略分别为合成性能 benchmark、宿主 root volume protocol 和两个需要独立桌面终端的原有检查。它们没有被当作通过。

macOS 本轮构建命令为 `env AETHER_BUILD_NUMBER=22 CARGO_BUILD_JOBS=3 scripts/build-app.sh`，release 编译耗时 3m36s。`codesign --verify --deep --strict` 再次通过；主程序与 helper 均为 arm64，helper 签名读回包含 `com.apple.security.cs.allow-jit=true`。这是 ad-hoc 本地开发签名，未执行 Developer ID 签名或 notarization。

[build 22 包清单](plugin-platform/build22-macos-package.json)确认当时的 `example.checksum` 和 `example.data-preview` v0.1.0，目录只有两个明确官方包。包内 helper 使用该 release 签名产物运行上述外部测试。默认 features 主程序以全新隔离 profile 启动，[build 22 启动记录](plugin-platform/build22-package-startup.json)确认 schema 6、首帧、原生窗口创建和持续存活，空闲时无 helper 子进程；该启动证据没有代替上方独立交互构建的 UI 场景。

## 前序构建产物清理（历史，最新见上方 build 25）

2026-12-06 10:06 的最新清理以 13 份成功 Cargo JSON 产物清单保护各用途的最新构建、测试和检查结果，包含调试 UI／工具、workspace tests／Clippy、macOS release、Windows MSVC 与原生测试所用 exe。失败的 Windows release 主程序构建不作为保留依据；成功的 release helper 及其依赖保留。根二进制的 deps 副本按 inode 或完整内容比对保护，不按文件年龄推断旧依赖。

在无 Cargo／rustc 和 target 文件占用时，按精确路径、inode、mtime 和大小复核，仅 unlink 5,124 个过期文件。`target` 从 27.575 GiB 降至 24.559 GiB，减少 3.016 GiB；8,777 个保留文件的 inode／大小／mtime 未变，全部 7,629 个目录结构未变。当前仍有多 profile／target 的有效依赖，时间戳较早的复用文件继续保留。macOS build 22 应用／ZIP、最新 debug／release／MSVC 二进制和 guest 构建均保留，没有执行 `cargo clean`。逐轮量值及本地逐文件清单入口见[清理记录](plugin-platform/artifact-cleanup.json)。

同日按用户要求清除本任务的 Windows 验收环境。该环境为 **AMD64／x86-64 Windows**，在 arm64 宿主通过 QEMU TCG 模拟，并非 ARM Windows。先退出直接 QEMU 实例，再由 Cua CLI 删除受管实例和专属镜像缓存；停止专属 daemon 后核对无占用，精确删除任务磁盘／ISO／运行时缓存文件，剩余目录结构保留。VM 清理释放约 11.641 GiB；连同 target 清理后，系统可用空间约 35.8 GiB。已导出的原生测试证据保留，共享 Cua 服务未受影响；[清理证据](plugin-platform/windows-vm-cleanup.json)记录本次范围。后续不自动重建该 VM。

## 架构、兼容与剩余平台依赖

[平台决定](../aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md)、`DESIGN.md` 与公开参考已同步。旧物理 `settings.plugins` 写路径已由 v5 迁移和数据库写屏障退役，v1 parser／public Settings JSON 映射保留；方案以双 CAS 同事务写入。没有新增文件操作、历史或任务事实 owner，也没有开发者私有绕行 API。

基座建立时新增的手写生产 owner 均少于 800 行。当时既有 `app.rs` 从 1,408 行到 1,468 行，增加服务／释放／保存完成回调适配；runtime、安装、broker 与结果投影留在独立模块。维护建议是监控该既有入口体积，新增插件行为继续归对应 owner；build 24 没有修改该入口。

最大的新增渲染块是 `render_plugin_results`，约 290 行，集中组合结果控制区、表头与虚拟列表；行投影已单独持有，任务聚合和 broker 位于其他 owner。复杂度治理建议为监控该视图和原 app 入口体积。净复杂度增加用于真实执行监督、公开协议和可恢复数据模型；同时退役旧存储双写、快捷键旁路和迟到结果重开路径，未增加平行事实 owner。

macOS build 25 开发预览可用，外部 AX、系统合成观察和真实 picker 仍只有前述 Accessibility 拒绝记录，尚无新的通过证据。前序 Windows 原生 PowerShell 17 项合同与 Rust 78 项测试已通过；当前 Windows 全部验收按用户决定暂缓，release 主程序／ZIP 和桌面插件场景留给后续目标环境，本任务 VM 不再自动创建。正式外部分发的 Developer ID／notarization 留在发行阶段。

</spec-entry>
