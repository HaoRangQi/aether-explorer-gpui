# 垂直标签与标签分组 - Checkpoint

## build 55 正常运行与桌面实看完成（2026-12-11，最终状态）

- 当前正常包为 build 55，原路径／原 profile，PID 70703／窗口 165362。旧 build 54 已经正常 Cmd+Q 退出，App／ZIP移入回收站；本接续未再次重启或终止用户进程。
- 原窗口实看 Downloads 62 项；列表列与工具栏设置均只显示拖动手柄，无上下箭头。安装包 deep strict 签名再次核验 exit 0，英文及四语1364键、包1.0.4，随附资源与源码完全一致。
- SQLite integrity ok／活动操作0／首次权限标记true；当前 revision275，切换前快照274。仅记录两时点差异，不用旧数据覆盖当前偏好；交付后另作在线快照。
- 有效证据沿用当前32项排序交互、build54 GPUI307／Settings23／Workbench17／键盘4／组Enter2／垂直标签10／指南7及完整workspace891／0／25，不为收口重复构建。普通／feature／MSVC all-targets Clippy、fmt、四语检查通过。
- `STATUS`、manifest、逐项清单、既有ADR／DESIGN、checkpoint／resume／proof bundle 随本轮交付统一；源码与交付提交f7ad616已push/readback一致，完整bundle验证含全部历史；最终文档ref及更新bundle由build55恢复集manifest记录。
- 用户追加点名的/tmp四个before-build App（39/40/46/48）、两个bundle（49/50）及build50两二进制，共8项880.8MiB已逐项移回收站；最新build55、运行PID70703和恢复集保留，拼音源/报告不动。
- 本机非拼音无剩余，拼音增强硬暂停；Windows原生执行、Developer ID／公证／TCC／公共Sparkle仍保留原发行条件。
- 下方所有“待解锁切换53／54／55”的段落是历史检查点，不能重新执行。当前交付以 [build55记录](../../../evidence/plugin-platform/build55-delivery.json)为准。

## 历史检查点（保留当时状态）

## build 55 最终源码验收完成，正常包进行中（2026-12-11）

- `settings-navigation-reorder` 8／`toolbar-layout` 14／`list-columns` 10 个 marker 全部通过，真实拖动及显隐／列宽／排序／Settings CAS 合同保留；列表浅色与工具栏深色实际图确认上下箭头已消失。
- 旧列表场景两个前提缺口已关闭：GPUI 和宏 crate 仅测试启用 debug provenance 后 AX 元素定位正常；收藏通知会遮住窄窗底部滚动条，场景现在等待该通知自然结束。首次手动关闭通知会转移键盘焦点，故该尝试已退役；产品源码不为测试 provenance 改造。
- 英文／法／俄／日／韩 1364 键、包 1.0.4、占位符／15 组指南／生产 `.t` literal 覆盖通过；仅替换 2 条退役箭头文案，其他原键值保持。当前源码 feature／normal Clippy、fmt 后构建正常候选 build 55。
- 最新 GUI 读回又是 `screen_locked`，已通知 coordinator 请求用户唤醒解锁；原 profile PID 46603／窗口 165193 保持，不绕过拒绝或强退。新包／备份／文档工作继续，最后正常切换和桌面验收保留为同一交付的未完成步骤。
- 下一步：候选签名、ZIP／解包和普通首帧；完成即退役缓存，归档 build 54／55 有效证据、更新 STATUS／manifest／恢复集并精确提交推送；解锁后沿原路径和原 profile 正常切换实看。

## yh-3 接续：build 55 排序退役已 GREEN，补齐旧场景运行条件（2026-12-11）

- 当前 owner：`orca_session_id:b3d07c72-3be4-49d6-8cd7-de620e5832ea`，任务 `task_279916fd747d`；承接同一完整任务，不缩减原 1—49 项。
- 工作树与前序一致：build 54 的键盘／布局偏好源码及 build 55 的两个设置控件箭头退役、3 个事件场景迁移、双语 README／指南／四语文案为同一任务产出；其他未跟踪文件不改动。
- 排序 RED：`/tmp/aether-build55-reorder-red.log` 明确因列表列箭头仍存在失败；GREEN：`/tmp/aether-build55-ui-green.log` 的 `settings-navigation-reorder` 8 个 marker 通过，保留列宽、排序、显隐与 Settings CAS。
- MSVC all-targets Clippy 已完成，日志 `/tmp/aether-build55-windows-clippy.log`；检查缓存已移回收站，路径记录于 `/tmp/aether-build55-windows-cache-trash-path`。共享归档 mode／权限位的 build 52 有效证据直接复用，不运行 Windows App。
- `list-columns` 的失败发生在旧 AX 夹具：GPUI `window/a11y/debug.rs` 只在 `debug_assertions` 下输出 `element_id`，普通 release 中实际 checkbox／toggled 正常。补 GPUI 及其宏 crate 的测试构建条件后运行两个受影响旧场景，不为调试 provenance 改产品代码。
- 正常 build 54 原 profile PID `46603` 保持；build 55 切换前备份已在 `/tmp/aether-build55-backup-path`，revision 274／SQLite integrity ok／build 54 回退包签名通过。
- 下一步：完成旧场景与实图、当前源码 Clippy／fmt，构建正常 build 55；签名／ZIP／在线 profile 最终快照、正常退出和安全切换；立即退役缓存及旧包，更新逐项清单／恢复集并精确提交推送。拼音/typeahead 持续硬暂停。

