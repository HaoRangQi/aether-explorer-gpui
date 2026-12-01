# 原生菜单重入闪退修复 - Intent

## TaskIntentDraft

- Requested outcome: 点击右上角三点菜单可停留、取消和选择动作且不闪退
- Goal: 点击右上角三点菜单可停留、取消和选择动作且不闪退
- Success evidence:
- 真实点击RED；菜单8项及标准15项、标签窗口20项通过；工作区、fmt、Clippy、正常release构建与文档检查有对应记录；本地提交确认存在
- Stop condition: 完成本地源码提交并说明选择框AX失败及安装包未更新的边界后停止；不继续发布。
- Non-goals:
- 不推送、不自动安装或重启、不新增产品能力、不修改原provider会话
- Scope: 原生菜单平台桥接、标签与文件原生菜单消费者、定向UI回归与修复构建；用户后续“完成提交”授权快捷传送与菜单修复一并本地提交
- Change kinds:
- bug-fix
- Risk hints:
- 原生选择框关联场景未通过；正常build8和build9候选均未包含菜单修复

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md
- docs/aegis/adr/implemented/bug-fix/2026-11-29-native-picker-reentrancy.md

## ImpactStatementDraft

- Compatibility boundary: 不改变菜单内容、稳定动作ID、转移提交、profile或数据库格式；保留未提交快捷传送实现
- Affected layers:
- 平台菜单生命周期、两个UI消费者、隔离test-support与验收记录
- Owners:
- aether-platform-macos/menu
- Invariants:
- NSMenu追踪期间不得持有GPUI App或Explorer的可变借用
- NSMenu追踪不得占住GPUI使用的main dispatch queue执行帧
- Non-goals:
- 不推送、不自动安装或重启、不新增产品能力、不修改原provider会话

These records are Method Pack drafts / hints, not authoritative runtime decisions.
