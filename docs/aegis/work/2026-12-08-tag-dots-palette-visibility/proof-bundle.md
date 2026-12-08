# Proof Bundle - 2026-12-08-tag-dots-palette-visibility

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 文件视图显示颜色标签圆点；更多配色默认隐藏，可在插件设置重新打开；打包重启供用户体验。
- Scope: Settings/Workbench、共享文件标签显示、外观/插件/搜索入口、macOS交付

## Impact

- Compatibility boundary: showMorePalettes 是可选布尔偏好，旧 profile 与旧工作台缺字段默认 false；原主题解析、安装、选择与覆盖语义不变。文件标记只消费现有 Store 投影和 TAG_COLORS，不新增 schema、依赖或标签持久状态。
- Non-goals:
- Windows、Finder Services、第二组参考图、其他未提交文件。

## Evidence Bundle Refs

- docs/aegis/work/2026-12-08-tag-dots-palette-visibility/evidence-bundle-draft-build37-checks.json
- docs/aegis/work/2026-12-08-tag-dots-palette-visibility/evidence-bundle-draft-build37-startup.json

## Drift Check

- Scope status: 标签圆点与显示开关已交付；原30款颜色冻结
- Compatibility status: 旧profile与工作台默认隐藏，主题选择/覆盖/CAS/导入导出/广播合同保持
- Retirement status: 仅退役旧的常显条件与紧凑网格副标题；主题库保留供显式开启
- Advisory decision: continue
