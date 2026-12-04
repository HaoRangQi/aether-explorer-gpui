# Aegis项目工作区

先读[当前产品状态](../STATUS.md)，再按[工作区索引](INDEX.md)查找对应记录。

| 位置 | 内容与用途 |
| --- | --- |
| `adr/implemented/` | 已实施决策：记录理由、备选方案和后果，按architecture、feature、bug-fix等分类 |
| `baseline/` | 保留helper要求的目录，目前没有独立架构快照；不把目录存在当作基线已审查 |
| `specs/` | 有明确日期的需求和设计范围，后续变化通过所属决策及DESIGN同步 |
| `plans/` | 实施计划与执行结果，不作为当前待办入口 |
| `work/<日期-任务>/` | 分任务意图、最终检查点、证据、复盘及辅助JSON |
| [BASELINE-GOVERNANCE.md](BASELINE-GOVERNANCE.md) | 既有基线治理约定，本轮不改动其规则 |

已完成任务的 `20-checkpoint.md` 与 `todo-checkpoint-draft.json` 应先给出一致的完成状态、交付提交和证据；`resume-state-hint.json` 应同步关闭已解决的等待，完成项不再列入 `knownPartialWork`。提交前的检查点保留在明确标注的历史章节。历史 PID、配置 revision 和权限结果必须带日期；历史“下一步”不自动成为新会话任务。整体迁移工作仍可未完成，不能因若干切片交付而清空安全或系统验收缺口。

索引统一使用一张表，每个路径只收录一次。工作记录与proof bundle是方法材料；证据源及其边界才决定能得出什么结论，不能凭目录校验通过宣称产品验收通过。
