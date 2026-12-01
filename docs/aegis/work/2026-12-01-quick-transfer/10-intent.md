# 快捷传送实施意图

用户确认实施第一轮快捷传送。范围为复制到/移动到、有限候选与路径、最近成功目标、目标新建、现有执行链、完成与历史定位；不含失败重试或暂存篮。

BaselineReadSetHint：批准设计、技术提案、当前 core operations/history/Store、GPUI AppServices/TransferManager、Dialog/FileAction、NoticeState、Tab/Pane 与目录提交。没有独立 baseline 快照，以直接源码与既有 ADR 核对。

ImpactStatementDraft：新增窗口级目标草稿，历史只读派生查询；调整任务提交与消费归属；沿用 schema v1、既有文件执行与取消。ArchitectureReviewRequired: yes。TDD Route: strict。

成功证据：实际 UI 完成复制/移动与新建目标，源标签保持，最近目标准确，输出可定位；乱序/取消/换对象无错误提交；工作区检查及实际渲染通过。停止状态可为完成、外部阻塞或需验证，不将文档检查当作运行验证。
