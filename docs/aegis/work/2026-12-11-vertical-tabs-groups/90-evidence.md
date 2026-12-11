# 垂直标签与标签分组 - Evidence

## build 55 原 profile 实看与最终交付（2026-12-11）

正常 build 55 已在原路径 `dist/Aether Explorer GPUI.app` 运行，PID 70703／窗口 165362。旧 build 54 经正常 Cmd+Q 退出后完成切换；本次接续通过 cua-driver 在该窗口查看列表列、工具栏设置和真实 Downloads 62 项，两个设置仅保留拖动手柄，文件浏览正常。截图保存在本地恢复集，不提交原 profile 私有文件名。安装包 `codesign --verify --deep --strict` exit 0，资源四语与当前源码 JSON 相同。见 [原 profile 验收](../../../evidence/plugin-platform/build55-user-startup.json)。

当前 SQLite integrity ok、活动操作 0、首次权限引导 true，revision 275。切换前快照 revision 274；两时点差异键为 `enableLiquidGlass`、`verticalTabs`、`verticalTabsCollapsed`，本接续只操作分类导航和文件浏览，没有修改偏好，当前值原样保留并另作交付后在线快照。正常包／ZIP／回退 App、两时点快照、Finder 服务、暂停 WIP 副本、完整 Git bundle 和恢复说明位于 `/Users/macos/Backups/Aether Explorer GPUI/build55-20261211-133614`；准确提交与远端读回由该目录 manifest 记录。

32 项排序交互、build 54 GPUI307／Settings23／Workbench17／标签键盘4／组 Enter2／垂直标签10／指南7，以及 build 53 未变完整 workspace891／0／25 的有效证据继续消费。当前普通／feature／MSVC all-targets Clippy、fmt 和四语1364键通过；没有重建已回收缓存。过期缓存及旧 App／ZIP移入回收站后，target132 MiB／dist186 MiB仅最新产物。见 [build55 交付](../../../evidence/plugin-platform/build55-delivery.json)。下方 build 53／54 的锁屏等待是历史状态，已经由这次实际运行验收关闭。

源码与交付提交 `f7ad6169c54f5b85bc1559a0840b85d86a2da300` 已推送，`origin/plugins` 读回一致；完整 bundle 验证为 complete history，包含同一 ref。追加清理的 `/tmp` build39／40／46／48 四个 before-build App、build49／50 两个 bundle 和 build50 两个旧二进制，共8项880.8 MiB已移回收站，逐项确认原路径消失和回收站存在。最新55及恢复集保留；最后文档提交纳入的完整bundle和准确远端ref由备份manifest记录。见 [追加清理](../../../evidence/plugin-platform/build55-tmp-history-cleanup.json)。

2026-12-11T16:20:48+08:00 最终读回时，原8项仍不存在，而该回收站目录也已不存在。此前移动后与提交前的存在性核对有效，但不再作为当前可恢复路径。原因未确认，本会话未执行清空回收站；恢复消费者只依赖仍在的build55、build54明确回退和最终完整bundle。清理记录的 `finalAudit` 已同步这一变化。

## build 54／55 续作：键盘、布局偏好与 drag-only 排序

build 54 已沿原 profile 正常启动并实看真实 Downloads 62 项文件，进程 46603／窗口 165193；revision 274、SQLite integrity ok、活动任务 0，首次权限引导标记保持。见 [原 profile 验收](../../../evidence/plugin-platform/build54-user-startup.json)。下方 build 53 的锁屏／旧运行包信息是当时历史状态，不能作为当前待办继续执行。

build 54 的键盘修正沿原 keymap 与 dialog owner：Ctrl+Tab／Ctrl+Shift+Tab 排除 Input；组名称 Enter 保存，非法名称留在编辑器并显示错误，Escape 取消。GPUI 307／Settings 23／Workbench 17、tab-keyboard 4／tab-group-enter 2／vertical-tabs 10／operation-guide 7 均通过。布局布尔偏好的公开导入导出与工作台恢复有直接测试；不把标签组写进新数据库。

build 55 删除列表列和工具栏设置中的上下箭头及私有移动函数，复用既有 drag handle／`reorder_list_column`／`move_to`／Settings CAS。补无箭头断言先 RED 后 GREEN；3 个旧箭头消费者转为真实拖动。当前排序导航 8／列表列 10／工具栏 14，共 32 个 marker 通过。浅色列表与深色工具栏实图已查看，显隐、列宽、排序、原动作、多窗广播和 stale-save 保护均保留。见 [build55 检查](../../../evidence/plugin-platform/build55-checks.json)。