## yh-3 接手：build 54 原 profile 已实看，继续关闭两项排序偏差（2026-12-11）

- 当前 owner：`orca_session_id:80b5efbb-2fdb-499c-bc26-a52c12288b7b`，完整接手 yh-2；分支 `plugins`，接手 HEAD `7c2ae85`。13 个已跟踪文件与新增 `tab_keyboard.rs` 是授权前序产出，其他未跟踪文件和拼音 WIP 不修改、不验证、不提交。
- 已读原 Intent、两份 checkpoint 和第 1—49 项验收表；原编号与要求不变。build 54 的 307 项 GPUI、Settings 23／Workbench 17、tab-keyboard 4／group-enter 2／vertical-tabs 10／operation-guide 7、普通／feature／MSVC Clippy、fmt、四语 1364 键与正常签名包证据都已在 `/tmp/aether-build54-*`，不重复有效检查。
- 实际状态超过交接摘要：build 54 已在原路径、原 profile 运行，PID `46603`／窗口 `165193`；激活后真实文件窗口显示 Downloads 62 项。SQLite integrity `ok`、revision `274`、活动操作 `0`；语言资源 `fr/ja/ko/ru` 1.0.3 与源码完整一致。私有窗口截图保存在 `/tmp/aether-build54-yh3-downloads-ready.png`，不纳入公开仓库。
- 新发现：第 11／22 项的列表列和工具栏设置仍绘制上下箭头，README／指南仍声称保留箭头，与本次追加全文“不再用上下箭头”不符。将删除两个设置控件的重复箭头及专属移动函数，保留拖动、显隐、排序、宽度和 Settings CAS；旧箭头测试迁移为真实拖动，补无箭头断言。
- 当前 slice：排序退役 RED→GREEN 与文案同步；源码变化后递增下一正常包，不把已运行 build 54 误报为新源码。
- 下一步：补真实场景 RED，最小删除及迁移消费者；复用最近完成缓存完成受影响场景和平台门禁，立即移回收站。随后正常新包、在线备份与原 profile 切换、文档／精确提交推送和完整恢复集。
- 现有库存：target 132 MiB／dist 185 MiB，物理可用空间约 48 GiB。当前无权限 blocker；拼音/typeahead 增强持续硬暂停；Windows 原生 App／API和正式 Developer ID／公证／Sparkle 保持原阶段边界。

- Task ID: 2026-12-11-vertical-tabs-groups
- Current todo: 形成垂直标签与分组设计并确认布局/生命周期
- Active slice: 只读探索与规格草案
- Blocked on: none
- Next step: 写设计草案并呈现推荐方案，确认后进入TDD与实施计划

## Checkpoint Update

- Current todo: 等待垂直标签布局与分组生命周期设计确认
- Active slice: 新追加功能设计阶段，不写实施代码；原非拼音build52已交付
- Completed todos:
- 已读Tab/strip/transfer/gestures、Settings/工作台、关闭历史和窗口转移基线，当前源码无冲突
- 草案明确独立可收起左标签栏、一层分组、稳定身份/拖动/跨窗/关闭恢复、水平默认与i18n/验收/清理
- Evidence refs:
- docs/aegis/specs/2026-12-11-vertical-tabs-groups-design.md
- crates/aether-gpui/src/views/tabs/strip.rs
- docs/aegis/adr/implemented/feature/2026-12-03-recently-closed-tabs.md
- Blocked on: none
- Next step: 主人确认推荐布局和是否保留当前进程内会话边界；随后实施计划、TDD和完整交付

## DriftCheckDraft

