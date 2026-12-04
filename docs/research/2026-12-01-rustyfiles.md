# 从rustyfiles吸收什么

研究日期：2026-12-01。对象：[gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles)，本地源码快照`7bf2a7c2c9540b5ebe50f557f28370bca92f5b13`，根工作区版本1.0.6。Aether研究起点为`gpui`分支`0ee9bf0`。

## 判断

值得认真学习。它把“大目录仍能操作”和“把文件整理完”作为产品主线：后台列目录、变化项更新、按预算管理缓存、可解释的传输状态，以及暂存篮、目录跳转、压缩包浏览和批量重命名。

对Aether最有价值的路线是：先减少现有投影开销，再改进变化目录的刷新；随后沿已有历史/暂存篮方案完成整理闭环，并补目录和标签快速跳转。保留我们已有的Material界面、原始文件身份、预检确认和记录执行链。投影优化、读取期间刷新合并和目录/标签快速跳转已经进入源码，其余条目按下表标明接入状态，不算已实现功能。

## 先认清两个产品

| 项目 | Rustyfiles源码事实 | 对Aether的含义 |
| --- | --- | --- |
| Windows界面 | GPUI Kit 0.9依赖线，加自有`gpui-pre-windows` fork；GPU/CPU热切换位于该fork | 我们Kit 0.11、Material 0.3与Fast后端不能直接换入这套组件和渲染补丁 |
| macOS界面 | `macos/Sources/RustyFiles`是Swift/AppKit，通过UniFFI使用`rf-mac` | 它的Mac版不构成GPUI macOS实现样板；共享核心和产品行为仍可研究 |
| 产品范围 | 文件管理器之外还有Windows Dock、桌面、启动器、自研播放器/解码器、下载器和LAN传送 | Aether继续服务macOS本地文件工作台；新网络/系统服务要有独立产品价值 |
| 主操作模型 | `rf-win`持有Windows复制与Shell能力，核心提供纯规则 | 不能用它替换Aether的锚定目录、ObjectIdentity、确认与history effect |
| 代码形态 | `rf-app/src/folder_view.rs`约8,384行，`workspace.rs`约6,935行；UI和Windows平台部分各超过12万行 | 学纯规则和边界，避免把大块文件整体搬进`Explorer` |
| 许可证 | 根项目MIT，版权归Özer Güzel；GPUI fork声明Apache-2.0，其他依赖分别授权 | 本轮性能实现是参考思路后的自有实现。后续若复制实质源码，随源码保留原MIT版权及许可，并登记third-party notices |

架构和版本依据：[Cargo.toml][manifest]、[rf-mac manifest][mac-manifest]、[根LICENSE][license]。本轮查看了README中的Windows列表和网格图片；尚未运行竞品GUI，不把图片视为Mac GPUI运行证据。

## 借鉴清单与本项目落点

“候选”表示已完成源码研究和适用性判断，进入新增行为设计；“保留”表示Aether已有相应机制，继续完善当前owner。

