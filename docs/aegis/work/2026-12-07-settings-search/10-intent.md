# 设置快速搜索与定位跳转 - Intent

## TaskIntentDraft

- Requested outcome: 设置标题下可搜索并点击或键盘跳转到真实设置，折叠项自动展开并高亮
- Goal: 设置标题下可搜索并点击或键盘跳转到真实设置，折叠项自动展开并高亮
- Success evidence:
- 真实输入、跨分类跳转、隐藏颜色展开、滚动锚点位置、键盘与窄窗；库测试与签名新包沿原profile重启
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Finder Services仍仅评估，不纳入本轮实施；不增加网络、数据库索引或通用搜索引擎
- Scope: 设置UI索引、输入与结果、产品锚点、分类展开和高亮；macOS构建交付
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- docs/aegis/plans/2026-12-07-wallpaper-toggle.md
- crates/aether-gpui/src/views/settings.rs
- crates/aether-gpui/src/views/settings/presentation.rs

## ImpactStatementDraft

- Compatibility boundary: 保留设置分类编号、现有控件与折叠行为；当前build32与用户profile保持
- Affected layers:
- none
- Owners:
- settings/search与search_catalog，沿Explorer持有非持久视图状态
- Invariants:
- 搜索与跳转不保存Settings、不调用ui_test探针定位
- Non-goals:
- Finder Services仍仅评估，不纳入本轮实施；不增加网络、数据库索引或通用搜索引擎

These records are Method Pack drafts / hints, not authoritative runtime decisions.
