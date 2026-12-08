# 工具栏收纳与常驻更多入口 - Intent

## TaskIntentDraft

- Requested outcome: 关闭工具栏开关只收纳到更多，更多不可关闭，并明确说明；回顾Finder服务结论
- Goal: 关闭工具栏开关只收纳到更多，更多不可关闭，并明确说明；回顾Finder服务结论
- Success evidence:
- Core旧配置与常驻更多测试；真实Window关闭、收纳动作、恢复、重启；新版可体验
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不实施Finder Services，不重建Windows，不改文件操作引擎。
- Scope: ToolbarLayout可见投影、原工具栏动作及更多菜单、设置说明；Services保持只读结论
- Change kinds:
- fix
- Risk hints:
- none

## BaselineReadSetHint

- DESIGN.md
- crates/aether-core/src/settings/toolbar.rs
- crates/aether-gpui/src/views/chrome/toolbar/actions.rs

## ImpactStatementDraft

- Compatibility boundary: 旧hidden中的more保留原始配置但不再隐藏入口；无schema变更。
- Affected layers:
- none
- Owners:
- root
- Invariants:
- Settings保存权、文件动作权限、快捷键、工作台与旧JSON格式保持
- Non-goals:
- 不实施Finder Services，不重建Windows，不改文件操作引擎。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
