<spec-entry category="quality" keywords="liquid-glass,performance,residency,lifecycle" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md:T10;work-state:liquid-glass-performance-map;crates/aether-gpui/src/ui_test/runner/directory_responsiveness.rs;crates/aether-platform-macos/src/graphics_probe.rs">

# T10 性能与释放验收交接

前置：T09 规格与独立质量审查通过。本文件是既有只读定位结果的交接，不代表性能门槛已执行。完整任务以主方案 T10 和 6.3 为准。

## 一轮测量须同时回答的问题

同一 release 候选、目录、viewport、主题，off/on 至少各 5 轮；分别记录 UI 同步工作、PNG/decode、B、field、采样/最终对比度、BGRA、上传提交与原生 frame interval。UI 同步工作 p95≤2 ms；on 相对 off 的 frame interval p95 增量≤2 ms；后台总 render 的 250 ms deadline 保持。未通过先依据实测降低唯一 RasterPlan 的 raster/表面面积，不放宽目标或阻塞 UI 等待。

静止 10 秒 starts 不增加；resize 5 秒最多 1 running + 1 pending。主题/壁纸替换 100 次、开关 100 次，在第 20/50/100 次稳定后读取 RSS、匹配 GPU 与逻辑资源；不能用每轮 readback 强迫回收。最小化、完全遮挡/隐藏和关闭后各观察 10 秒，无 lens 后台采样，同时验证真实文件传输仍完成。失焦但仍可见沿方案保留正常更新，不用永久停更制造性能通过。两窗并变必须 generation/source/图像独立。

CPU 自有分配准入≤128 MiB/窗；GPU/atlas 实际增量≤64 MiB/窗。分别报告 reservation/容量账本与实际 RSS，不能互相替代；真实峰值、稳定值与驱动开销均按其口径记录。

## 已定位的复用入口

- UI：`phase_timing.rs` 的 wall/thread_cpu span 可包住 GlassUi prepare/snapshot/deferred request/completion 和 GlassState request/dispatch/upload/feedback。Phase 是 UI thread-local，worker 不能直接写它；后台分阶段独立统计，可复用 `test_timing.rs::thread_cpu_time`。目前 integration 已有 queue_ms/run_ms，不足以代表分阶段成本。
- 原生帧：`directory_responsiveness.rs` 的递归 `on_next_frame` + Instant 序列与 p95 分布。`liquid_glass::native_frames` 的 bool + 10 ms 轮询仅可等帧，await 时长不能当 interval。通用 runner draw/key/text/wait 会 simulate，测量区间禁用这些模拟帧。静止/隐藏观察只用 timer 与计数读，不递归请求额外帧。
- GPU：现 `graphics_probe.rs` 可读进程 RSS 与 MTL currentAllocatedSize，但固定 SystemDefaultDevice。Fast 0.1.19 优选低功耗设备；必须由真实 `GPUIView.layer.device` 取得/核对 registryID，再采同一 device。`tabs::ns_view` 可到生产 view；不要把 Window.gpu_specs 的 None 或逻辑 texture 数冒充硬件匹配。
- 逻辑资源：GlassState 的 memory_usage、texture_residency 与 surface owner 已有；running/pending/current 和累计 starts/completions/cancel/peak 只补最小 feature-gated getter。关闭后观察 handle 仅保留轻量 ledger/counter，禁止保留 Explorer Entity、PaintSnapshot、Cohort 或纹理 lease，避免观察者自己阻碍 on_release/回收。
- 真实传输：沿 `quick_transfer.rs` 的 prepare_transfer / submit_recorded_plan，保留 services Arc 读取 tasks.snapshot/result 并核对最终文件字节。不能用 fake task 注册替代。窗口登记为 WeakEntity；关闭被测窗后用仍存活的 app/service 观察，不继续等待死窗帧。

## 执行与交付

独占源码/Cargo/隔离 GUI，父维护整合 docs；保留其他人的改动。仅使用本工作区唯一 target、隔离 profile 和 proof，不触碰日常 PID 15525。删除过期产物前重新审计、先列清单，构建中不清理。仅加 feature-gated 诊断，不写普通每帧日志。

保存原始轮次/时间戳、测量对象与 device identity、场景 JSON、失败与修复依据。报告五轮 p95、分阶段/总耗时、20/50/100 序列、静止/resize/隐藏/关闭/传输/双窗、最终计数归零和未验硬件组合。父核对原始证据与规格，独立质量审查闭环后才进入 T11。

</spec-entry>
