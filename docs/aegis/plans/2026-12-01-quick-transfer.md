# 快捷传送实施计划

Goal：实现用户已确认的第一轮：复制到/移动到、最近成功目标、目标新建与结果定位。

执行状态（2026-12-01）：五个切片及文档门禁均完成，最终201项工作区测试、94项交互检查及独立审查通过；正常build 9候选已签名并隔离启动，尚未安装。文档门禁结果见[验证记录](../work/2026-12-01-quick-transfer/90-evidence.md)。第二、三阶段未实施，未自动提交或推送。

Architecture：复用 core 预检/确认/记录执行、AppServices/TransferManager、Tab/Pane 和 NoticeState；目标草稿窗口所有，按 TaskId 关联提交，最近目标由历史派生。

Tech Stack：Rust、锁定版本的 GPUI Kit / Material、SQLite v1、异步原生目录选择框。

Baseline/Authority Refs：[批准设计](../specs/2026-12-01-file-workflow-design.md)、[技术提案](../adr/implemented/architecture/2026-12-01-file-workflow-execution.md)、DESIGN、STATUS。用户于 2026-12-01 回复“可以，做好他”，确认第一轮实施；不包含第二轮重试、第三轮暂存篮或远程推送。

Compatibility Boundary：保持旧动作数字 ID、既有剪贴板/拖放/标签转移、三秒提示及跨卷源保留；schema 不变。当前独立 GPUI 仓库无其他生产代码未提交改动，在 feat/quick-transfer 分支执行，保留本会话先前设计草稿。

Verification：先运行新增行为的失败测试，再实现并通过；最终 cargo fmt、workspace tests、Clippy、quick-transfer 原生 UI runner、standard 与相关回归、窄宽窗口深浅色实际截图和正常包签名。

## 切片与所有权

1. core 历史查询：新增 history/destinations.rs 与 tests/recent_destinations.rs，history.rs 仅声明与导出。API 为 Store::recent_transfer_destinations(limit)，返回 path、最后成功时间、目标父目录可选身份。只消费 Native/manual Copy/Move 成功且未撤销的 effect；完整有界分页、无损去重、无文件系统调用。验证：cargo test -p aether-core --test recent_destinations --locked。
2. 窗口状态与安全预检：state/transfer_target.rs 定义冻结源、候选、generation、目标与状态；operations/plan.rs 补源身份验证、批内重名预检及测试。验证：cargo test -p aether-core --test operations --locked；GPUI 状态单元测试。
3. 交互：新增目标选择控制器与 Material 对话框；共用 FileAction 尾部追加两个动作，接 contextmenu、dialogs 路由和输入事件。支持已知候选、路径、异步系统选择、目录创建、策略切换与一次明确提交。
4. 完成与定位：把提交上下文按 TaskId 绑定，替换无差别取剪切快照的完成分支；NoticeState 支持类型化目标/详情动作；历史逐项结果可定位；定位请求绑定 tab/pane/generation，保护源标签及实际对象身份。
5. 证据与交付：新增 ui_test/runner/quick_transfer.rs，覆盖主流程、冲突、新建/取消、目标变化、并发任务和定位；实际截图检查后修正布局；正常构建、签名与文档同步。源码改动不自动提交/推送。

## 任务顺序与检查点

各行为先建立 RED，再最小实现 GREEN。core 查询可以与 GPUI 开发分开，禁止改动对方所有文件。委派者负责 core 查询；root 负责其余集成与整体验收。独立审查按规格、质量顺序检查最终候选，不用自评代替。

Plan Pressure Test：预检与执行所有权不变；新 UI 状态只保存草稿，提交资料不复制 TaskState；每切片有确定性测试和最终用户路径。结果：proceed。

Plan-Time Complexity Check：app.rs 1,146 行、operations.rs 832 行；新控制器和结果展示按职责拆出，app.rs 只接线。既有函数迁移保留校验和错误处理，不进行无关整理。

Repair Track：修复完成事件可能误取其他任务剪切快照的问题，按 TaskId 绑定并验证两任务乱序完成。Retirement Track：移除该旧完成分支和重复手动任务启动代码，转用现有共享 submit_task；不并存第二套复制或任务执行器。

风险：迟到回调、源/目标同路径换对象、并发结果串用、历史记录较多。回退：源代码与应用包可回退；本轮不迁移数据。ArchitectureReviewRequired: yes。TDD Route: strict 行为与契约，light 纯视觉。
