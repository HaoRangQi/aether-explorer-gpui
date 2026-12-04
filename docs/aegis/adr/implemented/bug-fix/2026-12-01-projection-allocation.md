# Agent Note: 投影派生键仅在单次计算内准备

Status: implemented

## Problem

大目录Name/Kind比较器每比较两项就生成小写名称或分类String，分组排序反复格式化日期。4096条打散数据分别触发129,577、218,306和369,803次分配；虽然工作在后台，用户仍要等待完整投影才能看到稳定顺序。

## Decision

`state/projection.rs`继续作为唯一投影owner。Name排序准备一次小写名称数组并与查询共用；Kind排序预先分类并借用静态标签；分组采用标准库`sort_by_cached_key`。其他排序的查询只瞬时转换名称，空查询直接通过。派生键随本次投影释放，不存在跨generation缓存。

保持旧有Unicode小写、字典序数字、raw OsString兜底、稳定同键顺序、目录优先、降序、类型标签、分组与分类计数语义。后台调用和Arc输入快照提交仍由[目录与标签会话决定](../../implemented/architecture/2026-11-28-tab-window-transfer.md)约束；分类映射继续属于[分类决定](../../implemented/feature/2026-11-29-category-settings.md)，本次只缓存其输出。

参考来源为MIT项目[rustyfiles固定快照的sort.rs](https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/sort.rs)。吸收的是比较热路径少分配的做法，代码使用本项目原有规则和Rust标准库，自有实现未嵌入第三方源码。

## Alternatives considered

直接使用rustyfiles不分配的自然比较器能减少临时内存，并改善数字文件名的直觉顺序；但会同时改变既有数字和Unicode/locale规则。行为变化另作设计，本次保持原结果。

修改FileEntry、长期保存折叠键能使每次投影更省准备工作；但增加扫描生产者、持久状态与失效责任，影响所有调用者。本次仅在投影内准备。

对所有带查询的排序都缓存小写名称，代码路径较统一；实测Size过滤由39.07ms变为44.52ms，没有键复用却增加保留内存。最终只为Name排序保留数组，Size过滤为38.04ms。

## Consequences

同机release、同一10万项fixture的五轮中位数：Name为332.99→67.32ms，Kind为455.48→73.18ms，Name+Modified分组为745.59→154.05ms。分配数分别减少约92.7%、95.8%、88.8%；数据及完整样本见[基准记录](../../../../evidence/rustyfiles-projection-benchmark.json)。这些是受分配计数仪器影响的内存投影时间，不能代替扫描、启动或绘制速度。

代价是Name及group排序在一次调用期间使用O(n)临时键内存。只有后续实测该临时内存成为瓶颈，才重访保持相同Unicode语义的无分配比较。没有新依赖、表、服务或任务状态机；旧比较器内重复构造路径已移除。

## Testing

分配预算回归先在旧实现上按预期失败，再在新实现通过。新增4项排序兼容回归覆盖Unicode展开、非UTF8身份、raw name与稳定同键、缺失时间和降序。`cargo test --workspace --locked`为206通过、2忽略；其中一个新忽略项是显式运行的微基准，另一个为既有终端fixture。全feature Clippy与fmt通过。

活跃决定检索中，目录快照ADR和分类ADR是互补职责，均保留并互链；没有同责的旧排序提案需要退休。新增工作流仅在[接入建议](../../../specs/2026-12-01-rustyfiles-adoption-brief.md)中提出，不写成已实施架构。
