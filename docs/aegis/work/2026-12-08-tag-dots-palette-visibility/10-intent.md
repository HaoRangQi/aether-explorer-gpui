# 文件标签圆点与配色入口开关 - Intent

## TaskIntentDraft

- Requested outcome: 文件视图显示颜色标签圆点；更多配色默认隐藏，可在插件设置重新打开；打包重启供用户体验。
- Goal: 文件视图显示颜色标签圆点；更多配色默认隐藏，可在插件设置重新打开；打包重启供用户体验。
- Success evidence:
- Core/GPUI回归、真实Window截图、release签名ZIP、原profile重启及正常push
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Windows、Finder Services、第二组参考图、其他未提交文件。
- Scope: Settings/Workbench、共享文件标签显示、外观/插件/搜索入口、macOS交付
- Change kinds:
- feature
- Risk hints:
- medium

## BaselineReadSetHint

- 437752b
- DESIGN.md
- crates/aether-gpui/src/state/tags.rs
- crates/aether-gpui/src/views/chrome/sidebar/tags.rs
- crates/aether-core/src/settings.rs
- crates/aether-core/src/workbench.rs

## ImpactStatementDraft

- Compatibility boundary: showMorePalettes 为可选布尔偏好，旧 profile 与旧工作台缺字段默认 false；关闭仅隐藏配色库，不改变主题解析、安装、选择或覆盖。文件标记只消费 Store 投影与 TAG_COLORS，无新 schema、依赖或持久 owner。
- Affected layers:
- Core Settings 与 Workbench 偏好快照
- GPUI 文件项共享标签 renderer
- 插件、外观及设置搜索 UI
- Owners:
- root
- Invariants:
- 原主题包色值冻结；关闭配色入口不清主题或覆盖；Store为标签唯一owner。
- Non-goals:
- Windows、Finder Services、第二组参考图、其他未提交文件。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
