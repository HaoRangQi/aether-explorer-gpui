# 当前交付与验收状态

更新日期：2026-12-02。已交付本地预览为 **0.1.0 build 8**。当前源码包含第一阶段快捷传送、三点菜单修复、目录投影、刷新合并、快速跳转和大目录响应性改进，本轮进度在独立备份分支保存。快捷传送另有独立签名的 **build 9 候选包**。菜单修复已通过正常 release 构建与隔离 QA 回归。产品整体迁移验收仍在进行。

## 开发分支

2026-12-02起采用`master` / `develop`：

- `master`：稳定分支及GitHub默认分支，跟踪`origin/master`。
- `develop`：日常集成分支，跟踪`origin/develop`。
- 简单改动直接在`develop`进行；复杂任务再切`feature/*`或`fix/*`，验收后并回`develop`；准备稳定版本时再并回`master`。
- 两分支创建时都锚定在`0ee9bf0`，该提交包含此前已经整合的GPUI功能；旧`gpui`本地及远端引用已在精确核对相同提交后删除。创建时远端只有`master`与`develop`，`origin/HEAD`及GitHub默认分支指向`master`。
- 用户要求暂停性能任务并用新分支远程保存。本轮性能、Rustyfiles兼容改进、诊断、测试与恢复记录的备份入口为`backup/performance-checkpoint-20261202`，从`develop`的`0ee9bf0`切出；不并入`master`或`develop`。性能未完成项及恢复步骤见[检查点](aegis/work/2026-12-02-background-snapshots/20-checkpoint.md)。

此前`main`、`feat/view-zoom`、`feat/tab-window-drag`及`feat/quick-transfer`中的提交都已被`0ee9bf0`包含。旧报告里的分支名仅是各自采样时的历史事实，不追改。GitHub Actions没有分支白名单，现有push与pull_request检查继续适用。Tauri仓库保持原状，正常应用未更新或重启。

## 已交付能力

- 列表、网格、分栏独立缩放，Miller分栏拖宽与所属区域悬停滚动条。
- 标签重排、拆窗和窗口合并；标签整格仅移动该页，品牌/明确空白抓手才整窗合并；仅目标标签栏接收合并，整窗在文件区、侧栏或标签栏外标题区松手保留新位置；目录与投影共同提交，浏览状态随标签转移。
- 当前范围内的5组18子类筛选、默认侧栏折叠，以及分层设置页面。
- 主题配色实际应用到语义色角色，普通提示以三秒倒计时浮层显示。
- 原生文件选择框异步调用、自选终端名称展示、已运行终端从最小化恢复。
- 打开方式悬停级联、真实App图标、默认应用独立首组、复制文件路径；菜单表面分层，级联按窗口可用空间展开。

具体行为以[设计约定](../DESIGN.md)及[已实施决策](aegis/README.md)为准。

## 打开大目录时的实际响应

M1 Pro、32 GiB 的本机原生 release 窗口打开 10 万个空文件时，列表和网格在 17–35 毫秒内画出文件。已有文件和批量新建文件两种条件下，完整排序在 0.45–1.22 秒内可见，加载中 `⌘L` 从预定输入时刻到路径框获得焦点用了 8.5–55.0 毫秒。10 万项列表的最长帧间隔为 81.2 毫秒，全部规模的最大值为 95.7 毫秒。范围覆盖本地 APFS、空选区和名称排序。[完整测量与截图](evidence/directory-responsiveness.md)

每次目录交付至多处理 64 项。连续监听事件在当前读取的排序提交后触发下一轮刷新，网格重访在稳定顺序中恢复滚动位置。工作区 215 项测试和 21 项原生标签窗口回归通过。[原生回归](evidence/directory-refresh-and-anchor.json)

后续扫描中改查询和排序的压力测试确认：后台持有旧条目快照时，流式追加会深克隆整个已读前缀。现已改为 64 项共享块，至多复制 63 项未满末块；整批转换保持在后台。100k 压力场景的共享追加更新中位数由列表 5.710 ms、网格 5.434 ms 降为三轮中的 0.0269–0.0283 ms、0.0182–0.0236 ms。机制回归、完整工作区测试、29 项原生消费者检查及最终 Clippy/fmt 通过。[分块快照与完整对照](evidence/directory-snapshots.md)

