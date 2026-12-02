# 扫描中重排的分块快照

## Goal

消除流式追加因后台持有快照而在 UI 深克隆整个已读目录的路径。原生 baseline/stress 已复现：10 万项列表共享追加 62 次、单片最长 19.172 ms；网格 35 次、22.257 ms。默认没有共享追加但仍有长帧，因此本修复不把所有帧间隔归因于复制。

## Architecture

`Pane` 继续持有唯一目录状态，外层 `Arc` 仍标识快照。新增 `state/directory_entries.rs` 保存固定大小的共享块，写时复制只复制块句柄和未满末块。索引对应原始枚举顺序，已发布块不原地编辑。后台投影把条目引用收集为连续索引，复用排序算法，保留现有切片 API。`directory.rs` 继续独占请求、终态和提交校验。

## Tech Stack

现有 Rust `Arc` / `Vec`、GPUI job、Tokio 扫描管道；无新增依赖、数据库或调度器。

## Baseline / Authority Refs

- `DESIGN.md`、[目录交付决定](../adr/implemented/architecture/2026-12-02-directory-delivery-and-paint.md)：状态所有权、配对提交、取消和尾刷。
- [既有响应性证据](../../evidence/directory-responsiveness.md)：夹具、原生时钟与测量边界。
- `app/directory.rs`、`state/mod.rs`、`state/projection.rs`：追加、快照、随机访问和投影的实际契约。
- 现有模式：`selected_entries` 返回操作载荷副本；虚拟文件行随机下标读取；后台投影只消费稳定输入。

## Compatibility Boundary

保持 `RequestKey`、`Arc::ptr_eq`、流式部分可见、筛选排序分组、分类计数、选择与锚点恢复、刷新与跨窗行为。切片投影入口继续可用。正常 build 8、用户 profile、旧 Tauri 和竞品源码不变，不提交或推送。

## Verification

1. 在 `tests/projection_performance.rs` 对 `Pane.entries` 添加真实追加分配预算：保留 4,096 与 100,003 项快照，追加 64 项；先在当前容器运行并观察预算失败。
2. 新存储覆盖空值、块边界、部分末块、多轮快照、随机访问、正反迭代和旧快照不变。用 `cargo test --locked -p aether-gpui --test projection_performance --test ui_state` 验证机制与消费者。
3. 比较分块和切片投影的索引、keys、rows、分类计数与媒体标志，覆盖排序、分组、查询、类型筛选和非 UTF-8 身份。
4. `cargo test --workspace --locked`、全 feature Clippy、fmt。release visual-test 构建后，使用相同 1k/10k/100k 夹具按 baseline→stress 串行测量；复用原生标签窗口回归验证刷新、迟到结果、滚动和跨窗。

## Plan Pressure Test / Complexity

`ArchitectureReviewRequired: yes`；`TDDRoute: strict`。修复位于目录容器的 canonical owner，保留外层快照合同。`state/mod.rs` 仅改字段与构造；存储实现独立小模块，投影提取一个共享内部算法；不把新逻辑堆入 `app.rs`。风险是末块填充破坏下标或新旧投影混用，分别由机制测试和原生刷新/重排覆盖。

## Repair / Retirement

退休 `Arc<Vec<FileEntry>>` 的整表深克隆，所有追加仍从同一入口进入。保留 `Arc::make_mut` 的快照身份语义，内部 clone 改为共享块。块句柄表仍随块数线性复制，应如实记录其成本，不声称任意目录规模下绝对常数耗时。后台保留旧快照的内存回收成本和其他帧间隔另按实测判断，不额外加入缓存或兜底。

## 残余延迟的继续诊断

2026-12-02 用户再次明确先完成性能、追加功能排后。分块修复已通过验收，整体性能项继续保持进行中。下一步为每个后台 job 的前台完成回调记录时间，包含旧投影和拒绝结果的析构；用导航绝对时钟将 heartbeat、原生调用栈及窗口活动/屏幕状态对齐。

先确定长间隔期间主线程是在应用同步工作、平台绘制还是等待调度。仅在实际长任务或可复现机制确定后修复对应 owner；不把一次未重现解释为问题消失，不把等待帧等同连续阻塞。新增证据保留所有异常和诊断自身的时序影响。完成可归因修复及相应回归后，再按双栏、UI 参考方案、多暂存区的顺序继续。

### 合并同一窗格的投影需求

新诊断在未运行外部 sample 的同二进制压力轮发现：100k 列表完成 87 次 `project_pane` 回调，前台累计 88.696 ms；网格 30 次、28.686 ms。多次查询和排序请求分别启动任务，每条过期快照完成后又独立重试，导致重复计算与结果释放。外部 sample 没有得到有效运行期调用栈，不能用于解释先前的 360.820 ms 间隔。

第二项修复由 Pane 内的私有投影队列限制为一个运行任务和一个合并后的待处理需求。查询、排序、筛选与元数据仍由原 Tab/Pane 保存，任务启动时读取最新条件；队列只拥有调度和完成责任。流式终态不能被普通重排覆盖，整批 replacement 快照必须随其投影提交。旧 generation 的完成回调不能清掉新任务，扫描中的过滤不能推迟到扫描结束。

先用直接队列回归验证快速重排、终态责任、replacement 竞争、重置和跨窗，再构建 release。对照复用 `jobs-without-sample` 的 before 与固定 1k/10k/100k 夹具，报告实际任务数、前台完成耗时、输入响应、排序可见、帧和 heartbeat。受影响的 `tab-windows`、`category-settings` 与工作区检查在集成后执行。

### 合并请求保留搜索等待条件

独立审查发现：旧查询的投影运行时，成熟的查询请求进入 pending；此后用户又输入尚未达到 150 ms debounce 的新查询，旧任务完成却会直接按新查询启动 pending。队列必须记录普通视图请求入队时的 query，完成时丢弃已失效的普通需求，等待新查询自己的调度入口。新查询已经显式入队时照常续接；`StreamEnd`、`Replacement` 的完成责任及同查询旧 Arc 的串行重试继续保留。

本项采用严格 RED/GREEN，覆盖查询已变但尚未显式请求、最新查询已请求、终态与 replacement 跨查询、同查询快照重试。窄测试通过后统一构建，再运行同夹具压力和原生消费者回归。原先“合并保持 debounce”的完成记录以该修复及消费者验证通过为前提。

### 用现成 foreground journal 定位剩余执行阶段

最终合并候选已通过工作区、独立审查与 29 项原生行为。普通压力 100k 列表/网格各 11 次投影完成，前台合计 10.877/11.020 ms。首个 1k 的 60–76 ms 回调缺席仍存在；50 ms 阈值的进程内状态已证明缺口中 viewport 与 native content 对齐、窗口可见、Metal source 未暂停。另一 100k 轮在 debug getter 开始之前仍有 62.567 ms 唤醒缺口，同期投影不足 1 ms。

可选诊断以独立 `ui-profiler` feature 接入 `gpui-kit/profiler`，普通产品与 visual-test 默认路径不启用。使用既有 foreground journal 的独立 collector，在导航前开启，完成后正常让出一次执行机会再收集，保留稍后记录的外层 TaskPoll。结构化输出 TaskPoll、Draw phase、Present、PlatformSignal 和 frame skip 原因，同时记录 lost/discontinuity 与导航时钟换算。原生测量关闭高成本 frame-state getter，仅保留 heartbeat 与 journal，按真实执行阶段决定是否有应用 owner 需要修复；不预先改 occlusion 或强制重绘。
