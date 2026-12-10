# 文件操作与设置体验修正

<spec-entry category="debug" keywords="windows,archive,source,mode,xwin" date="2026-12-10" source="用户要求继续完成本机可做的非拼音剩余项；cargo xwin check：operations/archive.rs:382 E0609">
本机续作使用已安装 cargo-xwin 0.24.2 与已缓存的 Windows SDK／CRT，不再把缺 windows.h 视为不可推进。目标检查已越过 aws-lc／reqwest，发现共享归档读取 Windows Source 缺失的 mode 字段。canonical owner 为 fs/anchored_windows.rs 的 Source::at：补齐与 Unix Source 相同的字段合同，Windows 文件映射为 0644／只读 0444、目录 0755、符号链接 0777；这是归档可移植权限，不冒充 Windows ACL，目录只读属性不等同子项写权限。权限从已有 anchored file handle 获取，不重新按用户路径打开，不修改原文件。

TDD Route strict；ArchitectureReviewRequired yes。RED 为实际 MSVC 目标编译；先补 Windows Source::open 的普通／只读／目录模式回归和 macOS 归档权限兼容测试，再以最小字段初始化修复生产。Unix Source、归档 broker、ArchiveEntry IPC／Settings／DB 不改。依次执行 core archive 回归、cargo-xwin 平台与共享 UI 目标检查／Clippy；新发现的本仓库编译缺陷继续在其 owner 修复，缺少外部 SDK 工具的独立条件准确保留。独立 target/windows-local-check 保留本轮所需缓存，最后移入回收站，只留最新本机程序和包；不运行 Windows App，不终止 build51 原 profile 进程，不推进拼音。

修改前已读取三种相邻模式：Unix Source 在 no-follow stat 时保存 0777 权限；ArchiveIo broker 只传 Source 的已捕获权限；平台 AtomicFs 仅在 Unix 复制真实权限。修复恢复已有跨平台合同，没有新 API owner／fallback／依赖。若正常程序需重新打包，递增 build52，先备份并验证再切换。真实 Dock 菜单选择补充独立原生输入证据，原 61 项有效隔离验收不重复。

续跑共享 UI 的 MSVC all-targets 已发现第二组 RED：settings.rs 的分类9调用 macOS-only Finder Services renderer；Windows 窗口三灯 tests 的 super::* 间接导入 GPUI test 宏，造成属性递归。修复在 settings 原 owner 统一 section_available 给侧栏及搜索，renderer arm 添加原平台条件；tests 改用明确的常量／枚举导入，不提高 recursion_limit、不添加兼容 stub。新增平台可见性测试并复用三灯3项。macOS 分类编号和运行行为不变，Windows不再显示无实现的访达服务入口。
</spec-entry>

<spec-entry category="quality" keywords="feedback,icons,density,settings-position,language-update" date="2026-12-10" source="用户实际截图四项反证；ui_test/runner/feedback_polish.rs；ui_test/runner/settings_position.rs">
build 51 最终以实际绘制和离页往返作为验收。普通图标按卡片可用宽高及标题空间计算，并移除 thumbnail 内部 80px 上限；媒体封面保留原合同。列表密度复用 NumericControl 的草稿、松手提交、复位和 Settings CAS，0–3 只作控件值，持久值仍为 relaxed/normal/compact/ultra。列表、网格、分栏用独立标题和分隔线。终端名字经平台 owner 解析已安装应用路径，复用现有 App 图标缓存；图片实际绘制后截图验收。

设置分类仍归 Explorer.settings_section，当前窗口的 SettingsSearch 强持有各分类与侧栏滚动句柄、配色和指南展开 Entity；不保存短期导航至 Settings 或导出文件。先复现指南 -700px 往返归零及更多配色收起，再验证两个入口、独立分类和独立窗口。已安装官方语言包提供显式“安装随附版本”原行操作，更新版本与翻译但保持所选语言。旧重置重复入口退役，初始设置只在权限与诊断页。

