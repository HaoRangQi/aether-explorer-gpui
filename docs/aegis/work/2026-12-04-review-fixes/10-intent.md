# 十项追加反馈修复与 build 19 交付 - Intent

## TaskIntentDraft

- Requested outcome: 完成通知、菜单、撤销、解压、排序、SMB 和删除确认等十项反馈，并交付同 profile 的开发包。
- Goal: 完成通知、菜单、撤销、解压、排序、SMB 和删除确认等十项反馈，并交付同 profile 的开发包。
- Success evidence:
- 真实文件结果、界面交互和渲染通过；默认包构建签名并启动；提交推送读回。
- Stop condition: 全部有证据则交付；外部权限或 NAS 实机缺口注明具体依赖。
- Non-goals:
- 不连接用户私人 NAS，不修改前 provider 会话和 cusk/UI-demo。
- Scope: core operations/history/remote；macOS Trash/NetFS/menu；GPUI notice/menu/network/preview/projection 与相关测试文档。
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/plans/2026-12-04-review-fixes.md
- docs/aegis/adr/implemented/feature/2026-12-04-file-operation-interactions.md

## ImpactStatementDraft

- Compatibility boundary: 保留 schema4、旧调用、用户 profile 和同名/身份保护；无回执旧记录不可恢复。
- Affected layers:
- none
- Owners:
- root
- Invariants:
- none
- Non-goals:
- 不连接用户私人 NAS，不修改前 provider 会话和 cusk/UI-demo。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
