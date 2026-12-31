# P12–P15：交互、多栏、皮肤与操作后果 - Intent

## TaskIntentDraft

- Requested outcome: 在 plugin 上完成 P12–P15 的交互、多栏、皮肤与文件操作精修，交付本地提交、双语用法和验收记录。
- Goal: 让文件工作流在不同皮肤下既连贯又可预判，保留原版外观与默认值
- Success evidence:
  - 隐藏窗口实绘、焦点与 AX 交互、隔离文件内容、单测和集成测试；构建、严格 Clippy、文档检查与改动行覆盖率。
- Stop condition: 四阶段功能、架构复核和验收证据齐备，完成本地提交后停止。
- Non-goals:
  - P11、P16、发布、中线外部专项
- Scope: 栏头与菜单、最近工作集、活动栏和日期可见性、传送与删除的预期和回执。
- Change kinds:
  - GPUI 实现、隔离回归、设计与用法记录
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
