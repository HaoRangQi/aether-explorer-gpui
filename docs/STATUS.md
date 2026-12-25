# 当前交付与验收状态

更新日期：2026-12-25。当前开发主线为 `develop`。社区预览版 [v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) 对应源码 `35447fc`，提供两个平台的安装包。详见[发行说明](releases/0.0.1-draft.md)与[发布文档](release.md)。

- **macOS 12+**：Universal `build 4`（Apple Silicon + Intel），使用 ad-hoc 签名和 Sparkle Ed25519 更新签名，未使用 Developer ID，也未经过 Apple 公证。
- **Windows x64**：便携预览版，部分功能存在兼容性问题或尚未完善。已完成包级检查，尚未在独立 Windows 桌面验收。使用限制和替代操作见 [Windows 说明](windows.md)。

**尚未发布的 macOS 修复：**移入废纸篓、撤销新建或复制、替换后清理旧文件时，应用会核对同卷暂存目录和文件身份。若系统拒绝移入，不覆盖原位置的新文件；仅在核实旧文件仍在时提供取回路径。[本机验收记录](evidence/2026-12-25-community-and-draft.md)对应修复后的源码，公开的 build 4 不含此修复。

**历史记录：** build 62 是上一阶段的 macOS arm64 ad-hoc 验证包；其包、测试、隔离 runner 和真实 profile 检查见 [build62 交付证据](evidence/plugin-platform/build62-delivery.json)。本次分支整理后的源码入口为 `develop`，并已退役“中国雅色 1.x”；build62 真实 profile 中同时存在 1.x 与 2.x 的记录属于当时验收快照，不代表当前源码仍发现或应用 1.x。`dist/` 的历史包尺寸与 ad-hoc 签名仍按 build62 证据解释。

主题模式支持跟随系统、固定浅／深和本地定时；浅／深绑定完整配色快照，默认白／黑，配色在任一槽保持所见所得。列表与网格缩放下限为 **50%**，分栏仍为 70%。全 workspace all-features 检查：**931 项通过、0 失败、25 项忽略（105 个测试目标）**，GPUI 主目标 **327 项通过**；Clippy `-D warnings`、fmt、Windows 构建合同测试及 12 项文档测试通过。主题绑定／时间 runner 8 项、独立进程 reload 1 项、雅色 2.0 runner 4 项和 reload 1 项均通过。

## build62 主题优化逐项状态

- **浅／深配色绑定与调度：通过。** 隔离真实窗口覆盖默认白／黑、独立槽配色、雅色、自定义完整快照、同配色跨槽一致、定时器保存／取消／相同时间拒绝、跨午夜和独立进程恢复。完整报告与截图见 [build62 主题证据](evidence/plugin-platform/build62-theme-controls/theme-bindings/runner.json)及 [reload 报告](evidence/plugin-platform/build62-theme-controls/theme-bindings/reload-runner.json)。
- **文字颜色对比：通过。** 自动文字色按实际背景选择黑／白；十组雅色明暗预览与 30 个色样匹配。灰色 `dawn-ash` 点缀选择黑字以满足对比要求，深色背景才使用白字；雅色 2.0 将最浅色作表面、其余色作点缀。见 [雅色 2.0 runner](evidence/plugin-platform/build62-theme-controls/elegance-v2/runner.json)。
- **列表缩放下限：通过。** 设置、键盘／滚轮、几何和保存恢复在 50% 情况已由 runner 覆盖；真实 profile 保留用户原值 70%，没有为验收改写。
- **设置布局与时间选择器：通过。** 主题模式和浅深绑定置顶相邻，配色紧接其后，图标／标签布局等后移；绑定卡片在宽窗并排、窄窗换行，名称与动作相邻。定时控件使用 Material 24 小时制 TimePicker，取消不写设置。
- **原配色兼容与真实 profile：通过。** 正常退出 build61 后，从同一 `dist` 路径以默认真实 profile 启动 build62（PID **31398**，窗口 **170529**）。19:44 的设置页实图与 AX 树显示浅色模式，浅槽“茶白 · 绿灰 · 青磁”（`#2F4941`）、深槽黑色（`#000000`）、用户强调色 `#C7EDCC`、列表缩放 70%；原 `official.chinese-elegance` 1.1.0 与独立 `official.chinese-elegance-v2` 2.0.0 均启用，SQLite revision 切换前后均为 **433**、活动操作为 0。20:17 的只读复查读到 revision **435**（profile 自报更新时间 19:57），浅槽已是“紫藤”（`#9A86B7`），列表仍为 70%，两版雅色仍启用；当时窗口已在 Downloads。我们在 19:44 验收后没有向设置输入任何值，无法归因这次后续变更，因此保留该较新 profile 值、不回写。实机截图见 [设置页](evidence/plugin-platform/build62-real-profile-settings.png)，首次结构化树见 [AX 读回](evidence/plugin-platform/build62-real-profile-ax.json)，较新状态见 [后续只读复查](evidence/plugin-platform/build62-profile-later-readback.json)。

正式发行仍未完成：build62 是本机 ad-hoc 验证包，并非 Developer ID 签名／公证发行；正式发布还需要 Developer ID Application 证书与私钥、本项目 notarytool profile、Sparkle account／匹配公钥及生产 HTTPS feed／下载地址。Windows 原生 GUI／系统能力仍需 Windows 实机验收。

先前 build 57 的真实隔离窗口证据仍适用于未变的非拼音界面：雅色浅色／深色 10 组配色与 60 个色样像素、保存与独立重启、旧主题隐藏和导入拒绝均通过；配色库默认空态／启用／关闭／重启通过；垂直标签宽度、收起首字、分组拖动和跨窗身份通过；列表／网格／分栏三种视图的文件行与复选框语义通过。原始隔离场景报告保留在对应 `/tmp/aether-build57-final-*` 目录中。

build 58 的历史交付检查见 [build58 交付记录](evidence/plugin-platform/build58-delivery.json)：当时 App 普通文件合计 **142,439,584 bytes**，ZIP **51,007,921 bytes**，深度签名、Info.plist、ZIP 完整性均通过，签名类型为本机 ad-hoc。历史运行进程为 PID **79652**，现已正常退出；其旧恢复集已随 build 59 切换移入废纸篓。

build 58 的拼音焦点修复与 release-profile 复验已完成：`cmd-l` 路径编辑及 `cmd-f` 搜索入口同步清除文件定位前缀；完整 `pinyin-typeahead` runner 的 **13/13 markers** 通过，包含列表、网格、分栏、重复字母／超时、焦点往返、Tab、过滤排序、路径输入、重命名、IME 文本协议、双栏及 10k 场景；GPUI release `visual-test` **322 项测试通过**。非激活窗口直派发的历史测量为首键 **35.071 ms**、暖键 **47.418 ms**，报告见 [build58 direct-dispatch runner](evidence/plugin-platform/build58-pinyin-direct-dispatch-20261212.json)。

