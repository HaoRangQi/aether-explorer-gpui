# P5 独立 UI 运行时完整迁移 - Intent

## TaskIntentDraft

- Requested outcome: 从空白画布定义完整 UI、数据项与局部交互；原版与第三方使用相同协议和渲染，完成其余 P5 并统一交付。
- Goal: 从空白画布定义完整 UI、数据项与局部交互；原版与第三方使用相同协议和渲染，完成其余 P5 并统一交付。
- Success evidence: 同一已编译宿主运行随机 ID 原版副本及三类外部结构；几何/文件与导航操作、明暗宽窄、热改恢复、安装冷启动均覆盖；全量回归与隔离包。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals: P6 生态工具、Windows 实机、远程发布；不操作用户现有预览。
- Scope: aether-skin 原语/样式/状态/集合/视图协议，GPUI 原生运行时和文件容器接入，默认与旧包迁移、三种结构样包、原生验收与隔离包。
- Change kinds:
- architecture
- Risk hints: 跨协议/布局/文件视图迁移；虚拟化身份、旧包几何、焦点和主题兼容是主要风险。

## BaselineReadSetHint

- `3e42fb6`；DESIGN“界面皮肤”；结构皮肤 ADR；皮肤作者指南；P5.1/P5.2 证据；当前完整迁移计划。

## ImpactStatementDraft

- Compatibility boundary: 旧 JSON 可安装并经同一渲染器投影；核心文件身份、权限、执行和异步 owner 不转移给皮肤。
- Affected layers: aether-skin 协议/校验/兼容投影；GPUI 解释器及原生文件容器；原版和外部样包；验收和分发文档。
- Owners: 协议负责结构与白名单；skin_tree 负责展示和局部状态；Core/Browser/Services 保留业务和执行。
- Invariants: 同一解释器、不按 ID 绘制；文件区/来源身份唯一；旧预算不放宽；不复制业务 owner；无效试用保留可用布局。
- Non-goals: 不操作用户预览、不推送发布、不恢复历史 provider；Windows 实机按用户要求暂缓。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
