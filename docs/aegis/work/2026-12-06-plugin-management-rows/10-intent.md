# 插件统一横向行与官方禁卸载 - Intent

## TaskIntentDraft

- Requested outcome: 四类插件统一紧凑行，官方只能启停、本地可卸载，打包并重启新版
- Goal: 四类插件统一紧凑行，官方只能启停、本地可卸载，打包并重启新版
- Success evidence:
- 四类真实管理行、官方无卸载／本地可卸载；10 个 GUI 场景 50 markers；260 默认库测试与 Clippy/fmt；build 27 包及原 profile 两次独立启动。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不改公共 API／schema／权限 owner，不恢复 Windows 或外部 provider 会话。
- Scope: GPUI管理行与直接相关fixtures，不改变公共卸载API/存储/权限owner
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- `DESIGN.md`、插件平台 ADR、公开插件指南及本轮管理行计划。

## ImpactStatementDraft

- Compatibility boundary: 仅管理 UI 禁止官方卸载，公开工具 API 保持。
- Affected layers:
- 四类 GPUI renderer、直接 Window fixtures 和 macOS 分发。
- Owners:
- 共同行仅排版，各 Registry、权限与效果继续由原 owner 持有。
- Invariants:
- Settings CAS、启用审阅／禁用撤权、本地卸载和 schema 不变。
- Non-goals:
- 不新增 Registry、协议或持久状态 owner。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
