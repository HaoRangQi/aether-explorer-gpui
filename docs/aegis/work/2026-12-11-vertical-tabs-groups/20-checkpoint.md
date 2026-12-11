# 垂直标签与标签分组 - Checkpoint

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