原生菜单验收区分静态 MenuItem 与 AppKit 实际 update 后的启用状态；永久删除偏好关闭时使用无 handler 的禁用动作，执行层原有确认保留。无窗菜单场景等待原生主窗口关闭消息处理完毕后再派发，避免把同一事件循环的临时主窗口误当用户操作。Windows 最大化/还原使用 IsZoomed 的即时状态，ShowWindow 返回 0 不误报错误。拼音定位继续暂停；不运行 Windows App，不修改真实 profile 和权限。
</spec-entry>

<spec-entry category="quality" keywords="tasks,terminal,grid,settings,zoom,secret" date="2026-12-09" source="用户六项追加与文件视图分组截图；crates/aether-gpui/src/views/tasks.rs；crates/aether-gpui/src/views/settings/appearance.rs；crates/aether-gpui/src/views/providers/editor.rs">
目标：复制粘贴展示真实进度和可找到的完成任务；网格非媒体图标去圆形底板、放大并保持左上布局；已选择的非可执行脚本可经解释器执行；API Key 可显隐；Cmd+滚轮缩放默认开启且可关闭；返回设置保留分类、滚动和展开位置；列表/网格/分栏分别分组并统一滑条。

范围与设计：沿 Material 控件、Core Settings CAS、Pane 选区、共享 TransferManager/Store 与原终端启动 owner。列表密度保留 relaxed/normal/compact/ultra 四个存储值，仅以四档离散 MaterialSlider 表示。列表组放缩放/密度；网格组放缩放/宽高/间距/媒体尺寸；分栏组放缩放/宽高，标题和分隔线区分。新 wheelZoomEnabled 默认 true，仅限制鼠标修饰键+滚轮，不关闭键盘 +/- 或设置滑条。设置位置为窗口内临时状态，不污染用户偏好/导出/工作台。API Key 显隐只改变当前输入的 masked，关闭弹窗后恢复隐藏，不读取已保存凭据。卡片保留外形、复选框、媒体封面与标签，只去图标的圆底。

诊断：paste 入队完整但面板过滤终态、未展示 bytes；终端 scriptPath 已保存但直接 exec 0600 文件会失败；设置 keyed ScrollHandle 随页面卸载丢失。由原 owner 修复，不造任务历史第二份存储，不延时/虚构进度，不 chmod 用户脚本。

TDD Route strict；ArchitectureReviewRequired yes。root 负责设置/网格/密钥及集成；terminal_script_fix 负责原生终端脚本合同及测试；transfer_progress 负责 Core progress 与任务面板及测试。技能 dispatching-parallel-agents 明确允许独立域并行。共享 app.rs、runner.rs、翻译、INDEX、manifest、总体文档由 root 独占。所有 worker 不重启 app、不修改真实用户文件、不 commit/push。

步骤：各 owner 先读三个现有模式并最小 RED；修原 owner 后测试 GREEN。root 增真实窗口场景检查滚轮开关保存/导出与重启、三组滑条/密度、返回位置、Key 显隐/重开隐藏、网格图标几何和媒体邻居。运行终端与任务 worker 的独立场景以及 Shift 相邻回归。完成 GPUI/Core/平台定向测试、Clippy/fmt 后统一打包 build 48，签名ZIP、隔离启动并沿用户原 profile 重启；用户工作中的 build46 保持到最后统一切换。build47 已构建验收但尚未替换运行进程。

退役：完成任务被全部过滤、复制进度只显示 top-level 条目、绑定脚本总是直接 exec、设置位置只由挂载状态持有、密度按钮组和无分组尺寸混排的旧路径分别移除。原 task/history、持久密度值与已有主题/插件/用户文件保留。拼音方案已按本规范实施；Windows 继续只做源码合同与 CI 检查，不做原生 GUI 验收。仍待正式 Developer ID 候选包上的签名、公证、更新和 TCC/FDA 连续性证据。
</spec-entry>

