# Aegis 项目工作区

先读[当前产品状态](../STATUS.md)，再按[工作区索引](INDEX.md)查找对应记录。

| 位置 | 内容与用途 |
| --- | --- |
| `adr/implemented/` | 已实施决策：记录理由、备选方案和后果，按 architecture、feature、bug-fix 等分类 |
| `baseline/` | 工具要求保留的目录，目前没有独立架构快照 |
| `specs/` | 有明确日期的需求和设计范围，后续变化同步到所属决策及 [DESIGN](../../DESIGN.md) |
| `plans/` | 实施计划与执行结果，不作为当前待办入口 |
| `work/<日期-任务>/` | 分任务保存意图、最终检查点、证据、复盘及辅助 JSON |
| [BASELINE-GOVERNANCE.md](BASELINE-GOVERNANCE.md) | 架构基线的审查与变更约定 |

## 更新决策记录

沿用[文档与证据治理决策](adr/implemented/process/2026-11-30-documentation-evidence-governance.md)的格式：首行是 `# Agent Note: 标题`，第三行是 `Status: implemented`。依次说明问题、实际采用的决定、考虑过的备选方案和后果。原有决定被部分替换时，注明时间、依据和仍适用的部分。实现已落地但平台未实测时，把限制写在后果和对应证据中。

## 结束任务和接续工作

已完成任务的 `20-checkpoint.md` 与 `todo-checkpoint-draft.json` 应先给出一致的完成状态、交付提交和证据；`resume-state-hint.json` 应同步关闭已解决的等待，完成项不再列入 `knownPartialWork`。提交前的检查点保留在明确标注的历史章节。历史 PID、配置 revision 和权限结果必须带日期；历史“下一步”不自动成为新会话任务。整体迁移工作仍可未完成，不能因若干切片交付而清空安全或系统验收缺口。

索引统一使用一张表，每个路径只收录一次。`adr/`、`plans/`、`reviews/`、`specs/`、`work/` 等子目录的 Markdown 都要登记。JSON、日志与截图由所属记录说明用途，关键资产可另列索引。[离线检查](../README.md#提交前离线检查)可发现遗漏，产品验收以原始证据和实际覆盖范围为准。
