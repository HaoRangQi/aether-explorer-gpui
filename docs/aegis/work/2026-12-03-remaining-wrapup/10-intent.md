# 原生分享与性能收尾 - Intent

## TaskIntentDraft

- Requested outcome: 完成剩余原生分享生命周期与性能诊断修复验收
- Goal: 完成剩余原生分享生命周期与性能诊断修复验收
- Success evidence:
- 系统分享：两个准确文件 URL、真实取消、重开、文件菜单与主窗口活性通过；全程不投递文件。
- 性能：同夹具原生普通与压力场景，长间隔使用同期执行／CPU 证据；有可归因的产品问题时修复 owner 并回归。
- 统一检查、文档和待办同步，保留可运行 binary 与证据，清理本轮唯一构建目录。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- UI-demo
- 安装发布
- Scope: 独立交付worktree中的share桥接/原生验收、目录性能证据及必要owner修复
- Change kinds:
- bugfix
- Risk hints:
- 系统picker生命周期、异步主线程、性能测量归因

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/plans/2026-12-03-native-share.md
- docs/aegis/adr/implemented/bug-fix/2026-12-01-native-menu-reentrancy.md
- docs/evidence/directory-journal-20261203.md

## ImpactStatementDraft

- Compatibility boundary: 保留现有未提交功能；仅隔离profile和唯一gpui-build；不安装或提交推送
- Affected layers:
- platform-macos
- gpui
- Owners:
- root
- Invariants:
- 不在GPUI借用或主dispatch执行帧内阻塞原生追踪；性能修复必须有同期因果证据
- Non-goals:
- UI-demo
- 安装发布

These records are Method Pack drafts / hints, not authoritative runtime decisions.