同一 Pane 的投影现合并为一个运行任务和一份后续需求，保留终态、最新 replacement、查询的 150 ms debounce 及快照配对。最终同夹具 100k 压力轮，列表投影完成由 87 次 / 88.696 ms 前台总耗时降为 11 次 / 10.877 ms，网格由 30 次 / 28.686 ms 降为 11 次 / 11.020 ms；较近的旧二进制控制轮为 25 次 / 45.184 ms 和 24 次 / 21.795 ms。最终工作区 234 项通过、2 项既有忽略，29 项原生行为、独立审查及代码检查通过。完整轮次和比较条件见同一[快照报告](evidence/directory-snapshots.md)。

修后仍出现过一次 360.820 ms 帧回调间隔，不能归因于已移除的整表复制。三轮前台 heartbeat 诊断没有重现该间隔，同时观察到帧回调缺席期间前台任务持续执行，以及前台唤醒本身延迟两类现象；首轮 1k 的 21.916 秒帧间隔与 1.031 秒 heartbeat 异常均保留。最终普通压力轮 100k 最大帧间隔为列表 23.925 ms、网格 22.937 ms，其中前台继续执行；首个 1k 列表仍有 68–76 ms 间隔。缺口内状态已显示 viewport 对齐、窗口正常可见且 Metal source 未暂停，另一 100k 轮捕获前仍有 62.567 ms 前台唤醒缺口。可选 foreground journal 已实现并由实现 owner 完成离线窄检查；独立 release、原生事件及残余延迟归因尚未验收。整体性能按用户要求暂停，两项性能机制已修复，渲染与调度长间隔尚未完全归因，当前不能宣称“完全不卡顿”。

## Rustyfiles研究与兼容改进

已完成[固定源码研究](research/2026-12-01-rustyfiles.md)，整理23项适用经验与接入位置。首批减少目录投影排序的重复分配，保留原排序、筛选、分组及身份语义；同机release合成10万项的Name、Kind、Name+日期分组中位数分别为332.99→67.32ms、455.48→73.18ms、745.59→154.05ms。完整样本与条件见[性能记录](evidence/rustyfiles-projection-benchmark.json)，该数据不包含目录扫描、启动和绘制。

此前的刷新专项验证了读取期间 8 次连续失效合并为一次尾随完整刷新，读中创建的文件随后可见。后续大目录实测另行检查排序提交和窗口绘制。[早期刷新专项](evidence/rustyfiles-refresh-native.json) · [大目录实测](evidence/directory-responsiveness.md)

本轮也完成目录/标签快速跳转：`⌘K`和工具栏入口打开Material弹层，搜索收藏、最多500条最近位置及所有窗口已开标签；Enter导航或精确激活标签，Escape关闭。收藏/最近按无损路径键合并；离线收藏保留并提示，失效最近目录跳过。`900×600`浅深色隔离原生渲染已查看，证据见[快速跳转验证](evidence/rustyfiles-quick-jump.json)。

工作区回归212项通过、2项忽略，Clippy/fmt通过；签名隔离QA的15项原生投影交互通过。刷新合并通过Pane状态单测及现有20项标签窗口原生场景；快速跳转专项测试和隔离原生场景另有[独立证据](evidence/rustyfiles-quick-jump.json)。详情见[研究验证汇总](evidence/rustyfiles-research-verification.json)。三项源码改进与性能进度一同保存在上述备份分支；未封装正常产品包或替换build 8。精确变更路径刷新、历史安全重试和跨目录暂存篮仍是单列候选，不把23项研究清单写作全部已交付能力。

## 三点菜单闪退修复

build 8在GPUI更新内同步追踪NSMenu，嵌套事件循环重入AppCell并闪退。平台菜单现在由main run loop启动追踪，通过oneshot交付结果；标签三点菜单与系统文件菜单共用既有异步调用边界，保留原动作和转移提交逻辑。

菜单专项8项、标准15项、标签窗口20项通过；工作区201项通过、1项既有忽略，最终fmt与全feature Clippy通过。正常release构建成功，隔离签名QA包用于交互验收。原生选择框关联场景在首项检查前因`native picker AX tree unavailable`失败，尚无本轮选择框交互通过证据；不能据此断定是权限或产品缺陷。详见[菜单验证记录](evidence/native-menu-verification.json)。

正常build 8和build 9快捷传送候选均早于菜单修复，仍包含该缺陷；本次源码提交不表示已更新安装包、安装或重启应用。

## 第一阶段快捷传送候选

“复制到…”和“移动到…”共用菜单、目标选择与现有core执行链。支持最近成功目标、收藏、本窗口已打开目录、路径输入、异步系统选择与新建子目录；完成提示及历史详情在新标签定位真实输出。任务来源按TaskId隔离，最近目标由历史派生，schema保持v1。第二阶段历史搜索/安全重试与第三阶段暂存篮尚未实施。