列表旧 AX 场景依赖 GPUI 仅 debug 输出的 `element_id`；仅该测试构建对 GPUI 和宏 crate 启用 debug assertions，普通包不带这项 override。列表场景前一项收藏通知遮住了窄窗底部滚动条，等待通知自然结束后原滚动断言通过；没有改产品 hit testing 或放宽断言。

当前普通／feature workspace Clippy、MSVC all-targets Clippy 与 fmt 均通过；build 52 的 Source.mode／原权限恢复与归档 24 项、build 53 完整 workspace 891／0／25 和未变消费者证据继续有效，不重复全套。英文和法／俄／日／韩 1364 键、语言包 1.0.4、占位符与 15 组指南覆盖通过；仅退役两条箭头说明，其余旧值不改。

源码验收时 Mac 再次锁屏，原 build 54 运行包曾保留；后续正常退出及 build 55 原 profile 切换／实看已完成，见本页最上方。Windows 原生 App／API 不执行，正式 Developer ID／公证／TCC／公共 Sparkle 由发行身份和环境提供。拼音/typeahead 增强持续硬暂停。

## 源码、相关消费者与正常包已验证

- 正常 arm64 build 53／0.1.0 的 App、ad-hoc 深度签名、ZIP 完整性和解包签名通过。候选保存在 `dist/Aether Explorer GPUI-build53-candidate.app`，ZIP 根目录为 `Aether Explorer GPUI.app`。见 [包记录](../../../evidence/plugin-platform/build53-package.json)。
- 正常 release 程序使用独立 profile／inbox 和合成目录启动，输出 runtime／application callback／first frame，检查用时 3.25 秒；只停止本脚本创建的 QA 子进程，没有操作原用户进程。[正常启动记录](../../../evidence/plugin-platform/build53-normal-startup.json)覆盖启动和首帧，不替代原 profile／真实桌面验收。
- 当前 GPUI lib 306／0；此前完整 workspace 891／0／25、109 个测试组。后续布局／焦点／默认新建修正收到当前 GPUI、真实窗口消费者及平台 Clippy 证据，不将此前完整轮写成重复全量执行。
- macOS 普通与 visual-test／ui-profiler workspace all-targets Clippy、MSVC all-targets Clippy均 exit 0，使用 `-D warnings`；fmt exit 0。普通包没有启用 QA feature。见 [检查汇总](../../../evidence/plugin-platform/build53-checks.json)。
- 四语言与英文各 1362 键，包 1.0.2，新增 34 键；旧键值、重复／非空／占位符校验通过。见 [国际化](../../../evidence/plugin-platform/build53-i18n.json)。

## 4 个真实事件场景共 42 个 marker

| 场景 | 结果与关键合同 | 证据 |
| --- | --- | --- |
| vertical-tabs | 10 项：横竖切换、编辑取消／非法名、颜色与折叠、键盘展开、成员／跨组／整组拖动及取消、关闭恢复、组内默认首页、220／56 dp、浅深窄窗、整组拆并窗、解散与长列表滚动／设置入口 | [报告](../../../evidence/plugin-platform/build53-ui-vertical-tabs.json) |
| tab-windows | 21 项：原 Tab 身份／浏览内容／监听、同窗重排、跨窗与整窗转移、取消／失效目标／失败建窗保护、单页复用窗口与重复松手、溢出滚动 | [报告](../../../evidence/plugin-platform/build53-ui-tab-windows.json) |
| closed-tabs | 5 项：转移不记为关闭、真实关闭按钮、原生菜单与快捷键完整恢复、最后一页关闭后新窗恢复 | [报告](../../../evidence/plugin-platform/build53-ui-closed-tabs.json) |
| settings-navigation-reorder | 6 项：组级导航与精确搜索、设置列／文件表头／工具栏真实拖动、显隐／排序／宽度保持及初始设置入口 | [报告](../../../evidence/plugin-platform/build53-ui-settings-navigation-reorder.json) |

输入通过实际 GPUI 鼠标／键盘派发、原生菜单和生产窗口转移入口，不直接改状态冒充用户动作。最新浅色 220 dp、深色 900×600 与 56 dp 紧凑栏实图已查看，画面使用合成目录，不采集原 profile 私有文件名。原 build 51／52 未变行为的有效证据保留，不重复其余场景。

## 三处反证与原失败断言保持