- Scope status: 原48项非拼音保留，追加垂直标签/一层分组，当前只设计待确认
- Compatibility status: 同一Explorer.tabs/原窗口转移与任务owner；水平默认/用户profile保留，跨进程恢复需确认
- Retirement status: 垂直模式替代横排显示，不保留第二浏览模型；原横排仍为可切换布局
- New risk signals:
- 分组折叠后必须按稳定TabID/原插入边界拖动，不能按可见行下标误操作
- Advisory decision: pause-for-user

## Checkpoint Update

- Current todo: 垂直标签/分组真实8markers已GREEN，继续视觉/拖动回归和最终交付
- Active slice: 实看实际截图，补差异/负路径；复用原tab_window消费者，Clippy/fmt/跨平台/文档和新包
- Completed todos:
- Settings22通过；新增组状态/transfer/关闭恢复tests与GPUI305单测通过
- 真实vertical-tabs场景8markers通过：切换/编辑取消/改名颜色/折叠CtrlTab/成员与整组拖动/close-reopen/compact浅深窄窗/整组拆并窗/解散
- 四语与en.tsv1355键，包1.0.2，原值保持，占位符轻检通过
- Evidence refs:
- /tmp/aether-build53-integration-tests.log
- /tmp/aether-build53-vertical-path
- docs/aegis/plans/2026-12-11-vertical-tabs-groups.md
- Blocked on: none
- Next step: 视觉读回并修必要问题；同feature最终回归/Clippy，Windows目标，build53签名/原profile/备份/清理/精确推送

## Checkpoint Update

- Current todo: 完整workspace/Windows目标检查及原窗口消费者回归，递增build53交付
- Active slice: 原tab-windows夹具误等Home文件Ready已定位，转入目录夹具；Windows揭示scroll_active_tab误放macOS测试cfg已修，继续相同目标检查
- Completed todos:
- vertical-tabs真实场景9markers通过，包括双组/取消拖动；浅深220dp/56dp/窄窗实际截图已查看
- workspace visual-test/ui-profiler Clippy通过，四语与en1362键version1.0.2原值保持
- Evidence refs:
- /tmp/aether-build53-ui/vertical-tabs-1796943646030694000/report.json
- /tmp/aether-build53-clippy.log
- /tmp/aether-build53-windows-check.log
- Blocked on: none
- Next step: 最新lib/Windows check、原tab_windows/close/settings与最终vertical场景；签名包/正常profile/在线备份和及时清理精确推送

## Checkpoint Update

- Current todo: 完成精确提交推送与完整源码bundle；最后原profile切换和正常桌面实看待用户解锁
- Active slice: 源码与正常候选包已冻结；归档证据、完整恢复集和精确Git，屏幕锁定仅影响最后原用户窗口切换/实看
- Completed todos:
- 当前GPUI306、原完整workspace891/0/25、四真实场景42markers；普通与feature workspaceClippy、MSVCClippy/fmt均通过
- 三处反证按RED→GREEN修正，浅深220dp/56dp及900x600实图已查看；四语/en1362键1.0.2完整且旧值保持
- 正常build53/0.1.0/arm64、ad-hoc深度签名、ZIP完整性及解包签名通过；profile274在线备份与build52回退已验证
- 全部完成检查的release/MSVC/debug/plugin-guests缓存及旧ZIP移回收站，target132MiB仅最新两程序；在用build52App保留
- Evidence refs:
- docs/evidence/plugin-platform/build53-checks.json
- docs/evidence/plugin-platform/build53-package.json
- docs/evidence/plugin-platform/build53-artifact-cleanup.json
- Blocked on: screen_locked：原profile正常切换与桌面实看需用户唤醒并解锁Mac，PID95111保留
- Next step: 精确提交推送/readback和完整Gitbundle；解锁后由root正常退出build52并启动build53原profile，实看后更新运行证据

## DriftCheckDraft

