# 流式目录分块快照 - Checkpoint

## 当前状态：用户暂停，先处理插队任务

- 2026-12-05 分支治理更新：用户已授权所有开发分支归并，备份提交 `0a4e039a82cf26b1e328cfaa9c3d82a1f7253144` 已随完整历史进入 `develop` 的 `931f7e2`。恢复源码可直接使用该提交；下述“不并入主线”仅是 2026-12-02 保存时的历史约定。性能诊断仍暂停，未完成项保持。
- 2026-12-02 用户要求保存未完成项和进度，暂停整体性能任务。后续性能实现、构建、原生采集和追加验证停止，等待用户明确恢复。
- 已验收：分块快照、单运行投影合并及 query debounce 修复；工作区 234 项通过、2 项既有忽略，默认/压力与 29 项原生行为通过。
- 最新交付：可选 `ui-profiler` / `AETHER_UI_DIRECTORY_JOURNAL=1` 探针已实现。实现 owner 报告离线窄 check、Clippy、2 项 helper 测试及普通 `visual-test` 兼容 check 通过；尚未 release 构建或原生事件采集。
- 相关源码：`crates/aether-gpui/Cargo.toml`、`crates/aether-gpui/src/ui_test/runner/directory_responsiveness.rs` 及其 `directory_responsiveness/journal.rs` 私有模块。根 `Cargo.lock` 只新增本地已有的 `hdrhistogram 7.6.0` 和两条依赖边，没有已有依赖版本变化。
- 未完成：首个 1k 列表 68–76 ms 帧间隔、100k 捕获前 62.567 ms 唤醒缺口，以及旧 360.820 ms 帧间隔、21.916 s 帧缺席和 1031.178 ms 唤醒异常的归因与处理；最终普通模式性能验收和结论更新。
- 恢复入口：先读取本检查点、`resume-state-hint.json` 和当前 diff；由 root 构建独立 `ui-profiler` release，使用固定夹具、隔离 profile，以 JOURNAL 开启且 FRAME_STATE 关闭跑一轮 stress，再按 TaskPoll / Draw / Present / PlatformSignal 和 lost 判断实际边界。
- 原始证据根：`/var/folders/ms/jmdzxw6d0jxg51dmkxf84wgw0000gn/T/aether-snapshot-baseline-y5jmx4ap`；夹具：`/tmp/aether-resume-baseline.bEHy9X/data/interaction-1796210151020.directories`。复用根目录的 `run_candidate.py`，新建输出目录，不覆盖旧轮次。
- 用户随后明确授权本次远程备份：当前 GPUI 源码、测试、文档、必要测量证据及本恢复记录保存到新分支 `backup/performance-checkpoint-20261202`，从 `develop` 的 `0ee9bf0` 切出并推送到 origin。性能诊断仍暂停，不并入主线，不替换正常 build 8 或用户 profile。旧 provider / transcript 继续只读。

## 历史检查点：journal 接入前

- Task ID: 2026-12-02-background-snapshots
- Current todo: 整表深复制与投影合并机制已验收；整体性能继续定位首次绘制与帧源间隔
- Active slice: root 原生诊断与集成；latency_analysis 只读分析 50 ms 缺口内状态
- Completed todos:
- 旧容器 RED、64 项分块实现、定向 GREEN 与同夹具三轮压力验收完成
- 投影队列单任务/单待办及 query debounce 修复；queue 16、state 39、ui_state 17 通过，独立审查无新 finding
- 最终工作区 234 通过/2 既有忽略；Clippy/fmt、release、默认/压力及 29 项原生行为通过
- 100k 最终压力列表/网格各 11 次投影完成，前台合计 10.877/11.020 ms；实际截图首项与计数正确
- Evidence refs:
- docs/evidence/directory-snapshots.md
- Blocked on: none
- Next step: 消费 50 ms 阈值的缺口内窗口/帧源状态；依据同期 heartbeat 和 job 判断下一处实际边界，追加需求继续排后

## DriftCheckDraft

- Scope status: 两项性能机制已验收；用户要求的整体性能阶段仍在进行
- Compatibility status: Arc/RequestKey 配对、query debounce、终态与 watcher、扫描中筛选及跨窗保持兼容
- Retirement status: 退休整表 COW 和多条过期投影重试链；无新全局调度器、持久化或产品 fallback
- New risk signals:
- 旧 360.820 ms 帧间隔与 1.031 s 前台唤醒仍无同期有效栈，不宣称整体无卡顿
- 新证据首轮原生 content 900×600、GPUI viewport 1200×801；起终状态不代表缺口内状态
- Advisory decision: continue

