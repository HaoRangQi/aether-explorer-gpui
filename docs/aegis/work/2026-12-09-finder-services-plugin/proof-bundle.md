# Proof Bundle - 2026-12-09-finder-services-plugin

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 做一个官方插件：启用后在设置中出现开关，打开开关即把“在 Aether 中显示”加入 Finder 的服务菜单，关闭即移除
- Scope: 官方 Finder 服务插件、原生服务包安装/刷新、aether:// 回传、设置开关、构建与 macOS 交付

## Impact

- Compatibility boundary: macOS only；Windows、外部系统权限与现有插件包不变；服务包由宿主签名，不接收第三方原生代码
- Non-goals:
- Finder Sync 扩展、第三方插件自带原生二进制、Windows 实现

## Evidence Bundle Refs

- docs/aegis/work/2026-12-09-finder-services-plugin/evidence-bundle-draft-build41-startup.json
- docs/aegis/work/2026-12-09-finder-services-plugin/evidence-bundle-draft-build41-ui.json

## Drift Check

- Scope status: 范围保持：官方访达服务插件、系统设置入口、服务包安装与收件箱回传
- Compatibility status: Settings新键可选；原profile与现有插件/文件操作不变；Windows未改
- Retirement status: URL scheme与插件页孤立集成块已退役；静态服务名单与Finder全量菜单假设不采用
- Advisory decision: continue
