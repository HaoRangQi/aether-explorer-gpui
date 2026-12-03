# 目录 foreground journal：恢复后的原生证据

2026-12-03。在性能备份 `0a4e039` 的独立 worktree 上构建 `ui-profiler` release，复用同一组 APFS 1k / 10k / 100k 空文件；每轮使用隔离 profile。开启 `AETHER_UI_DIRECTORY_JOURNAL=1`，关闭高成本的 `AETHER_UI_DIRECTORY_FRAME_STATE`。本轮没有修改产品调度、依赖源码或正常产品包。

## 已验证的范围

- 独立基线 `cargo +1.99.1 test --workspace --locked --offline`：234 项通过，2 项既有忽略。
- 独立 `ui-profiler` release 构建成功。
- 四轮 stress，共 24 个目录/视图场景，均完成 64 项有界交付、100k 扫描中查询与排序注入、键盘焦点、最终排序及可见首项断言。
- 所有样本 `foreground_journal.lost == 0`，无 discontinuity。已实际查看首轮最终原生网格截图：首项为 `item-000000.jpg`，状态栏 100000 项。
- journal 提供的 `TaskPoll`、`Draw`、`View`、`PlatformSignal` 与 `presented_boundary` 内的 `Present` 均用同一导航时钟对齐。嵌套时长按区间并集计算，不把外层任务与内部绘制相加。

## 首个 1k 列表仍有长间隔

以下均为同一候选、相同夹具的连续独立运行，单位 ms。没有清空系统缓存或锁定后台负载。

| 轮次 | 最大 callback 间隔 | 最大 heartbeat 间隔 | 导航后最长 TaskPoll | 最长 Draw | 最长 Present |
| --- | ---: | ---: | ---: | ---: | ---: |
| 首轮 | 113.421 | 71.681 | 1.415 | 8.193 | 2.511 |
| 重复 1 | 141.824 | 91.587 | 0.890 | 23.418 | 6.597 |
| 重复 2 | 57.702 | 56.985 | 7.535 | 20.464 | 1.582 |
| 重复 3 | 62.549 | 41.148 | 1.309 | 10.282 | 2.292 |

首轮 111.589→225.010 ms 的 callback 缺口长 113.421 ms，其中已记录执行区间并集约 10.268 ms，包含 7.757 ms Draw 与 2.511 ms Present；中间仍有三次 heartbeat。重复 1 最长 141.824 ms 的缺口内，执行并集约 15.925 ms，也有三次 heartbeat。

这些区间内，下一次 `NativeCallback` 的 `signal_at` 接近其 `handled_at`，没有同等长度的“已进入 Metal callback 后等待 GPUI 处理”。但 Metal 路径的 `signal_at` 是 CPU 进入回调时刻，不能区分此前的系统调度、原生帧源或 GPU/drawable 状态。不能据 journal 空白断言主线程睡眠，也不能把这些缺口归到某个应用函数。

## 大目录中另有可定位的绘制长任务

重复 2 的 100k 列表有 65.102 ms callback 间隔、72.963 ms heartbeat 间隔，以及 51.093 ms 的输入到路径焦点延迟。80.023→131.106 ms 的 runner TaskPoll 内，键盘派发占 51.032 ms；其嵌套同步 Draw 占 48.506 ms，其中 Explorer prepaint 为 39.050 ms。随后又有 21.383 ms Draw。

该 heartbeat 区间与记录中的绘制路径重合约 72.595 ms；这是同步路径经过的 wall 时间，当时没有 CPU 计时，不能据此判定同等时长的计算。它与首个 1k 的“帧信号缺席但间内仍有前台执行”不同。其余三轮 100k 列表最大 callback 间隔分别为 33.529、23.571、22.706 ms。该次 prepaint 峰值仍缺具体内部调用证据，不能仅按名称修改 Explorer 或取消必要绘制。

## 采样与工具限制

尝试在一轮诊断外部运行 `sample -wait ... 7 1`。该轮在 100k 检查处报告 `input missed the streaming read`，不能作为普通压力成绩；采样记录又包含大量启动/系统库符号加载，不能据聚合栈反推先前缺口。该失败结果原样保留。当前机器只有 Command Line Tools，`xcrun xctrace` 不存在，本轮未安装 Xcode 或绕过权限。

分析器初版遗漏了 `presented_boundary` 内的 Present。添加最小断言后先观察失败，再补解析并运行通过，四轮数据均已重算。上表和执行并集使用修正后的结果；不把缺失顶层 Present 误报为零呈现耗时。

## 产物与继续边界

原始四轮报告、截图、分析 JSON 和脚本位于本会话 scratch 的 `perf-journal-1`、`perf-journal-repeats`、`analyze_journal.py`；带外部采样的失败轮在 `perf-journal-sampled`。它们是本机证据，未把大体积临时产物复制到仓库。

