# Proof Bundle - 2026-12-07-sidebar-settings

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 修正设置与插件布局、主题优先级和色差；菜单及法俄语言插件化；勾选批量启停；字体按需搜索；最近记录置灰和滚动条稳定；壁纸研究写入指南；交付并运行 macOS build29
- Scope: Core 菜单/语言包与选择子集合同、GPUI 设置与插件 UI、主题、操作指南、实际 Window 回归、macOS 打包

## Impact

- Compatibility boundary: 既有 JSON、导入和工作台恢复合同保持；显式选色按用户要求替换旧覆盖，后续细调优先；旧 imported 语言与菜单 bool 可继续消费
- Non-goals:
- Windows；外部 AX 权限；全局设置搜索实施；壁纸引擎重排

## Evidence Bundle Refs

- docs/aegis/work/2026-12-07-sidebar-settings/evidence-bundle-draft-build29-candidate.json

## Drift Check

- Scope status: 所有获准实施项已完成，设置搜索和壁纸合成保持研究边界，壁纸指南已交付
- Compatibility status: Settings和双CAS唯一持久来源；旧菜单bool、imported语言、工作台恢复兼容；19个Window场景及重启通过
- Retirement status: 插件页侧栏编辑、无勾选全开UI、滚动外层透明度已退役；2313过期构建文件、旧build28 ZIP和恢复副本普通文件已精确清理
- Advisory decision: continue