- 长列表真实滚轮未改变 y 偏移。`tabs/strip.rs` 的顶栏和垂直栏同时追踪一个 ScrollHandle，框架每帧用顶栏的零高度溢出钳制 y。移除垂直模式的顶栏追踪；当前布局只有一处绑定，旧轴几何由 `prepare_layout` 统一退役。[RED](../../../evidence/plugin-platform/build53-vertical-scroll-red.json) → vertical-tabs GREEN。
- Home 弹窗取消后，拆窗故障注入一直未消费。`close_dialog` 聚焦了未渲染的 FilePane。Files 保持原文件焦点，其他页返回持续存在的 workspace；原失败建窗／重复松手断言保留，增加 Home 取消焦点断言。[RED](../../../evidence/plugin-platform/build53-home-dialog-focus-red.json) → tab-windows 21 项 GREEN。
- 组内新建返回 `(Files,false)`，忽略原默认首页。`new_tab_in_group` 改为复用原 `new_default_tab` 后赋组，删除重复默认路径构造。[RED](../../../evidence/plugin-platform/build53-group-default-home-red.json) → vertical-tabs 10 项 GREEN。
- 原窗口与关闭恢复的文件夹具把默认 Home 误当目录读取，已在需要文件浏览时明确导航到合成目录；没有改生产 Home 状态或放宽 Ready 断言。

## 备份、清理与当前运行边界

在线 profile revision 274、SQLite integrity ok、活动操作 0；build 52 回退 App／ZIP、Finder 服务、原未跟踪工作、新 App／ZIP 和最终源码 bundle 保存在 `/Users/macos/Backups/Aether Explorer GPUI/build53-20261211-081548`。远端读回与 bundle 的准确 HEAD 由该目录 manifest 记录，恢复入口为 `RESTORE.md`。

完成检查后，约 7.6 GiB release 闭包、1.7 GiB MSVC 缓存、debug／plugin-guests 和旧 build 52 ZIP 均移入回收站；target 132 MiB 只留最新两程序。仍在用的 build 52 App 是切换保护对象，不当作过期包删除。回收站未清空，物理可用空间采样 38.82 GiB。见 [清理记录](../../../evidence/plugin-platform/build53-artifact-cleanup.json)。

**最后原 profile 切换与正常桌面实看待屏幕解锁。** `orca computer list-windows --app pid:95111 --json` 返回 `screen_locked`，原 build 52 PID 95111 保持，不绕过 GUI 拒绝或强制终止。用户唤醒／解锁后，实施者正常退出旧包、沿原 profile 启动新包，实看文件窗口并更新这项运行证据。

Windows 原生 App／API不执行；Developer ID、公证、TCC/FDA 与公共 Sparkle 仍属于正式发行环境。包构建保留原 Finder helper 的 1 条 Objective-C 弃用告警，Rust Clippy 零告警。拼音增强独立暂停，未纳入本轮。

## 精确文档与源交付

源实现与候选验收提交 `9a9d90840131a15e9d7f1b7f9f8e5b2b54dd146e` 已推送，远端 `origin/plugins` 读回同一 ref。80 个精确暂存文件不含独立暂停 WIP、`.DS_Store` 或 `__pycache__`。文档链接／证据 manifest／Aegis index 均通过；全工作树扫描只报告暂停 WIP 的 4 份未索引 Markdown，故对真实 Git-index 文档影像执行同一 helper 并通过，没有修改或提交暂停文件。

最后交付文档与完整 Git bundle 的准确 HEAD、remote readback 和 complete-history 验证保存在恢复集 manifest。源测试和 42 项场景对同一代码继续有效，不为文档收口重建已经回收的缓存。见 [交付记录](../../../evidence/plugin-platform/build53-delivery.json)。

## EvidenceBundleDraft

- Artifact key: build53-source-ui
- Type: checks
- Source: docs/evidence/plugin-platform/build53-checks.json
- Summary: 源门禁通过：GPUI306；原workspace891/0/25；4场景42markers；两种macOS与MSVCClippy/fmt；四语1362键；三处反证GREEN，原桌面单列待解锁
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build53-package-cleanup
- Type: package
- Source: docs/evidence/plugin-platform/build53-package.json
- Summary: 正常build53签名App/ZIP/解包通过，完整profile与52回退备份；完成缓存移回收站，target132MiB，仅在用52App保留待安全切换
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build53-source-remote
- Type: delivery
- Source: docs/evidence/plugin-platform/build53-delivery.json
- Summary: 源9a9d908已推送/readback一致；正常包/独立profile首帧/精确index文档通过，完整恢复集与最终Gitref由backupmanifest记录。只有原profile切换/实看待解锁，拼音仍暂停
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build55-local-delivery
- Type: delivery
- Source: docs/evidence/plugin-platform/build55-delivery.json
- Summary: build55原profile实际窗口、drag-only32markers、build54键盘/布局与有效回归、普通/feature/MSVCClippy/fmt、四语1364和正常包/备份/清理完成；最终Gitref/remote/bundle由恢复集manifest记录，拼音暂停
- Verifier: root
