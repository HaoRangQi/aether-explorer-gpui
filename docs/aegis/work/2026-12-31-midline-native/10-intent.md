# 中线专项：设备、双架构与升级 - Intent

## TaskIntentDraft

- Requested outcome: 补齐 P10 待验项目并修复实测缺陷，区分替代环境与实机结果。
- Goal: 补齐 P10 待验项目并修复实测缺陷，区分替代环境与实机结果。
- Success evidence:
- 可追溯的系统卷、双架构及更新验收记录；故障有回归和复验。
- Stop condition: 本机可执行部分复验完成；缺少真实设备、签名或交互许可时仅暂停对应验收。
- Non-goals:
- 不推送、不发布、不运行 Windows 实测。
- Scope: plugin 分支；本地隔离试用与 macOS 桌面、存储及更新链。
- Change kinds:
- verification
- Risk hints:
- 区分实际系统调用、模拟输入和物理设备。

## BaselineReadSetHint

- docs/STATUS.md
- docs/evidence/2026-12-31-midline.md
- DESIGN.md
- docs/release.md

## ImpactStatementDraft

- Compatibility boundary: 不改变发布身份与已有工作集，不替换运行中的应用。
- Affected layers:
- macOS 平台、GPUI 与打包验证
- Owners:
- 平台层负责设备和更新，GPUI 负责展示与确认。
- Invariants:
- 只操作新建测试卷及独立配置；原版默认，访达可选。
- Non-goals:
- 不推送、不发布、不运行 Windows 实测。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
