# Proof Bundle - 2026-12-08-icon-settings

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 默认图标常驻外观设置，轻彩启用后增加可选项，默认不再作为插件
- Scope: Core图标旧ID兼容、GPUI设置和插件管理、搜索翻译、macOS交付

## Impact

- Compatibility boundary: iconPlugins仍为唯一持久owner；旧original ID映射默认；不自动切轻彩
- Non-goals:
- 冻结配色、Windows、Finder Services

## Evidence Bundle Refs

- docs/aegis/work/2026-12-08-icon-settings/evidence-bundle-draft-build39-checks.json
- docs/aegis/work/2026-12-08-icon-settings/evidence-bundle-draft-build39-startup.json

## Drift Check

- Scope status: 默认图标内置与设置选择已交付，仅余Git保存
- Compatibility status: Settings唯一持久owner保持；旧ID映射默认且读取零写入，原SVG与主题保持
- Retirement status: 默认包移出插件分发，插件页使用/恢复入口退役；旧ID兼容保留到旧格式结束支持
- Advisory decision: continue
