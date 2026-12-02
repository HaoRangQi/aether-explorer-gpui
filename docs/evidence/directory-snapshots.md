# 扫描中重排的快照开销

2026 年 12 月 2 日，在 `develop` 的原生 release 窗口中复现：读取 10 万项期间修改查询和排序，后台持有旧快照，UI 随后追加 64 项时会深克隆整个已读前缀。分块存储将这条路径改为复制块句柄，至多克隆 63 项的未满末块。

## 修复前的直接证据

同一组已有 APFS 空文件，每轮独立 profile，先列表后网格，各覆盖 1k、10k、100k。压力轮在 100k 加载达到 25k 后注入查询和排序变更，其他配置相同。以下为单轮实测，时间单位 ms。

| 100k 场景 | 共享追加次数 | 最大 UI 更新 | 最大帧间隔 | `⌘L` 到焦点 |
| --- | ---: | ---: | ---: | ---: |
| 默认列表 | 0 | 1.745 | 216.495 | 9.646 |
| 压力列表 | 62 | 19.172 | 114.913 | 9.826 |
| 默认网格 | 0 | 0.498 | 33.382 | 4.325 |
| 压力网格 | 35 | 22.257 | 187.016 | 170.328 |

旧容器在共享追加时复制的前缀累计为列表 2,993,152 项、网格 1,765,504 项。这些更新的耗时中位数分别为 5.710 和 5.434 ms，非共享更新约为 0.012 ms。默认列表仍有长帧，说明共享追加不能解释全部帧间隔。

## 机制回归

回归直接操作 `Pane.entries`：保留快照，再追加 64 项，统计当前线程分配次数。旧容器在 4,096 项前缀产生 16,387 次分配，超过 528 次预算而失败；新容器在同样输入下仅 5 次。100,003 和 100,031 项分别为 148 和 260 次，后者覆盖 63 项末块的最大复制边界。

边界测试覆盖 0/1/63/64/65/127/128/129 项、空追加、多次保留快照、跨块下标与正反迭代。已完成块的条目地址保持共享，旧快照不变。分块与切片的排序、查询、分组、类型过滤、原始非 UTF-8 身份、分类计数和媒体标志结果一致。

```sh
cargo test --locked -p aether-gpui --test projection_performance --test ui_state -- --nocapture
```

20 项通过，1 项 opt-in 投影微基准忽略。工作区完整测试、全 feature Clippy 与 release visual-test 构建通过。隔离原生 `tab-windows` 21 项和 `category-settings` 8 项通过，覆盖迟到排序与短 replacement 竞争、筛选途中追加、刷新、滚动和跨窗。

## 修后的三轮压力对照

三个候选压力轮的共享追加切片中位数稳定降低。下面完整保留 100k 的全部轮次，时间单位 ms；这些是相同目录的顺序运行，未清空系统缓存，也未锁定系统后台负载。[完整汇总](directory-snapshots/comparison.json)

| 视图 / 轮次 | 共享追加次数 | 共享更新 p50 / max | 全部更新 max | 最大帧间隔 | 完整排序可见 | `⌘L` 到焦点 |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 列表 / 1 | 23 | 0.027 / 0.327 | 4.206 | 38.759 | 904.117 | 24.843 |
| 列表 / 2 | 20 | 0.028 / 0.118 | 8.280 | 75.111 | 1075.067 | 8.723 |
| 列表 / 3 | 19 | 0.028 / 2.459 | 5.387 | 360.820 | 1319.934 | 22.416 |
| 网格 / 1 | 16 | 0.018 / 0.031 | 0.415 | 17.333 | 432.825 | 5.588 |
| 网格 / 2 | 19 | 0.023 / 0.059 | 21.222 | 71.215 | 1390.533 | 11.513 |
| 网格 / 3 | 11 | 0.024 / 0.037 | 1.405 | 35.214 | 500.424 | 3.953 |

第三轮列表的 360.820 ms 间隔从导航后 797.164 到 1157.985 ms；扫描与终态分别在 744.307 和 745.812 ms 完成，最终投影在 1295.205 ms 提交，期间没有尾刷。当轮共享追加更新最大 2.459 ms，不能把这段间隔归因于已移除的整表复制。

