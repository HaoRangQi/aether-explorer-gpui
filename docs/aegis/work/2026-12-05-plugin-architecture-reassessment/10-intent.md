# 插件体系的架构复审 - Intent

## TaskIntentDraft

- Requested outcome: 建立能承载复杂官方与第三方功能、避免接口长期堆积的插件架构决策依据
- Goal: 建立能承载复杂官方与第三方功能、避免接口长期堆积的插件架构决策依据
- Success evidence:
- 源码耦合清单、一手资料、至少三类复杂功能的合同推演、明确反例与验证门槛、可打开的研究稿
- Stop condition: 完成有证据的架构判断与待验证清单；运行性能与Windows原生行为保留为后续决策依赖
- Non-goals:
- 不迁移官方功能、不冻结SDK、不安装新运行时、不改产品代码
- Scope: 源码与一手资料研究、场景推演、修订研究和开发指南；不实施运行宿主
- Change kinds:
- research
- Risk hints:
- none

## BaselineReadSetHint

- 5d1e157
- DESIGN.md
- docs/research/2026-12-05-plugin-architecture.md
- docs/plugins/README.md

## ImpactStatementDraft

- Compatibility boundary: 保留现有侧栏v1配置、原窗口和用户数据；旧Windows任务继续暂停
- Affected layers:
- 插件公开协议、运行宿主、UI扩展、核心服务与分发
- Owners:
- root
- Invariants:
- 同一文件操作、任务和Store事实来源
- Non-goals:
- 不迁移官方功能、不冻结SDK、不安装新运行时、不改产品代码

These records are Method Pack drafts / hints, not authoritative runtime decisions.
