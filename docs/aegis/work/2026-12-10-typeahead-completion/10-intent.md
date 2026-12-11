# 补齐中文文件定位与交付收口 - Intent

## TaskIntentDraft

- Requested outcome: 修复原名优先、多音字与混合名定位残留，完成当前可执行优化并保留外部验收边界
- Goal: 修复原名优先、多音字与混合名定位残留，完成当前可执行优化并保留外部验收边界
- Success evidence: matcher／缓冲／缓存测试通过；生产键盘事件在三视图、过滤排序、双栏、改名、焦点／IME 文本协议和 10k 目录下选择并滚动正确；正常 build 56 可用，原 profile、文档／四语、清理／源码恢复完整。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不测试Windows原生GUI，不改系统权限，不发布未经公证的正式版本
- Scope: filename_match、目录块缓存、键盘 consumer、定向场景、Clippy、文档、build 56 与产物治理
- Change kinds:
- bugfix
- Risk hints:
- none

## BaselineReadSetHint

- docs/aegis/specs/2026-12-09-pinyin-typeahead-brief.md
- docs/aegis/plans/2026-12-09-feedback-usability.md

## ImpactStatementDraft

- Compatibility boundary: Selection、循环、焦点、目录快照、原 profile 和 Finder 服务保留；输入窗口按原方案延长至 1,000 ms。搜索框的拼音过滤不在本任务内。
- Affected layers:
- none
- Owners:
- root
- Invariants:
- none
- Non-goals:
- 不测试Windows原生GUI，不改系统权限，不发布未经公证的正式版本

These records are Method Pack drafts / hints, not authoritative runtime decisions.