| 顺序 | 值得吸收的机制 | 源码定位 | Aether的实际差距、落点与状态 |
| --- | --- | --- | --- |
| 1 | 排序比较器避免重复分配 | [sort.rs][sort]：`natural_cmp`；[sortkeys.rs][sortkeys]：按不同目录生成rank | **首批已改源码**：`state/projection.rs`预备小写名称和类型标签，分组缓存键；保持现有排序规则 |
| 2 | 变化文件更新列表 | [watch.rs][watch]：`Changes/MAX_NAMES`；[folder_view.rs][folder]：`start_watch/apply_patch` | **优先候选**：平台watcher现在只交付“目录失效”，`app/directory.rs`每次重新扫描；可按变化路径刷新，事件丢失时完整重读 |
| 3 | 持续变化也会定期更新 | [watch.rs][watch]：`max_wait=debounce*5` | **已采纳一半**：Pane在读期间记录一个待刷新位；8次受控失效不取消当前请求，终止后只启动一次完整尾刷；原生场景在读取期间写入文件并确认尾刷可见。它证明取消/合并/最终可见路径，不是160ms以上真实目录扫描压力测试。[原生报告](../evidence/rustyfiles-refresh-native.json) |
| 4 | 条目与投影一起后台准备 | [folder_view.rs][folder]：`Msg::View/swap_in`，generation及`entries_gen` | **保留**：Aether已有Arc输入身份、RequestKey、后台投影和成对提交。此次优化留在该owner，不重建任务系统 |
| 5 | 字节预算与负缓存也占预算 | [thumbcache.rs][thumbcache]：最低16KiB计费，超限淘汰至90%；[image_cache.rs][image-cache] | **候选**：Aether已有4并发、24排队、窗口256项、磁盘512项/128MiB；可增加解码图像字节与多窗口总量观察，不能把现状称为无限缓存 |
| 6 | 暂存篮把跨目录材料收齐再操作 | [shelf.rs][shelf]、[shelf_view.rs][shelf-view]、[Mac Shelf.swift][mac-shelf] | **沿既有第三阶段**：进程共享、可持久化、条目身份和离线状态；执行继续走快捷传送与history，不能复制其路径小写去重/自动删除失效项 |
| 7 | 文件、命令、目录、标签搜索各有范围 | [command_palette.rs][palette]；[folder_history.rs][folder-history] | **已实施**：Aether以`⌘K`和工具栏入口搜索收藏、最多500条最近位置及所有窗口已开标签；空查询只列已知位置，不建全盘索引。目录按无损`Location::stable_key`去重，标签按`tab_id`精确激活；不可达收藏保留提示，失效最近位置跳过。详见[快速跳转证据](../evidence/rustyfiles-quick-jump.json) |
| 8 | 名称索引紧凑存储与去重 | [nameindex.rs][nameindex]：parent/name/attrs分列，名称驻留 | **后续候选**：当前只有本目录查询；可从用户选定根目录做只读索引，需说明覆盖范围/构建中/过期状态。Windows USN追赶不能移植到APFS |
| 9 | 缩小搜索范围与后台取消 | [search.rs][search]；[namefilter.rs][namefilter]：`ext:`等语法 | **候选**：先定义当前目录/子目录/索引范围；新语法须保留含`ext:`字样文件名的字面搜索途径，结果按scope隔离 |
| 10 | 自然排序与稳定兜底 | [sort.rs][sort]：数字段不转整数，ASCII快路与raw bytes兜底 | **行为候选**：本轮仍保留`file10`在`file2`前的旧规则。新增自然排序需验证超长数字、前导零、中英文和locale，不复制土耳其全局排序开关 |
| 11 | 速度、停顿与预计时间分开 | [transfer.rs][transfer]：`SpeedMeter/average/rate/eta_secs` | **候选**：Aether已有真实字节/项目进度和50ms节流，但没有速度/ETA/暂停状态。先可加吞吐观察；暂停需另扩展任务状态机 |
| 12 | 混合小文件的任务排列 | [fastcopy.rs][fastcopy]：`order`先大文件，再按目标父目录轮转 | **后续实验**：Aether已有操作并发2，但单批项目串行；只有在身份、确认、逐项journal和撤销仍可证明时才比较并行调度 |
| 13 | 中断恢复有自己的记录和校验 | [fastcopy.rs][fastcopy]：`journal_start/interrupted/resume` | **沿既有第二阶段**：保留active_operations和effects事实源；首轮仅安全重试可核实失败Copy/Move。不能把“历史存在”当作允许原地续写 |
| 14 | 归档像目录，智能解压少一层套娃 | [archive lib.rs][archive]：`list/single_root/smart_dest`，ZIP/7z/RAR/tar/ISO | **候选**：先只读浏览及输出目录预览；Aether已有ZIP安全提取和预算。格式增加、归档内编辑和实际输出效果分别验收 |
| 15 | 批量重命名先计算再执行 | [rename.rs][rename]：`compute/plan`、循环换名的临时步骤 | **候选**：本项目UI目前只允许单项重命名；增加预览和冲突清单后经既有core记录执行，必须覆盖交换/大小写变更/同批重名 |
| 16 | 自动整理先预览，默认关闭自动执行 | [organize/plan.rs][organize]、`rule/safety/store` | **后续候选**：先让确定规则产生与AI同类的显式计划，过滤下载临时文件、检测规则循环。不能新增绕开已确认操作的自动搬运者 |
| 17 | 重媒体预览与主窗口隔离 | [look模块][look]、[preview.rs][preview]；[textload.rs][textload]分段行索引与编码检测 | **保留+候选**：Aether已有系统Quick Look、PDF/媒体原生预览和受限文本；可补UTF16/编码标识、更多文本和高亮，继续保留敏感文件限制 |
| 18 | 预览在窄窗按空间布局 | [previewpane.rs][previewpane]、[preview-pane设计][preview-design] | **候选**：右侧/底部共用内容模型、最小文件区、拖动尺寸一次保存；不要为两种位置复制预览生命周期 |
| 19 | 命名工作会话与最近关闭标签 | [settings.rs][settings]：`SavedSession/SessionPane`；[workspace.rs][workspace]：`session_now` | **候选**：浏览会话owner仍为Tab/Pane。保存位置/视图/活动窗格即可，后台任务和未提交草稿不序列化；多窗口状态分别拥有 |
| 20 | Git列提供开发目录信息 | [git.rs][git]：`status --porcelain=v2 -z`，关闭repo程序配置；folder_view节流2s | **后续候选**：先只读状态、后台有界进程和NUL解析；不能在用户浏览陌生仓库时执行其fsmonitor/filter程序 |
| 21 | 文件夹大小和空间图按需计算 | [foldersize.rs][foldersize]、[treemap.rs][treemap]；Mac Rust size池限制2线程 | **补齐既有缺口**：Aether core已有精确/预算扫描、取消和allocated_bytes；先接现有UI，再考虑treemap，不重写大小引擎 |
| 22 | 本机可重做的性能测试 | [bench.rs][bench]、[Mac SpeedTest.swift][mac-speed] | **首批已建立**：合成投影微基准与分配预算。后续单独测首批可见/列表稳定/变化目录/帧时间，报告完整条件 |
| 23 | 局域网点对点传送 | [rf-nearby][nearby]、[协议][nearby-protocol] | **独立产品候选**：共享平台无关库值得保存；新建常驻网络服务、证书/配对/接收策略改变产品边界，后续单独设计 |