实际使用的 GPUI 0.1.19 中，`on_next_frame` 本身会安排帧并唤醒平台；递归回调保持帧需求。因此不能把长间隔简单解释为“没有脏内容，所以正常空闲”。回调在当前绘制与呈现前执行，其交付间隔混合主线程工作、原生 frame source 和系统调度。

原始帧和全部切片序列：[旧默认](directory-snapshots/before-default.json)、[旧压力](directory-snapshots/before-stress.json)、[新默认](directory-snapshots/after-default.json)、[新压力 1](directory-snapshots/after-stress-1.json)、[新压力 2](directory-snapshots/after-stress-2.json)、[新压力 3](directory-snapshots/after-stress-3.json)。消费者回归：[标签窗口](directory-snapshots/tab-windows.json)、[分类与筛选](directory-snapshots/category-settings.json)。

## 帧间隔与前台唤醒的对齐诊断

追加三轮可选 heartbeat 诊断，全部功能检查通过。探针在输入与重排注入后，每 8 ms 请求唤醒同一个前台 async 任务，记录真实执行时刻；不增加通知、输入或重绘。

| 观测 | 同期前台执行证据 | 支持的判断 |
| --- | --- | --- |
| 第二轮 100k 列表的一段 52.288 ms 帧间隔 | 期间执行 5 次 heartbeat，最大相交唤醒间隔 14.649 ms | 这段帧缺席不是同等时长的连续前台阻塞 |
| 第二轮 100k 网格的 62.890 ms 帧间隔 | 与 72.470 ms heartbeat 间隔重叠 | 同时存在前台任务唤醒延迟 |
| 首轮 1k 列表的 21,916.389 ms 帧间隔 | 期间执行 1,976 次 heartbeat；仍包含一次 1,031.178 ms 唤醒异常 | 长帧缺席与前台延迟需要分别记录，两项异常均保留 |

六个 100k 样本在扫描结束至投影提交期间，最大相交 heartbeat 间隔为 10.464–21.883 ms，最长相关帧间隔为 39.616 ms。三轮均未重现此前 360.820 ms 的间隔，不能回推那次长帧的原因。日志没有可用于归因的 inactive 或 visibility 记录。

8 ms 是定时器请求周期，实际间隔包含定时器与前台调度延迟；它不能直接定位占用 CPU 的调用栈。采样唤醒本身可能影响调度，且注入前的帧间隔没有 heartbeat 覆盖。因此本轮关闭的是已证实的整表深复制风险，剩余渲染与调度延迟仍未完全归因。

对齐分析保留相邻时间戳和覆盖范围：[分析](directory-snapshots/heartbeat-analysis.json)。完整原始序列：[诊断 1](directory-snapshots/heartbeat-1.json)、[诊断 2](directory-snapshots/heartbeat-2.json)、[诊断 3](directory-snapshots/heartbeat-3.json)。最终 heartbeat 候选重新完成 release visual-test 构建、全 feature Clippy 和格式检查；已查看最终原生截图，首项与 100000 项计数正确。

## 合并过期投影链

在分块存储候选上，增加整个前台 job 完成回调的计时，包含结果参数与闭包捕获的析构。没有运行外部 sample 的压力轮中，100k 列表执行 87 次 `project_pane` 完成回调，前台合计 88.696 ms、单次最大 5.989 ms；网格为 30 次、28.686 ms、2.211 ms。连续三次视图重排会分别开链，旧 Arc 结果又各自重试，实际工作超过最后一份需求所需。[合并前原始数据](directory-snapshots/coalescing-before.json)

现在每个 Pane 同时只运行一个投影，并合并一份后续需求。流式终态和最新 replacement 保留完成责任，查询、排序、筛选与元数据仍从原 Tab/Pane 读取。普通待办记录入队 query，查询变化后丢弃过期待办，等待新查询自己的 150 ms debounce 或显式重排请求；同查询的旧 Arc 重试继续串行运行。队列的单任务约束限制并行链数量，扫描仍可能依次需要多次投影，不把整次扫描的计算次数声称为固定一两次。

独立审查发现并修复了普通待办绕过搜索等待的问题。最小回归先失败后通过；队列 16 项、状态模块 39 项及 `visual-test ui_state` 17 项通过。覆盖未入队的新查询、已经显式入队的新查询、同查询旧 Arc、终态与 replacement 跨查询、generation 重置和标签跨窗。当前工作区完整测试、全 feature Clippy 与格式检查通过；最终原生结果单列在后续测量中。

