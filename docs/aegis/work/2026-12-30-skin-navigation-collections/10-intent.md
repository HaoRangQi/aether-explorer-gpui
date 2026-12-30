# P5.2 通用导航集合 - Intent

## TaskIntentDraft

- Requested outcome: 外部 JSON 可遍历收藏、设备、标签真实投影并用模板逐项排版，支持横竖集合及实时改稿，保留原导航行为。
- Goal: 外部 JSON 可遍历收藏、设备、标签真实投影并用模板逐项排版，支持横竖集合及实时改稿，保留原导航行为。
- Success evidence:
- 协议反例转绿；同一原生宿主验证横竖重排、真实点击、标签加载、设置投影、非法稿恢复及冷启动，检查截图。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 标签集合自绘容器、文件集合虚拟化迁移、完整画布、Windows 实机、推送发布和操作用户现有预览。
- Scope: aether-skin repeat 协议与模板作用域，GPUI 导航集合绑定，外部样包，原生验收、指南及隔离试用。
- Change kinds:
- architecture
- Risk hints:
- 导航身份重复、空集合、标签读取状态、横排溢出、旧包兼容。

## BaselineReadSetHint

- DESIGN.md
- docs/plugins/skin-plugins.md
- docs/aegis/work/2026-12-30-skin-item-templates/20-checkpoint.md

## ImpactStatementDraft

- Compatibility boundary: 新增可选 repeat 节点；现有 slot 和数据项模板使用方式保持，导航集合与 sidebar 槽位互斥以避免身份重复。
- Affected layers:
- aether-skin
- aether-gpui
- Owners:
- sidebar 原有导航与标签投影 owner
- Invariants:
- 不按包 ID 分派，不加载脚本，不新增目录/选区状态 owner。
- Non-goals:
- 标签集合自绘容器、文件集合虚拟化迁移、完整画布、Windows 实机、推送发布和操作用户现有预览。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
