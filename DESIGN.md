# Aether Explorer 设计与交互约定

本文描述开发分支应遵循的行为。核对公开包是否包含某项变更，请查[交付状态](docs/STATUS.md)；设计取舍见[决策索引](docs/aegis/INDEX.md)。

[标签分组与平台集成](#标签分组与平台集成) · [主题绑定与配色](#主题绑定与配色) · [首页、工具栏与浏览视图](#首页工具栏与浏览视图) · [玻璃、壁纸与颜色编辑](#玻璃壁纸与颜色编辑) · [侧栏和插件契约](#侧栏和插件契约) · [设置、输入与菜单](#设置输入与菜单) · [任务、文件操作与恢复](#任务文件操作与恢复) · [远程访问、删除与数据保留](#远程访问删除与数据保留)

## 标签分组与平台集成

<spec-entry category="arch" keywords="tabs,vertical,groups,layout,transfer" date="2026-12-11" source="主人追加垂直标签和垂直标签分组；state/tab_groups.rs；views/tabs；2026-11-28-tab-window-transfer.md">
水平标签仍为默认；顶栏切换按钮、标签菜单和“外观 → 标签布局”启用垂直标签。两种布局只投影同一个 Explorer.tabs，不重建文件浏览。左侧独立标签栏展开220dp、图标栏56dp，与目录收藏侧栏互不混合；顶部保留原三灯、品牌拖窗抓手和新建。Settings 保存 verticalTabs/verticalTabsCollapsed，原CAS、导出导入、工作台与恢复默认包含这两个布尔偏好。

一层标签组只有稳定ID、名称和颜色，Tab持有同一Rc组引用；成员来自真实Tab顺序，不维护第二列表。组名1–80字符，组颜色不改文件七色标签。标签菜单/组头支持创建、归组/移出、改名/颜色、折叠、组内新建和解散；解散保留所有标签和文件。每窗独立保存折叠集合，激活成员自动展开，Ctrl+Tab／Ctrl+Shift+Tab 在非 Input 上下文按真实标签顺序切换，不打断搜索、路径或设置输入。分组名称 Enter 沿原 dialog 提交，非法名保留错误，Escape 取消。标签和组头记录原数组插入边界与明确目标组，单标签可移组，整组拖动保留成员顺序与身份；文件drop仍沿FileDrag。单页/整组拆窗、并窗先验证后移动原会话，失败/取消不丢源；ClosedTab恢复保留组引用并生成fresh浏览身份。

水平/垂直共用tabs/item单卡片，布局与组头由tabs/vertical负责，编辑/菜单由tabs/groups负责；state/tab_groups仅投影/规范组关系，窗口转移和任务保持原owner。分组与打开标签沿当前进程生命周期，布局偏好跨重启；不把会话塞入Settings/工作台，不新增SQLite或平台分叉。详细合同见[标签窗口决定](docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md)。
</spec-entry>

<spec-entry category="arch" keywords="icons,plugins,svg,workbench" date="2026-12-08" source="用户图标插件要求；crates/aether-core/src/icon_plugins.rs；docs/aegis/adr/implemented/feature/2026-12-08-icon-plugins.md">
文件图标由静态 SVG JSON 数据提供，Settings 的 `iconPlugins` 是插件安装、启停与选择的唯一持久 owner。默认图标为 Core 内置资产，不参与插件生命周期；外观 → 图标始终提供默认项，只为已启用插件增加选项。原版字节和扩展名映射保持；安装／启用轻彩不改变选择，用户在外观设置中切换，禁用／卸载活动包回默认。旧 `official.icons-original` 注册项读取时移除，旧选择与 Workbench 引用解释为默认，不在读取时改写设置。第三方包沿同一合同导入，公开导入去除 bundled，官方批量操作沿原双 CAS。每窗 `FileIconSet` 在设置同步点派生，内容变化即清除图像缓存；文件项不解析 JSON。真实缩略图、文件夹标签着色和七色圆点保留。工作台只保存 `icons` ID，不安装依赖。仅轻彩随 macOS `Resources/Plugins/Icons` 分发，静态格式见图标插件指南。

2026-12-29：独立岚彩图标包通过同一导入入口提供紫色目录和彩色圆角字签，不绑定皮肤或颜色主题。可选 `badgePosition: center | bottom` 只选择宿主统一徽标的有限几何；缺省为 bottom 且序列化时省略，原版与轻彩保持原位置。center 仍显示真实扩展名，不在 SVG 写死字形；未知位置拒绝。旧宿主不能导入带新字段的包，旧包在新宿主内无需迁移。
macOS 缩略图缓存保留原生结果类型，媒体的系统通用图标不冒充真实预览；GPUI 只让真实缩略图或应用原生图标覆盖所选文件图标。
</spec-entry>

<spec-entry category="arch" keywords="finder,services,plugin,nsservices,settings" date="2026-12-09" source="crates/aether-core/src/finder_plugins.rs；crates/aether-platform-macos/src/finder_services.rs；packaging/macos/finder-service">
访达服务是官方插件 `official.finder-services`，Settings 的 `finderPlugins` 是安装、启用与注入状态的唯一持久 owner。入口位于“设置 → 系统 → 访达服务”，不再出现在插件页作为独立集成块。宿主在应用包内携带签名服务包；开关把它安装到 `~/Library/Services` 并刷新 `pbs`，关闭开关或禁用插件时移除。服务只读取 Finder 选区文件 URL，写入 `/tmp/aether-finder-inbox` 后激活 Aether；应用主线程轮询消费，按父目录打开或复用标签页，最多 8 个目录、32 条路径。服务菜单标题由 `ServicesMenu.strings` 本地化。不做 Finder 全量菜单复制、Finder Sync、URL scheme 或第三方原生服务包。
</spec-entry>

<spec-entry category="arch" keywords="windows,locations,drives,recycle-bin,icons" date="2026-12-25" source="35447fc；crates/aether-platform-windows/src/paths.rs；docs/windows.md">
Windows 的设备、标签、地址栏与标题使用实际盘符（如 `C:`），不借用 macOS 的卷名，也不提供“应用程序”和 iCloud 云盘入口。“位置 → 回收站”打开系统回收站，不将其视为普通文件夹。主程序嵌入的图标供资源管理器、任务栏与通知区域使用。预览、弹出和手动更新的差异见 [Windows 说明](docs/windows.md)。
</spec-entry>

<spec-entry category="arch" keywords="windows,platform,atomicfs,isolation,window-controls" date="2026-12-28" source="fc05f73；用户 Windows 平台隔离要求；crates/aether-platform/src/lib.rs；crates/aether-core/src/platform.rs；crates/aether-files/src/fs/windows.rs；crates/aether-gpui/src/app.rs；crates/aether-gpui/src/views/tabs/window_controls.rs">
UI 与业务操作保持共享：`aether-gpui` 仅调用 `aether-platform`，门面在编译期选择 macOS 或 Windows crate；操作确认、任务、历史和撤销仍由 `aether-core` 唯一持有。Windows 原生服务位于 `aether-platform-windows`；core 的 Windows 路径与句柄原语使用独立文件，macOS 平台实现及打包入口不变。

Windows 窗口使用 client decorations，左上红黄绿按钮分别复用关闭协调器、最小化与平台最大化／还原入口；关闭仍检查对话框、未保存设置与活动任务。macOS 保留原生三灯。该实现的 Windows 实机行为由平台验收维护，本轮只记录源码合同。

Windows 长持目录句柄允许重命名；cap-std 中依赖路径的原语在调用前从原句柄取得当前位置，打开不共享删除的临时句柄，并核对目录类型、卷和文件 ID。锁定失败或身份不符时停止操作。向 Shell 传递目录路径时，`AtomicFs::directory_path_guard` 必须覆盖身份检查、取路径及完整系统调用。目录符号链接的类型从已打开的 no-follow 源句柄传递，不根据目标是否存在推断；绝对链接内容原样保留。Unix 默认实现继续使用原有原语。理由与验证边界见 [Windows 平台决定](docs/aegis/adr/implemented/architecture/2026-12-05-windows-platform-isolation.md)。
</spec-entry>

这是一款每天反复使用的文件工作台：白天和夜间都要清楚可读，又要有 Pixel Material 3 Expressive 的轻快感。主题模式默认跟随系统，也可固定浅色、固定深色或按本地时间切换；浅色与深色分别绑定完整配色，默认白色与黑色。绑定槽只决定配色何时显示，不改变配色本身。用户在2026-11-27给出的 Material Gallery 两张参考图是形态、色彩与动效的当前视觉依据。

## 界面皮肤

<spec-entry category="arch" keywords="skins,plugins,appearance,navigation,ui-tree" date="2026-12-30" source="crates/aether-skin/src/ui.rs:1；crates/aether-gpui/src/views/skin_tree.rs:1；crates/aether-skin/src/registry.rs:58；crates/aether-gpui/src/views/composition.rs:1；crates/aether-gpui/src/views/skin_trial.rs:1；crates/aether-gpui/src/services/bundled_skins.rs:17；crates/aether-core/src/settings/appearance_presets.rs:34；crates/aether-gpui/src/views/skin.rs:39；plugins/skins/default.json:1">
皮肤改变完整界面骨架，主题只改变颜色。产品提供原版、暮岚、晴屿、夜航与竹序，共用声明式协议；旧的第三方包继续可安装，不再交付简约样包。原版定义内嵌为不可覆盖的回退包。`layout.shell` 为 `classic`（旧包默认）、`sidebar`、`panorama`、`transfer` 或 `workset`，不根据第三方 ID 分派产品渲染。

`skinPlugins` 是安装、启停、当前选择、classic 方向偏好及 `followTheme` 的持久 owner；`Appearance` 在原有设置同步点派生。切换到不同皮肤时，`SkinRegistry::select` 将 `followTheme` 设为 `false`，按当前明暗模式显示目标皮肤的配色。没有声明配色的皮肤沿用应用主题。显式选主题／调颜色后 `followTheme: true`；重复选择同一皮肤、安装、升级或重启不覆盖该选择。静态山景上的品牌文字与菜单图标保留作者配色。恢复皮肤默认配色不删除用户主题。切换不重建标签、目录、选区或任务。安装不抢占；禁用／卸载回原版。

首个窗口打开前，宿主从安装包读取四个指定 ID 的皮肤。新配置默认原版，四套随包皮肤直接可选。`skinPlugins.bundled` 区分随包与手动安装：已标记且已安装时只接受更高的随包版本，保留启停和选择；已标记但缺包表示已卸载，只能显式重装。手动更新同 ID 后转为本地管理，导入设置也不赋予包官方来源。原版始终可用。

`appearancePresets` 最多保存 16 个具名外观方案，记录皮肤、图标、配色优先级、明暗主题绑定、模式和窗口材质偏好。应用前在设置副本上校验全部依赖，不能自动启用缺失的组件或只应用部分字段。方案不携带插件包、权限、路径、命令或工作台布局，与目录工作集分开保存。

文件模型、目录扫描、路径历史和名称筛选在 `aether-files`，不依赖皮肤或窗口。独立的 `aether-skin` 负责 JSON、静态图形、注册表、区域顺序与断点，开发者工具直接使用它。应用仍通过 `aether-core::skin_plugins` 连接设置、导入校验和兼容调用。随包来源仅决定升级策略，手动安装无需登记 ID。验收在编译结束后生成第三方 ID，用同一宿主加载、改稿、取消和安装。

皮肤编辑器和 JSON 文件热预览共用当前窗口的试用会话。编辑器从已启用模板复制声明，以新 ID 重新校验；改动只进入 32 步的草稿历史，导出只新建文件。跨窗口更新皮肤注册表时旧试用失效。正式应用和丢弃不移动目录、不修改源包。

原版以 `ui.canvas: true` 显式声明完整窗口。所有窗口和选择器缩略图使用同一 Canvas 解释器；旧 `layout.shell/composition` 和非画布 UI 只在 `aether-skin::compatibility` 中投影为普通树，不再拥有绘制分支。窗口控件可作为语义叶子定位，试用条、权限与确认仍独立于皮肤。宽度变化只改变本次投影，保留用户方向偏好。试用不写入设置；无效文件保留上次有效定义，取消或换包释放监听任务，只有“安装并应用”持久化。

`contributes.skin.ui` 与 `layout.composition` 互斥。自由画布提供 Flex/Grid/Stack、定位、滚动、边框/字体/渐变、SVG/文字、命名样式与组件、布尔局部状态和可调整面板。声明宽窄两版，展开后各限 256 节点/16 层；旧非画布合同维持 64 节点/8 层。状态、滚动和面板尺寸归 `skin_tree::state`，换包/换定义重置；没有业务状态副本。事件只修改局部布尔值或分派白名单命令，文件按钮与右键菜单共享执行和启用条件。

`contributes.skin.templates` 提供标签、列表名称和网格模板；`views` 提供行/表头/单元格、树、多列、预览/详情和空/载入/错误模板及基准度量。字段作用域、唯一必需字段和资源预算在安装前校验，GPUI 共用模板 Canvas。原容器继续拥有虚拟滚动、身份、列宽、勾选、拖放、关闭、异步与无障碍。原版显式声明全部模板；省略时统一消费原版模板，旧列表和网格专用绘制已删除。显式 metrics 优先于密度基准，用户缩放继续生效。

UI 的 `repeat/source/template` 读取收藏、设备、标签、类型、位置、远程、目录树、窗口标签、路径历史、文件和任务。导航保留 sidebar 排序/隐藏/自定义与异步标签投影；历史调用原 Browser owner，任务订阅原任务中心，文件复用原虚拟容器。来源唯一，且与相同职责槽位互斥；逐项模板计入 UI 预算。路径、查询、选区和任务计数只读，不允许包携带脚本、任意路径或执行权限。

旧五种布局经兼容投影保留原有顶栏、导航、山景和文件组织。`views/shell.rs` 仅包装消息生命周期，`views/composition.rs` 只解析布局事实；旧窗口组装、Composition 绘制和缩略图专用分支已退休。暮岚仍有目录/设备/标签与更多导航；搜索从焦点和 query 派生。导航树只拥有展示/取消状态，扫描和身份继续归 `aether-files`。原版及编译后只改 ID/名称的副本通过相同布局、命令与方向能力；Arc/访达/资源管理器式外部样包也不需要 ID 分派。

晴屿用顶部横向导航和底部文件摘要释放网格宽度；夜航用窄导航轨和中央传送轴连接两个目录，两侧各有独立标签与历史；竹序的竖标签分别代表一组主目录、参考和交付栏，以小图标标记当前栏。一个窗口标签最多同时展示四个栏位，每栏显示自己的当前浏览器。布局只投影可见顺序；换肤、对调和临时单栏不把搜索、选区、路径历史或异步目录请求移交给其他浏览器。按名称切换皮肤不允许触发传送；传送轴必须沿用文件操作预检和确认。工作集可以通过 `layout.mainSide` 镜像主辅栏，选择器缩略图与标签图标共用列序，键盘仍按主目录、参考、交付循环。

`savedWorksets` 只记录用户主动保存的名称、布局、分隔点、各栏的本地标签与视图、当前标签及活动栏，独立于皮肤包。读取旧三路径快照时映射为一主两辅，保留原比例；只有主动写入时才保存新格式。工作集结构冷启动时优先恢复最近一次保存的快照，显式路径优先。目录扫描仍按栏独立执行，不恢复文件勾选、搜索、历史或操作。开发与验收见[皮肤指南](docs/plugins/skin-plugins.md)。
</spec-entry>

<spec-entry category="arch" keywords="worksets,active-pane,skin,contrast" date="2026-12-31" source="005e5fa；11edae2；crates/aether-gpui/src/views/tabs/worksets.rs:7">
布局菜单展开时按保存顺序取最近 3 份工作集。数字键 1–3 只在菜单内生效。按工作集名称匹配本窗口标签，当前标签优先，其次取最靠后的同名标签；命中只切换焦点，不用快照重建正在浏览的内容。未命中才从快照开新标签。管理面板仍可另开副本。

活动栏标记取可见栏位，按屏幕上的布局填格，镜像不改变键盘次序。工具栏布局图标在按钮内部取实际前景色，避免选中底色与图标同色；不按皮肤 ID 选颜色。
</spec-entry>

## 主题绑定与配色

<spec-entry category="arch" keywords="theme,hct,surface,contrast" date="2026-12-14" source="25fa9ae；crates/aether-gpui/src/theme/mod.rs::palette；crates/aether-gpui/src/theme/seed_tests.rs:4">
基础配色使用所选 seed 的 Material Content 方案。主题应用统一从当前 Settings 解析有效配色，启动、重载和交互切换共用同一路径，配色按钮同步刷新自定义强调色拾色器。国风雅色 2.0 保留原始三色色样，按需加深白字下的阅读面，使正文对比度至少达到 4.5:1。`DEFAULT_SEED` 保留薄荷作为无效或缺失值的渲染回退。新设置的默认浅深绑定分别为白色与黑色。

基础配色把工作台分为底布、阅读面、控件和轨道，HCT 彩度上限依次为 14、3、5、6。深色底布的 tone 为 `max(12, 10 + seed tone × 0.12)`，其余三层相对底布提高 5、10、17。浅色底布的 tone 为 `min(94, 78 + seed tone × 0.18)`，其余三层相对底布分别为 +5、+0.5、−6。纯黑白不加彩度。精确色板和显式颜色覆盖沿用各自的解析规则。主导航、设置分类栏与设置内容保持三级区域；设置正文居中并限制到 1280dp，相关控件按用途分组，普通标签使用中性文字，强调色主要用于当前选择与操作。
</spec-entry>

<spec-entry category="arch" keywords="theme,seeds,monochrome,compatibility" date="2026-12-09" source="crates/aether-gpui/src/theme/mod.rs::SEEDS；crates/aether-gpui/src/theme/mod.rs::palette">
基础配色现为 23 项，前三项依次为白色 #FFFFFF、黑色 #000000、豆芽绿 #C7EDCC，原 20 项名称、颜色和相对顺序保持。主题模式与配色解耦：默认跟随系统，也支持固定浅色、固定深色和本地时间定时；浅色、深色各绑定一份完整配色快照，默认分别为白色和黑色。基础色、国风雅色和自定义配色所见所得，绑定槽只决定何时显示，不二次改变颜色；配色文字按自身背景对比度选择黑／白。自定义时间支持跨午夜且只在定时模式显示；启动、系统外观变化、窗口激活和唤醒都会校正当前绑定。列表和网格缩放下限 50%，分栏下限 70%；列表行高最小 24dp、文件名最小 13dp。
</spec-entry>

“色彩氛围”沿用原开关：关闭使用平坦底布，开启从 surface-container-low 过渡到 surface，使浅深模式都保留可见的背景明度变化。

<spec-entry category="arch" keywords="theme,plugins,traditional,contrast,cards" date="2026-12-06" source="用户两类各12款小卡片要求；crates/aether-core/src/theme_plugins.rs；crates/aether-gpui/src/theme/plugin.rs">
“更多配色”默认显示，无启用主题时提示“开启相关主题插件可展示内容”。仅分发并接受国风雅色 2.0（`official.chinese-elegance-v2`）。茶白 · 绿灰 · 青磁使用黑色正文，其余九套使用白色正文。主题预览与实际应用共用 Scheme 与 WorkbenchTokens，阅读面按快照的 8 位通道精度生成。选择基础色会清除活动主题，保存的快照可在包不可用时恢复完整角色。旧中国色仅为设置兼容保留。

官方目录就绪后，Settings 移除已安装的旧雅色记录，按配色 ID 迁移浅深绑定。已安装的 2.0 保留启停状态。只安装过旧版时由随附 2.0 接替，继承原启停状态。修改过的快照脱离插件引用并保留原值。空配置不自动安装主题。
</spec-entry>

## 首页、工具栏与浏览视图

<spec-entry category="arch" keywords="workbench,home,sidebar,tabs,toolbar,expressive" date="2026-12-14" source="933b529；crates/aether-gpui/src/views/chrome/sidebar.rs:203；crates/aether-gpui/src/views/home.rs:245；crates/aether-gpui/src/views/tabs/item.rs:79；crates/aether-gpui/src/views/chrome/toolbar.rs:453">
普通材质下，侧栏设置入口、存储卡片和活动标签使用阅读面底色。侧栏当前位置由中性滑动选区和主题色花瓣标记，未选图标不带常驻圆底。品牌标志、当前导航、配色选择使用库内 `Cookie7Sided` 花瓣形；从 `Circle` 到花瓣的变化表达选中状态。壁纸玻璃保留独立的活动标签合成路径。

编辑路径按钮采用与个人目录选中标记一致的 Cookie7Sided 花瓣底形，铅笔图标居中，点击区与收藏按钮分开。文件信息页的复制按钮去掉常驻底色，默认使用低对比图标，悬停提高对比并显示状态层，复制成功仍显示勾和提示。

侧栏顶部只有一个设置入口，新建文件夹保留在文件操作菜单。工具栏上排为后退、前进、路径与目录搜索，编辑路径时输入框原位替换面包屑。可用宽度不足时，路径独占首行，后退、前进与搜索移到下一行。搜索框优先为输入文字和清空按钮留出空间。

下排为目录标题、常用功能组及独立视图切换组。列表、网格、分栏共用一个 Tab 停靠点，方向键循环切换，Home 和 End 直达两端。移动选区跟随当前栏的视图，不影响另一栏。窄窗口或大字号时，目录标题与三种视图、双栏开关留在一行，常用功能组另起一行并按需折行。900 × 600 窗口同时展开 300 px 竖栏和侧栏时，20 号字下的 14 个常用入口最多占两行，文件区仍能显示两行内容。工具栏不显示导入入口，菜单中的导入文件和目录继续可用。收藏用实心／空心星区分状态，侧栏开合图标随状态改变。

最近文件和目录用单行展示名称、路径和使用时间，名称与路径相隔 32dp，路径按需省略。默认打开与打开方式仅在平台确认成功后入列并去重，失败不记录。无法访问的记录保留以便清理。勾选后整行显示选区，悬停不覆盖选中状态；有记录时显示全选与清空，勾选后显示移除所选。清理仅操作最近记录，不删除文件，不影响收藏或标签。首页复用 Store 的最近使用和卷列表，不另存历史；用户显式选择的默认目录与收藏首页继续有效。首页和个人目录各有独立导航入口。
</spec-entry>

<spec-entry category="arch" keywords="home,drives,layout" date="2026-12-27" source="crates/aether-gpui/src/views/home.rs">
默认起始页为用户首页（`aether://home`），先给出最多 3 个本机位置，再依次展示最近使用、标签、驱动器。常用位置复用地址栏推荐和忽略规则，没有匹配时只显示存在且未忽略的桌面、下载和文稿。七色标签加“所有标签”采用固定四列、4＋4 两行磁贴，八块同宽同高、上下逐列对齐。“所有标签”读取 Store 中的自定义标签。磁贴组左对齐、最大宽 640dp，单块高 48dp，圆角 16dp，色点 18dp、文字 13dp。宽窗不拉满内容区，窄窗随可用宽度收缩。标签与驱动器使用中性控件底色，实心色标保持标签身份。

驱动器每行两张，间距 8dp，最大总宽 640dp。每张对齐两列标签，名称和打开箭头共用点击区，容量条标记已用比例，突出可用空间。第三张起自动换行。最近使用有记录时至少保留 184dp 高度，短窗口可纵向滚动整个首页。
</spec-entry>

<spec-entry category="arch" keywords="volumes,eject,identity" date="2026-12-31" source="63df78c；0006852；crates/aether-platform-macos/src/volumes.rs:156">
侧栏“外置磁盘”使用独立页面状态并复用存储页渲染和后台卷刷新，不直接浏览 `/Volumes`。`VolumeInfo.is_external` 由平台读取 NSURL 的 internal、root、local、browsable 属性及 DiskArbitration 设备协议得出，排除系统卷、网络、不可浏览恢复卷、快照和磁盘映像；缺失属性不猜测。页面只消费筛选后的卷，空态提供连接与刷新提示，每卷可打开实际挂载位置；存储总览和首页保留既有全部卷数据源。

普通弹出与物理外盘分类独立。首页和存储页的弹出按钮以卷名区分，确认时再次显示卷名；名称不参与身份判断。平台执行前重新核对挂载点、设备来源、卷 UUID 和挂载对象，同名换盘后旧确认失效。macOS 未给出内外置标记时，仅对系统明确标为可弹出、挂载身份完整的本地磁盘映像开放例外，并用限时系统查询复核。映像不能强制弹出。
</spec-entry>

快速前往使用 `⌘K` 或工具栏搜索入口，输入框默认带边框。弹层只从收藏、最多 500 条最近位置和所有窗口已开标签派生候选，不扫描磁盘或建立第二份历史；收藏与最近位置按无损 Location 键合并，同名目录保留父路径，已开标签保留窗口与稳定 `tab_id` 以精确激活。方向键、Enter 和 Escape 构成键盘主路径；不可达收藏保留并给出状态，过期最近位置跳过，弹层候选读取受 generation 保护。

工具栏常用功能组从快速前往与智能操作入口开始；侧栏底部使用真实磁盘容量、已用比例与可用空间卡片，保留操作历史，智能操作不再占据底部空间。文件行为设置提供默认开启的交替行底色；分组标题不占交替序号。修改日期与相对时间在同一行，行内主值使用统一字号与字重，选中与键盘焦点使用圆角轮廓。滚动区域固定预留 10dp 轨道，除预览面板和暂存列表溢出时常显滑块外，指针进入所属区域才显示滚动条，显隐不改变内容宽度。默认滑块宽 4dp、OUTLINE 35% 强度，悬停／拖动宽 6dp、ON_SURFACE_VARIANT 60% 强度。新建文件／文件夹、重命名与压缩对话框宽 480dp，正文与标题、操作区保持 24dp 对齐，名称输入填满正文宽度，路径提示单行省略。普通名称弹窗的 Enter 与主按钮共用提交路径；普通重命名和新建文件预检成功后直接执行，并在进行中阻止重复提交。同名冲突、无效名称和执行失败保留明确反馈；新建文件遇到同名项不会覆盖原件。

<spec-entry category="arch" keywords="toolbar,overflow,menu,visibility,reorder" date="2026-12-27" source="用户工具栏收纳反馈；crates/aether-core/src/settings/toolbar.rs；crates/aether-gpui/src/views/settings/toolbar.rs；crates/aether-gpui/src/views/settings/reorder.rs；crates/aether-gpui/src/views/contextmenu/toolbar_overflow.rs；docs/aegis/plans/2026-12-08-toolbar-overflow.md">

新配置和恢复默认时展示 10 个入口，保留共享、终端和刷新，插件工作台、标签、显示隐藏文件、新建标签／窗口收进更多。既有显式布局（含空的排序和隐藏列表）保持原义；“显示全部工具”只清除隐藏列表。工具栏的 14 个入口在“设置 → 功能与快捷键 → 工具栏”拖动左侧手柄重排，保留恢复默认；上下箭头和专属移动函数已退役。拖放只更新原顺序，保留各项显隐，沿 `set_setting` 和 Settings CAS 保存。其余 13 项的开关只控制是否直接显示在工具栏；关闭后按保存顺序收纳到“更多文件操作”，显示后移出收纳组并恢复原位置。“更多文件操作”始终显示且不可关闭，设置行以“始终显示”代替开关。收纳入口复用原按钮、任务面板与排序菜单，同义文件动作不在更多中重复。

`Settings.toolbarLayout` 独立保存 `order` 和 `hidden`；未列出的宿主项目按原顺序追加，旧配置保持全显示。旧 hidden 中的 more 可原样保存，但有效投影始终显示 More，全部工具收纳后仍保留该入口。隐藏不改变功能启停、权限或快捷键。布局沿用 Settings CAS、公开导入导出和工作台方案快照，`commandOrder` 仍只表示插件工作台内的命令顺序。

</spec-entry>

<spec-entry category="arch" keywords="list,columns,reorder,width,last-opened,selection" date="2026-12-10" source="crates/aether-gpui/src/state/list_columns.rs；crates/aether-gpui/src/views/files/list.rs；crates/aether-gpui/src/views/settings/list_columns.rs；crates/aether-gpui/src/views/settings/reorder.rs">
列表默认带勾选框列，表头支持全选／取消、部分选择状态；文件菜单独立提供全选、取消选择与反选。表头字号和字重高于行内数据，分隔线拖动实时预览列宽，松手保存，Escape 撤回本次拖动。文件行为设置管理名称、修改日期、大小、类型、创建日期、扩展名、所在目录、标签、上次打开共 9 列的显示和顺序；上次打开读取应用已有记录，没有记录时显示 `—`。设置中的列手柄与文件表头共用重排入口，上下箭头和专属移动函数已退役；顺序写回原 `listColumns`，列宽沿 `listColumnWidths` 保存，不另建布局状态。名称可移动但始终保留，宽度按 100% 缩放保存，重启恢复；“恢复默认列与宽度”需双击确认。网格卡片与 Miller 复用同一勾选框偏好和 Pane 选区。每侧浏览区独立横向滚动，双栏及 Miller 不共用横滚位置。列表和 Miller 内容区只消费纵向滚轮分量，到达顶部或底部也不向横向容器传播；横向滚动仅在指针位于底部 10dp 轨道时接受滚轮，或直接拖动滑块。
</spec-entry>

<spec-entry category="arch" keywords="list,viewport,date,scroll" date="2026-12-31" source="11edae2；crates/aether-gpui/src/views/files/list/columns.rs:308">
修改日期和创建日期按当前浏览器的列宽、视口余宽及缩放选择显示精度。右边缘空间不足时先显示年月日，横滚至空间足够时恢复时分秒。显示精度不写回列宽，也不改变排序依据或滚轮归属。
</spec-entry>

<spec-entry category="arch" keywords="tabs,windows,menu,dock,creation" date="2026-12-27" source="crates/aether-core/src/settings.rs；crates/aether-gpui/src/views/tabs/strip.rs；crates/aether-gpui/src/views/native.rs；docs/aegis/plans/2026-12-09-feedback-usability.md">
顶栏“＋”单击新建默认标签，遵循首页或用户指定目录；双击新建当前活动位置的窗口，复用原生菜单和 `⌘⇧N` 的窗口创建路径。鼠标单击等待系统双击时限后提交，第二次按下立即取消首击，避免多留标签；快速三击不重复开窗。Enter、Space 和 `⌘T` 即时新建标签。编辑路径时，按下“＋”右侧的空白拖动区先取消建议和编辑，焦点回到文件区，再处理窗口拖动。

标签右键“复制标签”复用轻量浏览快照：复制当前位置、模式、双栏与浏览条件，插入源标签右侧并激活；新标签有独立 ID、目录监听与任务，导航互不影响，不改变已关闭标签历史。

`enableMultiWindow` 在新安装时默认 true，控制 `⌘／Ctrl+N` 新建窗口还是标签；已有显式值保持，顶栏“＋”及明确的新标签／窗口动作不受此偏好影响。macOS Dock 菜单注册新建窗口、标签、个人目录、桌面、下载、快速前往和设置，复用原窗口与导航动作；系统文件菜单在废纸篓后提供按偏好禁用的“永久删除…”，执行仍沿原确认与任务链。Dock 的无窗口恢复和系统真实点击另做验收，当前源码登记不作为这些路径已经通过的证据。
</spec-entry>

<spec-entry category="arch" keywords="list,tree,selection,browse-focus" date="2026-12-28" source="7bda9f2；crates/aether-gpui/src/state/list_tree.rs；crates/aether-gpui/src/views/files/list/tree.rs；docs/research/2026-12-27-list-tree.md">
列表内展开不新增视图模式。未筛选、未分组的普通目录按需展开：macOS 限内置盘，Windows 限能确认为本地固定盘的路径。Windows 逐层检查目录，排除共享、映射盘、回收站、重解析点和云占位标记；无法确认时不提供展开入口。根投影只含当前目录直属项，子目录快照单独排序，虚拟列表按屏幕行映射；子行和状态行不提供勾选或拖放。展开箭头保留明确选区，进入子行浏览则清空当前栏选区、锚点和预览。折叠可退回祖先的浏览焦点，但不选中祖先。切换视图、筛选和标签挂起时撤销分支与监听。
</spec-entry>

<spec-entry category="arch" keywords="views,zoom,sliders,density,grid,icons,hidden" date="2026-12-27" source="846ce8d；crates/aether-gpui/src/state/view_zoom.rs；crates/aether-gpui/src/views/files.rs；crates/aether-gpui/src/views/settings/zoom.rs；crates/aether-gpui/src/views/settings/numeric.rs；crates/aether-gpui/src/views/files/grid.rs；crates/aether-gpui/src/views/appearance.rs">
列表、网格、分栏各自记忆缩放比例，默认 100%，范围分别为 50%–200%、50%–200%、70%–200%，步进 10%。文件区聚焦时使用 +/-（也支持 Command 组合），指针在文件区时使用 Command／Ctrl＋滚轮。`wheelZoomEnabled` 默认 true，关闭后仅停止滚轮缩放。普通鼠标按非零垂直行事件触发，精细滚动累计 16 像素触发，每个事件最多调整一档。

外观中的文件布局按视图分组，使用 MaterialSlider 调整和复位。列表密度仍保存 `relaxed`／`normal`／`compact`／`ultra`。列表 100% 使用原 80% 的尺寸，标准密度下 50%、100%、200% 的行距分别为 24、32、64 点。保留原始列宽和设置值，渲染与拖动采用同一换算。网格、媒体尺寸和分栏宽高的基准不变。工具栏、设置和对话框不随文件视图缩放；全局字号仍然生效。缩放保留可见条目与选择。以点开头的文件和文件夹仅在未选中时淡显名称和图标，不削弱勾选框和焦点提示。

网格中的图片和视频以真实缩略图铺满卡片上部，下部独立放置文件名、类型和大小，不叠加角落小缩略图。紧凑尺寸只保留文件名，较大卡片允许两行名称。可见卡片均请求后台缩略图，加载不依赖选中状态；加载期间图标占据固定图片区域，完成后不改变卡片几何。图片区域使用 Cover 裁切，选中、悬停、键盘焦点和勾选框保留当前主题反馈。双栏及按目录分组的网格使用同一张卡片和每个 Pane 自己的布局。目录分组标题优先显示末级目录名，父路径作为可省略的辅助文字，悬停可查看完整路径；普通类型等非路径分组保留原名称。

非媒体网格图标保持左上布局，移除圆形底板；可用大小由卡片宽高、文字与间距共同计算，类型图标直接消费该尺寸，内部不再另设 80dp 上限。媒体 Cover、勾选框、颜色标签与选区合同保持。
</spec-entry>

<spec-entry category="arch" keywords="preview,actions,scrollbar" date="2026-12-27" source="crates/aether-gpui/src/views/preview.rs；crates/aether-gpui/src/views/scrollbars.rs">
文件信息预览宽 336dp，图片利用 311px 内容宽度按原比例绘制。图框根据实际信息面板的可用高度受控裁切，上限为 420px，为文件名、详情和完整预览入口留出空间；较短图片保留自然高度。超高图片从顶部显示并裁切下部，点击图片或右下“完整预览”按钮沿用 Quick Look 查看完整内容。高度不足时“完整预览”收为图标，保留无障碍名称。缩略图尺寸来自同一后台缓存。文件名固定在顶部，类型在图下方，大小、占用空间与各日期采用紧凑键值行，路径最多显示三行。名称、路径、大小和日期分别提供复制按钮，缺失值禁用；复制完整值后显示勾和短提示。无缩略图的文件夹使用 72dp 高占位和 44dp 图标。详情溢出时滚动条常显，单项可用的“打开”和“暂存…”位于详情之后、“复制到…”之前，随操作区一起滚动。预览跟随活动 Pane 的选区，切换对象时重置预览滚动位置。
</spec-entry>

<spec-entry category="arch" keywords="folder-size,preview,async,projection" date="2026-12-05" source="用户目录大小修复要求；crates/aether-files/src/fs/mod.rs；crates/aether-gpui/src/app/directory_sizes.rs；docs/aegis/plans/2026-12-05-folder-size.md">
文件夹大小在目录完成交付后后台粗算，沿用 16 ms、600 文件等软预算与取消检查点；未遍历完的数字是下界，显示 `≥`。结果进入 Pane 的条目快照，由 Enrichment 来源通过已有串行投影队列配对提交，参与大小排序；它不承担读取完成责任，新的目录 Replacement 优先。粗算使用独立的单并发槽，不占目录枚举槽。

文件信息面板对本地文件夹选区进行无预算的后台完整统计，包含隐藏文件；重叠选区按目录覆盖去重，不跟随符号链接。等待时显示现有 LoadingIndicator 花瓣和文字，大小复制暂不可用；完成显示精确字节、占用空间及文件/子目录数。Windows 占用空间读取句柄的 FileCompressionInfo，查询失败标记不完整，不以逻辑长度代替。详情请求绑定目录 RequestKey、EntryKey 选区与独立请求代数；刷新、选择变化、关面板或窗口释放取消工作并隔离迟到结果。不持久化统计缓存；不可读项显示部分统计和跳过数量。操作系统阻塞 I/O 无法在单次调用中强行中断，活动目录的统计也不是原子文件系统快照。
</spec-entry>

<spec-entry category="arch" keywords="miller,scrollbar,columns" date="2026-12-27" source="crates/aether-gpui/src/views/scrollbars.rs">
Miller 分栏边界提供可拖动的 9dp 命中带，拖动实时预览共同列宽，松手后将 200–600dp 宽度写回现有 `columnWidth` 设置一次。列标题使用 semibold 字重；链超出视口时，底部水平滚动条按实际视口和内容宽度布局，拖动滑块可到达最后一列。滚动条在对应侧栏、文件、分栏和设置滚动区悬停时显示；10dp 轨道固定预留且不挤压内容，每个视口使用独立 hover group。长应用路径等辅助文本限制在本行可用宽度内单行省略，操作按钮保持完整可见。
</spec-entry>

<spec-entry category="arch" keywords="pane-layout,browser,skin,transfer" date="2026-12-30" source="crates/aether-gpui/src/state/pane_layout.rs:1">
窗格排列独立于列表、网格和 Miller 分栏。工具栏下拉箭头打开 4 × 3 选择器：单窗格、左右、上下、四宫格，四种一大两小排列，三行、三列、四列、四行。缩略图与文件区共用 `PaneLayout` 的行列定义。每个标签记住各类皮肤的布局；原版与侧栏皮肤共用偏好，传送和工作集保留各自的专用默认布局。主按钮或 `⌘4` 收合／展开上次布局。原版首次展开为左右双栏。临时收合保留所有列链及其请求，保存工作集时仍包含整组；选择器显式选单窗格后只保存当前栏。用选择器减少窗格只隐藏多余栏，始终显示当前目录。

`⌘1/2/3` 只改变活动窗格的展示方式；点击或在文件区按 Tab、Shift-Tab 正反向切换。共享地址、搜索和侧栏作用于活动窗格。双栏传送预填对侧目录；三、四窗格将其余可用本地目录按 A–D 标记置顶，选定目标后走同一套来源身份检查、预检、冲突处理和确认流程。取消不改文件。

`Tab.browsers` 保存独立的视图、条件、历史、活动 Pane 和横向滚动；`BrowserLayout` 将各逻辑栏的当前标签投影为一至四个可见 Browser，隐藏标签和 Miller 列都不充当额外窗格。Pane 通过 `browser_index` 归属浏览器。目录批次、投影与分组按 `RequestKey` 定位，读取目标条件；`(pane_id, EntryKey)` 区分同目录的行命中。布局随标签转移和轻量关闭快照恢复，树状排列的每组分隔点以万分比记录，窄窗临时约束最小尺寸，拖动只预览，松手提交，Esc 还原，双击均分本组。每栏至多 16 个标签；至少保留一个。跨栏拖动仅更改标签归属，不移动文件。见[双栏决定](docs/aegis/adr/implemented/feature/2026-12-03-dual-pane.md)。
</spec-entry>

<spec-entry category="arch" keywords="tabs,window-drag,skin" date="2026-12-30" source="crates/aether-gpui/src/views/tabs/gestures.rs:236">
标签与窗口共享浏览会话：标签整格（含卡片上下留白）只起拖该页，两窗均有多个标签也不扩大转移范围；声明拖动区的顶栏可从标题、留白和控件间隙拖动整窗，按钮、输入框和标签优先处理各自手势。保存设置期间可以移动窗口，但不能转移标签。34dp 卡片的命中区覆盖 48dp 标签栏高度。标签附近优先重排，离开容错区展示轻量内容预览；有效目标显示插入线和让位，边缘自动横滚。只有目标窗口的标签栏是合并落点：拖窗指针落在另一窗口的文件区、侧栏或标签栏外标题区域时，按普通窗口移动停在松手位置，不显示合并反馈或回弹；曾进入标签栏再移出也遵循此规则。松手才提交，Escape、目标关闭或标签栏拒绝转移时保留会话，整窗显式取消或合并失败才恢复原位置。单标签拖出复用原窗，整窗合并后源空窗关闭，后台任务继续。Reduce Motion 使用静态落点。标题栏保留系统窗口按钮。
</spec-entry>

<spec-entry category="arch" keywords="directory,refresh,selection,preview" date="2026-12-31" source="2aa1c15；crates/aether-gpui/src/state/directory_delivery.rs:13；crates/aether-gpui/src/app/directory.rs:448">
`Explorer/Tab` 拥有浏览状态，`Windows` 是唯一窗口登记与临时手势协调入口，`AppServices` 拥有任务与持久化。平台 `window_drag` 只处理活动手势和原生几何。标签逻辑集中在 `views/tabs`；目录加载、监听与投影集中在 `app/directory.rs`。后台刷新期间保留旧 entries/projection，新的数据和匹配投影一起提交；generation 与输入 Arc 身份隔离迟到结果。同一 Pane 读取期间到达的 watcher 失效合并成一次尾随刷新，不取消当前读取；显式刷新、导航与标签生命周期仍可取消旧请求。无数据库格式变更。

目录失效时保留位置供重试，清除旧列表、投影和选区；只有失效的是当前窗格才清除窗口预览和框选。远程读取失败不展示上次快照。本地流式读取中途失败可保留本次已交付的条目，但目录本身消失时全部清空。子项错误或本地权限提示保留已有结果。重试成功后重新订阅该位置。
</spec-entry>

目录投影在单次计算内准备Name排序的小写名称和Kind排序的类型标签，分组排序缓存派生键；空查询不为其他排序转换名称。临时键随本次投影释放，现有Unicode小写、字典序数字、raw OsString兜底、稳定同键顺序、目录优先与分组标签保持。派生键不成为跨generation的独立缓存。

时间和大小排序按实际值混排文件与目录，不先将目录置顶；名称等非数值排序继续保留目录优先。未知值独立于升降序处理，大小 `—` 和缺失日期都固定在末尾，同值保留原稳定顺序。

本地目录初次加载时，后台每批最多枚举 256 项，前台每次最多追加 64 项，随后让出执行机会。网格从当前可见投影读取图片或视频标志，空选区绘制直接返回。目录读取的完成边界包括最终排序提交。若此时已有监听刷新排队，下一轮读取保留刚显示的结果。重访目录时，Pane 在排序提交后按保存的 `EntryKey` 恢复滚动位置。可见首项、排序结果和加载期间的键盘响应由同一原生窗口验证。见[实现决定](docs/aegis/adr/implemented/architecture/2026-12-02-directory-delivery-and-paint.md)。

`Pane.entries` 使用 `Arc<DirectoryEntries>`：每块 64 项，外层 Arc 继续标识整个快照。后台持有旧快照时，流式追加只复制块句柄和最多 63 项的未满末块，不再深克隆整个已读前缀；完整目录转换在后台读取任务中完成。投影在后台建立连续的条目引用索引，保留原排序算法与切片入口。块内顺序及全局下标固定，目录状态仍由 Pane 唯一持有。块句柄表复制仍随块数增长，并非任意目录规模下的严格常数工作量。

文件区键入定位由 `state/filename_match.rs` 统一匹配原文前缀、无声调全拼、中文首字母及词段起点，按此顺序优先，同级沿当前可见投影顺序。英文和数字保持原位置，大小写忽略，`ü/v` 等价；中英切换、数字切换、驼峰和分隔符形成词段入口，扩展名不单独匹配。多音字使用字库合法读音逐字推进，不枚举读音组合。每个目录块的派生键在后台读取／投影时准备，随共享块复用；按键只读已准备缓存，重命名沿既有刷新生成新快照。

`state/typeahead.rs` 保存当前窗口的短期输入，绑定 `(tab_id, pane_id, generation)`。相邻输入间隔至多 1,000 ms；快速重复同一单字符沿可见顺序循环，超时、Escape、导航键、文本失焦或浏览身份变化重新开始。输入框、重命名和其他对话框继续使用原文本 owner。定位沿原 Selection 选中并滚动，不改变排序、筛选或打开文件。搜索框仍按原查询规则过滤，不额外引入拼音搜索。

同一 Pane 的后台投影只运行一个任务，并合并一份后续需求，避免多条过期快照重试链。队列仅拥有调度身份，查询、排序、筛选和元数据仍由原 Tab/Pane 保存。普通视图请求保留入队时的查询身份，查询已变化时等待新查询自己的 150 ms debounce 或显式重排入口；读取终态与整批替换保留完成责任及最新替换快照。旧 generation 的完成不能清除新任务，扫描中的筛选仍可按当前快照串行重试，entries/projection 保持配对提交。

真实传输使用8dp波浪线和42dp波浪进度圈，有总量才显示百分比。扫描/AI等待用库内LoadingIndicator的连续变形；任务完成变为静止花瓣勾，不继续循环请求动画帧。主操作按压、导航选择和主题换色统一使用Material Expressive语义token；快速连续换色从当前已绘制颜色继续过渡，旧frame chain由generation淘汰。

普通操作反馈使用正文右下角 360 × 64dp 的紧凑浮层；带文字动作时加宽至 468dp，16dp圆角、小勾和单行省略消息，不占用文件布局行。关闭按钮居于48dp Wave·2dp圆形进度环内，进度从满环递减，3秒后自动关闭；点击X立即关闭，新提示（包括相同文字）重新计时。悬停关闭按钮同时冻结剩余时间与圆环，离开后按剩余时间继续。hover 直接绑定按钮，每条提示用独立序号标识，避免替换或关闭后残留状态。`views/chrome/notice.rs`统一拥有消息、剩余时长和可取消计时任务；错误提示保持原有手动关闭语义。Reduce Motion停止波浪运动，未悬停时独立计时仍到期关闭。文件任务成功数在前，失败数及首个原因最后用 error 色独立显示，完整原因保留在错误栏和历史。

<spec-entry category="arch" keywords="motion,preview,tasks,notice,dual-pane,accessibility" date="2026-12-26" source="crates/aether-gpui/src/views/motion.rs；crates/aether-gpui/src/views/dual_pane.rs；crates/aether-gpui/src/ui_test/runner/workspace_motion.rs">
工作区使用 Material Expressive 的 `FastEffects`（175 ms）。预览从右侧滑入 14 dp，任务面板从工具栏下移 6 dp，操作提示向上浮动 8 dp，三者均从 55% 不透明度过渡到完全显示。预览首帧就预留 336 dp，不随动画反复调整文件区宽度。切换文件、刷新任务和替换提示不重播入场动画。关闭立即生效，鼠标切换预览或双栏后可直接使用文件快捷键。

双栏的操作目标和焦点轮廓立即换边，两个表头的底色和文字颜色共用一个可反向的过渡。系统开启“减少动态效果”时，这四处直接显示最终状态，关闭该偏好也不重播。
</spec-entry>

系统 Reduce Motion 由平台桥接到 GPUI，等待状态保持可辨识的静帧。大量文件行不逐行播放入场动画。文件扫描、排序、缩略图、壁纸与网络任务都在后台执行，动画不能占用文件 I/O 执行资源。

## 玻璃、壁纸与颜色编辑

<spec-entry category="arch" keywords="appearance,glass,toolbar" date="2026-12-15" source="crates/aether-gpui/src/views/settings/glass.rs, crates/aether-gpui/src/views/chrome/toolbar/material.rs">
Liquid Glass 默认关闭。原生玻璃与壁纸折射插件选择宿主已有的两种窗口渲染管线，可分别安装和启用，实际只选一种。没有启用的窗口来源时，外观页和搜索隐藏表面材质。所选来源失效时保留偏好，若有其他可用来源，仅显示来源选择。工具栏样式独立生效，插件提供底板、选中层、渐变、圆角和阴影，原控件负责布局、键盘和点击。

系统原生 Liquid Glass 不支持时明确提示。壁纸折射只消费应用已有 PNG，与根底布同源。每窗 GlassState 统一调度后台光学和 UI 纹理生命周期，CPU 上限 128 MiB、软截止 250 ms。Settings 继续拥有来源、0–100 折射范围和表面不透明度。原生模式沿用 0% 无着色、100% 不透明，壁纸模式将其作为底色上限，实际强度随模糊度增加。侧边栏、工具栏和活动标签保留三个内置槽，文件面板颜色半透明时中部槽覆盖整个面板。皮肤 `element.style.material` 支持 `solid/surface/glass/controlGlass`。最多八块可见自绘透镜与内置槽共用一份壁纸和 100 万采样点；每帧最多四块自绘控件玻璃复用工具栏 GPU，另限合计 524,288 设备像素。旧背景槽保留，不按包 ID 增加接口。macOS 原生采用 Clear 材质。减少透明度、高对比度和图像失败回到实体材质。自动增强文字对比度为显式选项，默认关闭，开启后允许增加壁纸底色。详见[材质插件指南](docs/plugins/material-plugins.md)和[玻璃移植决定](docs/aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)，原始研究和全部源提交见[归档入口](docs/research/liquid-glass/archive/README.md)。
</spec-entry>

<spec-entry category="arch" keywords="appearance,glass,toolbar,metal" date="2026-12-28" source="5327af7；crates/aether-core/src/material_plugins.rs::ToolbarStyle; crates/aether-gpui/src/glass_pilot.rs; vendor/gpui-fast-apple/AETHER_PATCH.md">
工具栏材质的可选布尔字段 `backdropRefraction` 默认 false，官方玻璃工具栏 1.1.0 显式请求。macOS 默认构建提供同帧 GPU 折射，覆盖未换行常用动作、目录视图和双栏三个独立胶囊；原控件继续负责布局、输入与选区。换行组、Windows、未请求该字段的旧包沿原声明式材质。随附包只提供安装来源。新配置不安装或启用玻璃工具栏，应用升级保留既有启停选择。

工具栏 GPU owner 与壁纸 GlassState 各自管理其原输入与资源；前者采样应用当前 Scene，后者处理已加载壁纸。GPU owner 沿圆角裁切子 Scene 寻找 marker，保留祖先背景并排除玻璃与后景。每窗复用一张最多 8,388,608 像素的背景纹理，每胶囊最多 2,097,152 像素；当前每个胶囊额外执行整窗背景 pass 与 compute，尚未实现区域采样和层叠玻璃。系统减少透明度／高对比度或停用材质清退胶囊；准备或执行失败触发一次性 UI 通知并恢复完整原材质，失败实例不热循环重试。视觉验收使用壁纸环境下浅深主窗口和原材质对照，详见[工具栏折射决定](docs/aegis/adr/implemented/architecture/2026-12-17-toolbar-backdrop.md)。
</spec-entry>

<spec-entry category="arch" keywords="appearance,rgba,opacity,glass" date="2026-12-15" source="crates/aether-gpui/src/theme/transparency.rs, crates/aether-gpui/src/views/settings/colors/presets.rs, docs/aegis/plans/2026-12-05-appearance-transparency.md">
15 项高级颜色沿用既有字段，接受 #RRGGBB 和 #RRGGBBAA，强调色 seed 保持六位。颜色按文字（4 项）、背景（5 项）、图标与标签（3 项）、边框与效果（3 项）分组。标题常驻，组内沿用宽窗三列、窄窗两列。二维色盘和色相条始终可用。背景类颜色（含活动图标背景和标签选中）仅在所选窗口来源启用时显示透明度条、不透明与全透明按钮及插件预设。其他高级颜色保留原有透明度编辑能力。

官方窗口包 1.1.0 提供“透明玻璃”，将当前颜色设为 16% 不透明度，开启玻璃并清除根底色。独立色卡包可追加预设和搜索词。停用来源同步撤下这些控件和搜索词，保留已应用值。null 恢复主题颜色和默认不透明度规则，配色库及公开导入导出保留 alpha。文件区同一底色只绘制一次，普通列表行和详情不重复覆盖，列头及交替行跟随面板不透明度。
</spec-entry>

<spec-entry category="arch" keywords="wallpaper,toggle,settings" date="2026-12-07" source="用户壁纸开关要求；crates/aether-gpui/src/views/appearance.rs；docs/aegis/plans/2026-12-07-wallpaper-toggle.md">
外观的“启用壁纸”开关只控制普通壁纸与壁纸折射是否显示；关闭保留图片、模糊度和材质参数，重新开启恢复，原生玻璃独立。选择或编辑图片不隐式打开开关，移除仍明确清空图片。`wallpaperEnabled` 由既有 Settings 保存，默认 true 兼容旧 profile，工作台方案和设置导入导出携带该状态。
</spec-entry>

<spec-entry category="arch" keywords="wallpaper,panel,opacity" date="2026-12-07" source="crates/aether-gpui/src/views/appearance.rs::panel_background；docs/aegis/plans/2026-12-07-wallpaper-file-panel.md">
已加载普通壁纸时，默认文件面板透明，显示连续根背景；模糊度为 0 时原图强度 100%、无默认底色，随模糊增加连续混入主题底色，模糊 100% 时保留 18% 图像。普通绘制与玻璃 BackdropSpec 消费同一派生图像强度。壁纸玻璃默认表面 alpha 为表面不透明度上限 × 模糊度，显式面板颜色使用自己的 alpha，系统减少透明度／高对比度强制实体表面。无壁纸和原生玻璃保持原行为。有效面板色由原 appearance owner 解析，玻璃 Palette／几何与普通绘制共用，不保存派生 alpha。
</spec-entry>

<spec-entry category="arch" keywords="appearance,color-editor,palettes" date="2026-12-05" source="用户调色盘与配置选择反馈；crates/aether-gpui/src/views/settings/colors/state.rs；crates/aether-gpui/src/views/settings/palettes.rs">
二维色盘横向调整饱和度、纵向调整明度；窗口局部 HSV 草稿保留黑色/灰色时的色相，拖动只更新色样，松手提交一次，键盘每步提交。色相及不透明度沿用 base Slider 的键盘与辅助功能操作。Settings 仍是唯一持久值，配置选择、导入和恢复主题同步非拖动控件，包括已展开的色盘。“更多配色”由安装的主题插件提供，默认隐藏，在插件页打开“显示更多配色”后呈现；高级颜色之后常驻“配色配置”，包含保存、重置及可选择的配置列表。配置沿用宽窗三列、窄窗两列，每项最小 48 px，保留名称、五色色样、选中标记和独立删除入口；列表最高 160 px，超出后内部滚动，不随数量拉长页面。当前配置由强调色、可选 surfaceSeed 和全部 15 项覆盖匹配保存快照得出，修改后显示未保存。选择配置补齐缺失覆盖与 surfaceSeed 为 null，使用既有批量验证和保存链；旧保存项缺可选字段继续有效。

</spec-entry>

<spec-entry category="arch" keywords="tags,palettes,visibility,settings" date="2026-12-08" source="用户颜色标签圆点与更多配色开关要求；crates/aether-gpui/src/views/files/tags.rs；crates/aether-core/src/settings.rs">
文件的内置颜色标签复用 Store 投影与 TAG_COLORS，列表和 Miller 在名称后显示色点，网格在图像边缘显示，首页最近记录共用相同标记。多个颜色按既有七色顺序排列，悬停和辅助功能提供颜色名称；文字标签保留原名，不生成颜色。无标签不占位，渲染不读磁盘。

`Settings.showMorePalettes` 默认 false，控制外观页主题插件配色库的呈现。插件页始终提供显示开关，设置搜索在关闭时只定位开关，打开且已安装主题时也可定位配色库。关闭保留主题包、活动主题、自定义颜色及保存的配色。开关沿原 CAS、导入导出、多窗口广播和工作台快照保存；旧 profile 与旧工作台缺字段时默认关闭。
</spec-entry>

圆角28工作区、16小面板、胶囊及可变形按钮；主信息14、辅助12，中文字体使用系统字体与真实Material字体覆盖。初始1200×800，最小900×600；侧栏与检查器可折叠，搜索和路径需要给文件内容留足空间。

## 侧栏和插件契约

<spec-entry category="arch" keywords="settings,sidebar,workbench,layout" date="2026-12-07" source="crates/aether-gpui/src/views/settings/sidebar.rs；crates/aether-gpui/src/views/plugins/workbench.rs">
侧栏排序、显隐和目录入口位于“外观 → 侧栏布局”，编辑区最大宽度 680dp，名称与行内箭头、开关保持相邻；插件页保留安装和启停。外观页可选择所有已安装布局，编辑停用包只保存配置。工作台方案名称有可见标签，40dp 输入框与保存主操作同行，导入和恢复放在下一行；已存方案行统一名称、状态与应用／导出／删除区。布局和方案继续使用原 Registry／Workbench Store。
</spec-entry>

侧栏“类型”提供 5 组 18 个子类；父组点击筛全组并自动展开子类，独立箭头可收起，同类再点或筛选条可清除。2026-12-03 改为从文件系统根目录递归查找，后台分批交付真实结果，以所在目录分组展示；列表和网格共享目录分组，网格标题、虚拟高度、键盘及框选按同一几何计算。扫描不跟随符号链接，目录身份去重，尊重隐藏文件设置，提供停止入口；无法读取的位置计入状态，不能将部分结果称为全盘总数。权限失败就近提供选择目录和系统授权入口，返回后可重试。分类映射、标签和符号图标统一在 `state/categories.rs`，流式结果按 generation 和快照身份拒绝迟到更新。

侧栏每个新窗口默认展开“个人收藏”“设备”“远程访问”，收起“类型”“位置”“标签”，保留分组标题作为入口；用户本窗口内的手动展开／收起持续有效。目录颜色标签同步染色文件夹图标，多个标签按稳定的七色优先级取色；Material 和 NSMenu 的标签项使用同一标签色。

<spec-entry category="arch" keywords="plugins,sidebar,layout,settings" date="2026-12-28" source="crates/aether-core/src/plugins.rs；crates/aether-gpui/src/views/plugins.rs；docs/aegis/adr/implemented/architecture/2026-12-05-sidebar-layout-plugins.md">

设置的“插件”分类分为“官方提供”和“我的插件”：官方区提供随应用附带的侧栏自定义包和可选功能包，本地导入包归我的插件，来源按安装入口保存。两区共用安装校验、启停和配置能力；官方包安装后只可停用，第三方包还可卸载。切换分类不切换活动布局。v1 JSON 包只声明六个侧栏分组及组内项目的排序、显隐和最多 64 个自定义文件夹入口；一次启用一个包。编辑选择对应包配置，立即应用并通过 Core Store 保存；包更新保留完整用户布局覆盖，恢复默认清除覆盖，卸载保留按 ID 保存的配置。schema v5 将侧栏 Registry 从 settings payload 一次性迁入独立表；public Settings 导入导出保留原逻辑形状，普通设置、AI 设置与撤回均经同一存储映射，不双写旧字段。

Core 拥有格式和排序规则，GPUI 从原导航目录做唯一投影。折叠按稳定分组身份读取，子类型始终跟随父类型；隐藏或删除入口只改变布局，不修改文件、收藏、标签或连接。设置与底部存储／历史入口保留。编辑器项目列表最高 320dp，已安装列表最高 176dp，长列表内部滚动。数据包不需要执行宿主。公开格式见[插件指南](docs/plugins/README.md)。

</spec-entry>

<spec-entry category="arch" keywords="plugins,component,wit,capabilities,workbench,schema-v7" date="2026-12-28" source="5327af7；crates/aether-plugin-protocol；crates/aether-plugin-runtime；crates/aether-core/src/storage/plugin_platform.rs；docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md">

代码插件 API 0.1 使用独立 Rust SDK 与 WIT Component，API 0.2 另提供受限归档流。公开 CLI 验证、检查和生成 `.aether-plugin` 包；协议 crate 统一校验 manifest、ZIP 和有界 IPC。Core Store 自 schema v7 起沿原代码 Registry 保存版本／来源／授权与显式贡献关系，工作台方案保持独立 CAS。用户安装／更新在同一确认中审阅准确权限与互斥影响，成功后默认启用；不继承旧授权或替代绑定，回退仍清空授权并停用，失败保留已知可用版本。低层未审阅安装仍保持停用 staging。包按内容地址保存，安装预检真实激活，运行前再次验证内容。核心文件能力由 SHA-256、CSV／JSON 预览、选区报告、文本统计、文件比较、ZIP 目录预览、图像信息和 ZIP 编码八个包提供。另有折射、AI 编解码和远程目录筛选，共 11 个官方代码包，与第三方使用相同协议和权限。`plugins/official.json` 是明确构建输入，生成有界 `catalog.json`；GPUI 后台读取清单，安装仍校验真实包并明确授权，资源读取失败即撤下旧安装投影。

首次启动不因随附清单而安装或启用插件；沿用既有数据目录时保留启停选择。插件列表默认空选，提供“启用所选／禁用所选”，全选仅改变勾选。一次审阅所选缺失官方包的安装、准确权限和启用；禁用所选停用已安装的侧栏、主题、材质、菜单、语言、图标和功能插件，撤回代码授权并取消相关运行。已安装第三方也可勾选，未选包与未变化的设置保持。Core 的只读批量审阅对象沿原 Store 事务双 CAS 提交 Settings 和代码 Registry，runtime 复用 prepared 字节与激活预检，取消、冲突、预检失败或过期均零部分写入。同名来源占用或其他冲突需先处理；不自动更新已有包、选择语言或配色、打开玻璃总开关或绑定 ZIP／override。用户主动安装声明式插件成功后默认启用，侧栏仍单选，主题与语言仍需显式选择。见[启用策略决定](docs/aegis/adr/implemented/feature/2026-12-07-plugin-activation.md)。

主题使用独立声明式 `ThemePackage` schema 1，通过 `contributes.palettes` 提供命名配色、category、可选 surfaceSeed 与三至五个 swatches。主题不执行 Wasm，不承载 sidebar v1。Core `ThemeRegistry` 在原 Settings CAS 中保存包、宿主设置的来源、启停与一个当前选择，导入设置清除官方来源。GPUI 的发现、安装、选择和渲染只开放 `official.chinese-elegance-v2`。未知主题记录保留但不会应用。普通主题继续使用原 HCT 路径。明确选择主题或基础主色会清除旧的细节覆盖。后台目录、官方列表和安装共用现有投影，重载失败撤下旧投影。

显式正文覆盖与派生容器的对比度小于 4.5 时，统一 Scheme owner 用已声明的 `colorPanelBg` 替换该容器；可读的原有层次保持，保存配色仍可恢复完整 Scheme。根背景和搜索背景保留各自角色，路径面包屑采用实际正文颜色，深底浅色模式不会出现白字浅底。此映射只在存在显式面板色时生效，不改基础色生成算法。

`aether-plugin-runtime` 按需启动独立 `aether-plugin-host`，后者运行 Wasmtime 51 Component；无预开目录、网络、shell 或凭据。读取选区文件的插件只见当前明确选中的本地普通文件的 opaque token，通过 broker 每次最多读取 64 KiB，并复核路径及文件身份。helper 有内存、fuel、IPC 和运行时间限制，取消后须终止并回收进程。插件计算进入原 TransferManager，typed 结果与原文件操作结果并存，不另建任务或历史 owner。GPUI 只持有窗口结果投影，原生虚拟表支持筛选、排序、列宽、键盘选择和复制；关闭窗口、撤权和卸载使相应任务退出。

工作台方案白名单保存外观、文件区域、侧栏包引用与实际 `sidebarLayout` 快照、命令顺序及键位覆盖，不含选区、代码或权限。应用方案由 Core 在一个事务内以 Settings 和 profile 双 CAS 写入，始终保留内置默认；缺包可诊断并保留布局快照。迁移事务及既有 v6 初始化建立数据库写屏障，拒绝旧连接复活通用 settings 中的物理插件字段。跨窗口更新在本地编辑期间保留 pending Settings，保存后消费；旧异步重载不倒退当前 revision。

插件工作台使用原快捷键目录，默认无键；各窗口只保存自有任务 ID，回选结果时读取统一任务事实，关闭时取消全部自有未完成任务。导航撤下旧结果，迟到结果不抢回文件区。“数据预览”动作按扩展名消费已保存的提供方偏好，无可用提供方时打开内置文件信息；选择文件不会自动运行插件，Quick Look 保持原通路。公共入口、限制和外部开发流程见[API 参考](docs/plugins/code-plugins.md)、[压缩与替代指南](docs/plugins/archive-and-overrides.md)及[独立开发记录](examples/DEVELOPMENT.md)。系统窗口验收、打包签名和 Windows 原生证据分别记录，跨目标编译不替代实机使用。

压缩编码属于独立 API 0.2 guest；Core 仍持有锚定输入、预算、唯一暂存输出、无损验证、journal、提交与历史。guest 使用顺序 token I/O，不能获得任意路径、Seek、rename 或提交权。Core 单次解码验证成员类型、名称、大小、SHA-256、CRC 与压缩流实际消费边界。最终授权检查与文件提交处于同一 Store Immediate transaction，闭包不嵌套 Store 调用；成功取得执行生命周期才获得清理权，失败重入不能释放别的任务。历史保留 manual／ai 来源，另存准确贡献、版本、hash 和 slot 的 provenance。

清单 v2 声明 `replaces` 和 `conflicts`，Registry 是唯一关系 owner。ZIP slot 必须由用户明确选择实际贡献；精确替代绑定双方贡献身份与包 hash，不按 handler 或名称推断。任一包声明互斥即双向约束；安装／启用等影响先生成绑定完整前态和 revision 的审阅计划，批准停用集合后一次 CAS 提交。取消零写入，过期需重审；更新、回退和同内容重装不继承旧替代同意。手工与 AI 审阅时冻结 provider，执行不临时重选；旧无 provider 压缩 API 明确失败，生产 native ZIP 编码已退役。

</spec-entry>

<spec-entry category="arch" keywords="plugins,material,glass,settings,conflicts,slots" date="2026-12-28" source="5327af7；crates/aether-core/src/material_plugins.rs, crates/aether-gpui/src/views/plugins/materials.rs, docs/research/2026-12-15-deepseek-harness.md">
材质使用 `MaterialPackage` schema 1。`contributes.material.source` 中 `native`、`wallpaper` 和 `toolbar` 各自独占。同来源冲突时整次安装或启用失败，用户需先停用原包。`backgroundPresets` 允许多个包并存，依赖当前启用且选中的窗口来源。预设按当前来源、独立包 ID、包内声明顺序排列，使用包 ID 和预设 ID 定位。点击时复核贡献仍有效。

官方清单从应用资源目录 `Plugins/Materials`（Windows 为 `plugins/Materials`）加载。`MaterialRegistry` 在原 Settings CAS 的 `materialPlugins` 中持有安装、启停和宿主来源。用户主动安装或替换材质包后默认启用，升级应用本身不改动既有状态。设置导入清除官方标记。设置同步时刷新 `VisualAssets.materials` 快照，绘制与设置读取当前贡献。原生窗口桥接和 GlassState 负责窗口渲染与回收，窗口效果同时要求插件启用、用户总开关和系统条件满足。静态包不执行代码，也不授予捕屏、网络或文件权限。
</spec-entry>

<spec-entry category="arch" keywords="plugins,permissions,component,surface,ai,remote" date="2026-12-25" source="plugins/official.json；sdk/aether-plugin-sdk/Cargo.toml；docs/plugins/README.md">
[代码接口](sdk/README.md)按能力区分：0.3 计算表面几何，0.4 参与行为链；0.5 只处理已授权的 AI 请求与响应，不接触密钥或网络；0.6 接收远程叶名与可见性位，不接收连接或文件内容。显示隐藏项时跳过远程筛选链。以上能力不等于通用文件访问权。
</spec-entry>

## 设置、输入与菜单

<spec-entry category="arch" keywords="settings,layout,appearance,surfaces,quick-access" date="2026-12-27" source="crates/aether-gpui/src/views/settings.rs；crates/aether-gpui/src/views/settings/navigation.rs；crates/aether-gpui/src/views/settings/appearance.rs；crates/aether-gpui/src/views/settings/theme_preview.rs；crates/aether-gpui/src/theme/mod.rs">
设置独占页面导航并提供淡色 Tonal“返回文件”，与侧栏 Filled 设置入口区分：210dp 分类导航、1280dp 限宽正文，导航图标统一包裹底形，滚动区域留出选中胶囊和 hover 阴影的绘制空间。导航标题下固定搜索设置，“常用”不预填。每个配置只在本机缓存最近 32 次设置分类访问，同一分类连续操作不重复计数，单纯打开设置不记录。再次进入时，访问至少两次的分类按频次、最近访问排序，最多显示四项；为空则隐藏整段。两列等宽、36dp 行高，过长的文字单行省略，无障碍名称使用完整分类名。展开箭头弱化为辅助色。所有设置仍按原有分类和子项展开，不隐藏能力。正文标题带分类图标与保存状态，描述先说明这一页解决的任务；设置保存状态只读展示，不产生额外持久字段。外观页按图标、右键菜单、主题、文件布局、侧栏布局、文字、已安装材质、壁纸分成独立表面：22dp 圆角、16dp 内边距、大类间 20dp 间隔，各自有图标和标题。组内保持紧凑，宽窗口三列、窄窗口两列，字体选择固定一行三列。主题区展示当前配色、真实工作台预览与模式选择，23 个 seed 直接可选，插件配色库与 15 个高级颜色分别展开，保存配置常驻其后；高级颜色同时只展开正在编辑的一项。预览只消费活动 Pane 已加载投影的最多 3 个条目、选区、交替行和当前主题；缩略图只复用已有缓存，未命中使用类型图标，不触发源文件读取、缩略图生成或修改选区。
</spec-entry>

<spec-entry category="arch" keywords="settings,menu,reset,initialization" date="2026-12-10" source="crates/aether-core/src/settings.rs；crates/aether-gpui/src/views/settings/context_menu.rs；crates/aether-gpui/src/views/settings/maintenance.rs；crates/aether-gpui/src/views/settings/diagnostics.rs；crates/aether-gpui/src/views/settings/files.rs；docs/aegis/plans/2026-12-07-menu-selection-reset.md">

外观中的右键菜单显式提供 MD（默认）／系统选择，接入设置搜索；`useSystemContextMenu` 仍是唯一样式字段，`menuPlugins` 仅拥有提供方。安装／启用不自动选系统，选 MD 保留插件状态，禁用／卸载提供方回到 MD。旧 profile 明确的系统选择保持，不做强制迁移。

“还原初始设置…”只位于“设置 → 系统 → 权限与诊断”页面底部的“初始设置”卡片；侧栏和文件行为页的重复执行入口已移除。文件行为的设置备份只提供导入与导出；组导航和精确搜索可定位权限页的原 `resetPreferences` 锚点。文件夹访问、可选完整磁盘访问、诊断和初始设置使用独立分组。Material 确认列明范围；取消和 Escape 零写入，提交前复核 revision、活动任务和本窗草稿，沿 Store CAS 写入默认 Settings，再通过既有 apply_workbench_settings 和广播更新所有窗口及壁纸资源。保留磁盘文件、收藏、标签、历史、远程连接、工作台记录和代码 Registry；声明式插件与 AI 配置随偏好还原。“恢复内置工作台”仅切回默认组合，不等同于这项广泛还原。交付不会主动执行初始化。

</spec-entry>

<spec-entry category="arch" keywords="settings,controls,sliders,terminal,scripts,shortcuts" date="2026-12-28" source="crates/aether-platform-windows/src/terminal.rs；crates/aether-core/src/settings/terminals.rs；crates/aether-gpui/src/views/terminals.rs；crates/aether-gpui/src/views/settings/files.rs；crates/aether-gpui/src/views/settings/numeric.rs；crates/aether-gpui/src/views/settings/maintenance.rs；crates/aether-gpui/src/views/settings/scripts.rs；crates/aether-platform-macos/src/terminal/startup.rs；docs/aegis/adr/implemented/feature/2026-12-04-settings-customization.md">
文件行为页把浏览习惯、预览与窗口分别组成连续设置行：24dp 外轮廓、2dp 行间隔，组标题放在表面之外；默认首页、终端和备份使用单层分组。设置页标题 32dp、常用开关主文字 15dp、辅助文字 13dp，以大小、留白和已有 tonal surface 建立层次。设置底布与导航使用 surface-container，内容分组使用 surface-container-lowest，强调色集中在当前数值、选中状态和操作。

数值设置全部使用 MaterialSlider，展示当前值、单位、范围与恢复默认；三种视图缩放保留各自范围和 10% 步进，其他数字保持原整数范围。字号 12–20px、字重 300–700 同样由滑块调整，实际作用于 Material 控件、文件主值与布局测量，预览及复位共用主题链。拖动只更新窗口局部控件与数值，松手后经现有 set_setting 保存；键盘每步提交，历史保留天数只在提交后触发清理。导入、重载与其他入口变更会同步到非拖动控件，Settings 仍是唯一持久状态。

强调色及 15 项颜色覆盖使用色块、只读 Hex 和可展开的二维调色盘；松手应用，覆盖可一键跟随主题。字体默认只显示当前值，点击选择才展开搜索与字体列表，按名称过滤、选中后收起，可恢复系统字体；首页与本地壁纸通过选择器设置。自定义命令和远程壁纸来源在编辑弹窗中输入，取消丢弃草稿，保存先验证再复用原链路。“文件行为 → 终端”集中展示当前应用、命令开关、命令、参数与启动脚本；“功能与快捷键”提供跳转。脚本按行常驻编辑，支持添加空行、选文件、独立勾选启停和删除；按勾选顺序合并为一次启动，简单命令以分号连接，跳过空行。旧 `customTerminalCommand`、`terminalArgs` 仍依次作为命令在逐行脚本之前执行，由该终端的 `terminalCommandsEnabled` 开关控制。macOS 配置入口直接执行，显示原命令并保留交互 shell；Otty 使用所选应用的 CLI。脚本文件不限后缀，当前目录内显示 `./脚本名`；macOS startup owner 检查执行位，对无执行位的文本读取首部，按 shebang 解释器及字面参数执行，无 shebang 使用 `/bin/zsh`，可执行文件及二进制仍直接运行。Windows 默认使用 Windows PowerShell，只有 `powershell.exe` 和 `pwsh.exe` 支持启动命令和脚本，其他自选应用只允许打开目录。程序不更改原文件内容或权限；导入待审阅脚本须自行审查内容和来源后明确启用。保存配色提供不重名的默认名称，可直接确认；同名替换保留配色身份。控件与保存的原始验证见[设置控件证据](docs/evidence/settings-controls.md)，逐行脚本及新设置见[追加验收](docs/evidence/ui-feedback.md)。

快捷键卡片在窗口宽度达到 1100dp 时分两列，窄窗单列，行高 40dp、按键胶囊 112×32dp、正文 14dp。点击胶囊录制，支持冲突提示、Escape 取消及单项／全部恢复。自选终端名称和删除按钮位于同一胶囊内，macOS 系统 Terminal 不可删除，删除当前项恢复 Terminal 自己的配置；移除有启动设置的应用需确认，清除对应配置，保留脚本文件；“选择其他应用…”为全宽 tonal 按钮。Terminal、iTerm、Otty 及自选应用通过平台解析真实 App 路径，复用既有应用图标缓存显示 28dp 图标，解析或读取失败时保留终端符号及名称。终端历史、脚本和键位覆盖进入唯一 Settings 文档及统一 JSON 导入导出。见[设置定制决定](docs/aegis/adr/implemented/feature/2026-12-04-settings-customization.md)。

工具栏和快捷切换条使用一致的 20dp 终端图标和单行高度。没有可用路径或图像读取、解码失败时回退通用终端图标，保留当前启动配置。单击复用文件操作的启动链路；右键或长按约 420ms 打开图标选择器，悬停显示名称，当前项有底色和圆点。点选或添加只切换应用，不启动。启动字段只代表当前应用，非活动应用的独立配置保存在同一设置文档的 `terminalProfiles` 中。切换时原子交换，原设置只归原选中项。导入时对所有配置禁用启动命令，脚本逐行标记待审阅。
</spec-entry>

<spec-entry category="arch" keywords="smart-actions,smart-organize,selection,plan,privacy" date="2026-12-26" source="crates/aether-core/src/ai/plan/organize.rs；crates/aether-gpui/src/views/ai_settings/organize.rs；crates/aether-gpui/src/views/ai_settings/overview.rs；crates/aether-gpui/src/views/ai_settings/review.rs；crates/aether-gpui/src/views/ai_settings/search.rs；crates/aether-gpui/src/ui_test/runner/organize.rs">
“智能操作”在文件菜单与工具栏使用同一入口，保留 `⌘⇧R` 和原有 `ai-assistant` 配置标识。`Scope` 区分智能整理、智能查找、目录工具和软件操作。目录工具以本地根目录为边界，后台扫描只返回审阅快照，不会提交模型。单向复制和废纸篓复用文件任务，按各项实际路径记录历史；确认前校验来源、目标、父目录以及保留件或新增子树，执行时再次核对。智能文件夹只存范围、查询和隐藏偏好。切换场景时作废上次请求、预览和发送授权；文件要求和软件要求分别保留。

“智能整理”打开时按面板顺序固定可重命名的选中项；本地目录无选区时固定全部符合条件的筛选结果。最多 5,000 个候选项，生成计划时另限 500 步，含新建文件夹。按类型整理默认显示“整理后”，以实际勾选项汇总各目标目录的文件数、拟建目录和保留项；可切换“整理前”，或进入分组调整去向。改派仅限计划已有分组，不能输入任意路径。批量重命名按前缀和位数生成编号，先对照原名与新名，再按需逐项修改，取消勾选不重排编号。两种规则只在本机运行，依赖随勾选调整，确认前不改文件。

“智能查找”只读当前本地面板已有的列表元数据，不调用模型或递归遍历目录。只匹配可重命名的普通文件，排除符号链接。名称片段、文件类型、本地自然日／月的修改时间和严格大小比较可组合，条件标签与输入框同步。仅有 1–5,000 个匹配项时可将全部结果按列表顺序转入整理，替换原范围并清除原选区授权，不直接执行文件操作。返回查找后，命中路径或顺序变动即作废旧的整理范围，必须重新转入。

“用 AI 描述”显示提供商、模型和范围。无选区或由查找转入时，发送范围内全部项目的名称、类型与完整路径须另行同意。请求还包含要求和目标目录路径，不发送文件正文。发送前复核提供商配置。模型只能提出受限计划或编号规则。按勾选步骤计算移到废纸篓的数量，与模型摘要无关；数量非零需单独确认，改选或修改计划后重新确认。直接确认模型计划按 AI 来源记录；复用编号规则转回本地编辑器，重新预览后按手工来源记录。两种来源共用操作历史，按实际回执决定撤销能力。
</spec-entry>

<spec-entry category="arch" keywords="smart-actions,software,settings,history" date="2026-12-27" source="crates/aether-gpui/src/views/ai_settings/software.rs；crates/aether-gpui/src/views/ai_settings/content.rs；crates/aether-core/src/ai/settings.rs；crates/aether-gpui/src/ui_test/runner/smart_actions.rs">
“软件操作”区分本机快捷操作和模型外观建议。本机预览不要求选中文件或配置模型。未选用模型时仍可填写软件要求，发送必须先配置并选择模型，草稿与文件整理要求分开。确认双栏布局后设左侧列表、右侧网格，保留活动侧；隐藏文件显示沿用 `showHiddenFiles` 偏好。插件入口只转到原管理页，不代为安装、授权或启用。

模型仅能调整主题模式、字号、字重、HTTP(S) 壁纸 URL。请求带这四项当前值与用户要求，不带文件清单。发送前与文件计划共用提供商复核；主题样例在主线程用候选设置的明暗绑定生成，撤回预览只显示将恢复的差异，不复用旧指令。Host 捕获旧值、revision 与计划身份；输入／场景变化撤销旧计划，审阅差异并确认后才写入。自 schema 4 起，同事务保存设置、公开备份、差异记录和壁纸引用，按字段冲突检查后撤回。成功的 AI 变更和撤回在“设置记录”展示，可导出变更前配置；普通手动保存沿用原 CAS。确认前准备壁纸图像，提交后保留资源以支持断网回退和重启；JSON 不包含图像，完整备份需保留 profile 内的资源目录。多窗口同步已提交设置并保护未保存草稿。见[AI 设置决定](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)。

智能整理、智能查找、软件操作和设置记录共用当前项选中样式，仅当前入口使用 Filled 并设置 `aria_selected` 为真。设置记录为不可压缩的独立条目，内边距与条目间距均为 16dp，使用主题表面和细边界。标题／状态、时间版本、字段前后值和操作分别分组，差异按字段、旧值、箭头、新值对齐；长值单行省略，完整数据仍由原记录与导出保存。
</spec-entry>

<spec-entry category="arch" keywords="ai,textarea,file-menu,list-sort" date="2026-12-26" source="crates/aether-gpui/src/views/ai_settings/content.rs；crates/aether-gpui/src/views/ai_settings/instruction.rs；crates/aether-gpui/src/state/list_columns.rs；crates/aether-gpui/src/views/files/list.rs；docs/evidence/ui-feedback.md">
“智能操作”标题为 21px，模型请求的目录路径单行省略；输入框使用 `TextareaState`，默认 3 行、Enter 换行、拖动 3–12 行，编辑仍使旧计划失效。应用内取消统一 tonal 胶囊。空白右键保留选区；粘贴仅在真实文件剪贴板有内容且存在本地目标目录时启用。列表 9 列均提供排序标记与升降序，标签排序读取同一 Store 元数据，上次打开使用已有应用记录。新建文件／文件夹、重命名和压缩从名称输入直接预检并提交，冲突留在输入框内；压缩单选默认 `原文件名.zip`、多选默认 `归档.zip`，存在同名时递增。文件菜单的普通移到废纸篓操作直接提交共享任务并记录系统回执，具备精确位置和身份的项目可在应用内恢复。将其他系统服务动态消费到 Aether 菜单仍处于[研究阶段](docs/finder-services-feasibility.md)；向 Finder 提供“在 Aether 中显示”的官方插件已按本文上方 Finder Services 合同交付。
</spec-entry>

空白右键在保留 Pane 选区的同时固定显示空白菜单，文件行／网格卡片右键显示文件菜单。输入命中产生 Directory／Selection 目标，Material 和系统菜单共用；取消选择按真实选区启用，空白处新标签／窗口和终端使用当前目录。原快捷键仍作用于选区。

<spec-entry category="arch" keywords="toolbar,view-switcher,selection,contrast" date="2026-12-26" source="crates/aether-gpui/src/views/chrome/toolbar/view_switcher.rs；crates/aether-gpui/src/views/chrome/toolbar/actions.rs；crates/aether-gpui/src/ui_test/runner/toolbar_layout.rs">
列表、网格、分栏始终有且只有一项选中。移动选区使用实心主题色 `PRIMARY` 和配套图标色 `ON_PRIMARY`。即使启用玻璃工具栏、移开指针或焦点离开，当前视图也应清晰可辨。

预览侧栏、显示隐藏文件和双栏布局是独立开关。普通工具栏上开启为 Tonal 胶囊，关闭为 Standard。预览和隐藏文件状态分别取 `show_preview` 和 `showHiddenFiles`；从侧栏关闭预览时，工具栏状态同步恢复。
</spec-entry>

分类切换只挂载当前页面，位置使用 Material `DefaultSpatial`、透明度使用 `DefaultEffects`；静止后换页从 12dp 位移入场，连续改选沿用当前进度，立即响应当前页操作，不排队播放或保留旧表单。Reduce Motion 将空间位移直接就位，透明度保持有界并结束。动效状态只存窗口局部进度，保存仍由原有 Explorer/settings 链持有。见[本轮实施与验收计划](docs/aegis/plans/2026-12-03-md3-settings.md)。

<spec-entry category="arch" keywords="settings,search,quick-jump,guide" date="2027-01-01" source="crates/aether-gpui/src/state/quick_jump.rs:4；crates/aether-gpui/src/views/quick_jump.rs:348；crates/aether-gpui/src/views/settings/search_catalog.rs:390；f4bcc16">
文件页目录搜索和快速前往共享 `s::` 前缀，接受全角冒号和 `set:`。完整前缀才进入快速前往的设置模式；目录查询恢复到输入前，普通关键字和插件表格筛选保留原行为。已打开标签与收藏仍走原匹配，异步返回不覆盖设置结果的选中行。

设置页和弹窗共用可见项目录。只在搜索时追加操作指南的中英文标题、当前译名和别名，设置优先，不将指南正文纳入匹配。选定后共用 `jump_to_setting`。指南标题用作窗口内定位键，按需展开所在主题，不覆盖已展开的其他主题。
</spec-entry>

<spec-entry category="arch" keywords="settings,search,navigation,anchor,window-state,guide" date="2026-12-10" source="crates/aether-gpui/src/app.rs:108；crates/aether-gpui/src/views/settings/search.rs:10；crates/aether-gpui/src/views/settings/search_catalog.rs:209；crates/aether-gpui/src/views/settings/navigation.rs；crates/aether-gpui/src/views/settings/guide.rs；crates/aether-gpui/src/ui_test/runner/settings_position.rs；docs/aegis/adr/implemented/feature/2026-12-04-settings-customization.md">
设置追加“操作指南”，原分类编号保持，按 15 个功能主题展开／收起，末尾读取当前实际快捷键。内容与渲染归 `settings/guide`，展开实体由当前窗口的 `SettingsSearch.guide_expanded` 保留，离开设置仍保留，不写入偏好。

设置分类栏的子项默认收起，展开后按设置组浏览。导航从既有可见搜索目录按组名去重，使用第一个可见入口的 target／reveal，不另建目录；具体字段继续通过精确搜索定位。标题下常驻搜索框，主区显示匹配设置、分类路径与数量。目录按中英文名称、当前翻译、关键词及实际快捷键过滤，多词同时匹配；材质、主题与独立媒体尺寸只纳入当前可呈现的控件，缺少材质时保留插件入口。点击或方向键选择后 Enter 切换到原分类，展开高级颜色／配色库，使用实际布局锚点滚动并高亮约 3 秒。展开请求消费后允许手动收起，不持续强制打开。Escape 和清空恢复分类页，设置页的 `⌘F` 聚焦设置搜索。

`Explorer.settings_section` 保留本窗口当前分类；`settings/search.rs::SettingsSearch` 持有查询、结果选择、各分类 `content_scroll`、导航／结果／保存配色的滚动位置，以及分类、高级颜色、当前颜色、配色库、字体列表和指南的展开 Entity。页面只挂载当前分类，离开设置、返回或改选分类不会销毁这些窗口状态；新窗口从独立默认值开始。`settings/search_catalog.rs` 只描述入口与匹配，开关、数值、文本与颜色沿原控件提供生产锚点；定位不读取测试探针。搜索、跳转和展开不保存 Settings，不进入导出或工作台，不建立数据库或磁盘索引。`settings-position` 的指南深滚、分类往返、二窗隔离、高级区与更多配色路径由独立原生场景验证。
</spec-entry>

目录 Cmd 单击新标签、Cmd 双击新窗口，使用系统双击间隔；第二次按下即取消待开的标签，派发前复查源页面、标签、栏和位置。列表、网格、Miller、侧栏目录、首页驱动器／最近目录共用 `interaction/directory_open.rs`，显示勾选框时，点行只移动焦点，不改勾选或范围锚点。方框独立命中，Shift 点方框可选范围。没有勾选时，点行提供单项预览与操作目标，不计入底栏勾选数。右键未勾选项目时清空原批次并只针对该项；隐藏勾选框后保留行选择。文件菜单的复制与传送组紧接打开组，选择三项下移且无标题；双栏移动图标明确指向目标栏。

2026-11-30打开方式：Material及系统菜单均为级联子菜单。LaunchServices提供唯一兼容应用列表，精确默认App先纳入并去重；默认应用是首行独立组，其余兼容应用在下组，底部管理入口保留选择其他应用和修改默认关联的原对话框。点应用直接打开当前选中的单个本地文件。`views/contextmenu/open_with.rs`统一应用项顺序与动作ID；级联状态携带Context/Operations来源，关闭中的另一入口不能撤销当前入口。MaterialContextMenu只桥接既有MenuPopup级联能力，不另建定位或键盘状态。

打开方式悬停父行直接展开，移入子菜单保持，移到其他同级行收起且不激活该行；同帧快速移动按最后目标收敛。子菜单和管理弹窗分别以20dp、32dp显示同一真实App图标；平台主线程读取NSWorkspace图像并输出最多64px PNG，目录加载时缓存，绘制只消费缓存。系统菜单同步使用同一应用路径显示图标。复制文件路径位于复制文件名下一行，保留⌘⇧C、多选换行与原动作ID；滚动菜单右侧轨道和内容预留统一为8dp，快捷键/子菜单箭头不再被额外20dp推离边缘。

应用内右键、文件操作、空白区及打开方式子菜单统一使用 Standard 样式。菜单直接消费当前主题的低彩度表面：浅色 surface-container-low、深色 surface-container-high，outline-variant 细边缘和阴影区分浮层。勾选项使用 secondary 的 12% 状态层与 on-surface 前景，普通 hover 沿用 8% on-surface。theme::menu_colors 从当前 paint 计算，无新增配置或颜色状态；各入口共用 themed_menu。MaterialMenu 的可选 surface_color/selected_colors 接收解析结果；已有 selected_roles 和默认样式保留，最后调用的选中配色生效。文字、图标、快捷键和状态层使用同一前景，危险动作优先使用 error；禁用内容统一为 38% 强调度。默认仍使用 Material 菜单，显式启用 macOS 系统菜单的偏好继续有效。外部点击、Escape 和窗口失活关闭菜单，隐藏级联不占命中区。子菜单独立按窗口可用高度限高，优先首行对齐父项，遇上下边界整体移位；短列表完整显示，长内容滚动。共享 MenuPopup 拥有整个级联的定位与点击区域。

系统NSMenu由平台准备并持有view/window/菜单对象，在main run loop追踪，oneshot异步交付动作；追踪期间既不持有GPUI状态借用，也不占住main dispatch queue。三点标签菜单与文件系统菜单共用此生命周期，关闭后才经原窗口和实体派发原动作，失效窗口不接收迟到结果。

文件、操作及打开方式的 Material 菜单通过局部 MenuDensity::Desktop 使用 32dp 行高、较小字体和图标，其他 MaterialMenu 消费者保留原默认值。macOS NSMenu 使用 12pt 字体和 14pt 图标，级联同样生效，动作 ID、禁用及键盘语义不变。

系统共享复用 `FileAction::Share`，工具栏、Material 与原生文件菜单冻结同一份本地选区。后台检查路径与对象身份，任一失效时整批拒绝；平台 `share.rs` 唯一持有文件 URL、选择器与 delegate，在主 run loop 展示 `NSSharingServicePicker`。等待期间不持有 GPUI 借用；系统报告取消或选中服务后释放窗口 pending。完成只表示关闭或选定服务，投递结果由 macOS 负责。沿用上述原生菜单时序约定，不建立自有服务列表或文件传输执行器。

2026-12-01快捷传送：右键与文件操作菜单共用“复制到…”“移动到…”，冻结源路径与身份；窗口目标草稿提供最近8个成功目标、收藏、本窗口已打开目录、名称筛选、绝对路径和~/路径、异步系统目录选择及新建子目录。Enter与“检查此路径”仅预检，明确确认才提交；切换目标/策略或关闭使旧计划失效。创建是独立记录操作，取消传送仍保留新目录。最近目标由Native/manual成功Copy/Move历史派生，撤销和清理同步失效；历史目录身份缺失始终标“待确认”，身份变化阻止直接使用，不新增持久表。

`views/transfer_target.rs`拥有目标交互，`state/transfer_target.rs`保存窗口草稿；`views/file_tasks.rs`经既有AppServices/TransferManager提交任务并按TaskId绑定来源及完成上下文，普通粘贴显式传入剪贴板快照。终态刷新保留源查询、筛选、选区与滚动锚点，Move只消费实际移走的剪切项，跨卷仍复制并保留源。三秒普通提示提供目标或详情动作，操作历史保留定位入口；新结果标签按实际输出身份选择，局部显示隐藏输出。定位请求属于Pane，同位置刷新迁移generation，导航/关闭自然释放，成功撤销的输出不再定位。历史安全重试仍未实施。

操作历史是可查询的紧凑列表：直接显示操作类别、文件名／来源与目标、数量和结果，支持搜索、状态与操作类型组合筛选及分页；详情继续展示完整路径和逐项结果。中文界面将状态、数量和已知不可撤销原因转为中文，保留用户文件名与自定义文本。

## 任务、文件操作与恢复

<spec-entry category="arch" keywords="transfer,preflight,identity,conflict,receipt,delete" date="2026-12-31" source="005e5fa；204e554；crates/aether-gpui/src/views/transfer_target.rs:22；crates/aether-gpui/src/views/operations.rs:305">
传送方向取发起时的来源和所选候选的类型，不从路径反推栏号。多目录暂存区按实际来源展示；相同末级目录向上补到可区分的父级。显示名称不参与执行。

两条入口共用 `TransferImpact`：按顶层项目的目标路径和对象身份区分新增、目标已有、来源重名和原地移动。快捷传送遇到 `Abort` 冲突时，用 `Skip` 取只读清单，草稿只留摘要与目标身份。换目标撤销替换选择，切策略重新预检，核对来源、目标目录和同名对象后仍需确认。普通粘贴和拖放遇到冲突时冻结清单，选择策略后复核再执行。两条入口均禁止自覆盖和多来源互相覆盖。

通知与历史按执行回执统计，替换计入成功数，撤销另读恢复结果。移到废纸篓仍直接执行；永久删除确认同时列出所选数、含子项总数及字节容量，沿用原有清单校验。
</spec-entry>

<spec-entry category="arch" keywords="tasks,cancellation,volume-recovery,history-deletion" date="2026-12-31" source="63df78c；crates/aether-gpui/src/views/tasks.rs；用户任务面板与历史删除要求；crates/aether-core/src/transfer.rs；crates/aether-gpui/src/services/task_execution.rs；crates/aether-core/src/history/deletion.rs">
工具栏列表图标打开 504dp 宽任务面板，默认有任务高 488dp、空态高 234dp。拖动左下角可调整宽高，上限受视口约束，尺寸仅当前窗口记忆。长标题最多两行，悬停查看全文，路径中间省略。面板显示活动数量、排队／执行／停止、进度和涉及路径；列表在面板内滚动，保留全部活动任务和最近 10 条已完成、失败或取消任务。复制显示真实累计字节和已确认总量；目录总量未知时只显示已传字节／条目，同卷移动明确为元数据移动，不伪造百分比。左下操作历史入口保留。TransferManager 是任务事实的唯一 owner；AppServices 保留共享双槽执行限制，每个文件操作使用专属线程。Queued 取消立即完成且不调用操作；运行中保持 Cancelling 并占有槽位，直到真实读写和清理返回。Windows 通过线程句柄请求 CancelSynchronousIo，无待取消 I/O 时有界间隔重试，一旦请求接受即停止重试以免重复打断清理。目录枚举和详情统计继续由原 Pane 请求拥有，未合并到文件操作队列。

macOS 的停止中任务只对已关联、可弹出且缓存身份完整的非系统物理外置卷显示“恢复磁盘”。面板、确认框和执行入口共用 `can_force_eject` 判断。明确确认后请求停止所有文件操作，再独立执行强制弹出整盘；不等待文件任务槽位。平台以带超时的 diskutil 查询重新核对 UUID、设备和挂载点，然后请求强制弹出。不再次 stat 无响应卷；失败或超时不宣称成功，也不替工作线程生成终态。确认框说明未写入数据可能丢失、系统确认前勿拔盘。Windows 目前提供线程 I/O 取消，设备级强制弹出仍不支持。

历史顶部“删除记录…”冻结当前筛选的全部记录，跨分页统计；没有筛选则选择全部。确认框显示数量及失去历史撤销能力，确认后只删数据库历史，不触碰文件。删除与撤销复用 undo 锁并在单一事务中核对快照；正在撤销或确认后变化的记录令整批失败，新记录不加入已打开的确认。既有单条删除保留。
</spec-entry>

<spec-entry category="arch" keywords="file-operations,undo,trash,identity,ai" date="2026-12-25" source="1e38fdd；6c25a9d；crates/aether-core/src/operations/staging.rs；crates/aether-core/src/ai/plan.rs">
2026-12-04 粘贴与撤销：普通 Copy／Move（含粘贴、拖放、副本）预检成功直接提交共享任务。同名时显示完整来源／目标及“同时保留、跳过、替换、取消”，策略只用于本次；Enter 不替用户选择。同目录复制禁用替换自身，选择期间源或目标身份变化则停止。`⌘Z` 在文件工作区查询 Store 最近原生操作，复用 revision、身份检查及 `undo_session`；查询不受历史面板筛选／分页影响，文本控件保留自己的撤销。最近操作不可恢复时说明原因，不跨过它撤销更早操作。MacTrash 用 NSFileManager 返回的精确项目 URL 和记录身份恢复，不列举或打开整个废纸篓；原位置占用或回执对象变化时明确失败且不覆盖。旧无回执记录、替换及永久删除仍不可撤销。撤销摘要读取 undo_state，真实恢复才计为成功。

macOS 直接移入废纸篓、撤销创建或复制、替换后清理都先选同卷受信暂存位置，向系统交接前复核祖先目录和项目身份。没有合适位置时停止，不改成跨卷复制删除或永久删除。失败时只退回原对象，不覆盖新占位；原位置被占用时，仅在核实暂存路径与身份后给出取回位置。替换已生效但旧项清理失败时，保留新文件并单独说明清理结果。

AI 计划显式批准目标目录时，将解析后的目录身份与预检捕获的实际父目录对照，变化则拒绝执行。见[文件操作决定](docs/aegis/adr/implemented/feature/2026-12-04-file-operation-interactions.md)和[分版本复验](docs/evidence/2026-12-25-community-and-draft.md)。

ZIP 操作入口先验证全部内容并写入私有暂存目录，再按顶层项目复用 core commit 的 Abort／KeepBoth／Skip／Replace。KeepBoth 使用实际空闲名称并记录全部输出供撤销；Replace 核对预检时的目标身份。既有 extract_zip 直接调用继续采用 Abort，不改变旧调用合同。
</spec-entry>

## 远程访问、删除与数据保留

<spec-entry category="coding" keywords="remote,history,protocol,search,reconnect" date="2026-12-26" source="crates/aether-gpui/src/views/dialogs/remote/history.rs;crates/aether-core/src/remote.rs;crates/aether-gpui/src/ui_test/runner/remote_history.rs">

“连接服务器”首次进入表单，有保存记录时先显示可搜索列表。协议、账号与路径用于区分同名连接，唯一匹配可按回车连接。列表和侧栏按最近使用或保存时间排序。只读协议成功打开起始目录时，用连接 ID 和 revision 限定行时间更新，不重写配置或凭据；只测试、失败和过期请求不提序。SMB 沿用系统挂载成功后的保存流程。搜索不写入连接记录。

</spec-entry>

<spec-entry category="arch" keywords="smb,netfs,mount,remote,credentials" date="2026-12-04" source="crates/aether-core/src/remote/smb.rs;crates/aether-platform-macos/src/smb.rs;crates/aether-gpui/src/views/network/smb.rs">

SMB 地址与保存连接归 core RemoteConnection，支持主机及共享地址；凭据必须单独输入，不接受 URL 内密码。平台 NetFS 异步挂载负责系统认证、钥匙串、共享选择与取消，返回挂载路径后 UI 导航至 Location::Local，多个共享分别开标签。保存地址和用户名，不向配置写入密码；已保存 SMB 连接重走系统挂载。SFTP／FTP／WebDAV 继续沿原只读远程浏览器，SMB 不进入该请求通道。

采用系统挂载可复用 macOS 身份与已有文件操作，而独立 SMB 客户端需要重复实现认证、共享发现和文件写入。持久化仍为既有 RemoteProtocol JSON，不升级 schema；当前隔离夹具验证挂载返回后的完整应用链，真实 NAS 的认证、断连和服务器兼容性尚未验收。

</spec-entry>

<spec-entry category="arch" keywords="providers,ollama,models" date="2026-12-27" source="crates/aether-gpui/src/views/providers/editor.rs">
AI 提供商类型固定 Ollama／OpenAI／Claude，新建默认 Ollama，预填可修改的名称和 http://localhost:11434，API Key 可选。切换服务时清除旧凭据输入与模型选择，不覆盖自定义名称；新建 Ollama 在主动刷新且仅返回一个模型时自动选中。已保存列表稳定按 Ollama 优先展示，执行仍遵循明确选择的提供商。Magpie 推荐入口读取公开端口配置并探测 `/api/hello`，复用 OpenAI 模型协议；不读取网关私钥。模型刷新使用草稿和凭据绑定校验，单一下拉支持搜索、单选、加载／空态／错误；关闭或修改服务身份使旧请求失效。AI 等待使用单段 8 秒增长波浪，未知进度语义不变，Reduce Motion 静止。
</spec-entry>

界面错误由 i18n 的 `UiError` 携带结构化 kind／code／用户路径，后台保持数据，回到前台按当前语言及导入包转换。导入警告另保留兼容的持久诊断字符串；可见摘要、历史错误、系统材质原因和状态提示使用本地化入口。文件名、路径、模型名和模型正文按原值显示。

永久删除默认关闭。开启“文件行为 → 删除保护”后，文件菜单在“移到废纸篓”下方显示入口；每次先清点并冻结实际对象树，再专门确认路径、项目数、容量及不可恢复提示，普通 Enter 不触发删除。准备阶段可取消，执行前整批校验身份；符号链接仅处理链接本身，拒绝根目录、父子重叠及跨挂载边界。执行用私有暂存与 no-follow 操作，只删除已确认项目，失败恢复剩余对象且不覆盖新占位者；部分删除明确报告已删与保留状态，不提供撤销。共享任务将结果保存为独立的 `delete` 历史类型。

<spec-entry category="arch" keywords="file-trays,collect,transfer" date="2026-12-28" source="crates/aether-core/src/storage/migrations.rs；crates/aether-gpui/src/views/dialogs/file_trays.rs；crates/aether-gpui/src/state/file_trays.rs">
多个文件暂存区：Store 持有 profile 共享、跨重启的命名本地引用，最多 32 个区、合计 500 条。窗口的 `state/file_trays.rs` 只保存面板快照、勾选和 generation；工具栏和选区的暂存动作冻结可用本地选区，收集时展示来源、文件名和大小或文件夹标记，首次可免命名，建区与写入引用共用事务。收集成功只展示名称、原件去向和“完成／管理暂存区”。管理时按需展开新建或改名，编辑及确认清空、删区期间不能发起传送或暂存。无可收集选区时直接进入管理，收集时也可切换到管理。复制或移动使用打开面板时的活动栏目标。两列各自滚动，溢出时常显滑块。右侧以文件名和来源目录区分同名项，悬停查看完整路径；清空和删区明确确认，所有引用管理均不碰原件。多区合批按路径和对象去重；失效或换对象整批阻断，同对象当前版本供本次预检。冲突策略出现后保留修改入口，更换策略重新预检，取消不提交。
</spec-entry>

暂存区在 schema v2 追加两表；v3 扩展操作历史约束以保存永久删除，v4 增加 AI 设置记录与壁纸引用，v5 分离侧栏 Registry，v6 增加代码插件与工作台方案，v7 更新代码插件 Registry 格式，v8 为最近记录增加访问权重，当前 v9 增加目录间的访问关联。升级先做包含已提交 WAL 的一致性备份，再事务迁移；备份或迁移失败保留旧库，恢复旧二进制时使用迁移前备份建立独立 profile。复制保留暂存引用；移动由共享任务在记录历史后按本次真实 `Moved` effect 精确清理，跳过、失败、取消、跨卷保留源及后来重新加入的引用不清理。任务不依赖发起窗口，Store 更新广播给所有已开面板。普通传送／剪贴板执行语义不变，设置 JSON 导出不含暂存区。见[持久暂存区决定](docs/aegis/adr/implemented/feature/2026-12-03-file-trays.md)、[永久删除历史与恢复](docs/aegis/adr/implemented/feature/2026-12-03-permanent-delete-history.md)、[AI 设置恢复](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)及[插件平台决定](docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md)。

实现入口：`src/theme/mod.rs`负责palette和主题过渡；`src/views/expressive.rs`统一shape与进度部件；`views/chrome.rs`、`files.rs`、`operations.rs`消费实际状态。不得仅在文档或截图里加动效而让应用仍使用静态矩形。