<spec-entry category="quality" keywords="settings,groups,i18n,release,non-pinyin" date="2026-12-10" source="用户要求侧栏颗粒度收粗及继续非拼音收尾；search_catalog.rs；native.rs；terminal/startup.rs">
最终收尾以 build 51 承接 build 50 的本地候选。侧栏只展示设置组：在既有可见搜索目录中按组名去重，使用第一个可见入口的 target 与 reveal；具体字段继续只由精确搜索承载，不新增导航目录或偏好字段。普通外观为八组，安装材质后按既有 gating 增加表面材质。首个导航合同先失败于旧四十字段，再实现去重；覆盖主题、媒体尺寸与材质的同名组以及高级颜色展开。真实窗口验收包括组级跳转、精确字段搜索、设置列及文件表头拖动、工具栏拖动，并确认表头拖动不改变排序或宽度。复用现有快捷键自定义后恢复场景；增加菜单共享动作的新窗口、前往及全部窗口关闭后重开设置场景，实际 Dock 点击与动作链证据分别记录。

旧 terminalArgs 与 customTerminalCommand 均保留导入和执行合同，界面说明实际执行顺序及 terminalCommandsEnabled 总开关，推荐新命令使用逐行启动脚本。法、俄、日、韩同步本轮文案，并补齐操作指南现有静态标题和内容的翻译；维护同一英文基线键、格式占位符与语言包生命周期。README、插件指南、操作指南、STATUS 与证据索引对齐真实功能及版本，最新候选验收后统一打包、沿原 profile 重启、清理历史产物、完整备份、精确提交推送并读回远端。

编辑前复杂度检查：导航目录与导航渲染仍由原 owner 管理，仅增加分组投影，无新状态源；列表与工具栏复用同一拖动模型与 Settings CAS；菜单动作复用已存在的窗口／导航入口。架构审查关注动作冒泡、无窗口恢复、列排序／调宽竞争。拼音增强明确暂停，源文件和独立 WIP 不进入本轮；Windows仅源码／逻辑，不要求实机应用验收。正式 Developer ID、公证与授权连续性保留发行环境边界，不将本机 ad-hoc 预览等同于正式发行。
</spec-entry>

<spec-entry category="quality" keywords="settings,navigation,reorder,dock,parity" date="2026-12-10" source="用户完整追加清单；续作逐项核对 settings/list_columns.rs、toolbar.rs、settings.rs、native.rs、settings.rs 默认值">
补漏范围：上下箭头不满足拖动排序；搜索跳转不替代默认折叠的侧栏子项；菜单栏不替代 Dock。复用 GPUI typed drag/drop、原 Settings CAS 和 search_catalog，不建立第二种排序／定位模型。列与工具栏拖柄拖到目标行即移动至目标序号，保留箭头键可达；列表表头也支持列重排且不干扰调宽和排序。侧栏每分类有展开按钮，默认收起，子项来自可用搜索目录，点击复用 jump_to_setting。权限、诊断、初始设置继续独立 settings_group，明确其卡片背景与说明。Dock 用 GPUI 公开 set_dock_menu；无窗口时新建／前往仍可创建默认窗口。系统文件菜单在废纸篓后提供永久删除，沿原动作开关和确认。enableMultiWindow 新profile默认 true，旧偏好不迁移，说明只控制 Cmd/Ctrl+N，显式新标签/窗口不受影响。

Windows 三灯由应用标题栏在左侧绘制，分别调用现有关闭协调器、minimize_window 和平台 toggle_maximize，关闭保留任务保护；绿灯使用即时 IsZoomed 状态实现最大化／还原。Windows 使用 client decorations，macOS 保留原生三灯。只做源码／逻辑合同与目标编译，不创建 Windows GUI 验收。小范围颜色文案、脚本安全审查、恢复术语和中英 README／指南、四个语言插件同步。TDD：先新增隔离 settings-navigation-reorder 场景证明拖柄／子项缺失，再实现；边界单测验证重排、默认值、菜单顺序。独立 visual-test 场景保留与操作系统真实合成/指针验收的差别。
</spec-entry>