## 不照搬的内容及理由

- **Windows路径语义**：`rf-core::shelf`把路径转有损字符串再小写去重，`organize::plan`有259个UTF16单元限制；Aether要保留大小写敏感卷、原始非UTF8路径与设备/inode身份。
- **系统替换与桌面套件**：默认文件管理器、劫持Open/Save、Dock、桌面和Alt+Tab不服务当前Finder增强定位；继续使用系统原生集成。
- **GPU/CPU渲染fork**：这是它的Windows GPUI后端工程，不能说明我们macOS Fast后端也需要相同改造。
- **全新媒体/下载平台**：已有系统Quick Look、AVFoundation、PDFKit和Sparkle的成熟入口；自研解码器、DirectLook子程序和HyperDownload不会作为文件操作改进的前置项。
- **另起持久化事实源**：它分散的TOML/JSON/UserDefaults适应其项目；Aether已经使用SQLite，操作历史、最近目标和暂存篮不能各自写另一套历史。
- **永不阻塞的绝对承诺**：源码中的Mac `ShelfStore.prune`仍在MainActor上同步检查文件存在，不能只凭README“never freezes”就认可全部主线程I/O边界。

## 数字与验证如何理解

README的“100k文件281ms”“小文件复制14倍”等是作者在单台Windows机器、指定旧版本和缓存条件下的测量，不能用于证明Aether或Mac性能。Mac `SpeedTest.swift`的比较对象是自行编写的Foundation枚举实现，不是启动Finder并测其窗口；它与Windows的独立进程比较也不是同一个指标。

本轮把`rf-core`原样复制到临时最小工作区，仅替换工作区元数据以绕开Windows成员和GPUI fork的解析；运行`cargo test -p rf-core --lib`，**413通过，57个上游ignored**。这验证了本次主机上纯规则的测试，包括排序、缓存、传输显示及整理规则；没有验证Windows Shell、渲染fork、网络配对或竞品实际窗口。