| 范围 | 候选结果 | 证据 |
| --- | --- | --- |
| 工作区与代码检查 | 201项通过、1项既有终端fixture忽略；fmt与全feature Clippy通过 | [汇总](evidence/quick-transfer-verification.json) |
| 快捷传送专项 | 主流程10、结果6、归属及12项批传送5，共21项检查通过 | [主流程](evidence/quick-transfer-final-quick-transfer.json)、[结果](evidence/quick-transfer-final-quick-transfer-results.json)、[归属](evidence/quick-transfer-final-quick-transfer-ownership.json) |
| 兼容回归 | 标准15、界面19、标签20、单页派发5、操作审阅3、提示6、AppKit单页5，共73项通过 | [汇总与限制](evidence/quick-transfer-verification.json) |
| 正常候选包 | release正常feature、ad-hoc签名、ZIP完整性及解包签名、隔离启动通过；未安装 | [候选记录](evidence/quick-transfer-product-candidate.json) |
| 实际渲染 | 900×600深色、1200×800浅色、历史待确认及结果选区已查看 | [代表截图](evidence/README.md) |

本轮AppKit原生回归曾分别在首个落点及重叠落点失败；最终签名QA进程独占运行通过5项，尚不能将先前波动定因为某个代码缺陷。Notice首次带同步截图采样的报告在约3.5秒未读到中点进度，在去除定时段截图I/O后6项通过，未修改产品三秒生命周期。上述自动输入不代替真实硬件鼠标、跨屏、全屏或真实外接盘拔出/只读验收，候选使用隔离profile与合成fixture。

## 已交付build 8的验证

| 范围 | 已归档结果 | 证据 |
| --- | --- | --- |
| 工作区测试 | 184通过，1项独立原生终端fixture按默认配置忽略 | [汇总](evidence/single-tab-verification.json) |
| 原生交互 | 71项检查：AppKit自有窗口事件5、单页派发5、落点7、标签窗口20、标准流程15、界面回归19 | [单页原生场景](evidence/single-tab-final-native.json)、[标签窗口回归](evidence/single-tab-tab-windows.json) |
| 代码检查 | Clippy及格式检查通过 | [汇总](evidence/single-tab-verification.json) |
| 本地产品交付 | 正常feature构建、签名、ZIP完整性及解包签名通过；交付时47项设置保持一致 | [交付记录](evidence/single-tab-product-delivery.json) |
| 视觉检查 | 隔离签名QA包实际渲染：源保留其余标签、目标仅插入一页及重叠窗口 | [代表截图](evidence/README.md) |

这是build 8单页起拖修复候选及相关回归的证据。build 6菜单和build 7落点验收保留为历史证据。交付记录中的配置revision和PID只表示采样时点，不是持续运行状态。应用包和配置备份位于本地`dist/`，不纳入Git。

## 尚未关闭的验收

| 事项 | 当前边界 | 继续条件与责任 |
| --- | --- | --- |
| 整体迁移覆盖 | 原功能表仍含partial、known_bug和未运行项；本批通过不代替整体完成 | 实施者逐项核对[功能覆盖表](evidence/feature-coverage.csv)，只依据对应证据更新 |
| 安全复核 | 历史复核留下Trash pathname桥、AI approved-directory绑定及集成消费者的检查点；尚无覆盖当前提交的完整独立闭环报告 | 后续安全复核先对照当前生产代码重核[历史报告](evidence/core-security-rereview.md)，再决定修复或关闭，不直接复用旧行号 |
| 真实系统输入 | 跨屏不同缩放、遮挡/悬停置前、全屏目标及真实鼠标出窗松手等未全部验收 | 在相应权限和显示环境具备时补[标签窗口记录](aegis/work/2026-11-28-tab-window-drag/20-checkpoint.md)中的实机证据 |
| 外部集成与发行 | 外部端点、VoiceOver语音、Developer ID、公证及公共更新渠道需要各自独立证据 | 进入对应集成或发行阶段时验收，当前仍为本地ad-hoc预览 |

上游Material独立lib测试还受9个缺失conformance素材及2个既有theme测试类型错误阻塞；应用工作区与上述原生回归通过。build 8正常产品的版本、签名、进程路径和启动完成状态已核实；真实鼠标拖动未自动化验收，最近Orca AX读取仍返回permission_denied。同候选AppKit自有窗口事件投递、生产拖拽跟踪/窗口命中和GPUI派发已验证。后续任务应引用这些边界，不继承旧记录中的临时授权、进程号或未完成施工步骤。
