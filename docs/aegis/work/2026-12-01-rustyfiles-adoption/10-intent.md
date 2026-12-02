# 研究rustyfiles并吸收适用实现 - Intent

## TaskIntentDraft

- Requested outcome: 研究本地rustyfiles全部主要文件工作流与性能机制，对照Aether已实现契约，形成来源可核实的采纳清单并落地兼容改进。
- Goal: 研究本地rustyfiles全部主要文件工作流与性能机制，对照Aether已实现契约，形成来源可核实的采纳清单并落地兼容改进。
- Success evidence:
- 源码定位与许可明确；采纳项有本项目owner和验证；首批保持行为的性能优化有同输入等价及前后测量；新功能有具体设计与优先级。
- Stop condition: 研究与兼容改进完成可交付；新增交互/架构需独立设计审阅时保留具体规格和接续；无法复现的平台数字明确标来源。
- Non-goals:
- 不接管系统文件管理器、不改GPUI后端、不开启LAN服务、不自动发布/安装、不修改rustyfiles源仓库
- Scope: Rustyfiles与Aether核心/GPUI性能、暂存篮、搜索、预览、传输、会话和工程工作流研究；优先既有排序投影的兼容性能改进。
- Change kinds:
- research-and-performance
- Risk hints:
- 第三方Windows语义、比较基准不公平、数据安全和既有文件身份契约

## BaselineReadSetHint

- PRODUCT.md
- DESIGN.md
- docs/STATUS.md
- docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md
- docs/aegis/adr/implemented/architecture/2026-12-01-file-workflow-execution.md

## ImpactStatementDraft

- Compatibility boundary: 保留Material体系、4/4/2后台并发、历史事实源与跨卷复制保留源；不照搬Windows默认接管/路径大小写
- Affected layers:
- state/projection性能与研究文档；其余新增能力仅形成设计候选
- Owners:
- root
- Invariants:
- 目录优先、所有排序/分组/Unicode过滤/稳定顺序/原始非UTF8身份保持；无schema或文件执行契约变更
- Non-goals:
- 不接管系统文件管理器、不改GPUI后端、不开启LAN服务、不自动发布/安装、不修改rustyfiles源仓库

These records are Method Pack drafts / hints, not authoritative runtime decisions.