用户随后要求优先清理过时构建。原项目与本轮临时 `target`、20 个旧应用及 8 个重复 ZIP 已清理；只保留当前 build 8、build 9 候选及本轮单个 journal 诊断程序。源码、用户 profile、SQLite 备份及证据未删除。

本轮确认了 journal 的原生接入与丢失计数，并缩小了不同长尾的执行边界，**尚未完成整体性能归因或新增性能修复**。旧 360.820 ms callback、21.916 s 帧缺席和 1031.178 ms heartbeat 异常仍保留开放，不能用本轮未重现代替解释。后续需要低扰动且能与具体缺口同步的调用证据；不通过固定 sleep、额外 redraw 或伪造空闲来关闭问题。参见[已有快照与投影证据](directory-snapshots.md)。

## 继续收尾：同期 CPU 时钟排除了长时间绘制计算

2026-12-03 11:03–11:07，本次交付 worktree 的 `ui-profiler` release 增加可选根元素 CPU 计时，仍复用同一组目录。构建结束后串行执行压力 CPU、关闭 CPU 探针的压力对照、普通 CPU、外部线程观察四轮，共 24 个场景，全部功能断言通过、journal lost 为 0。各轮原始报告、主机状态与完整数值索引见[CPU 证据](directory-cpu-20261203.json)。

测量同时记录导航 `Instant` 和主线程 `CLOCK_THREAD_CPUTIME_ID`，后者只累计当前线程 user/system CPU。根元素 render、request_layout、prepaint、paint 使用同一边界；阶段可能嵌套，不能相加。正常构建不包含此探针，`ui-profiler` 也须显式设置 `AETHER_UI_DIRECTORY_CPU=1` 才收集。没有增加产品 redraw、sleep 或调度路径。

| 观测 | wall 时长 | 主线程 CPU | 解释 |
| --- | ---: | ---: | --- |
| 压力 100k 列表 prepaint | 89.676 ms | 2.547 ms | 97% 的阶段耗时没有在该线程执行 CPU 工作 |
| 压力 100k 列表 request_layout | 70.937 ms | 3.019 ms | 主要为非 CPU 经过时间 |
| 普通 100k 列表 request_layout | 140.391 ms | 2.339 ms | 同样不是约 140 ms 的布局计算 |
| 压力 100k 最长 callback 间隔 | 266.214 ms | 15.496 ms | 整个主线程在区间内仅运行约 5.8% |
| 外部观察轮 10k render | 17.944 ms | 0.480 ms | 两个同期内核观察均为 runnable |

前两轮含 CPU 的普通／压力测量中，任一根元素阶段最大 CPU 为 3.528 ms。关闭 CPU 探针的同一 release 对照仍出现 1,466.742 ms callback 和 1,229.670 ms heartbeat；长间隔并非新 CPU 探针独有。对照并非固定负载微基准，不能由轮次间差异估计探针开销。

外部只读 `libproc` 观察从进程启动时唯一有效线程确定主线程，持续采样状态、累计 CPU 和进程 page-in，不暂停或唤醒应用。1,913 个观察点中，有 414 个完整落入根阶段边界，其累计 CPU 全部位于对应阶段的主线程 CPU 起止范围内。16 个超过 10 ms 且采到点的阶段中，点位均为 runnable；例如上表 render 的两点之间累计 CPU 只增加约 0.155 ms，支持调度未及时运行的判断。采样间隔也会被系统延迟，不能把点数当各状态持续时间。最后观察晚于最终测量阶段 84.056 ms，随后正常退出造成 `ESRCH`；原始记录保留。首次采样在 pthread 身份仍为 0 时过早绑定，仅取得 1 点，已弃作线程归因证据，失败记录也保留。

四轮机器为 8 逻辑核、32 GiB，load average 在约 228–315，swap 使用约 21 GiB；首个 1k 长缺口也有 WAITING、UNINTERRUPTIBLE 和少量 page-in。**本轮重现的长阶段主要是非 CPU 延迟，具体采样支持系统调度竞争；现有证据不支持再改目录计算或人为加帧。**首个小目录的原生帧源等待、系统内存压力与调度各自贡献仍不能由离散点精确分摊。

普通轮 100k 输入到焦点为列表 205.116 ms、网格 26.797 ms；压力轮为 217.299 ms、6.098 ms。功能验收通过不等于延迟验收通过。这台机器当前不具备可信的低负载验收条件，性能任务继续开放：复用保留的 release，在正常主机负载下执行普通／压力对照；旧三项无同期 CPU/状态数据的异常保留历史未归因状态，不追溯套用本轮原因。没有新增性能产品修复。
