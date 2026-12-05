# 插件体系的架构复审 - Intent

## TaskIntentDraft

- Requested outcome: 将插件架构收敛为固定基座、有限框架与少量可组合积木，以定制工作台为主要价值，同时保留复杂代码插件与公共 API 路线
- Goal: 用明确的职责、组合规则和验证门槛支持丰富定制，避免为功能数量预建通用平台
- Success evidence:
- 同步研究稿、开发指南与阅读版；三层职责、方案分享与恢复规则、E0 两套工作台验收及 G16；沿用源码与官方资料证据，完成文档和页面检查
- Stop condition: 设计文档与阅读版交付、本地保存；E0–E3 均保留为下一阶段实验，不实施原型
- Non-goals:
- 不迁移官方功能、不冻结SDK、不安装新运行时、不改产品代码
- Scope: 在既有复审上吸收用户的积木式定位，修订研究、开发指南、阅读版和同任务工作记录
- Change kinds:
- research
- Risk hints:
- none

## BaselineReadSetHint

- 5d1e157
- 03d95f0
- DESIGN.md
- docs/research/2026-12-05-plugin-architecture.md
- docs/plugins/README.md
- docs/plugins/sidebar-layout.md

## ImpactStatementDraft

- Compatibility boundary: 保留现有侧栏v1配置、原窗口和用户数据；旧Windows任务继续暂停
- Affected layers:
- 研究中的基座、贡献框架、工作台方案、插件公开协议与分阶段验证；无生产实现变更
- Owners:
- root
- Invariants:
- 同一文件操作、任务和Store事实来源
- Non-goals:
- 不迁移官方功能、不冻结SDK、不安装新运行时、不改产品代码

These records are Method Pack drafts / hints, not authoritative runtime decisions.

2026-12-05 用户在复审交付后进一步明确：功能不必很多，重点是限定基座与框架，让用户像搭积木一样定制。该要求调整研究方向和验证顺序，未改变本任务的文档范围。2026-12-06 恢复任务：以当前工作区和同一文档任务记录为事实，原 Orca provider 会话与 transcript 保持只读；完成之前已启动的报告、指南、阅读版与工作记录收尾。
