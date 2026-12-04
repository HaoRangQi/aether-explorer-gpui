# 保持文件排序语义，减少投影分配

Goal: 吸收rustyfiles在排序热路径避免重复分配的思路，降低大目录投影成本，所有现有排序、分组、筛选和身份输出保持一致。

Architecture: `state/projection.rs`仍是唯一投影owner。后台调用、Arc快照和generation提交逻辑保持现状。派生字符串仅属于一次投影，不增加长期缓存或新服务。

Tech Stack: Rust标准库排序、已有chrono及serde_json；无新增依赖。

Baseline/Authority Refs: [DESIGN](../../../DESIGN.md)、[标签与窗口目录快照约定](../adr/implemented/architecture/2026-11-28-tab-window-transfer.md)、用户本轮“研究……把值得学习的借鉴的，都搞过来”。本切片是既有行为的内部性能改进；新增工作流另列设计候选。

Compatibility Boundary: 文件夹始终优先；降序仅反转组内主键及raw name兜底；Unicode使用现有完整`to_lowercase`语义；非UTF8名字和路径保留原始身份；同键稳定排序；类型标签、分组字典序、分类全量计数和交替行不变。

Verification: 同输入分配预算RED/GREEN、现有ui_state/categories、新增排序边界、同fixture前后微基准、工作区测试、全feature Clippy、实际原生列表/筛选冒烟及文档检查。

ArchitectureReviewRequired: yes。TDD Route: strict（性能预算先RED）；行为等价用既有契约与明确边界断言。

## 事实与选择

- 事实：当前Name比较器每次调用都生成两个小写String；Kind比较器每次生成两个分类标签；分组`sort_by_key`反复调用日期/标签格式化。
- 事实：rustyfiles在`rf-core/src/sort.rs`使用不分配的自然比较，在`folder_view.rs`持有排序索引和派生快照。其自然排序与土耳其字符权重不等于本项目当前排序。
- 选择：本项目复用现有Unicode小写及排序规则，字符串键一次准备；分组使用标准库`sort_by_cached_key`。不引入它的自然排序或GPUI fork。
- 代价：Name排序新增一次投影生命周期内的O(n)派生键内存；非Name排序的查询只瞬时转换被检查的名称，不保留整份小写键。

## 文件与复杂度

- 修改`crates/aether-gpui/src/state/projection.rs`：约300行，归属正确，原地修改键准备及排序，不扩展职责。
- 修改`crates/aether-gpui/tests/ui_state.rs`：明确Unicode、raw name和降序边界。
- 新增`crates/aether-gpui/tests/projection_performance.rs`：合成fixture、按线程计数分配、确定性预算与显式忽略的可重复微基准。
- 研究和取舍位于本批research及work文档；新能力不写入已实施设计。

Plan Pressure Test: 单一owner、无public API/schema变化；相关消费者为列表/网格/分栏和后台project_pane；可以沿用现有原生测试。proceed。

## 执行

1. 写确定性分配预算：4096条打散、包含大小写和非ASCII名称的数据，分别Name、Kind、Name+Modified分组。计数只在调用投影时打开，fixture准备及报告不计入；每个场景预算`20*n + 256`。先运行旧实现，保存预期超预算失败。
2. 运行同文件中显式忽略的微基准：1k/10k/100k，预热一次后五轮，中位数及完整序列；记录调用内分配次数。夹具构造、磁盘扫描、启动及绘制不计时，不能据此宣称应用打开速度。
3. 增补明确的现有排序契约断言，确认旧实现也满足。
4. 在过滤前仅为Name排序建立`Option<Vec<String>>`小写名称键；空查询直接通过过滤，其他排序的查询沿用瞬时小写转换；Name比较仅索引缓存；Kind预先分类并借用静态标签；group排序改为`sort_by_cached_key`。删除比较器内重复String生成。
5. 运行目标测试及相同微基准，记录收益和内存代价，再跑工作区、Clippy/fmt与标准原生路径。
6. 汇总研究、已采纳代码及后续新工作流的设计候选，保持状态与证据入口一致。本轮不自动Git提交、推送或替换用户应用。

```sh
cargo test -p aether-gpui --test projection_performance --locked -- --nocapture
cargo test -p aether-gpui --test projection_performance --locked -- --ignored --nocapture --test-threads=1
cargo test -p aether-gpui --test ui_state --test categories --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all --check
python3 scripts/check-docs.py
```

## 退出与恢复

旧比较器内即时构造键的路径由本次缓存键替换，不保留双实现。恢复只需回退投影键优化，不涉及任何用户数据或数据库。微基准代码是维护入口，忽略测试默认不占用日常工作区测试时间；确定性分配预算仍默认运行。