### 最终候选的原生结果

修复 query 身份后的 release `visual-test` 候选重新运行同夹具默认与压力场景，以及 21 项标签窗口、8 项分类设置回归，全部通过。独立只读审查无新 finding；完整工作区 234 项通过、2 项既有忽略。实际截图已检查，网格首项为 `item-000000.jpg`，状态栏 100000 项；分类视图的 2 项与计数一致。

| 100k 轮次 | 列表完成次数 / 前台总耗时 ms | 网格完成次数 / 前台总耗时 ms |
| --- | ---: | ---: |
| 合并前，无外部 sample | 87 / 88.696 | 30 / 28.686 |
| 旧二进制控制轮 | 25 / 45.184 | 24 / 21.795 |
| 最终候选默认 | 1 / 1.968 | 1 / 1.527 |
| 最终候选压力 | 11 / 10.877 | 11 / 11.020 |
| 最终候选压力，加 100 ms 帧状态探针 | 11 / 10.773 | 11 / 14.800 |

普通压力轮单次投影前台完成最长为列表 2.013 ms、网格 2.469 ms，完整排序可见为 503.212 / 530.967 ms，`⌘L` 到焦点为 9.965 / 3.147 ms。最大帧间隔为 23.925 / 22.937 ms，区间中分别有 5 / 2 次 heartbeat，无相交前台 job；将两端 callback 与中间 heartbeat 作为前台执行观测，相邻观测最大间隔为 9.917 / 12.157 ms。这两段帧间隔不支持同长连续主线程阻塞的解释。

首个 1k 列表仍有默认 68.591 ms、普通压力 75.898 ms 的帧间隔。默认轮该样本的全部投影完成仅合计 0.062 ms；不能把这部分首轮延迟归因于重复投影。旧、新 heartbeat 覆盖阶段不同，状态诊断又增加 getter 捕获成本；可以比较实际 job 工作量与对齐区间，不能将 heartbeat 百分位或端到端耗时直接当作确定的加速比例。

原始测量：[默认](directory-snapshots/coalescing-final-default.json)、[压力](directory-snapshots/coalescing-final-stress.json)、[100 ms 状态诊断](directory-snapshots/frame-state-100ms.json)。行为回归：[标签窗口](directory-snapshots/coalescing-final-tab-windows.json)、[分类设置](directory-snapshots/coalescing-final-category-settings.json)。[最终候选完整对齐分析](directory-snapshots/coalescing-final-analysis.json)保留区间端点、全部 job、heartbeat 覆盖及窗口状态。

### 首次绘制长尾及覆盖边界

只读分析核对 15 份原始 measurement、90 个样本。唯一超过 500 ms 的帧回调间隔是旧 heartbeat 首轮 1k 列表的 21,916.389 ms：投影在 70.061 ms 已提交，首次非空绘制直到 21,951.964 ms 才发生，期间执行了 1,976 次 heartbeat。该轮仍含 20,800.005→21,831.183 ms 的 1,031.178 ms 前台唤醒缺口，没有同期有效栈，不能归因于某个应用函数。

初版合并两轮及旧 diagnostic 控制轮的首个 1k 列表最长间隔分别为 110.530、105.515 和 98.202 ms，未重现秒级间隔。旧控制轮的 100k 列表仍为 25 次投影完成、45.184 ms，网格 24 次、21.795 ms，说明次数也会随运行时序变化，应结合多轮总耗时而非只挑首轮比例判断收益。[旧二进制控制轮](directory-snapshots/coalescing-control.json) · [完整对齐分析与原始 JSON pointer](directory-snapshots/coalescing-latency-analysis.json)

旧版 heartbeat 直到输入和 25k 重排注入后才开始，不能覆盖此前的长间隔。例如合并第二轮 100k 列表最长间隔在 514.837→551.146 ms，但 heartbeat 到 877.059 ms 才开始。后续诊断补记导航后、既有 1 ms 输入轮询和最终帧等待的时间戳；原有 8 ms 定时唤醒只用于最终等待阶段。普通测量在关闭 heartbeat 时不增加定时唤醒。