Aether分配回归在旧实现上已失败：4096条固定打散、混合ASCII/中文/重音/希腊文名称，Name为129,577次分配，Kind为218,306次，Name加日期分组为369,803次。新实现保持同一API和结果契约后通过预算。精确前后release结果、完整样本和运行条件写入[性能记录](../evidence/rustyfiles-projection-benchmark.json)。这只是内存投影成本，不能称作“打开目录耗时”。

| 10万项内存投影 | 旧实现中位数 | 新实现中位数 | 本机倍率 |
| --- | --- | --- | --- |
| 名称排序 | 332.99ms | 67.32ms | 4.95× |
| 类型排序 | 455.48ms | 73.18ms | 6.22× |
| 名称加修改日期分组 | 745.59ms | 154.05ms | 4.84× |
| 不排序、空查询 | 45.27ms | 25.51ms | 1.77× |
| 按`report`过滤后按大小排序 | 39.07ms | 38.04ms | 1.03× |

每场景预热一次后测五轮，保留完整数列；单线程分配计数仪器会影响绝对时间。中间版本的过滤场景曾为44.52ms，原因是非Name查询也保留整份小写键、却没有复用；最终保留原来的瞬时转换。Name与group键使用O(n)临时内存，随投影调用结束释放。

最终Aether工作区212项通过、2项忽略，Clippy/fmt通过；隔离签名QA的15项原生交互覆盖搜索、选择、Miller、网格和复制移动，实际渲染已查看。完整验证与交付边界见[汇总](../evidence/rustyfiles-research-verification.json)。

## 接下来怎么落地

采用三个层次：已有路径上的兼容性能改进、读中失效合并和目录/标签快速跳转直接完成；其余新增流程按[接入规格](../aegis/specs/2026-12-01-rustyfiles-adoption-brief.md)独立切片；系统替换、LAN和自研解码平台保留研究引用，不照搬到本地文件工作台。当前尚未实现按变化路径局部更新、历史安全重试和持久暂存篮；不能把23项研究清单表述为全部已交付。

投影、watcher 请求合并和快速跳转已有回归。下一步先测真实目录全量读取成本；只有它成为实测瓶颈，才评估按变化路径局部更新。历史重试和持久暂存篮沿既有执行链与Store方案推进。全盘索引排在搜索范围明确之后，每一步都要用可复现材料与契约证明收益。

[manifest]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/Cargo.toml
[mac-manifest]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-mac/Cargo.toml
[license]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/LICENSE
[sort]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/sort.rs
[sortkeys]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/sortkeys.rs
[watch]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/watch.rs
[folder]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/folder_view.rs
[thumbcache]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/thumbcache.rs
[image-cache]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/image_cache.rs
[shelf]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/shelf.rs
[shelf-view]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/shelf_view.rs
[mac-shelf]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/macos/Sources/RustyFiles/Shelf.swift
[palette]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/command_palette.rs
[folder-history]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/folder_history.rs
[nameindex]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/nameindex.rs
[search]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/search.rs
[namefilter]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/namefilter.rs
[transfer]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/transfer.rs
[fastcopy]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/fastcopy.rs
[archive]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-archive/src/lib.rs
[rename]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/rename.rs
[organize]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/organize/plan.rs
[look]: https://github.com/gelenmedya/rustyfiles/tree/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/look
[preview]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/preview.rs
[textload]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/textload.rs
[previewpane]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/previewpane.rs
[preview-design]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/docs/design/preview-pane.md
[settings]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/settings.rs
[workspace]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/workspace.rs
[git]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/git.rs
[foldersize]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-win/src/foldersize.rs
[treemap]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-core/src/treemap.rs
[bench]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-app/src/bench.rs
[mac-speed]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/macos/Sources/RustyFiles/SpeedTest.swift
[nearby]: https://github.com/gelenmedya/rustyfiles/tree/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/crates/rf-nearby
[nearby-protocol]: https://github.com/gelenmedya/rustyfiles/blob/7bf2a7c2c9540b5ebe50f557f28370bca92f5b13/docs/nearby-protocol.md
