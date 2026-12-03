# 原生分享与性能收尾 - Checkpoint

- Task ID: 2026-12-03-remaining-wrapup
- Current todo: 低负载普通／压力延迟验收，整体性能项保持开放
- Active slice: directory-responsiveness
- Blocked on: 主机当前高负载及约 21 GiB swap，缺少可信的低负载延迟验收条件
- Next step: 主机恢复正常负载后，复用保留的 aether-gpui-cpu-release 串行执行同夹具普通／压力对照；先读 90-evidence.md 的命令与边界。

## 已消费证据

- `native-share-final/report.json`：4 项通过，实际向系统交付两份文件 URL；三个弹层均用外部原生 Escape 取消，生产 delegate 回调清理 pending；取消后重开与文件菜单同样通过。
- 删除不稳定的测试内 `picker.close()` 路径；`native-share` 需显式 `AETHER_UI_SHARE_EXTERNAL=1`。没有为测试改写生产分享行为。
- 早期 `native-share-external` 完成前两次后，第三次没有及时外部取消而超时；失败报告保留。最终候选与前一外部输入轮均完整通过。
- CPU 诊断仅 `ui-profiler` + `AETHER_UI_DIRECTORY_CPU=1` 启用：在根元素 render/request_layout/prepaint/paint 两端读取当前线程 CPU 时钟，与现有导航 Instant 对齐。既有 journal 不含线程 CPU，因此不能将其 wall 时长直接解释为计算量。
- TDD Route: light（诊断探针与原生测试输入修正）；保留生产行为，检查线程时钟排除 sleep、记录生命周期及原生数据有效性。若发现产品机制需改，另走 strict RED/GREEN。
- ArchitectureReviewRequired: yes；主线程／AppKit owner 不变，不修改依赖源码，不新增调度、sleep 或 redraw 来改变测量结果。

## 已完成的收尾

- 分享最终 4 项、原生菜单 8 项、标准交互 15 项通过。菜单源窗关闭时序的测试修复有失败与通过报告。
- 工作区 279 项通过、2 项既有忽略；最终 Clippy、默认 feature 编译及 fmt 通过。
- release 同夹具 4 轮共 24 场景功能通过、journal lost 为 0；长阶段的 wall 时间主要不是主线程 CPU，414 个同期内核 CPU 对照通过。
- 两份独立 binary 已保存在 `../remaining-wrapup-20261203/`：`aether-gpui-native-final` 与 `aether-gpui-cpu-release`，复制及签名检查通过。release 仅早于一项菜单测试助手修复。
- `../gpui-build` 的 7.91 GiB 编译缓存已清理，原始证据与正常应用保留。
- 文档、Aegis sidecar 与主待办同步；最终候选检查记录在 scratch `final-checks.json`。用户随后授权将本分支本地提交，源码、文档和已登记证据纳入暂存后，正式 tracked-only 文档检查已通过，结果见 scratch `commit-checks.json`。

## 继续入口

以 [90-evidence.md](90-evidence.md)、[CPU 证据](../../../evidence/directory-cpu-20261203.json)及主列表 `gpui-other-tasks-delivery-20261203` 为准。没有仍需等待的构建或原生测试会话；无需重复分享或整套工作区测试。主机正常负载后，由该性能项继续低负载验收；不要修改用户其他进程以制造空闲，不把当前状态写成用户暂停。

旧 360.820 ms callback、21.916 s 帧缺席、1031.178 ms heartbeat 缺少同期 CPU 证据，仍未归因。本次结论仅适用于同期采集的轮次，不能倒推旧异常原因。

## DriftCheckDraft

- Scope status: 分享、原生邻居、代码检查、文档和缓存清理完成；性能同期CPU归因完成当前切片，低负载延迟验收开放
- Compatibility status: aligned：产品调度、依赖源码、正常profile和安装包未修改
- Retirement status: 测试内picker.close已删除；临时取消实验已撤回；诊断仅显式feature/env启用；已保留独立binary并清理唯一gpui-build缓存
- New risk signals:
- 高主机负载与约21GiB swap导致无法确认低负载时延；旧异常缺少同期证据
- Advisory decision: needs-verification
