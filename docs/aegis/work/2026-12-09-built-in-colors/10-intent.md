# 基础配色新增白黑豆芽绿 - Intent

## TaskIntentDraft

- Requested outcome: 前三项白色、黑色、豆芽绿，原20项顺延保留，最新代码重启
- Goal: 前三项白色、黑色、豆芽绿，原20项顺延保留，最新代码重启
- Success evidence:
- 23色顺序与旧色保留；白黑灰阶和豆芽绿浅深对比通过；真实Window选择/布局/重启；build40签名和原profile启动保持数据
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Windows、Finder Services和更多配色插件不变
- Scope: 主题基础预设、灰阶生成、翻译、UI回归、macOS交付
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- DESIGN.md
- crates/aether-gpui/src/theme/mod.rs
- docs/aegis/adr/implemented/bug-fix/2026-11-30-sidebar-theme-coherence.md

## ImpactStatementDraft

- Compatibility boundary: 无schema迁移，无主题插件包变更
- Affected layers:
- none
- Owners:
- root
- Invariants:
- Settings accentColor和mode仍是唯一设置；原20色与当前选择保持
- Non-goals:
- Windows、Finder Services和更多配色插件不变

These records are Method Pack drafts / hints, not authoritative runtime decisions.
