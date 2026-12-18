# 工具栏折射玻璃正式接入 - Intent

## TaskIntentDraft

- Requested outcome: 将已认可折射胶囊接入工具栏并交付可运行签名包
- Goal: 将已认可折射胶囊接入工具栏并交付可运行签名包
- Success evidence:
- none
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不提交推送、不覆盖真实profile及运行中旧包
- Scope: toolbar-glass材质协议与macOS工具栏三个独立胶囊
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- docs/aegis/plans/2026-12-17-toolbar-backdrop.md
- docs/aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md

## ImpactStatementDraft

- Compatibility boundary: 保留原布局输入与插件撤销，Windows及旧包回退原材质
- Affected layers:
- none
- Owners:
- root
- Invariants:
- none
- Non-goals:
- 不提交推送、不覆盖真实profile及运行中旧包

These records are Method Pack drafts / hints, not authoritative runtime decisions.
