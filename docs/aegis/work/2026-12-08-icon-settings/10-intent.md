# 图标设置与内置默认图标 - Intent

## TaskIntentDraft

- Requested outcome: 默认图标常驻外观设置，轻彩启用后增加可选项，默认不再作为插件
- Goal: 默认图标常驻外观设置，轻彩启用后增加可选项，默认不再作为插件
- Success evidence:
- Core contract tests reject installing the reserved default ID and project legacy IDs to the built-in default without mutating persisted settings.
- Real Window tests show a permanent default choice and enabled-plugin choices in Appearance; installation/enabling does not auto-select.
- Build 39 arm64 package passes signature, archive-content, isolated-start, and original-profile restart checks with profile data unchanged.
- The selected-option UI and settings-search destination are visually reviewed; regression suites pass.
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 冻结配色、Windows、Finder Services
- Scope: Core图标旧ID兼容、GPUI设置和插件管理、搜索翻译、macOS交付
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- docs/aegis/adr/implemented/feature/2026-12-08-icon-plugins.md
- crates/aether-gpui/src/views/settings/context_menu.rs
- crates/aether-gpui/src/views/plugins/languages.rs

## ImpactStatementDraft

- Compatibility boundary: iconPlugins仍为唯一持久owner；旧original ID映射默认；不自动切轻彩
- Affected layers:
- Core icon registry and bundled resource packaging
- GPUI Appearance and Plugins views, settings search, translations, and UI tests
- Build 39 macOS package, user profile launch, evidence and docs
- Owners:
- root
- Invariants:
- `Settings.iconPlugins` remains the only persisted owner; install/enable do not select.
- Original SVG bytes and rendering/cache behavior remain intact.
- Legacy registration and Workbench IDs resolve to default without read-time writes.
- Non-goals:
- 冻结配色、Windows、Finder Services

These records are Method Pack drafts / hints, not authoritative runtime decisions.
