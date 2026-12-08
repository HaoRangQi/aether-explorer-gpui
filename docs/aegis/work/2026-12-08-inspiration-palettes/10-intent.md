# 六组灵感配色独立分类 - Intent

## TaskIntentDraft

- Requested outcome: 新增第一张参考图的六组配色，原传统色和撞色分类及24款冻结
- Goal: 新增第一张参考图的六组配色，原传统色和撞色分类及24款冻结
- Success evidence:
- 新增6款独立分类、30个色样；浅深真实窗口；保存缺包恢复和重启；冻结快照相等
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 第二组不处理；不实施Finder Services；Windows继续暂停
- Scope: ThemePackage新增可选灵感色样与浅深角色；原主题owner和卡片消费；保存恢复与macOS交付
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- DESIGN.md
- docs/plugins/theme-plugins.md
- crates/aether-core/src/theme_plugins.rs
- crates/aether-gpui/src/theme/plugin.rs
- crates/aether-gpui/src/views/settings/palettes.rs

## ImpactStatementDraft

- Compatibility boundary: 既有24款JSON与生成逻辑不变；缺新字段的旧包保持；用户选择与设置不自动更新；原Settings CAS持久化
- Affected layers:
- none
- Owners:
- root
- Invariants:
- none
- Non-goals:
- 第二组不处理；不实施Finder Services；Windows继续暂停

These records are Method Pack drafts / hints, not authoritative runtime decisions.
