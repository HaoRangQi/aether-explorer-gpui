# 主线程响应性与大目录分片

## Goal

把“主线程始终不卡”收敛为可测的 Aether 约束：大目录加载期间，UI 主线程不执行目录 I/O、数据库 I/O、缩略图解码或整目录投影；单次目录批次提交和每帧的目录规模判断保持有界。用真实 1k/10k/100k 本地目录、流式提交耗时和帧间隔证据验收，不能把合成投影微基准或 Rustyfiles 的 Windows 宣传数字当成结论。

## Architecture

`aether-core::fs` 继续拥有目录读取；`app/directory.rs` 继续拥有 RequestKey、取消和 Pane 快照提交；投影仍由 `state/projection.rs` 在后台 job 计算；视图只消费已计算的计数和虚拟行。新增的响应性边界只做两件事：把本地流式批次按有限 UI slice 交付并在 slice 间让出 frame；把网格媒体判定变为投影提交时的 O(1) 元数据，而不是每帧扫描全部索引。

## Tech Stack

现有 Rust、Tokio runtime、GPUI/Material uniform list、`CancelToken`；不加依赖，不改 GPUI 后端，不增加持久字段或数据库 schema。

## Baseline / Authority Refs

- `DESIGN.md`：目录加载、entries/projection 成对提交、Pane/Tab 所有权
- `docs/STATUS.md`：当前 build 8 与 develop 未提交边界
- `docs/research/2026-12-01-rustyfiles.md`：Rustyfiles 研究及“不能把 100k/281ms 直接迁移”的边界
- `docs/aegis/specs/2026-12-01-rustyfiles-adoption-brief.md`：真实 1k/10k/100k 扫描、提交、帧间隔验收要求
- `crates/aether-gpui/src/app/directory.rs`：目录读取与 UI 提交 canonical owner
- `crates/aether-gpui/src/state/projection.rs`：投影 canonical owner

## Compatibility Boundary

- 保持目录排序、筛选、分组、分类计数、选择、滚动锚点和原始 `EntryKey` 语义。
- 保持流式加载期间可见的部分列表和现有 `Finished`/`Failed` 生命周期；只改变交付切片和让帧机会。
- 保持 `Pane::begin`、RequestKey、watcher coalescing、导航/关闭取消语义。
- 不把完整投影或文件系统读取挪到主线程；不引入第二个目录事实源。
- 正常 build 8、用户 profile、`master` 和 Rustyfiles checkout 不修改；代码留在 `develop`。

## Verification

1. RED：加入可测的 UI-slice 状态/投影 metadata 测试，证明批次不会无限在一个 UI 回调中消费，网格媒体标志不依赖每帧全量扫描。
2. GREEN：本地流式目录批次在后台接收任务中按固定条目上限和 frame-yield 交付；投影计算一次写入 `has_media`/等价 O(1) 元数据，网格读取该字段。
3. 真实目录：独立 profile 创建 1k、10k、100k 文件，记录首批可见、完整扫描、UI 提交 slice 最大耗时和 frame 间隔 p50/p95/p99；至少在 900×600 列表/网格各跑一次。
4. 回归：`cargo test --workspace --locked`、全 feature Clippy、fmt、docs 门禁、现有 tab-window/refresh 原生场景和专门的 directory-responsiveness smoke。

## Plan Pressure Test

- Owner / contract / retirement: `app/directory.rs` 负责交付切片，`Projection` 负责 O(1) 视图元数据；退休 UI 批次内逐项重算与网格每帧全量 `any` 扫描。
- Verification scope: 真实本地目录和 native frame loop，而不是只看 core `read_dir` 时间。
- Task executability: 两个明确 owner、无跨产品 API 迁移；可先测试纯状态，再接真实场景。
- Pressure result: proceed.

## Plan-Time Complexity Check

- Target files: `app/directory.rs`, `state/mod.rs`, `state/projection.rs`, `views/files.rs`, `views/files/grid.rs`, UI state tests, native runner, evidence/docs。
- Existing pressure: `app.rs` 已超过 800 行；不在 `app.rs` 添加性能状态。目录生命周期集中在现有 `directory.rs`；网格几何集中在 `files.rs`/`grid.rs`。
- Better boundary: 新增小型 `DirectoryDelivery`/projection metadata 字段，保持 owner；不增加通用调度器。
- Recommendation: edit-in-place with bounded helper and dedicated benchmark runner.

## 实施结果

1. `directory_delivery::split_event` 把批次拆为最多 64 项的小片。状态测试覆盖分片和终态顺序。每片 UI 更新后重新排队。
2. 流式及最终投影都计算 `has_media`，网格直接读标志。绘制空选区、准备未选中行拖拽、空查询匹配均跳过多余扫描。分类、选择和排序沿用原有身份与归属。
3. `directory-responsiveness` 分别采集扫描、交付、提交、文件行绘制和原生帧时钟。在 10 万项读取期间计时派发 `⌘L` 并检查焦点。新建夹具与复用夹具分开记录。
4. 实测增加了两项兼容修复。监听尾刷在被接受的排序结果提交后启动，重访目录的滚动锚点在稳定顺序中定位。原生测试分别覆盖终态时刻的 generation 和真实首项行矩形。

完整测量和回归记录见[本机报告](../../evidence/directory-responsiveness.md)。所有权和复现的失败用例见[实施决定](../adr/implemented/architecture/2026-12-02-directory-delivery-and-paint.md)。

## Risks

- GPUI layout/render work can still exceed a frame budget even after filesystem and projection work are off-thread; the native runner must measure it.
- Smaller slices improve interaction but increase total time and message overhead; choose from measured p95 rather than intuition.
- A 100k synthetic directory is not an external disk or a pathological network share; report those as uncovered.

## Repair Track

Root cause candidates are in the existing directory UI commit and grid render owners, not in the caller or a presentation-only guard. Repair at those owners, then verify the full producer→carrier→consumer path.

## Retirement Track

Retire the direct unbounded batch-to-UI callback and per-frame full projection scan. Retain full directory rescans and existing background projection as the correctness fallback. Revisit only if real measurements show a different dominant owner.
