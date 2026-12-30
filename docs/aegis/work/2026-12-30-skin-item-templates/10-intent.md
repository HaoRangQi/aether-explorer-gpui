# P5.1 真实数据项模板 - Intent

## TaskIntentDraft

- Requested outcome: 原版和外部 JSON 经同一路径绘制真实标签、文件名称单元格及网格卡片，保留选择、拖放与关闭。
- Goal: 原版和外部 JSON 经同一路径绘制真实标签、文件名称单元格及网格卡片，保留选择、拖放与关闭。
- Success evidence:
- 协议反例转绿；同一原生构建验证默认副本、外部改稿、文件与标签交互及旧皮肤回归；查看实际截图。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- P5.2–P5.5 完整画布及全窗口原版迁移；Windows 实机；发布；操作已有预览。
- Scope: aether-skin 模板协议、GPUI 数据项运行时、默认 JSON、外部示例、原生测试与指南。
- Change kinds:
- architecture
- Risk hints:
- none

## BaselineReadSetHint

- 0e72f31
- docs/plugins/skin-plugins.md
- DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: 旧包缺省模板沿用原行为；宿主继续拥有虚拟滚动、命中区域、权限和业务状态。
- Affected layers:
- none
- Owners:
- aether-skin
- aether-gpui
- Invariants:
- 不按皮肤 ID 分派渲染；无任意脚本。
- Non-goals:
- P5.2–P5.5 完整画布及全窗口原版迁移；Windows 实机；发布；操作已有预览。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
