# Proof Bundle - 2026-12-07-menu-selection-reset

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 默认MD且明确可切换系统菜单；常驻还原初始设置入口与确认，完成新版交付
- Scope: Settings菜单选择语义、外观与搜索入口、既有维护确认与保存链；macOS build34

## Impact

- Compatibility boundary: 保留旧显式系统选择、插件安装启用合同与CAS；Windows继续暂停
- Non-goals:
- 不删除收藏/历史/远程/代码插件/真实文件；不实施FinderServices

## Evidence Bundle Refs

- docs/aegis/work/2026-12-07-menu-selection-reset/evidence-bundle-draft-build34-artifact-cleanup.json
- docs/aegis/work/2026-12-07-menu-selection-reset/evidence-bundle-draft-build34-delivery.json
- docs/aegis/work/2026-12-07-menu-selection-reset/evidence-bundle-draft-menu-reset-window.json

## Drift Check

- Scope status: 菜单和初始化已随build34交付，全部本轮检查通过
- Compatibility status: 原Settings/Store/字段/schema保持；仅用户菜单显式切MD，其余偏好/代码/工作台不变
- Retirement status: 启用强改样式与隐藏唯一重置入口已退役，无未闭合替代路径
- Advisory decision: continue
