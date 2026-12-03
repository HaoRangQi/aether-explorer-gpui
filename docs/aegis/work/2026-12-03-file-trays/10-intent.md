# 多个文件暂存区

用户要求推进到完成。既有范围见[计划](../../plans/2026-12-03-file-trays.md)及[文件整理设计](../../specs/2026-12-01-file-workflow-design.md)。

TaskIntentDraft：在不同目录收集文件到多个命名区，重启仍在；到目标目录选择若干区复制或移动。加入、移出、清空和删除区均不删除原件。停止条件为持久化迁移、用户入口、共享预检/执行、失败恢复、原生交互与实际渲染通过。

BaselineReadSetHint：Store 的 settings/collections/history 模式，transfer_target 的源快照与 generation，file_tasks 的 TaskId 与共享任务，MaterialDialog 与双栏活动目标。

ImpactStatementDraft：core 新增 file_trays 和真实 v1→v2 迁移；GPUI 新增窗口局部选择状态及面板；现有预检和执行器继续唯一拥有文件操作。复制保留引用，移动按已记录的真实成功 effect 清理本次引用。ArchitectureReviewRequired: yes。TDD Route: strict。

兼容：保留前序未提交 WIP；正常应用和 profile 不动，测试仅隔离数据库；设置导出范围仍为设置和原集合，不含暂存区。迁移前一致性备份供旧版恢复，不修改版本号或重建库。只复用 gpui-build，不新建构建缓存。