## 历史检查点：分块后的诊断入口

- Current todo: 整表复制修复已验收；整体性能项继续诊断残余延迟
- Active slice: 完成回调计时、导航绝对时钟、主线程sample与窗口状态对齐
- Completed todos:
- 分块快照机制、同夹具对照、消费者与工作区回归完成
- Evidence refs:
- docs/evidence/directory-snapshots.md
- Blocked on: none
- Next step: 等待新release构建后由snapshot_baseline独占原生诊断，依据调用栈决定修复

## 历史检查点：投影合并实施前

- Current todo: 整表深复制机制验收完成；整体性能继续修复同Pane重复投影链
- Active slice: snapshot_contracts独占队列与接入，root负责原生集成及证据
- Completed todos:
- 无sample诊断确认列表87次/88.696ms、网格30次/28.686ms前台投影完成
- Evidence refs:
- docs/evidence/directory-snapshots.md
- Blocked on: none
- Next step: 接收投影队列与窄测试，统一release和同夹具after对照

## 历史检查点：本轮 Orca 接管时

- Current todo: 完成投影合并的查询debounce兼容修复，并核清剩余原生长间隔
- Active slice: 新Orca会话接管：projection_debounce负责队列与窄测试，latency_analysis只读分析，root统一集成与证据
- Completed todos:
- 核对实际develop工作区、最近交接及进程；当前无旧cargo/native运行
- 分块与投影合并候选已在源码，合并候选29项原生行为通过，debounce修复仍待验收
- Evidence refs:
- docs/evidence/directory-snapshots.md
- Blocked on: none
- Next step: 接收query身份修复与RED/GREEN，统一release和同夹具最终原生对照；依据分析决定残余诊断

## DriftCheckDraft

- Scope status: 分块和单flight投影已验收，整体性能继续查真实前台唤醒缺口，不启动追加功能
- Compatibility status: RequestKey/Arc、query debounce、终态/watcher、扫描中筛选和跨窗均有回归；独立审查无新finding
- Retirement status: 退休整表COW及多条重试链；无新全局调度器/持久化/产品fallback
- New risk signals:
- 50ms状态轮的缺口内viewport已对齐、occlusion正常、link未暂停；100k有捕获前62.567ms唤醒缺口，探针随后17.778ms成本单列
- Advisory decision: continue

## Checkpoint Update

- Current todo: 按用户要求暂停整体性能任务，保存残余延迟与journal验收入口，先接插队任务
- Active slice: paused_by_user；停止性能实现、构建、原生采集与追加验证
- Completed todos:
- 分块快照、单运行投影合并与query debounce修复已验收；workspace234通过2既有忽略，default/stress与29项原生行为通过
- 50ms缺口内状态已分析：viewport已对齐、active/visible/occlusion正常、Metal未暂停；不能继续把resize或窗口隐藏当成原因
- 可选ui-profiler journal已实现；owner报告离线窄check/Clippy、2项helper测试及visual-test兼容check通过；未release/native
- Evidence refs:
- docs/evidence/directory-snapshots.md
- crates/aether-gpui/src/ui_test/runner/directory_responsiveness/journal.rs
- Blocked on: none
- Next step: 先处理用户插队任务。用户明确恢复性能后，由root读取journal与当前diff，构建独立ui-profiler release；同夹具以AETHER_UI_DIRECTORY_JOURNAL=1且关闭FRAME_STATE跑stress，按事件归因后修复和验收

## DriftCheckDraft

- Scope status: 用户要求保存性能进度并暂停，先插队处理其他任务；整体性能未完成
- Compatibility status: 产品机制既有回归通过；新增journal默认关闭，owner报告visual-test兼容检查通过；原生journal待恢复后验收
- Retirement status: 整表COW及多条过期重试链已退休；本轮仅增加可选既有profiler诊断，无产品调度owner变化
- New risk signals:
- 保留68–76ms首轮帧间隔、62.567ms前台唤醒缺口与旧严重长尾；新诊断未取得原生事件，不据窄编译关闭性能任务
- Advisory decision: pause-for-user