桌面解锁后，使用同一 release `visual-test` runner 在 native 模式复跑：原生窗口激活断言成立，13/13 markers 通过，10,000 项目录首键 **33.129 ms**、暖键 **49.374 ms**，选中“重庆报告.md”并滚动到末行。完整报告、测量和实际渲染快照见 [native runner](evidence/plugin-platform/build58-pinyin-native-20261212.json)、[10k 数据](evidence/plugin-platform/build58-pinyin-native-20261212.measurements.json)、[native 快照](evidence/plugin-platform/build58-pinyin-native-20261212.png)。随后使用 macOS 内置简体拼音输入源 `com.apple.inputmethod.SCIM.ITABC`，在 build58 搜索框通过真实前台键盘事件输入 `chongqing`：候选窗可见，按空格提交后搜索框 AX 值为“重庆”，过滤结果包含“重庆报告.md”，定位验收通过。候选窗与提交结果截图分别见 [IME 候选窗](evidence/plugin-platform/build58-system-ime-candidates-20261212.png) 和 [IME 提交及定位](evidence/plugin-platform/build58-system-ime-committed-20261212.png)，结构化记录见 [真实系统 IME 验收](evidence/plugin-platform/build58-system-ime-acceptance-20261212.json)。独立 runner 的 `TestInput` 仍只覆盖文本输入协议，不自动化系统候选窗；源码链路与测试边界详见 [IME 链路核对](aegis/work/2026-12-10-typeahead-completion/90-evidence.md#2026-12-12-ime-代码链路核对)。

正式发行仍有外部前置条件：当前 build62 仍为 ad-hoc 本机验证包；此前 `release-macos.py check` 已正确拒绝 ad-hoc 包。仍缺 Developer ID Application 证书与私钥、notarytool 已保存 profile、本产品 Sparkle account／匹配公钥，以及真实 HTTPS feed 和下载地址。真实 Sparkle 工具集成与篡改拒绝测试通过，但产品公证、真实 N→N+1 更新及 TCC 连续性在这些发行输入到位前不能验收。Windows 原生 App／API 未运行，仍需 Windows 实机环境。

build 55 阶段的排序导航 **8**／列表列 **10**／工具栏 **14**，共 **32 个 marker** 通过；build 54 的 GPUI **307 项**、Settings **23**／Workbench **17**，以及标签键盘 **4**／组 Enter **2**／垂直标签 **10**／指南 **7** 项继续有效。build 53 完整 workspace **891／0／25**及未变消费者证据保留，没有重复全套。普通与 `visual-test,ui-profiler` workspace Clippy、MSVC all-targets Clippy、fmt 均通过。法／俄／日／韩与英文各 **1364 键**，包版本 **1.0.4**；浅深隔离图及正常包两处设置实图确认箭头已退役。见 [build55 检查](evidence/plugin-platform/build55-checks.json)。

build 55（历史）release **0.1.0／arm64** 的深度签名、ZIP 完整性、解包签名和独立 profile 首帧通过；当时 App／ZIP 名称及清理结果见 [包](evidence/plugin-platform/build55-package.json)、[原 profile 运行](evidence/plugin-platform/build55-user-startup.json)和[清理](evidence/plugin-platform/build55-artifact-cleanup.json)。build 57 已替换 `dist/` 中的 build 55 包。

build 55 历史恢复集位于 `/Users/macos/Backups/Aether Explorer GPUI/build55-20261211-133614`；当时的 SQLite、Finder 服务、回退包及源码恢复记录见 [build55 交付](evidence/plugin-platform/build55-delivery.json)。本轮 build 57 的切换前 profile 快照与 build 56 回退包在 `/Users/macos/Backups/Aether Explorer GPUI/build57-20261212-0435`。

build 55 的非拼音源码提交 **`f7ad616`** 和 build 57 优化提交 **`e9b9784`** 均已推送至 `origin/plugins`。此前清理 `/tmp` 的 build 39／40／46／48 四个旧 App、build 49／50 两个旧 bundle 和 build 50 两个旧二进制，共 **8 项、880.8 MiB**，原路径均已消失；记录见 [build55 临时产物清理](evidence/plugin-platform/build55-tmp-history-cleanup.json)。

build 58 收尾时，14 份历史 build 备份及当次临时构建物均已移入废纸篓、未清空。最新切换后的恢复集为 build 59，其中保留 build 58 回退 App／profile 快照。废纸篓未清空前，不将移入视为物理空间已释放。

本机非拼音实现与交付无剩余。Windows 原生 App／API按原要求未运行；Developer ID／公证、TCC/FDA 连续授权和公共 Sparkle 升级由正式发行身份与环境提供。build 53／54 的锁屏等待已被后续实际运行验收关闭，历史报告保留当时状态。

2026-12-11 继续第 36／37 项：现已补齐 [`release-macos.py`](../scripts/release-macos.py) 的候选身份检查、公证／装订、最终 ZIP 与签名 appcast 编排，macOS CI 纳入隔离回归；已配置更新源的构建显式要求签名 feed、提取前验签和用户确认安装。真实 build 55 的只读预检正确拒绝 ad-hoc 包。本机有效 Developer ID 身份仍为 0，尚未提供本项目的公证 profile／独立更新密钥 account／真实 feed 配置；真实公证、N→N+1 与 TCC 连续性仍开放。该轮仅修改发布工具，未重打、重启或替换正在运行的 build 55，拼音保持暂停。具体命令见[发布流程](release.md)及[工具验收](evidence/release/tooling-20261211.json)。

随后补齐[真实 Sparkle 工具回归](evidence/release/sparkle-real-20261211.json)：以独立临时 App 和一次性测试密钥实际运行固定 2.9.6 官方工具，生成的 ZIP／签名 appcast 被生产校验器接受；篡改归档、篡改 feed、错误密钥均被真实验签拒绝。全 Python 回归为 44 通过／9 项 Windows 条件跳过，发布专项累计 16 项。该轮未发现新的生产代码缺陷，仅补测试和证据；真实产品公证及升级条件仍未满足，用户 build 55 和拼音保持原状。

## build 52 的已交付基线

更新日期：2026-12-11。完整插件版本的交付分支为 **`plugins`**，对应远端 `origin/plugins`。当前正常包为 **arm64 build 52**，在 build 51 的完整非拼音优化基础上关闭本机 MSVC 目标检查并修复 3 项平台缺口。设置列／文件表头与工具栏直接拖动、组级设置导航与精确搜索、窗口独立的设置位置／展开状态、放大的网格图标、三视图分组滑条与四档密度、终端 App 图标、永久删除系统菜单和 Dock 共享动作，以及法／俄／日／韩完整文案与显式随附包更新均保留。恢复／还原、脚本审查、9 列和 15 组指南在界面与文档中统一。**拼音增强继续暂停**，既有基础能力不变。

build 52 续作使用现成 `cargo-xwin 0.24.2` 和缓存 SDK／CRT，修复 Windows Source 缺归档 `mode`、Finder Services 的平台 renderer／导航／搜索可见性，以及 Windows 三灯测试引入 GPUI `test` 宏的递归。core／平台／共享 GPUI／helper 的 **MSVC all-targets check 和 Clippy 均通过**；macOS **GPUI 297 项、归档 24 项**通过，workspace Clippy／fmt 通过。没有运行 Windows App。build 51 的完整 workspace **877／0／25**、12 场景 **61 项**及四语言 **1328 键**继续作为对应未变行为的有效证据，不冒充本次重复全量执行。详见[build52 检查](evidence/plugin-platform/build52-checks.json)。

build 52 正常 release、ad-hoc 深度签名和 ZIP 校验通过，原 profile 窗口 **164559**／进程 **95111** 已实看 Downloads **62 项文件**。切换时 profile 在线快照 revision **274**，SQLite 为 ok、活动操作为 0、首次权限引导标记仍为 true；两份 build 51 进程均正常退出后只保留新包。完整备份 `/Users/macos/Backups/Aether Explorer GPUI/build52-20261210-225301` 含 build 51 回退包、切换前 SQLite／资源／Finder 服务和最终源码 bundle。旧 App／ZIP、Windows 检查缓存和过期 release／debug／plugin-guests 已移入回收站；**target 132 MiB，dist 185 MiB**，只留最新两个程序和新 App／ZIP。没有清空回收站，不把 workspace 减量归因为物理磁盘回收。见[build52 备份与清理](evidence/plugin-platform/build52-delivery.json)。

build 52 已完成前一轮本机非拼音功能与交付；本轮追加的垂直标签与分组状态见上方 build 53 记录。外部边界为 Windows 原生 API／App 执行，以及需要有效 Developer ID 的公证、TCC/FDA 连续授权和正式 Sparkle 更新。build 52 核对时有效签名身份为 0，ad-hoc 包不能替代这些发行条件。

## build 51 的交付与有效历史证据

本轮完整 workspace 测试 **877 通过、0 失败、25 忽略**，workspace 与 `visual-test,ui-profiler` Clippy、fmt 通过；Python **28 通过、9 条件跳过**。12 个隔离窗口场景共 **61 个 marker** 通过，其中设置位置 6 项、组导航与拖动 6 项、精确搜索 14 项、指南 7 项、快捷键恢复 5 项、维护 5 项、媒体网格 7 项、最终原生菜单动作 5 项。四语言包与英文基线各 **1328 条**，版本 **1.0.1**。原生菜单此前的 `exitStatus -6` 已通过把 AppKit `menu.update` 移出 GPUI App 借用修复，最新场景 exit 0；虚拟列表标签探针也已修复。详见[检查汇总](evidence/plugin-platform/build51-checks.json)和[原 48 项逐项验收](aegis/work/2026-12-10-build50-non-pinyin-optimization/80-item-acceptance.md)。

build 51 正常 release 构建、ad-hoc 深度签名与 ZIP 校验通过，沿原 profile 打开进程 **70394** 和 **1200×800** 窗口；采样时 Settings revision **270**，首次权限引导标记仍为 true，SQLite 检查为 ok，Finder 服务与插件／工作台记录保持。PID 22458 在 yh-2 接手时已不存在，没有提前终止用户进程。最初 `screen_locked` 拒绝外部 AX，后续正常窗口实图已显示 Downloads 的 **62 项文件**，AX 也可读回；用户原 profile 的文件浏览已确认。后续真实右键 Aether Dock 图标，系统截图确认新建窗口／标签、前往和设置；对应动作、AppKit 启用态和无窗重开由隔离原生场景验证，不将两种输入证据混写。详见 [Dock 实际入口记录](evidence/plugin-platform/build51-native-dock-pointer.json)。

过期编译缓存已移入回收站，`target` 从 **7.87 GiB** 降至 **132 MiB**，只留当前两个 release 主程序；`dist` 仅 build 51 App／ZIP，约 **185 MiB**。未清空回收站，不能将 workspace 减量等同于物理磁盘回收；采样可用空间约 **48 GiB**。完整恢复集位于 `/Users/macos/Backups/Aether Explorer GPUI/build51-20261210-170745`，含 build 50 回退包、在线 profile 快照、资源／插件与 Finder 服务；最终源码提交和 bundle 见[备份记录](evidence/plugin-platform/build51-backup.json)。

非拼音实现已精确提交 `30522ea` 并推送，`origin/plugins` 读回一致；完整 Git bundle、应用／ZIP 和在线 profile 恢复集验证通过。原 Image #6／#7 已从原始消息找回，是“终端参数／自定义终端命令”与“终端启动脚本”的区别，build 51 的执行顺序／共同开关说明已覆盖，原待定位项关闭。

build 51 当时的 MSVC 目标检查缺 `windows.h` 已在 build 52 通过现成 cargo-xwin 关闭。Windows App 仍按原要求不运行；Developer ID、公证、TCC/FDA 连续性及公共 Sparkle 更新需正式发行身份和目标环境。ad-hoc 包只用于本机体验，未重复用指针逐个选择已有有效动作链检查的 Dock 菜单项。

此前 MD 默认菜单与显式系统菜单选择、带确认的初始设置还原、设置快速搜索、壁纸独立开关，以及 build 29 的侧栏配置归位、工作台排版、勾选批量启停、法俄及系统菜单插件、字体搜索和滚动稳定性继续保留。图片缓存 2048 像素、折射 1× 的限制保持。Finder Services 已按官方插件实现：设置 → 系统 → 访达服务，开关安装/移除 Finder 的“在 Aether 中显示”服务。

正常应用的既有交付记录仍为 **build 8**，快捷传送另有 **build 9 候选包**。此前 build 20 的交付包括目录 Cmd 手势、操作指南、菜单优先级与双栏方向，保留 build 19 及更早的累计功能；该轮默认包曾沿隔离预览 profile 启动并实看，schema 4、revision 130 与完整设置保持。`931f7e2` 归并至 `develop` 与下文各轮数字仍是历史记录，按当时的候选和时间范围解释；本地／远端唯一分支的最新状态见下文 **2026-12-14** 记录。这不代表 Windows 原生桌面已验收。

## 开发分支

### 当前入口（2026-12-14）

按用户要求，本仓库本地和 GitHub 只保留 `develop`，并将 GitHub 默认分支设为 `develop`。完整插件预览与本轮“中国雅色 1.x”退役已进入 `develop`；此前的本地与远端分支已经归并或验证归档后删除。液态玻璃的原始分支与 7 个提交由[版本化 bundle](research/liquid-glass/archive/lgp-28126b5.bundle)保存；用基线加 bundle 独立恢复的检查通过。历史工作区保留并转为 detached，不清理其目录或文件。

分支尖端清单、合并检查、删除和默认分支核对见[分支治理证据](evidence/documentation-governance.md#2026-12-14-仅保留-develop)。该整理不代表 Windows 原生运行和 GUI 已验收，也不改变 Developer ID、公证和产品更新发行验收的状态。

2026-12-06，ZIP 插件、受管提供方、精确贡献替代和显式包互斥已随 build 25 完成交付；[设计](aegis/specs/2026-12-06-plugin-archive-overrides-design.md)、[实施计划](aegis/plans/2026-12-06-plugin-archive-overrides.md)、[架构决定](aegis/adr/implemented/architecture/2026-12-06-plugin-archive-overrides.md)与[开发指南](plugins/archive-and-overrides.md)已同步。macOS 包的外部 AX 实际调用仍返回 Accessibility `permission_denied`，系统合成和真实 picker 尚未验收；Windows 全部构建、打包与验收继续按用户要求暂缓。用户点名的旧 native／cleanroom／示例 target 已于 14:41 逐文件清理，回收约 11.05 GiB 文件占用，详见[历史清理证据](evidence/plugin-platform/artifact-cleanup-build24-external.json)；build 25 的最新清理量值见[当前验收](evidence/plugin-platform.md)。

2026-12-06，`plugins` 在首版 13 项完整 GPUI 场景和独立重启证据上继续交付六款官方功能及主题。新官方功能 4 项完整流程、主题 7 项与另进程恢复、经典配色英文窄窗浅深 2 项均通过。真实使用修复了 IPC 本地拒绝后序号跳号、目录刷新失败保留旧安装缓存、结果末列不可见的问题；文本八列横向滚动已实际验证。全工作区 660 项通过、0 失败，15 项默认忽略中的 11 项组件夹具已用当前签名 helper 单独通过，另有 1 项仓库外组件通过；其余 4 项环境／性能检查未计为通过。GPUI／host／runtime／protocol／CLI all-targets Clippy、fmt 和 19 项 Python 夹具通过。macOS 外部 AX 最新为 Accessibility `permission_denied`，系统合成与真实选择器继续未验收。Windows 全部构建、打包和验收按用户最新要求暂缓，不重建已删除的 VM；前序原生 PowerShell 17 项与 Rust 78 项结果见[Windows 记录](evidence/plugin-platform-windows.md)。

Windows 移植在 `HaoRangQi/Windows` 分支开发，复用现有 UI 和 core 操作引擎，经 `aether-platform` 选择独立 Windows 实现；macOS 平台 crate 未改动。Windows x86_64 MSVC 全目标 check／Clippy 已通过，macOS 回归为 core 174 项、GPUI 149 项通过（另 1 项原有性能基准默认跳过）。这些结果覆盖源码编译及共享行为，不代表 Windows 原生运行和 GUI 已验收。构建入口、产物清理规则、能力缺口和后续验收见 [Windows 开发说明](windows.md)，平台隔离合同见 [Windows 平台决定](aegis/adr/implemented/architecture/2026-12-05-windows-platform-isolation.md)。

2026-12-05 本分支追加侧栏配置插件：设置中的“官方提供／我的插件”分别管理随应用提供与本地导入的包，支持分组／项目排序、显隐、自定义目录增删、导出及配置恢复。现有 Store 保留包、来源与用户覆盖；宿主实际交互和重启检查通过，Windows x64 构建通过，原生 Windows 桌面仍待验。安装与开发见[插件指南](plugins/README.md)，具体候选及证据见[侧栏插件验收](evidence/sidebar-plugins.md)。本轮没有更新上述历史应用包。

此前 UI 交付位于 `develop`，当时原设计分支及其他开发分支的历史均已包含；本轮插件版本保留在 `plugins`。build 20 的交付提交为 `ee9a0cf`；各开发包对应历史如下：

| 开发包 | 交付提交 | 范围 |
| --- | --- | --- |
| build 38 | `plugins`，以本轮验收记录定位 | 原版与轻彩文件图标插件、第三方静态 SVG 包、显式使用与恢复、搜索焦点修正 |
| build 37 | `plugins`，以本轮验收记录定位 | 文件颜色标签圆点、默认隐藏更多配色及插件页显示开关 |
| build 36 | `plugins`，以本轮验收记录定位 | 中国色 0.4.1 按原图底色重配六组，保留独立分类、旧 24 款及工具栏收纳 |
| build 35 | 与 build 36 同轮增量 | 独立灵感分类与工具栏收纳；配色视觉被用户否定，已由 build 36 修正 |
| build 34 | `8a5d6a3` | MD 默认菜单与显式切换、常驻初始设置还原和确认、多窗同步与用户数据保留 |
| build 33 | `plugins`，以本轮验收记录定位 | 设置搜索、点击与键盘跳转、折叠展开／滚动／高亮，110 个入口零配置写入 |
| build 32 | `plugins`，以本轮验收记录定位 | 壁纸独立开关保留图片与模糊参数，普通／折射停用恢复，工作台与重启持久化 |
| build 31 | `plugins`，以本轮验收记录定位 | 模糊 0 无默认主题底色，模糊增加逐渐显色，玻璃上限与显式 alpha 保留 |
| build 30 | 与 build 31 同轮增量 | 文件面板透出连续壁纸，玻璃消费有效面板色 |
| build 29 | `plugins`，以本轮验收记录定位 | 侧栏归位、勾选批量、法俄与菜单插件、字体搜索、主题完整切换、禁用态与滚动稳定性 |
| build 28 | `plugins`，以本轮验收记录定位 | 工具栏排序显隐、官方首次使用批量装启、安装默认启用、多窗口设置广播与窄视口预览修复 |
| build 27 | 本地 `plugins`，以本轮验收记录定位 | 四类插件统一横向条目，官方禁卸载，本地卸载和权限审阅／撤权保留 |
| build 26 | 本地 `plugins`，以本轮验收记录定位 | 中国色传统／撞色各 12 款，独立材质 JSON 插件与完整 Scheme 保存恢复 |
| build 25 | 本地 `plugins`，以本轮验收记录定位 | 真正 ZIP 编码插件、API 0.2 受限流、准确贡献替代、显式互斥与仓库外开发回验 |
| build 24 | `237e33b` | 第七款图像信息插件、Excel BOM CSV、表头与随附版本入口修复 |
| build 23 | 本地 `plugins`，以本轮验收记录定位 | 六款独立代码插件、中国色主题、目录分发与 IPC／实际应用问题回修 |
| build 22 | `4d43672` | 无读取权限 metadata 插件独立开发回验与前序平台验收 |
| build 21 | 本地 `plugins`，以本轮验收记录定位 | 插件基座、SDK／CLI、两款独立代码插件、组合工作台与恢复 |
| build 20 | `ee9a0cf` | 目录 Cmd 手势、操作指南、菜单顺序与双栏移动方向 |
| build 19 | `bf6dacf` | 十项文件操作与界面反馈、SMB 系统挂载 |
| build 18 | `e5098e6` | 终端、粘贴撤销、AI 与外置卷等累计修复 |
| build 15 | `c32925b` | 设置定制、逐行终端脚本与 AI 设置备份回退 |

2026-12-05 按用户“所有现存开发分支都合入 develop，其他开发分支可以消失”的要求归并。合并节点为 `931f7e2`，第一父提交保留旧 `develop` 的 `0ee9bf0`；合并提交 CI 全部成功，3 条开发分支已在本地和远端删除，两端仅保留 `master` 和 `develop`。完整分支尖端、CI 修复、校验和恢复方法见[分支治理记录](evidence/documentation-governance.md#2026-12-05全部开发分支归并)。

2026-12-02起采用`master` / `develop`：

- `master`：稳定分支及GitHub默认分支，跟踪`origin/master`。
- `develop`：日常集成分支，跟踪`origin/develop`。
- 简单改动直接在`develop`进行；复杂任务再切`feature/*`或`fix/*`，验收后并回`develop`；准备稳定版本时再并回`master`。
- 两分支创建时都锚定在`0ee9bf0`，该提交包含此前已经整合的GPUI功能；旧`gpui`本地及远端引用已在精确核对相同提交后删除。创建时远端只有`master`与`develop`，`origin/HEAD`及GitHub默认分支指向`master`。
- 2026-12-02 曾按用户要求，将暂停的性能工作从 `0ee9bf0` 保存到 `backup/performance-checkpoint-20261202`，当时约定不并入主线。此次“全部归并”的新授权覆盖分支保留约定：性能检查点 `0a4e039` 已随完整历史进入 `develop`，仍可按该提交恢复。整体性能任务继续暂停，未完成项与恢复步骤见[检查点](aegis/work/2026-12-02-background-snapshots/20-checkpoint.md)。

此前`main`、`feat/view-zoom`、`feat/tab-window-drag`及`feat/quick-transfer`中的提交都已被`0ee9bf0`包含。旧报告里的分支名仅是各自采样时的历史事实，不追改。GitHub Actions没有分支白名单，现有push与pull_request检查继续适用。Tauri仓库保持原状，正常应用未更新或重启。

## 当前源码能力

- 目录 Cmd 单击在新标签页打开、Cmd 双击在新窗口打开；列表、网格、Miller、侧栏目录及首页驱动器／最近目录一致。单击等待系统双击间隔，双击不多开标签。设置增加 14 个可展开功能主题与实际快捷键清单；菜单复制与传送组前移，选择三项下移并去标题，双栏移动箭头指向目标栏。
- 默认 Home 依次显示七色标签及“所有标签”、驱动器和最近使用；八磁贴固定四列、4＋4 两行，高 48dp，组宽最多 640dp，色点 18dp、文字 13dp，宽窗左对齐。驱动器名称使用淡中性胶囊底；最近名称、父路径和时间在同一行，名称与路径间隔 32dp，默认打开和打开方式成功后入列，失败不记录。可勾选、移除所选或清空记录，原文件、收藏和标签保留；自定义默认目录与收藏首页继续有效。
- 外置磁盘入口按系统属性和设备协议展示真实外置卷，排除系统／恢复卷、快照、网络与磁盘映像；无设备时显示空态和刷新入口。外置分类与可弹出性独立，首页和存储总览继续显示原有卷列表。
- 双栏是独立布局，左右可分别使用 List、Grid、Miller，目录、选区、搜索、历史和横滚互不混用。三种模式各自保留缩放；Miller 支持拖宽、加粗列标题和到达末列的水平滚动条。列表和 Miller 内容区仅纵向滚动，横向滚轮限底部横条区域，保留滑块直接拖动。
- 列表支持 8 列的显示、顺序、宽度与升降序，表头显示当前或可用排序标记；名称可移动但不可隐藏。拖宽预览、松手保存、Escape 撤回。默认复选框、三态全选与菜单中的全选／取消／反选共用选区；空白右键保留选区并固定显示空白菜单，文件右键显示文件菜单，Material 与系统菜单共用命中目标。行内主值统一字号和字重。
- 图片／视频网格使用上方真实大图与下方精简文字，所有可见卡片独立加载，去掉角落重复缩略图。双栏和按目录分组使用同一卡片，分组标题优先显示末级目录名并辅以父路径。图片预览按宽度放大，长图从顶部裁切、点击进入 Quick Look 完整预览；名称、完整路径、大小及日期可复制并显示反馈。
- 类型提供 5 组 18 个子类，父组点击自动展开；从文件系统根目录后台查找，按目录展示，支持停止并显示部分结果／访问失败。权限失败提供选择目录、按需系统授权和返回重试；文件夹图标与 Material／系统标签菜单共享标签色。
- 外观设置大类有独立标题和表面，内部宽窗三列、窄窗两列，字体固定三列；字号／字重滑块真实影响控件和文件行，15 项高级颜色只展开当前项。设置导航保留胶囊阴影空间，返回文件使用 filled 状态；应用滚动条收细、边槽收窄。
- 快捷键支持点击录制、冲突校验和单项／全部恢复，1100dp 及以上窗口两列、窄窗单列；文本输入保留原快捷操作。自选终端支持历史与删除，系统 Terminal 保留；启动脚本逐行编辑、勾选启停、选择文件与删除，空行跳过、启用行在同一窗口直接执行。Otty 支持自选路径；命令可见，结束保留交互提示符。脚本文件不限后缀、不猜解释器。全部偏好随统一 JSON 导入导出。
- AI 默认文件／选区作用域，可切软件设置调整主题、字号、字重和壁纸 URL。标题 18px，文本域默认 3 行、Enter 换行，可拖动至 12 行。生成不写配置，差异确认后同事务保存配置、公开快照和记录；支持按字段撤回、冲突拒绝、导出变更前配置、多窗口同步及壁纸离线回退。设置记录按标题／状态、时间版本、字段差异和操作分组，条目不压缩重叠，三个入口只高亮当前内容。设置日志保留，UI 显示最近 100 条；手动设置沿用原 CAS，JSON 不包含图片。
- 工具栏移除导入入口，菜单仍保留；收藏星和侧栏开合图标反映状态。预览与显示隐藏文件开启时使用与视图按钮一致的 Tonal 选中胶囊，关闭恢复普通图标。窄窗或大字号时常用动作独立换行，三种视图与双栏开关保持可达。快速前往与编辑路径默认有边框；右键、三点和空白菜单使用柔和主题表面，并响应外部点击、Escape 与失焦关闭。
- 普通重命名、新建文件／文件夹和压缩从 Enter／主按钮直接预检执行，创建操作提供可编辑默认名称，重复提交受限，同名冲突不覆盖。废纸篓直接执行并记录系统精确回执，可验证的文件和目录支持应用内恢复；原位置占用或回执对象改变时明确失败，旧无回执记录仍不可恢复。最近不可撤销操作会阻止快捷键误撤销更早记录。解压支持 KeepBoth／Skip／Replace 并记录实际输出。文件剪贴板为空时粘贴禁用并变灰。取消按钮统一 tonal 胶囊。历史支持摘要、搜索、状态／类型筛选及分页，中文结果本地化。永久删除默认关闭、每次独立二次确认并保存不可撤销历史；磁盘弹出仅对可弹出的非系统卷开放，确认后复查身份。
- SMB 使用 macOS NetFS 认证、共享选择和挂载，挂载后的文件在应用内浏览，多共享分别开标签；地址和用户名保存，密码交由系统管理，保存的连接可重连。SFTP／FTP／WebDAV 沿用只读远程浏览器。真实 NAS 认证和网络兼容性尚未测试。
- 顶栏“＋”单击遵循默认首页／目录新建标签，双击沿用当前活动位置新建窗口，第二次按下取消首击，三击不重复开窗；键盘激活即时新建标签。右键“复制标签”在源右侧创建独立浏览状态。标签重排、拆窗、窗口合并、关闭恢复、快捷传送、持久文件暂存区、系统共享和异步文件选择继续沿用既有入口与任务所有权。

具体行为以[设计约定](../DESIGN.md)及[已实施决策](aegis/README.md)为准。

## 2026-12-04 目录手势与操作指南（build 20）

共享目录手势按系统双击间隔区分单／双击，第二次按下立即取消待开的标签；导航、切页或弹窗后过期单击不执行。普通文件 Cmd 多选、目录勾选和 Shift 范围选择保持。指南为设置分类 7，原 0–6 编号不变，内容覆盖现有浏览、整理、网络、终端、AI 与备份功能；展开状态留在当前窗口，快捷键读取真实配置。

6 份原生报告共 52 项通过：目录手势 8、操作指南 7、双栏 12、首页 9、主题菜单 8、系统菜单 8。GPUI lib 118 项、all-targets／visual-test Clippy、fmt、默认 features 构建及文档检查通过；中英、浅深、宽窄画面和方向箭头已实看。测试使用真实 GPUI 窗口事件，硬件鼠标路径沿用未测边界。完整报告见[本轮验收](evidence/ui-feedback.md#目录手势操作指南与菜单优先级2026-12-04build-20)。

默认 features、arm64、ad-hoc build 20 已签名并沿原 profile 启动，验收时 PID 15525／窗口 140308，1366×912 首页与指南均正常，schema 4、revision 130 和完整设置保持。build 19 保存在 `dist/Aether Explorer GPUI - before UI build20.app`，回退继续使用最新 schema 4 profile。详见[包与启动记录](evidence/ui-build20-package.json)。

## 2026-12-04 十项追加反馈（build 19）

通知 X 的真实 hover 冻结倒计时和圆环，离开后按剩余时间继续；菜单从真实指针入口执行 Trash 后可立即用 Cmd+Z 恢复原字节。恢复冲突显示“已撤销 0”、红色失败与原因，移开占位后可重试。Material 菜单 32dp 行高、系统菜单 12pt 字体；时间混排文件与目录，未知大小始终最后。路径编辑采用 Cookie7Sided 花瓣，信息页复制图标默认减淡、悬停突出。永久删除取消或普通 Enter 均不执行，明确确认后才删除。

8 份原生报告共 52 项通过：通知 7、追加复核 5、永久删除 3、预览 6、粘贴撤销 9、结果定位 6、主题菜单 8、系统菜单 8。工作区测试通过；最后定向 archive 8、history_import 10、系统 Trash 恢复 1 通过。Clippy、fmt、默认构建及文档检查见[本轮记录](evidence/ui-feedback.md)。SMB 端到端采用隔离挂载夹具，未连接用户示例服务器。

默认 features、arm64、ad-hoc build 19 已签名并启动，打包验收时 PID 23940／窗口 139994 的首页加载完成和系统菜单已实看，profile 为 schema 4、revision 112，完整设置保持；build 18 保存在 `dist/Aether Explorer GPUI - before UI build19.app`，可沿相同 profile 回退。详见[包与启动记录](evidence/ui-build19-package.json)。

## 2026-12-04 外置磁盘、记录布局与空白菜单（build 18）

外置页复用平台卷列表和后台刷新，按 NSURL internal／root／local／browsable 及 DiskArbitration 协议分类，不再直接打开 `/Volumes`。缺失属性不猜测，不按显示名称排除，外置但不可弹出的卷仍可显示。当前主机没有真实外置盘，原生夹具验证设备打开和刷新，未执行真实弹盘。

AI 设置记录使用 16dp 内边距与条目间距，字段前后值对齐；当前内容入口唯一高亮，既有记录、导出与撤回不改写。空白菜单按实际命中区选择，保留勾选；空白处新标签和新窗口使用当前目录。首页驱动器背景调淡，名称与路径拉开间距。

8 份本轮原生报告共 73 项通过：AI 6、首页 9、外置卷 4、终端 5、名称历史 13、标准 15、追加 UI 13、主题菜单 8。菜单专项另有 2 项独立复现，不重复计数。GPUI 117 项和平台 33 项通过；Clippy、fmt、默认构建通过。浅深宽窄与三视图截图已查看，完整证据见[本轮记录](evidence/ui-feedback.md)。

build 18 为默认 features、arm64、ad-hoc，签名和 plist 校验通过，沿原 schema 4 profile 启动，revision 110 和完整偏好保持。build 17 保留在 `dist/Aether Explorer GPUI - before UI build18.app`。最初因锁屏未完成最终实看；2026-12-04 续作时已解锁并确认首页加载完成，此依赖已关闭。机器记录见[build 18](evidence/ui-build18-package.json)。

## 2026-12-04 粘贴、模型与交互收尾（build 17）

普通复制／移动、粘贴和拖放预检后直接执行。同名时显示“同时保留、跳过、替换、取消”，选择只应用于本次；替换自身被禁用，选择期间对象变化会阻止执行。`⌘Z` 撤销最近可撤销的原生文件操作，文本框继续撤销文字；替换、永久删除及 MacTrash 的应用内恢复保持不可用。

Ollama 在类型和配置列表优先，新建默认选中；模型刷新和可搜索单选不提前保存草稿，服务身份或凭据变化会丢弃旧请求。Magpie 推荐入口已在本机读取模型列表，没有请求推理。AI 等待为 8 秒单段增长循环，Reduce Motion 静止。后台错误保留结构，回到 UI 线程按当前语言和导入包翻译。

最终 14 份原生报告共 106 项通过，覆盖粘贴／撤销、跨窗真实文件结果、快捷传送、名称历史、追加 UI、AI 设置、模型、中英文冲突、波浪和宽窄布局。工作区测试通过，3 项按既有标记忽略；末次 GPUI 116 项、all-targets／visual-test Clippy（`-D warnings`）、默认 features 构建、格式及文档检查通过。早先终端真实新窗口、PTY 和持久化证据继续有效。完整报告与边界见[累计验收](evidence/ui-feedback.md)。

开发包为默认 features、arm64、ad-hoc，签名和 plist 校验通过，PID 25197／窗口 138758 已实看首页。通过 Store 仅将启动设置改为 `aether://home`，revision 109→110；重启后完整偏好原样读回，schema 保持 4。build 16 保存为 `dist/Aether Explorer GPUI - before UI build17.app`，可用同一 schema 4 profile 回退。机器记录见[build 17](evidence/ui-build17-package.json)。

## 2026-12-04 设置定制与 AI 软件管控（build 15）

逐行终端脚本、快捷键双列／单列与真实键位替换、复制标签、AI 差异确认／备份／撤回及同 profile 真正进程重启均已有原生证据。AI 验收使用本地 HTTP fixture，经生产请求解析与保存链检查取消、输入失效、两窗口、草稿与 revision 冲突、真实 JSON 导出、无效图片拒绝及断网壁纸回退。窄窗四项计划的图片压缩问题已由真实滚动检查定位并修复；脚本空行标签重叠也已修正。

核心 AI 7 项、迁移与文件边界 39 项、GPUI 110 项和平台 24 项通过。全工作区 all-targets／visual-test Clippy（`-D warnings`）及默认 features 构建通过。build 15 的 ad-hoc deep strict 签名、Info.plist、实际启动与迁移前 v3 一致性备份完整性已确认；原 profile revision 74、Otty、浅色、中文、系统字体 14／400 和收藏启动偏好保持。旧 build 14 保留，旧二进制恢复必须使用 v3 备份的独立 profile。

具体报告、画面和检查范围见[本轮验收](evidence/ui-feedback.md)，架构与恢复见[AI 设置决定](aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)。

## 2026-12-04 紧凑首页、双语 README 与跨窗口文件移动（早期切片）

首轮按截图反馈将首页磁贴从 64dp 高、宽窗铺满改为 48dp 高、整组最大 640dp；当时四列 4＋3 的等尺寸和对齐合同保留，Home 6 项通过。随后增加“所有标签”、驱动器胶囊及单行最近记录，最终 Home 9 项通过。项目入口改为默认中文 README，顶部可切换完整英文版，两版共用最新八磁贴的真实浅深截图与对应启动、构建说明。

新增 `file-windows` 专项：两个真实 GPUI 窗口完成跨窗口剪切／粘贴、取消、应用内拖放遵循 move 偏好、ask 后取消／移动及两侧 watcher 更新，共 6 项通过。3 个源文件真实消失，目标字节精确匹配，原有目标文件保留。输入覆盖 macOS 剪贴板和 GPUI 跨窗口鼠标事件；系统 NSDraggingSession 与硬件鼠标路径未包含在该场景中。首轮仅缺少“移动到此处”的测试定位点，补齐既有 `ui_test::probe` 后完整通过，未改移动逻辑。精确报告见[本轮记录](evidence/ui-feedback.md)。

## 2026-12-04 首页、滚动与新窗口（build 12）

最终原生报告确认 Home 6 项、列表 10 项、Miller／媒体 7 项、加号手势 5 项通过。首页验收直接比较七块尺寸与上下列边线，并覆盖浅深色、900／1200 px 宽及 900×600 紧凑布局；列表和 Miller 覆盖内容区双轴输入、上下边界、底部横条双轴滚轮、全程拖动及双栏独立位置。

默认 features 的 dev 构建、all-targets／visual-test Clippy（`-D warnings`）、workspace 与 checkbox 格式检查、差异空白检查通过。build 12 为 arm64、ad-hoc 签名开发包，不含 `visual-test`；签名、资源与版本验证通过。原 profile 的 revision 59、Aurora 浅色、中文、系统字体 14／400、网格 120% 和收藏启动偏好保留，schema 为 3。实际窗口截图已查看，启动日志为空。

本机 Orca GUI 自动化实际调用返回 Accessibility 权限错误，权限查询却显示已授权；打包后的按钮操作未重复执行，交互证据采用同一源码候选的上述原生报告。屏幕捕获使用单独已授权的录屏能力，确认了真实开发包的收藏启动页。详情见[追加验收与打包记录](evidence/ui-feedback.md)。

## 2026-12-03 工作台反馈（已验收并重启隔离预览）

本轮覆盖上述工作台、设置和文件安全调整。`round3` 已确认 `dual-pane` 12 项、`list-columns` 8 项、`quick-jump` 6 项通过；`round4` 确认名称操作／历史、永久删除及列表重启恢复。`round5` 的 Grid／工具栏、Home、全局类型和设置场景已通过；`round8 preview` 6 项全部通过，最终大字号与窄窗长图画面已查看接受。Mac 解锁后，`round9 native-experience` 9 项全部通过，完成真实窗口激活／失焦及权限完整场景。目前 17 份成功原生报告合计 118 项检查。应用另有 109 项测试和 visual build 通过；核心已通过 70 项定向检查及 core／platform 全套测试。永久删除内部错误与校验参数整理后，12 项删除安全测试及 3 项 schema v3 迁移测试已再次通过，迁移专项覆盖历史约束、失败回滚和已提交 WAL 的备份。

最新源码的应用全 targets／features Clippy（`-D warnings`）、默认 features 的 all-targets check、工作区格式、24 个修改后的 vendor 源文件定向格式、差异空白检查及正式 docs checker 全部通过。最终 visual 候选已完成原生场景；22:02:29（Asia/Shanghai）重启原隔离 profile，PID `47614`、窗口 `134041`，1200×800。浅色 Forest `#6EAAA0` 与 revision 54 保留；schema v2 一致性备份验证完整，迁移至 v3 后实际首页已查看，启动日志为空。

| 最新候选的范围 | 验收证据 |
| --- | --- |
| 双栏、列表列和快速前往 | 上述 `round3` 共 26 项已通过；`round4` 的 `list-columns-reload` 1 项确认列表配置重启恢复 |
| Home 与全局类型 | `round5` 的 `home` 6 项、`global-types` 6 项通过，分组标题修订后的导航、框选和缩放路径已复验 |
| Grid 大图、Miller 横滚与工具栏 | `round5` 的 `grid-media` 6 项通过，包含全部 17 个工具栏控件的几何与关键点击；新分组标题、900×600 默认及 20px／700 字体三张画面已查看，目录名、全部动作与视图开关完整可见 |
| 图片预览、直接名称操作与历史 | `round4` 的 `dialog-history` 13 项通过；`round8 preview` 6 项通过，包含全宽自然比例顶裁、图片／按钮两种 Quick Look 入口、完整复制、真实滚动、20px／700 及滚动后关闭；大字号与 900px 深色长图两张画面已查看接受 |
| 设置密度与控件 | `round5` 的 `settings-density` 7 项、`settings-controls` 8 项通过，包含导航阴影、字体点击区、多列密度、保存／复位和真实字体变化 |
| 菜单与权限 | Mac 解锁后，`round9 native-experience` 9 项全部通过，包含菜单关闭、真实窗口激活／失焦及权限完整场景 |
| 永久删除与 schema v3 | 内部错误与校验参数整理后，核心删除／审查 12 项及迁移专项 3 项再次通过；`round4` 的 `permanent-delete` 3 项确认完整确认、取消、真实任务和不可撤销历史 |

精确轮次、失败与修复、报告、截图及隔离预览重启结果由[本轮 UI 验收记录](evidence/ui-feedback.md)维护。schema v3 的备份和旧版恢复条件见[永久删除与历史决定](aegis/adr/implemented/feature/2026-12-03-permanent-delete-history.md)。源码状态与已安装 build 8 分开记录。

## 首轮 MD3 设置页（设计分支源码）

`design/ui-demo-review-20261202` 已通过 `a0d4b01` 合入其他会话完成的功能。外观页以当前主题和真实文件预览为重点，保留 20 个 seed、更多配色与 15 项覆盖；文件行为采用连续设置组，标题、正文与背景建立清楚层次。分类过渡复用 Material token，连续改选沿用当前进度，Reduce Motion 关闭空间位移；输入与保存继续使用原有链路。

浅深色 × 900×600／1200×800 两页共 8 张实际画面及深层配色、空态、中间帧已查看。MD3 专项 9 项、分类设置回归 8 项、双栏回归 10 项、界面消费者回归 19 项，共 46 项原生检查通过；工作区 276 项通过、2 项既有忽略。全 feature Clippy、默认 feature 编译、格式和正式文档检查通过。精确结果、动效采样、诊断修正与复验命令见[首轮设置证据](evidence/md3-settings.md)。

该轮完成外观与文件行为样例，以及共用分类导航和过渡；工作台工具栏、文件网格和预览面板随后纳入上方的工作台反馈轮次。玻璃风格探索后置，性能低负载验收继续由原性能任务负责。该轮交付为源码与隔离原生候选，未更新日常 profile 和正常安装包。

## 设置控件与背景层次（设计分支源码）

13 项数值设置全部改为滑块，展示当前值、单位、范围与恢复默认；拖动预览、松手保存，历史保留天数只在提交后触发清理。强调色及 15 项覆盖使用 HSL 拾色滑块，字体、首页和本地壁纸使用选择器。命令、脚本和远程壁纸来源收纳到明确的编辑弹窗，取消不写入。设置底布与连续分组通过主题表面的明度区分，强调色集中表达当前值与操作。

应用 94 项单元及控件、MD3、缩放、原生选择器、主题和进程重启共 36 项原生检查通过；16 张浅深／宽窄控件画面已逐张检查。保存合同、代表截图及复验入口见[本轮证据](evidence/settings-controls.md)。本轮源码候选沿用独立预览 profile，正常安装包尚未替换。

## 主题与右键菜单一致性（设计分支源码）

16 张内置配色卡改为显示实际生成的底布、内容、选中和强调色，候选与运行界面共用颜色解析。Material Content 保留来源色特征；浅色阅读底带同色相，深色保持炭灰并轻染高层容器。文件右键、操作与打开方式菜单统一表面、secondary 选区及成对文字／图标颜色，危险与禁用状态保持。显式系统菜单、自定义覆盖、配色保存和已有动效继续有效。

最终主题／菜单 8 项、英文 900×600 布局／真实渐变 2 项、Open With 9 项通过；加上本轮侧栏、重启、设置和系统菜单的有效回归，共 42 项原生检查。工作区 280 项通过、2 项既有忽略，构建、Clippy、默认 feature 和格式检查通过。[实际色值、截图与复验记录](evidence/theme-coherence.md)说明了最终候选及证据边界。交付沿用独立预览 profile，正常安装包未替换。

随后按用户“右键菜单颜色太浓”的反馈，菜单改为轻染的中性表面与 12% secondary 勾选层，保留全局主题和文件选区。文件、操作及打开方式共用局部配色。应用 90 项单元、全 target／feature Clippy、构建与格式检查通过；[新原生专项](evidence/menu-softening-native.json) 8 项通过并实际查看浅深效果，最新菜单截图见上述记录文末。

## 双栏初版（2026-12-03 历史切片）

`feat/remaining-delivery-20261203` 首版曾将双栏作为第四种模式，左右固定使用紧凑列表，提供末尾图标与 `⌘4`。当时已独立保存目录、选区、滚动、搜索、排序和历史，支持点击或文件区 Tab/Shift-Tab 换栏、共享导航跟随活动侧及切回单栏保留当前侧。复制／移动到对侧走现有身份预检、明确确认、任务与历史；取消和重名冲突已验证，轻量关闭快照与标签转移保留双栏状态。

当前源码已把双栏改为独立布局，`⌘1/2/3` 只改变活动侧的展示方式。Browser／Pane 归属和转换规则见[修订后的双栏决定](aegis/adr/implemented/feature/2026-12-03-dual-pane.md)。以下数字属于固定列表的初版，不覆盖新增的双侧模式组合、媒体卡或列表列设置。

隔离专项 10 项及原有标准流程 15 项、关闭恢复 5 项、标签窗口 21 项、缩放 7 项、快捷传送 10 项通过，共 68 项；工作区 253 项通过、2 项既有忽略。已查看 900×600 和 1200×800 实际渲染。一次标准回归未生成报告，保留该轮，并在同一候选独占重跑后通过全部 15 项；未将缺失报告当作通过。实现及证据位置见[双栏计划与结果](aegis/plans/2026-12-03-dual-pane.md)。当前为源码和 debug 验收候选，没有更新 build 8/9、安装或发布。

## 多个文件暂存区（交付分支源码）

已实现多个命名本地引用集合：文件菜单“加入暂存区…”收集，工具栏“暂存区”管理，可选择多个区复制／移动到打开时的活动栏目录。profile 内跨窗口共享、跨重启保留；最多 32 个区、合计 500 条引用。同路径同对象跨区只执行一次，同名不同源经冲突预检，失效或换对象整批阻断。复制保留引用，移动只按本次已记录的真实结果精确清理；跳过／失败／取消／跨卷保留源不清。移出、清空和删区不删除原件，后两项明确确认。

该轮 schema v2 及迁移前一致性备份、失败回滚和多进程竞争有 22 项专项；完整工作区 277 项通过、2 项既有忽略，Clippy all-targets、默认 feature check、fmt 和 diff check 通过。暂存区 7 项及同 profile 真正重启 5 项、原有消费者 48 项原生回归通过，共 60 项。已查看 900×600 和 1200×800 实际画面；同对象编辑后预检及清空后的 Escape 缺陷均先复现再修复。精确证据见[验收记录](aegis/work/2026-12-03-file-trays/90-evidence.md)及[原始报告汇总](evidence/file-trays-verification.json)。当前 schema v3 保留暂存区两表，新增删除历史约束的证据见本轮工作台反馈记录。

仅源码与隔离原生候选，未安装或迁移日常 profile。设置 JSON 导出不含暂存区，完整 DB 备份包含；旧版需使用迁移前 v1 备份在恢复 profile 中运行，见[持久化决定与恢复步骤](aegis/adr/implemented/feature/2026-12-03-file-trays.md)。历史安全重试、性能残余长间隔及旧安全／远程集成验收继续单列。

## macOS 系统共享（交付分支源码）

工具栏与文件菜单共用系统 `NSSharingServicePicker`，后台核对冻结的本地选区与对象身份，系统决定可用服务。空选区禁用、两个精确文件 URL、取消重开、原生文件菜单共 4 项通过；三次取消由外部原生 Escape 驱动，关闭状态由生产 delegate 回调确认。实际系统弹层截图已查看，未选择真实投递目标。测试内不稳定的程序化关闭已移除，测试运行方式见[分享计划](aegis/plans/2026-12-03-native-share.md)，[原始报告](evidence/native-share-final.json)。正常安装包尚未更新。

本轮工作区 279 项通过、2 项既有忽略，Clippy、默认 feature 编译及格式检查通过；最终原生菜单 8 项和标准交互 15 项通过。菜单测试原先在合并关闭源窗口后继续等待其绘制，已将存活检查移到每次等待之后；目标标签完整性和源窗关闭断言保留，产品窗口逻辑没有变更。独立验收程序与性能 release 已保留，本轮 7.91 GiB 构建缓存已清理。最终证据和继续入口见[收尾记录](aegis/work/2026-12-03-remaining-wrapup/90-evidence.md)；性能低负载验收仍开放。

## 打开大目录时的实际响应

M1 Pro、32 GiB 的本机原生 release 窗口打开 10 万个空文件时，列表和网格在 17–35 毫秒内画出文件。已有文件和批量新建文件两种条件下，完整排序在 0.45–1.22 秒内可见，加载中 `⌘L` 从预定输入时刻到路径框获得焦点用了 8.5–55.0 毫秒。10 万项列表的最长帧间隔为 81.2 毫秒，全部规模的最大值为 95.7 毫秒。范围覆盖本地 APFS、空选区和名称排序。[完整测量与截图](evidence/directory-responsiveness.md)

每次目录交付至多处理 64 项。连续监听事件在当前读取的排序提交后触发下一轮刷新，网格重访在稳定顺序中恢复滚动位置。工作区 215 项测试和 21 项原生标签窗口回归通过。[原生回归](evidence/directory-refresh-and-anchor.json)

后续扫描中改查询和排序的压力测试确认：后台持有旧条目快照时，流式追加会深克隆整个已读前缀。现已改为 64 项共享块，至多复制 63 项未满末块；整批转换保持在后台。100k 压力场景的共享追加更新中位数由列表 5.710 ms、网格 5.434 ms 降为三轮中的 0.0269–0.0283 ms、0.0182–0.0236 ms。机制回归、完整工作区测试、29 项原生消费者检查及最终 Clippy/fmt 通过。[分块快照与完整对照](evidence/directory-snapshots.md)

同一 Pane 的投影现合并为一个运行任务和一份后续需求，保留终态、最新 replacement、查询的 150 ms debounce 及快照配对。最终同夹具 100k 压力轮，列表投影完成由 87 次 / 88.696 ms 前台总耗时降为 11 次 / 10.877 ms，网格由 30 次 / 28.686 ms 降为 11 次 / 11.020 ms；较近的旧二进制控制轮为 25 次 / 45.184 ms 和 24 次 / 21.795 ms。最终工作区 234 项通过、2 项既有忽略，29 项原生行为、独立审查及代码检查通过。完整轮次和比较条件见同一[快照报告](evidence/directory-snapshots.md)。

旧 360.820 ms 帧间隔、21.916 秒帧缺席及 1.031 秒 heartbeat 缺口缺少同期 CPU/线程证据，仍保留历史未归因状态。2026-12-03 用户恢复性能收尾后，foreground journal 已完成 release 原生验收；进一步加入仅诊断开启的主线程 CPU 时钟，在同夹具普通／压力／无 CPU 探针对照及只读线程观察四轮中，24 场景功能通过且 journal 无丢失。

此次 100k 列表 prepaint 的 89.676 ms wall 时间仅消耗 2.547 ms CPU，普通轮 request_layout 的 140.391 ms 仅消耗 2.339 ms CPU；266.214 ms 帧间隔内主线程累计运行 15.496 ms。同期内核状态与 414 个 CPU 对照点支持调度竞争造成的非 CPU 延迟。机器为 8 逻辑核、32 GiB，load average 约 228–315、swap 使用约 21 GiB；未修改用户其他应用或平台调度。关闭 CPU 探针的对照也出现 1.467 秒帧间隔，不能当作性能验收通过。

当前完成了可复现长绘制阶段的 CPU／等待区分，没有新增产品性能修复。低负载下的普通／压力延迟验收及历史异常仍开放；保留独立 release 与同夹具复验入口，待主机处于正常负载后继续。两项既有性能机制修复有效，不能据此宣称全部卡顿消失。完整数据与解释见[journal 和 CPU 归因](evidence/directory-journal-20261203.md)。

## Rustyfiles研究与兼容改进

已完成[固定源码研究](research/2026-12-01-rustyfiles.md)，整理23项适用经验与接入位置。首批减少目录投影排序的重复分配，保留原排序、筛选、分组及身份语义；同机release合成10万项的Name、Kind、Name+日期分组中位数分别为332.99→67.32ms、455.48→73.18ms、745.59→154.05ms。完整样本与条件见[性能记录](evidence/rustyfiles-projection-benchmark.json)，该数据不包含目录扫描、启动和绘制。

此前的刷新专项验证了读取期间 8 次连续失效合并为一次尾随完整刷新，读中创建的文件随后可见。后续大目录实测另行检查排序提交和窗口绘制。[早期刷新专项](evidence/rustyfiles-refresh-native.json) · [大目录实测](evidence/directory-responsiveness.md)

本轮也完成目录/标签快速跳转：`⌘K`和工具栏入口打开Material弹层，搜索收藏、最多500条最近位置及所有窗口已开标签；Enter导航或精确激活标签，Escape关闭。收藏/最近按无损路径键合并；离线收藏保留并提示，失效最近目录跳过。`900×600`浅深色隔离原生渲染已查看，证据见[快速跳转验证](evidence/rustyfiles-quick-jump.json)。

工作区回归212项通过、2项忽略，Clippy/fmt通过；签名隔离QA的15项原生投影交互通过。刷新合并通过Pane状态单测及现有20项标签窗口原生场景；快速跳转专项测试和隔离原生场景另有[独立证据](evidence/rustyfiles-quick-jump.json)。详情见[研究验证汇总](evidence/rustyfiles-research-verification.json)。三项源码改进与性能进度一同保存在上述备份分支；未封装正常产品包或替换build 8。精确变更路径刷新、历史安全重试仍是单列候选；跨目录暂存区已在本次独立交付分支实施，不把23项研究清单写作全部已交付能力。

## 三点菜单闪退修复

build 8在GPUI更新内同步追踪NSMenu，嵌套事件循环重入AppCell并闪退。平台菜单现在由main run loop启动追踪，通过oneshot交付结果；标签三点菜单与系统文件菜单共用既有异步调用边界，保留原动作和转移提交逻辑。

菜单专项8项、标准15项、标签窗口20项通过；工作区201项通过、1项既有忽略，最终fmt与全feature Clippy通过。正常release构建成功，隔离签名QA包用于交互验收。原生选择框关联场景在首项检查前因`native picker AX tree unavailable`失败，尚无本轮选择框交互通过证据；不能据此断定是权限或产品缺陷。详见[菜单验证记录](evidence/native-menu-verification.json)。

正常build 8和build 9快捷传送候选均早于菜单修复，仍包含该缺陷；本次源码提交不表示已更新安装包、安装或重启应用。

## 第一阶段快捷传送候选

“复制到…”和“移动到…”共用菜单、目标选择与现有 core 执行链。支持最近成功目标、收藏、本窗口已打开目录、路径输入、异步系统选择与新建子目录；完成提示及历史详情在新标签定位真实输出。任务来源按 TaskId 隔离，最近目标由历史派生。下列第一阶段候选采用 schema v1；当前源码已升级至 v3，历史搜索、筛选和分页已在工作台反馈轮次实现。历史安全重试仍未实施。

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
| 安全复核 | [历史报告](evidence/core-security-rereview.md)中的 R1 废纸篓交接、R2 AI 批准目录绑定均已修复并通过[定向回归](evidence/2026-12-25-community-and-draft.md) | 尚需独立复核当前源码和实际调用方；旧报告只反映修复前的状态 |
| 真实系统输入 | 跨屏不同缩放、遮挡/悬停置前、全屏目标及真实鼠标出窗松手等未全部验收 | 在相应权限和显示环境具备时补[标签窗口记录](aegis/work/2026-11-28-tab-window-drag/20-checkpoint.md)中的实机证据 |
| SMB 真实 NAS | 多共享、保存重连和应用内浏览通过隔离挂载夹具；真实认证、断连及网络兼容性未测 | 用户实际连接 NAS 时验证系统认证与网络行为，依据实测补充 [build 19 记录](evidence/ui-feedback.md#十项追加反馈修复2026-12-04build-19) |
| 真实外置盘 | 系统属性、分类单测与 UI 夹具已通过；真实插拔和弹出未测 | 有真实设备时补插拔、刷新、打开及弹出证据 |
| 外部集成与发行 | 外部端点、VoiceOver语音、Developer ID、公证及公共更新渠道需要各自独立证据 | 进入对应集成或发行阶段时验收，当前仍为本地ad-hoc预览 |

上游 Material 独立 lib 测试还受 9 个缺失 conformance 素材及 2 个既有 theme 测试类型错误阻塞；应用工作区与上述原生回归通过。build 8 正常产品的版本、签名、进程路径和启动完成状态已核实；该轮真实鼠标拖动未自动化验收，当时 Orca AX 读取返回 permission_denied。同候选 AppKit 自有窗口事件投递、生产拖拽跟踪／窗口命中和 GPUI 派发已验证；后续开发包的实看记录见对应版本。后续任务应引用这些边界，不继承旧记录中的临时授权、进程号或未完成施工步骤。