- Scope status: 原48项与追加49垂直标签/组保持；源码/包/相关验收已完成，拼音仍暂停
- Compatibility status: 同一Tab/Pane/任务与Settings owner；默认水平，分组进程内；正常userprofile/PID95111保留至切换
- Retirement status: 共享item替代重复描画；垂直顶栏重复ScrollHandle绑定与组内默认路径构造退役；过期缓存/旧ZIP移回收站
- New risk signals:
- screen_locked阻止最后原profile正常切换和桌面实看；用户解锁后root继续，不把候选视为已运行
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 本机源码和正常候选交付完成；最后原profile正常切换/桌面实看待用户唤醒解锁
- Active slice: 源与可执行候选冻结，最后交付记录入库和完整源码bundle；正常用户桌面切换仍等待解锁
- Completed todos:
- 源实现9a9d908已精确提交推送，origin/plugins读回一致；原48项和追加49垂直标签/分组完整保留
- 当前GPUI306、原完整workspace891/0/25、4场景42markers；普通/feature workspaceClippy、MSVCClippy/fmt、四语1362键、实际浅深/compact图均通过
- 正常build53签名/ZIP/解包通过，正常release独立profile首帧3.25秒通过，QA子进程已停止；原build52PID95111保留
- 完成缓存及旧ZIP移回收站，target132MiB；在线profile274/SQLiteok、52回退、新App/ZIP、资源/服务/原WIP和恢复说明已验证保存
- 精确Git-index文档门禁通过；全树仅独立暂停WIP4份未索引，原文件不改；最终文档/完整bundle/remote准确ref见备份manifest
- Evidence refs:
- docs/evidence/plugin-platform/build53-checks.json
- docs/evidence/plugin-platform/build53-delivery.json
- docs/evidence/plugin-platform/build53-normal-startup.json
- docs/evidence/plugin-platform/build53-artifact-cleanup.json
- Blocked on: screen_locked：用户唤醒并解锁Mac后root完成最后正常退出/沿原profile启动与实际文件窗口验收；不绕过GUI拒绝
- Next step: 解锁后只复查原窗口任务/草稿与当前profile，正常退出build52/安全切换build53原路径并实看；不用重跑有效源码/42markers或重建缓存；拼音仍暂停

## Checkpoint Update

- Current todo: 本机非拼音实现、正常包和原profile实看完成；精确Git与恢复集最终收口
- Active slice: 核对精确暂存内容、文档门禁和完整源码bundle；生产源码冻结，用户窗口保持运行
- Completed todos:
- build55正常包已沿原路径/原profile运行PID70703，Downloads62项和两处drag-only设置实际窗口已验收
- 当前32项排序交互、build54 GPUI307/Settings23/Workbench17/键盘4/组Enter2/垂直标签10/指南7；原workspace891/0/25有效；普通/feature/MSVCClippy和fmt通过
- 英文及四语1364键1.0.4，正常release签名/ZIP/解包/首帧通过；当前包及54回退签名已读回
- 旧54正常退出后App/ZIP与完成缓存移回收站；target132MiB/dist186MiB仅最新；切换前274与交付275在线profile快照和恢复说明已保存
- Evidence refs:
- docs/evidence/plugin-platform/build55-checks.json
- docs/evidence/plugin-platform/build55-user-startup.json
- docs/evidence/plugin-platform/build55-delivery.json
- docs/evidence/plugin-platform/build55-artifact-cleanup.json
- Blocked on: none
- Next step: 精确暂存和文档门禁后提交推送；远端读回并验证完整bundle，准确ref写本地备份manifest。完成后不重开历史锁屏任务，拼音仍暂停。

## DriftCheckDraft

- Scope status: 原1—49项保持；本机非拼音实现、正常build55及原profile实看完成；拼音硬暂停
- Compatibility status: 同一Tab/Pane/Settings/任务owner，水平默认、组进程内；布局沿原导入/工作台保存；原profile当前revision275保留
- Retirement status: 两处排序箭头与私有移动函数退役；共享drag/CAS/宽度/排序/显隐保持；旧App/ZIP和完成缓存移回收站
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: build55本机非拼音交付及追加/tmp历史产物清理完成
- Active slice: 最终交付文档入库；准确最终Gitref/远端/bundle由build55备份manifest记录
- Completed todos:
- 源码与交付f7ad616已push/readback一致，完整Gitbundle验证complete history
- build55原profile PID70703/window165362 Downloads62项和两处drag-only设置实看完成；32markers与build54 GPUI307等有效检查已归档
- 正常release签名/ZIP/解包/首帧，普通/feature/MSVCClippy/fmt，四语1364键1.0.4与文档链接/manifest/精确index检查通过
- 在线profile274/275、Finder服务、新包/54回退、完整源码bundle和RESTORE已保存；target132MiB/dist186MiB仅最新
- 用户点名/tmp四旧App、两旧bundle及50两二进制共8项880.8MiB已移回收站，逐项读回；最新55、运行进程和恢复集保留
- Evidence refs:
- docs/evidence/plugin-platform/build55-delivery.json
- docs/evidence/plugin-platform/build55-user-startup.json
- docs/evidence/plugin-platform/build55-tmp-history-cleanup.json
- Blocked on: none
- Next step: 本机非拼音无剩余；等待用户新指令。拼音持续暂停；Windows原生执行/正式发行身份与环境进入对应阶段。最终文档ref见备份manifest。
