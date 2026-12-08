# MD 菜单选择与初始设置还原 - Intent

## TaskIntentDraft

- Requested outcome: 默认MD且明确可切换系统菜单；常驻还原初始设置入口与确认，完成新版交付
- Goal: 默认MD且明确可切换系统菜单；常驻还原初始设置入口与确认，完成新版交付
- Success evidence:
- Core选择/插件边界、真实Window切换与还原取消确认/多窗；签名release新包沿原profile启动
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不删除收藏/历史/远程/代码插件/真实文件；不实施FinderServices
- Scope: Settings菜单选择语义、外观与搜索入口、既有维护确认与保存链；macOS build34
- Change kinds:
- fix
- Risk hints:
- none

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/plans/2026-12-07-menu-selection-reset.md

## ImpactStatementDraft

- Compatibility boundary: 保留旧显式系统选择、插件安装启用合同与CAS；Windows继续暂停
- Affected layers:
- none
- Owners:
- Settings保存与菜单样式；maintenance还原；现有Store CAS
- Invariants:
- 新安装默认MD，插件批量不改样式；用户数据文件不删除，交付不执行初始化
- Non-goals:
- 不删除收藏/历史/远程/代码插件/真实文件；不实施FinderServices

These records are Method Pack drafts / hints, not authoritative runtime decisions.
