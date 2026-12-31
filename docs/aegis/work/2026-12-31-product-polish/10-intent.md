# P12–P15：交互、多栏、皮肤与操作后果 - Intent

## TaskIntentDraft

- Requested outcome: P12 已提交，先备好 P13–P15 的实施顺序、前置检查与验收对照；用户放开后再开发。
- Goal: 让文件工作流在不同皮肤下既连贯又可预判，保留原版外观与默认值
- Success evidence:
  - 准备：定位最后失败、复核实绘、校验复跑命令和隔离样本；实施后再验 GPUI 交互与磁盘结果。
- Stop condition: 本轮在操作步骤、可复现证据和隔离复跑入口就绪后暂停。功能完成另以原四阶段验收为准。
- Non-goals:
  - P11、P16、发布、中线外部专项
- Scope: 本轮限于现有证据、设计复核、测试准备和接续文档；保留 P13 的在途实现和测试。
- Change kinds:
  - 计划、复审与验证准备
- Risk hints:
  - 不把旧版截图当新版本验收；不把只读冲突统计当作可执行计划。

## BaselineReadSetHint

- 145427c
- 1c262fa
- DESIGN.md
- docs/usage.md
- docs/STATUS.md

## ImpactStatementDraft

- Compatibility boundary: 只在 plugin；不推送、不重启现有应用；不改变插件协议和用户数据
- Affected layers:
  - aether-gpui
- Owners:
  - Explorer 与现有文件操作预检
- Invariants:
  - 用户配置、原版视觉与选择、快捷键边界、文件预检语义不变
- Non-goals:
  - P11、P16、发布、中线外部专项

These records are Method Pack drafts / hints, not authoritative runtime decisions.