可选 `AETHER_UI_DIRECTORY_FRAME_STATE=1` 启用上述 heartbeat，并在导航后、回调缺席达到 50 ms、恢复及完成时读取 GPUI 已有 `App::debug_state()`。记录目标窗口的 pending callback、dirty、AppKit occlusion 和 Metal frame source attached/paused/woken，另记读取耗时。读取位于窗口更新闭包之外，不主动请求帧、输入、激活或重绘；读取 JSON、锁和 AppKit 状态本身仍有观测成本。CGWindow 的 onscreen 不能代替 NSWindow 的 occlusion 状态。首轮使用 100 ms 阈值，只捕获到起终状态；随后根据实际 62–76 ms 的首轮间隔把阈值降到 50 ms，以获得缺口内的状态。

100 ms 诊断的首个 1k 导航时，原生 content 已为 900×600，GPUI viewport 仍为 1200×801；完成时才对齐。首个 getter 耗时 15.791 ms，起终状态均 active/visible，Metal link 已附着且未暂停。这只能定位首轮 resize 尚未收敛，起终状态不能替代缺口内证据。[50 ms 阈值原始轮次](directory-snapshots/frame-state-50ms.json)另行保留，未覆盖或删除旧异常。

50 ms 轮的 1k 列表在 116.962 ms 和 190.039 ms 捕获到真正缺口内状态：viewport/content 均为 900×600，窗口 active/visible、occlusion 正常，CAMetal 已附着且未暂停，dirty 且有 2/3 个待处理 callback。因此，启动时的尺寸过渡不能解释这两段持续的回调缺席。getter 总耗时 71.472 ms 也表明该轮只适合定位状态，不能当作普通运行的性能成绩。

同轮 100k 列表最长 callback 间隔为 427.406→513.727 ms，共 86.321 ms。前台 heartbeat 在 431.144→493.711 ms 间缺席 62.567 ms，其中记录到的投影完成仅约 0.538 ms；随后的 debug_state 捕获自身又花 17.778 ms，之后有 0.972 ms 的 job，最终 callback 恢复。观测明显增加了后半段成本，但无法解释捕获之前的唤醒缺口。[逐段对齐与缺口状态](directory-snapshots/frame-state-50ms-analysis.json)

下一项诊断改用 GPUI 已有的 foreground journal，记录 TaskPoll、Draw/Present phase 和 PlatformSignal 的 signal/handled 时刻。它能进一步区分同步绘制、呈现、任务与帧源交付，避免每次缺口都读取完整窗口状态。Metal signal_at 是 CPU 进入 callback 的时刻，仍不能代替独立的 vsync 或 WindowServer 时间；事件在完成时记录，必须保留稍后到达的外层 TaskPoll，并检查丢失计数。

## 实现和范围

`state/directory_entries.rs` 只管理分块存储。Pane、RequestKey、外层 Arc 身份、后台投影与最终配对提交保持原有所有权。整批 Vec 到分块的转换位于后台 `spawn_blocking`，应用分组仍每轮处理最多 24 项。没有新增数据库、缓存权威或依赖。

原生探针中的 `shared_append_prefixes` 表示共享时的已加载数量；仅旧容器会深克隆这个数量，新容器不能将它解释为复制条目数。句柄表复制随块数增长；后台任务的旧快照和结果仍有释放成本。帧间隔同时包含布局、绘制和系统调度，不能由单次采样宣布“完全不卡顿”。

测量使用同一固定夹具与独立数据目录。基线二进制、脚本和原始数据另保存在本机临时目录：`/var/folders/ms/jmdzxw6d0jxg51dmkxf84wgw0000gn/T/aether-snapshot-baseline-y5jmx4ap`。复现先按[响应性报告](directory-responsiveness.md)构建，用新数据目录运行 `directory-responsiveness`；压力模式增加 `AETHER_UI_DIRECTORY_REPROJECT=1`。`AETHER_UI_DIRECTORY_FIXTURES` 指定同一套目录。可选 `AETHER_UI_DIRECTORY_HEARTBEAT=1` 在输入和重排注入后，每 8 ms 唤醒同一前台任务并记录时间，不要求额外重绘或输入，供残余时钟诊断。
