# 当前交付与验收状态

更新日期：2026-12-01。已交付本地预览仍为 **0.1.0 build 8**。本批源码包含第一阶段快捷传送及三点菜单闪退修复。快捷传送有独立签名的 **build 9候选包**；菜单修复已完成正常release构建与隔离QA回归，尚未封装新产品包或替换正常应用。产品整体迁移验收仍在进行。

## 统一开发分支

GPUI独立仓库本地和远端均只保留`gpui`分支，包含`c34923f`的快捷传送及菜单修复。GitHub默认分支及`origin/HEAD`均指向`gpui`，本地已切换并跟踪`origin/gpui`。原三个功能分支是严格祖先链，无分叉或冲突，均已完整纳入：

| 原本地分支 | 整合前提交 | 内容关系 |
| --- | --- | --- |
| `feat/view-zoom` | `f7f69ca` | GPUI源码基线 |
| `feat/tab-window-drag` | `e644ffd` | 包含源码基线及后续界面、菜单和标签窗口修复 |
| `feat/quick-transfer` | `c34923f` | 包含前述全部改动及快捷传送、原生菜单重入修复 |

此前本地三个功能分支已清理；本地及远端旧`main`（`f7f69ca`）、远端`feat/tab-window-drag`（`e644ffd`）也已在确认全部提交属于`gpui`后删除。后续GPUI开发、修复与验证从`gpui`继续；历史证据不改写分支采样字段。GitHub Actions不限制分支名，现有push与pull_request检查继续适用。

此次整合及说明已推送，产品源码与`c34923f`一致，复用其测试和交互证据；仅更新开发入口文档。Tauri仓库保持原状，应用未更新或重启。

## 已交付能力

- 列表、网格、分栏独立缩放，Miller分栏拖宽与所属区域悬停滚动条。
- 标签重排、拆窗和窗口合并；标签整格仅移动该页，品牌/明确空白抓手才整窗合并；仅目标标签栏接收合并，整窗在文件区、侧栏或标签栏外标题区松手保留新位置；目录与投影共同提交，浏览状态随标签转移。
- 当前范围内的5组18子类筛选、默认侧栏折叠，以及分层设置页面。
- 主题配色实际应用到语义色角色，普通提示以三秒倒计时浮层显示。
- 原生文件选择框异步调用、自选终端名称展示、已运行终端从最小化恢复。
- 打开方式悬停级联、真实App图标、默认应用独立首组、复制文件路径；菜单表面分层，级联按窗口可用空间展开。

具体行为以[设计约定](../DESIGN.md)及[已实施决策](aegis/README.md)为准。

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
