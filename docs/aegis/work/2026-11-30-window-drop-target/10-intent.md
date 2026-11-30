# 整窗拖动非标签区落点修复 - Intent

## TaskIntentDraft

- Requested outcome: 整窗拖动只有进入目标标签栏才触发合并；非标签区松手保留新窗口落点
- Goal: 整窗拖动只有进入目标标签栏才触发合并；非标签区松手保留新窗口落点
- Success evidence: 未修复代码RED；修复后7项定向及54项相关原生派发回归、184项工作区测试/Clippy/格式；正常build7签名启动且47项设置不变；文档校验后本地提交。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 推送、外部应用操作、修改用户设置；用户随后明确授权本地提交
- Scope: views/tabs唯一手势协调器、对应原生回归、设计/状态/证据及本地build7交付
- Change kinds:
- bug-fix
- Risk hints:
- 窗口几何与拖拽终止、标签所有权，需保留取消和草稿保护

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md
- docs/aegis/specs/2026-11-28-tab-window-drag-design.md

## ImpactStatementDraft

- Compatibility boundary: 不改原生monitor、文件拖放、设置或数据格式；单标签body拒收与Escape恢复保持
- Affected layers:
- GPUI手势与原生窗口几何
- Owners:
- views/tabs/gestures::sample
- Invariants:
- 仅标签栏可接收；普通窗口移动不取消；转移失败不丢页
- Non-goals:
- 推送、外部应用操作、修改用户设置；用户随后明确授权本地提交

These records are Method Pack drafts / hints, not authoritative runtime decisions.
