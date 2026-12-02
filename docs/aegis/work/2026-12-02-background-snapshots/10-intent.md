# 流式目录分块快照 - Intent

## TaskIntentDraft

- Requested outcome: 避免扫描中重排使主线程深克隆全部已加载条目，保留快照与投影配对并实测对照
- Goal: 避免扫描中重排使主线程深克隆全部已加载条目，保留快照与投影配对并实测对照
- Success evidence:
- 旧实现共享追加分配预算失败；分块后通过，并保持快照与消费者语义；同夹具原生对照降低共享追加耗时。
- 完整工作区和相关原生回归通过，帧间隔与输入响应按实际观测报告。
- Stop condition: 上述复制机制修复与兼容验收完成；未能解释的独立帧间隔保留证据和边界，不扩展为无限制渲染优化。
- Non-goals:
- 不承诺任意目录和系统负载下零长帧，不替换正常 build 8、不改用户 profile、不提交推送。
- Scope: DirectoryEntries存储、Pane/投影消费者与原生测量；只改当前develop，不提交推送或替换正常应用
- Change kinds:
- performance
- Risk hints:
- 共享条目容器及迟到投影契约

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/adr/implemented/architecture/2026-12-02-directory-delivery-and-paint.md
- docs/evidence/directory-responsiveness.md

## ImpactStatementDraft

- Compatibility boundary: 保持排序筛选分组、选择、滚动、watcher、部分失败与跨窗语义
- Affected layers:
- Pane 条目存储、目录生产与追加、后台投影、原生响应性测试。
- Owners:
- root owns storage/consumer implementation; snapshot_baseline owns native evidence
- Invariants:
- RequestKey与外层Arc身份仍共同拒绝过期结果；索引保留原始枚举序
- Non-goals:
- 后续双栏、ui-demo 设计方案与多暂存区分别记录，待当前性能验收完成后按用户顺序处理。

实现范围和验证命令见[计划](../../plans/2026-12-02-background-snapshots.md)。
