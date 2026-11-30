# 双多标签窗口间移动单页 - Intent

## TaskIntentDraft

- Requested outcome: 两窗口各有多个标签时，拖某个标签只移动该页，源其余页与两窗位置保留
- Goal: 两窗口各有多个标签时，拖某个标签只移动该页，源其余页与两窗位置保留
- Success evidence:
- 新增双多标签逐帧跨窗回归；精确记录起拖与移页结果；修复后原有整窗及落点回归通过；正常包构建签名运行
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 无关UI改造、修改用户偏好；用户已追加授权修复后文档治理、提交与推送
- Scope: 标签起拖/命中/提交已有owner、对应原生回归及本地产品交付
- Change kinds:
- bug-fix
- Risk hints:
- 原生输入与派发测试差异、窗口遮挡与起拖范围，禁止把单页操作提升为整窗

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md
- docs/aegis/specs/2026-11-28-tab-window-drag-design.md

## ImpactStatementDraft

- Compatibility boundary: 保留现有整窗落点、Escape、模态保护、状态与任务所有权，不改存储格式
- Affected layers:
- GPUI标签命中与原生拖拽事件
- Owners:
- views/tabs
- Invariants:
- 标签本体只移动稳定单页ID，品牌/空白区才整窗合并，无丢页/重复页
- Non-goals:
- 无关UI改造、修改用户偏好；用户已追加授权修复后文档治理、提交与推送

These records are Method Pack drafts / hints, not authoritative runtime decisions.
