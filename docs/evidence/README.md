# 验证证据

当前社区测试版为 [1.0.1-beta](../releases/1.0.1-beta.md)，包含 macOS Universal build 5 和 Windows x64 便携包。Windows 版部分功能存在兼容性问题或尚未完善，包级检查不等于桌面实测。当前验收范围见 [STATUS](../STATUS.md)。

**2027 年 1 月 1 日 · Apple Silicon 开发分支，阶段一**：[文件保护与撤销](core-security-rereview.md)覆盖 128 项回归；[目录响应与四栏窗口](directory-responsiveness.md)记录原生帧计时与 360 轮开关窗口；[设置搜索与操作指南](documentation-governance.md)记录 `s::` 跳转、多语言和双语手册校验。

**[12 月 31 日 · 开发分支 P6–P10](2026-12-31-midline.md)**：用示例试四栏工作集、目录对比、插件发现和本地规则。[双架构本地 build 3](2026-12-31-midline.md#双架构试用包复验)补验跨架构恢复、断连、同名换盘与更新中断；与社区发行分开编号。另见[10 万项滚动与四栏窗口回收](directory-responsiveness.md)。

**[12 月 31 日 · 遗留任务与开发分支验收](2026-12-31-backlog.md#本轮开发分支验收)**：10 个原生场景覆盖列表、预览、首页、历史、语言、远程连接与智能整理。另列需要设备或授权的验收和已结清的历史任务。原始记录见[迁移功能覆盖](feature-coverage.md)、[升级与文件操作验收](2026-12-25-community-and-draft.md)和[文档治理记录](documentation-governance.md)。追溯旧包请查[分阶段交付记录](../STATUS-history.md)。

本目录的历史 build 记录（包括 build 62）只反映各自采样时点。此前完整整合开发分支的过程见[2026-12-05 治理记录](documentation-governance.md#2026-12-05全部开发分支归并)；用户随后要求只保留 `develop` 的操作与核对见[2026-12-14 治理记录](documentation-governance.md#2026-12-14本地与-github-只保留-develop)。正常应用 build 8 与独立候选 build 9 仍按各自证据理解。

## 五套界面皮肤与外观方案（2026-12-30，本地开发包）

Apple Silicon 本地 release 构建（`3405125`）采用 ad-hoc 签名。签名验证与 ZIP 完整性检查通过。归档内有 11 个可选代码包，以及与源码逐字节一致的暮岚、晴屿、夜航、竹序 JSON。原版嵌在主程序中。用独立数据目录启动，确认原版窗口正常，四个随包皮肤已启用但没有抢占选择。此构建未发布。

在仅更新应用内指南前，用同一版皮肤代码和独立 SQLite 副本验证了两种升级：

- 无随包标记的旧配置：保留浅色、已选竹序、三套手动包和命名工作集，只新增随包暮岚。旧版本未记录的历史卸载意图无法恢复。
- 有随包标记的模拟旧配置：暮岚从 `0.1.0` 升到 `1.1.1`，晴屿仍禁用，夜航仍卸载，自改竹序仍为 `0.2.0` 且保持选中。

[原生窗口交互回归](../plugins/skin-plugins.md#在仓库外修改后用同一个宿主验收)共 31 项通过：场景与冷启动 11 + 3 项，外部包与重启回退 16 + 1 项。测试在 macOS 隐藏窗口中派发事件。另在实际 release 窗口核对了首次启动和三栏布局。

Windows x64 通过 `cargo xwin check --locked --offline -p aether-gpui --target x86_64-pc-windows-msvc`。构建脚本测试 13 项通过，9 项依赖 Windows 的测试未运行。还需在 [Windows 原生环境](../windows.md#原生构建)构建 ZIP 并验证解压启动、皮肤切换、外观方案和旧配置升级。

## 1.0.1-beta 发布核对（2026-12-28）

在 Apple Silicon 上直接启动两个社区包，指定同一临时文件夹和独立数据目录。全新 build 5 创建 schema 9，材质、侧栏和代码插件注册表为空。另一个全新目录先运行 build 4，确认它会自动装入工具栏玻璃；再连续启动两次 build 5，注册表和玻璃状态保持不变，schema 7 → 9 只产生一份旧库备份。四次打开均创建原生窗口，SQLite 完整性与外键检查通过。这里验证本地换包，不涉及 Sparkle 在线替换。

同一版界面的隔离窗口回归覆盖操作指南、媒体网格、大字号底栏、列表树形、插件批量安装与取消、工具栏布局及重启恢复。启用玻璃后模拟设备错误，工具栏恢复原材质；停用再启用插件能释放并重建纹理。官网使用单独的演示目录，未采集用户文件。

[Windows 原生作业](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/52138138098)运行 core 和 Windows 库测试，并复验目录操作期间的重命名保护。包内容、架构、签名与桌面验收边界见[发行说明](../releases/1.0.1-beta.md)。

## B4.2 多终端版（2026-12-27）

在 macOS 上用独立配置运行本地版（`2fc2f31`），11 个窗口场景共 57 组检查通过。[终端切换](../../crates/aether-gpui/src/ui_test/runner/terminal_switcher.rs)验证了右键、长按、Esc、窄窗添加后取消及移除前确认。给 Terminal 和 Otty 设置不同启动项，切换时没有生成输出文件；切回 Terminal 并单击后，文件内容为 `systemrow`，依次来自它的命令和脚本。重启后，两个应用各自的设置都还在。

[脚本场景](../../crates/aether-gpui/src/ui_test/runner/terminal_scripts.rs)用临时目录执行命令文件，核对执行顺序、停用、导出和源文件权限。另复验了设置搜索与控件、快捷键、应用选择、工具提示和操作指南。测试通过平台夹具执行命令，没有实际唤起 Otty 或 iTerm。旧配置归属、系统路径别名和导入审阅见[核心测试](../../crates/aether-core/tests/settings_customization.rs)。

## B4 列表树形版（2026-12-27）

**B4.1 紧凑列表（`846ce8d`）。** 在 macOS 独立窗口中，`zoom` 以相邻两行起点测得标准列表 100% 行距为 32 点，50% 到 100% 逐档增高。三个视图分别验证了按住 Command 时 0.25 行和累计 16 像素的滚动事件各改变一档，普通滚动不缩放。`list-columns` 验证拖动和取消后的列宽，两个重启场景验证缩放与列宽保存。`list-tree` 新增隐藏项场景，复核了列表、树形和网格截图。测试用窗口事件模拟滚动，实体鼠标和触控板的手感需在设备上体验。

在 macOS 上用独立配置和临时文件运行本机 B4（`af976c5`）。[树形场景](../../crates/aether-gpui/src/ui_test/runner/list_tree.rs)的 9 组检查通过。先勾选父目录，再单击子文件、收起目录，分别按 Delete 和 `⌘⌫`：没有新增任务，原件仍在。对照操作只点展开箭头，原来的勾选保留。另核对了多层同名项、键盘和框选、右键菜单、拖放、分支刷新及进入目录后的选择。

修复重开标签时误清空选区后，`dual-pane` 的 12 组检查通过，包括恢复两栏及活动侧。`list_tree` 的 10 项单元测试通过。复验可按[工作区动效](#工作区动效2026-12-26)运行 `list-tree` 和 `dual-pane`，每个场景使用独立配置。完整的 [18 项组合与性能测试](../research/2026-12-27-list-tree.md#怎样验证而不是只看箭头能不能动)尚未跑完，真实 NAS、外接盘和完整 VoiceOver 操作仍待实测。

## 地址栏与常用目录（2026-12-26）

Apple Silicon 隔离配置下运行 [path-suggestions](../../crates/aether-gpui/src/ui_test/runner/path_suggestions.rs)。用窗口内的键盘、指针事件依次打开两个项目的同名“设计稿”，再次访问其中一个，再进入“工作台”。确认双击铅笔全选中文路径，退格一次清空；常用目录排在仅访问过一次的目录前，文件、失效目录和当前位置不出现。输入 `sjg` 后用方向键和回车进入第二项，也可点击路径补全项。快速换词后立即回车只采用最后一次查询。在 740 × 580 点的窄窗口复核了建议显示与取消。清空最近记录后仍能看到收藏；无匹配不会跳转，打开不存在的路径不新增记录。

新增场景在同一栏重复从“工作台”前往“春季发布/设计稿”，验证关联优先。点 `…` 固定收藏目录后，它排在关联之前；取消固定会恢复排序。忽略后拼音不再命中该目录，完整路径仍能找回并恢复推荐，收藏不变。输入路径前缀后立即按 `Tab`，再按一次补到第二层，焦点留在输入框，回车才打开目录。

[存储测试](../../crates/aether-core/tests/recents.rs)覆盖 schema 7 和 8 升级时的备份、重启和移动后的偏好保留、衰减与清除。[匹配测试](../../crates/aether-gpui/src/state/path_suggestions.rs)覆盖名称优先级、拼音、`~/` 补全、隐藏项和取消。同期复验了 `toolbar-layout`、`home`、`quick-jump`、`tab-keyboard`、`pinyin-typeahead`、`native-experience` 和 `directory-gestures`。运行方式见[工作区动效](#工作区动效2026-12-26)，替换场景名并为各场景使用独立配置。

### 应用包升级与回退（2026-12-26）

在 Apple Silicon 上分别启动公开 build 4 和 `1c47081` 的本地调试包。用 `AETHER_GPUI_DATA_DIR` 隔离数据，用 `--open` 指向同一个测试目录。这里验证的是两个应用包读写本地数据的兼容性，不是通过 Sparkle 发行更新。

1. 在 build 4 开启“显示隐藏文件”、收藏“项目回归”，进入“交付”写入最近使用。退出后保留这份 schema 7 数据。
2. 用新包打开旧库副本。首次加载和重开都直接显示 `.hidden-example`，收藏按钮为“取消收藏当前目录”。数据库已迁至 schema 9，重开后仍只有一份自动生成的 schema 7 备份。
3. 将该备份复制到另一个空数据目录，命名为 `aether.sqlite3`，用 build 4 启动。旧版可打开收藏的目录；升级后的新库留在原处。备份、升级库和回退库的 SQLite 完整性及外键检查均通过。隐藏文件设置、收藏、最近使用及其时间戳、插件注册表一致；新库中旧访问记录的初始分值为 1,000。

首轮发现设置已写入，窗口却先按默认值扫描，刷新后才显示隐藏文件。`1c47081` 将[普通窗口首扫](../../crates/aether-gpui/src/app.rs)移到设置读取结束后，并加入[新窗口回归](../../crates/aether-gpui/src/ui_test/runner/toolbar_layout.rs)。修复后 `toolbar-layout`、`path-suggestions` 分别通过 23、8 项。`home` 和 `native-experience` 首次未获得应用焦点，改用独立配置串行运行后分别通过 13、9 项。

## 插件专项（2026-12-26）

[23 个随附插件的逐项复验](2026-12-26-plugins.md)区分了安装授权、真实功能输出、原生窗口和独立进程重启。远程筛选使用本机 WebDAV，访达服务使用隔离服务目录。

## 智能操作（2026-12-26）

在 Apple Silicon 上用独立配置、原生窗口和临时文件验收源码版。`efd7e7f` 的 `organize`、`smart-actions`、`ai-settings` 和 `ai-settings-reload` 共 21 项通过。按[工作区动效](#工作区动效2026-12-26)中的命令构建和运行，将 `AETHER_UI_SCENARIO` 换成以下场景名。每个场景使用新的 `base`，仅 `-reload` 重启场景沿用前一次的配置目录，另存 JSON 报告。模型请求只发给本机回环测试服务。

- [organize](../../crates/aether-gpui/src/ui_test/runner/organize.rs)：在 900 × 600 点窗口从快捷键和工具栏进入，核对整理前后、保留项、点选第二组后置顶、改派和排除。确认后检查实际文件去向、扩展名和跳号。切换场景或提供商后原授权失效；模型只收到一次请求，不含文件正文，复用编号规则后离线执行。改选移到废纸篓的步骤后必须再次确认数量。预览后新建同名目标目录，确认原件保留、目标为空、通知和历史均显示失败。
- [smart-actions](../../crates/aether-gpui/src/ui_test/runner/smart_actions.rs)：移除大小条件，先查 `Garden.jpg` 再改查 `Cover.jpg`。两次均命中一项，但旧预览作废，重新转入后只移动了 `Cover.jpg`。同目录其他图片和文稿保留。回执分别显示移动和建目录的数量，点击进入操作历史。无模型时先取消再应用双栏，核对两个面板的路径与视图，检查隐藏项设置落盘并在双栏生效，确认插件入口只打开管理页。
- [ai-settings](../../crates/aether-gpui/src/ui_test/runner/ai_settings.rs) 和 `ai-settings-reload`：核对当前场景的选中状态、请求范围、壁纸暂存、跨窗口同步与冲突、备份导出和按字段撤回。采样确认深色预览已变暗，撤回时不显示旧指令。另一窗口更换同一提供商的地址后，两个测试端点都没有收到新请求。重启后再查设置和记录。`provider` 验证未选提供商不能发送。
- `ui-followups`：先构建 `aether-plugin-host` 并按 `scripts/build-app.sh` 为其签名。空白菜单保留选区，输入框支持换行和拉伸。通过审阅安装并选择官方 ZIP 插件后检查压缩、冲突和自定义名称；将临时 ZIP 移入 macOS 废纸篓，从历史撤销后逐字节核对。

[核心测试](../../crates/aether-core/tests/organize.rs)覆盖既有目录、同名跳过、链接目标、被替换的来源、步骤依赖、逐步进度与 500 步边界。[默认场景的模型重命名与撤销](ui-build17-standard.json)为历史记录。外部模型的生成质量未在本轮测试。

`3da8e1c` 补齐了三个场景和操作按钮的辅助功能名称。已在 macOS 应用包核对名称与可见文字一致，`ai-settings` 也检查了当前场景的选中状态。完整 VoiceOver 操作仍待实测。

## 退出与关窗（2026-12-26）

修复前，空闲时按 `⌘Q` 和确认取消任务后退出都会在清理当前窗口时重复借用它，两个进程均异常终止（退出码 134）。`9c25921` 改为等窗口更新结束后再清理。[原生回归场景](../../crates/aether-gpui/src/ui_test/runner.rs) `quit`、`quit-after-task` 均正常退出（退出码 0），确认任务收尾前保留目录监听、收尾后取消监听。`close`、`closed-tabs` 同时验证了任务期间关窗保护、空闲时仅关闭目标窗口和恢复最后一个标签。另用默认功能的应用包打开智能操作、取消、从应用菜单退出并沿用原配置重启，未新增崩溃记录。

## 远程连接与历史记录（2026-12-26）

在 Apple Silicon 上用 `scripts/build-app.sh --debug` 构建 `cc16a29`，启动默认功能的本机应用。独立配置内预存了 4 条无凭据的示例连接。实际点击侧栏“连接服务器”，确认 1200 × 801 点窗口中的列表顺序与侧栏一致，搜索框、连接、编辑和移除入口均可见。此次界面检查未连接外部服务器。

- [remote-history](../../crates/aether-gpui/src/ui_test/runner/remote_history.rs)：在 900 × 600 点的 macOS 窗口检查首次新建、协议切换、粘贴地址、深浅主题。同名记录不会因按回车误连；列表超过四行时可以单独滚动，过滤和清空时搜索框不移位。从编辑或新建返回保留筛选。唯一匹配时按回车通过本机 WebDAV 打开指定目录，重新读库确认排序变化、记录数和配置版本不变。
- [review-fixes](../../crates/aether-gpui/src/ui_test/runner/review_fixes.rs)：只测试 WebDAV 草稿不写入连接。SMB 使用隔离挂载夹具，验证多共享、侧栏与列表重连不重复保存、编辑失败保留旧值、取消移除回到列表、确认后保留共享文件。真实 NAS 认证和网络中断重连仍需设备。

按[工作区动效](#工作区动效2026-12-26)的原生窗口命令分别运行，将 `AETHER_UI_SCENARIO` 设为 `remote-history` 或 `review-fixes`。每个场景使用新的空数据目录。

## 工作区动效（2026-12-26）

Apple Silicon 上使用独立数据目录和 macOS 原生窗口。[工作区动效场景](../../crates/aether-gpui/src/ui_test/runner/workspace_motion.rs)在 1200 × 800 点浅色窗口检查预览入场时文件区宽度不变、换文件不重播、关闭后可用 `⌘I` 重开，以及任务面板和提示的移动方向。900 × 600 点深色窗口核对双栏切换的中间帧颜色、快速反向和焦点归属。通过测试桥接切换“减少动态效果”，确认正在滑入的预览立即就位，恢复偏好后不重播。两种窗口均核对了实际画面。

[目录视图选中态](../../crates/aether-gpui/src/ui_test/runner/toolbar_layout.rs)已在玻璃工具栏上复验。浅色和深色下分别切换列表、网格、分栏，移开指针后从窗口截图采样，确认选中底色与另外两项明显不同。另检查了方向键循环切换、单个 Tab 停靠点和双栏视图互不影响。复跑此项时将下方的 `AETHER_UI_SCENARIO` 改为 `view-selection`。

复跑时用 `cargo build --locked -p aether-gpui --features visual-test` 构建，再运行以下命令。报告以 `passed` 字段为准。

```sh
base=$(mktemp -d)
env -u GPUI_HEADLESS GPUI_A11Y_ACTIVE=1 AETHER_GPUI_DATA_DIR="$base/profile" \
  AETHER_UI_SCENARIO=workspace-motion AETHER_UI_POLISH_CAPTURE_DIR="$base/shots" \
  target/debug/aether-gpui --ui-smoke "$base/motion.json"
jq -e '.passed' "$base/motion.json"
```

## 性能与稳定性（2026-12-26）

[本地复测与复现步骤](directory-responsiveness.md)区分目录加载、滚动、窗口资源、批量撤销与插件释放。原始 12 月 2 日窗口响应数据仍保留在同页。

## 社区升级、Windows 草稿与专项复核（2026-12-25）

[本轮验收](2026-12-25-community-and-draft.md)记录 Apple Silicon 隔离升级、Windows 草稿包、Safari 轮播以及 macOS 系统废纸篓的移入、恢复与同名冲突重试。废纸篓修复自 build 5 起随包提供。

## 历史专项与开发包

以下各节按当时的环境解读。“当前”“未完成”和分支名均限于对应记录；跨版本追踪请回到[交付状态](../STATUS.md)。

### 插件平台与独立开发闭环（2026-12-06 至 12-09）

[插件平台验收](plugin-platform.md)覆盖 SDK／CLI、真实 Wasm 算法、授权与恢复、独立进程重启及开发者修改后的插件，包含后续 build 39 的分发记录。[Windows 历史证据](plugin-platform-windows.md)包含特定候选在 Windows Server 2022 上的包合同与 Rust 用例。当前 x64 便携包的验证对象和限制见[发行说明](../releases/1.0.1-beta.md)。

### Windows 开发分支：侧栏插件（2026-12-05）

[侧栏插件验收](sidebar-plugins.md)记录当时官方／我的分类、独立 JSON 包安装、排序与入口增减、停用恢复、卸载重装和跨进程配置保留，包含宿主实际宽窄浅深窗口、26 项内部滚动及 Windows 交叉构建范围。该轮尚未建设代码插件 SDK，后续实现与存储升级以上方插件平台记录为准。

## build 20 开发包（2026-12-04）

目录 Cmd 单击新标签、Cmd 双击新窗口，设置新增操作指南，菜单复制组前移／选择组下移，双栏移动图标修正方向。[本轮验收](ui-feedback.md#目录手势操作指南与菜单优先级2026-12-04build-20)记录 6 份报告、52 项原生检查、失败修复及架构与复杂度。交付提交可用 `git log -1 -- docs/evidence/ui-build20-package.json` 定位。

| 证据 | 覆盖 |
| --- | --- |
| [包与启动](ui-build20-package.json) | 默认 features、arm64、ad-hoc；schema 4／revision 130 完整设置保持，首页与指南实看、build 19 回退路径 |
| [目录手势 8 项](ui-build20-directory-gestures.json) | List／Grid／Miller 单击标签、双击仅一窗口、长按第二击、源导航失效、文件多选、侧栏及 Home 目录 |
| [指南 7 项](ui-build20-operation-guide.json) | 分类入口、四组语言／主题／尺寸、展开收起及滚动、真实自定义键位和设置跳转、原分类编号 |
| [双栏 12 项](ui-build20-dual-pane.json)、[首页 9 项](ui-build20-home.json) | 独立状态与传送、宽窄布局、Miller 链及首页既有操作 |
| [主题菜单 8 项](ui-build20-theme-coherence.json)、[系统菜单 8 项](ui-build20-native-menus.json) | 复制／传送排在选择前，主题、级联、禁用态、AppKit 追踪及原动作 |

代表画面：[中文指南](ui-build20-captures/guide-zh-light-1200.png)、[英文窄窗](ui-build20-captures/guide-en-light-900.png)、[当前快捷键](ui-build20-captures/guide-shortcuts-zh-dark.png)、[复制组前移](ui-build20-captures/theme-forest-light-context.png)、[双栏方向](ui-build20-captures/dual-pane-wide.png)。真实 profile 截图只留本地，版本库截图均为隔离夹具。

## build 19 开发包（2026-12-04）

提交 `bf6dacf` 已推送至 `design/ui-demo-review-20261202`。十项追加反馈、52 项原生检查、工作区与定向回归、架构及复杂度说明见 [累计验收记录](ui-feedback.md#十项追加反馈修复2026-12-04build-19)。

| 证据 | 覆盖 |
| --- | --- |
| [包与启动](ui-build19-package.json) | 默认 features、arm64、ad-hoc 签名；schema 4／revision 112 完整设置保持；首页与系统菜单实看及回退路径 |
| [通知 7 项](ui-build19-notices.json)、[追加复核 5 项](ui-build19-review-fixes.json) | X 悬停暂停、菜单尺寸、Trash 真实恢复与失败重试、SMB 多共享及保存重连 |
| [永久删除 3 项](ui-build19-permanent-delete.json)、[预览 6 项](ui-build19-preview.json) | 独立确认、取消及真实删除；复制、滚动、浅深宽窄 |
| [粘贴撤销 9 项](ui-build19-paste-undo.json)、[结果定位 6 项](ui-build19-quick-transfer-results.json) | 冲突策略、真实字节、焦点与身份保护、实际输出 |
| [主题菜单 8 项](ui-build19-theme-coherence.json)、[系统菜单 8 项](ui-build19-native-menus.json) | 主题角色、级联、禁用态及 AppKit 菜单追踪 |

代表画面：[紧凑菜单与路径花瓣](ui-build19-captures/review-compact-menu-and-path-petal.png)、[暂停通知](ui-build19-captures/notice-hover-paused.png)、[SMB 应用内浏览](ui-build19-captures/review-smb-mounted-in-app.png)。SMB 使用隔离挂载夹具；真实 NAS 的认证、断连和网络兼容性尚未实测。build 18 的原锁屏依赖已由解锁后的首页实看关闭，见 [build 18 包记录](ui-build18-package.json)。

## 工作台与设置的累计反馈

早期 37 项反馈将双栏与展示模式分开，恢复首页，增加列表列配置、真实媒体大图、可复制详情、直接新建与重命名、历史查询和默认关闭的永久删除；设置继续收紧密度并统一主题层次。[累计记录](ui-feedback.md)按轮次保留这些反馈及后续 build 15–19 的验收；早期永久删除历史对应 schema v3 一致性迁移，AI 设置记录随后迁至 schema 4。

## 设置控件与背景层次

13 项数值设置改为滑块，颜色、字体和路径提供直接选择，文字内容通过明确编辑入口保存。底布、连续分组和当前值统一使用主题角色。[当前控件、36 项原生检查、实际截图与复验](settings-controls.md)覆盖拖动提交、键盘、历史清理、跨页重载及浅深宽窄；首轮手填控件的截图保留为历史记录。

## 主题与右键菜单一致性

内置卡片展示实际主题角色，浅色底布与阅读面加强同色系层次，深色高层容器轻微染色；右键、操作与打开方式菜单统一选中、文字、图标和状态色。[实际色值、42 项原生检查、最终截图与复验](theme-coherence.md)记录本轮修正及候选边界。

后续菜单柔化已降低大面积底色与勾选色强度；[新专项 8 项](menu-softening-native.json) 与最新浅深截图见同一记录文末，调整前的菜单图片保留为历史证据。

## 首轮 MD3 设置页

外观与文件行为已在合入功能交付的设计分支上实现：主题预览、浅深背景层次、连续分组与可打断分类动效。[实际截图、原生检查、动效样本与复验入口](md3-settings.md)覆盖两种窗口尺寸、配色保存、输入草稿、键盘和 Reduce Motion；工作台及其余设置的视觉轮次继续单列。

## 本地大目录的窗口响应

实测覆盖 900 × 600 原生窗口打开 1 千、1 万和 10 万项目录。分别记录首项绘制、完整排序绘制及加载期间 `⌘L` 获得焦点的时间，区分已有文件和刚批量创建文件两种条件。[测量、原始帧序列与复现步骤](directory-responsiveness.md)

扫描中修改查询和排序的后续测量复现了共享条目向量的整表复制。64 项分块快照降低了共享追加开销，并保留过期结果校验；三轮压力数据同时保留尚未归因的长帧。[快照机制、同夹具对照与消费者回归](directory-snapshots.md)

## Rustyfiles研究与投影源码改进

[研究报告](../research/2026-12-01-rustyfiles.md)核实固定源码的23项机制与适用性。首批投影优化的[完整release数列](rustyfiles-projection-benchmark.json)保留旧实现、中间反例和最终结果；只有内存投影被计时，不包含磁盘、启动或绘制。[验证汇总](rustyfiles-research-verification.json)记录212项工作区测试、fmt/Clippy与[15项原生交互](rustyfiles-projection-native.json)。报告采样时，投影、刷新合并和快速跳转源码位于 `develop` 未提交工作区，正常应用未替换；后续分支与交付状态见 STATUS。原生PNG为已查看的隔离采样，快速跳转的浅深色截图已随证据保留。

## 读取期间的目录刷新合并

[原生回归](rustyfiles-refresh-native.json)覆盖重复watcher失效、读中不取消、只安排一个尾刷及读中新增文件最终可见。受控慢读模拟的是Pane读取生命周期，不是人为延迟的10万目录I/O测试；报告不包含刷新时延或帧时间结论。使用单独隔离profile，正常build 8与用户数据未触碰。

## 目录与标签快速跳转

[专项证据](rustyfiles-quick-jump.json)覆盖`⌘K`/工具栏入口、收藏与最近位置合并、同名路径、离线收藏、过期最近目录、当前窗口和跨窗口精确标签激活、过滤、方向键、Enter、Escape以及`900×600`浅深色实际渲染。候选只来自已知位置，不建立全盘索引或第二份历史；截图是隔离 visual-test 构建，不代表正常 build 8 已安装或替换。

| 主题 | 截图 |
| --- | --- |
| 浅色 900×600 | [quick-jump-light](rustyfiles-quick-jump-captures/quick-jump-light-900x600.png) |
| 深色 900×600 | [quick-jump-dark](rustyfiles-quick-jump-captures/quick-jump-dark-900x600.png) |

## 原生菜单闪退修复源码

本批包含三点标签菜单和系统文件菜单的异步追踪修复。正常release构建通过，隔离签名QA包完成菜单8项、标准15项、标签窗口20项检查；没有生成build 10产品包，也未替换或重启正常应用。正常build 8及早于修复的build 9候选仍包含菜单缺陷。

| 内容 | 报告 |
| --- | --- |
| 根因、工作区201项、最终fmt/全feature Clippy、构建与验收边界 | [native-menu-verification.json](native-menu-verification.json) |
| 真实AppKit三点点击、停留更新、取消、拆窗、子菜单迁移及系统文件菜单动作 | [native-menu-final.json](native-menu-final.json) |
| 标准流程与标签窗口回归 | [standard](native-menu-standard.json)、[tab-windows](native-menu-tab-windows.json) |
| 原生选择框关联回归：首项检查前AX树不可用，未通过 | [native-pickers](native-menu-native-pickers.json) |

`native-menu-final.json`的输入描述保留了旧文案；实际回归代码对每次三点点击均投递AppKit事件，只有文件右键使用GPUI派发，汇总已注明。原始RED和构建日志留在本机；未将缺少最终采样依据的`native-menu-final.png`纳入清单。

## 快捷传送build 9候选

此候选完成第一阶段，未安装；正常build 8及用户profile保留。对应源码与后续菜单修复在`feat/quick-transfer`本批提交。第二阶段安全重试、第三阶段暂存篮未实施。

| 内容 | 报告 |
| --- | --- |
| 201项工作区测试、94项交互检查及边界 | [quick-transfer-verification.json](quick-transfer-verification.json) |
| 正常feature、签名、ZIP和隔离启动 | [quick-transfer-product-candidate.json](quick-transfer-product-candidate.json) |
| 目标选择、预检、复制/移动/新建与键盘 | [主流程](quick-transfer-final-quick-transfer.json) |
| 隐藏输出、Partial、撤销、并发刷新与身份 | [结果定位](quick-transfer-final-quick-transfer-results.json) |
| 两窗口逆序任务、最终像素锚点、历史待确认、12项批传送 | [归属与批传送](quick-transfer-final-quick-transfer-ownership.json) |
| 标准、界面、标签、操作审阅及提示 | [standard](quick-transfer-final-standard.json)、[polish](quick-transfer-final-polish.json)、[tab-windows](quick-transfer-final-tab-windows.json)、[operation-review](quick-transfer-final-operation-review.json)、[notices](quick-transfer-final-notices.json) |
| 单页标签派发与最终AppKit输入 | [派发](quick-transfer-final-single-tab-transfer.json)、[签名QA](quick-transfer-native-diagnostic.json) |

AppKit此前失败样本保留于[raw运行](quick-transfer-final-single-tab-native.json)和[签名运行](quick-transfer-final-single-tab-native-signed.json)，最终单独运行通过不说明此前波动根因已确定。Notice计时最终运行关闭定时段的同步PNG/AX保存，避免采样本身耗尽三秒；断言未放宽，产品计时未改。其余原始诊断留在本机，不将中间报告当最终结论。

## 已交付build 8

| 内容 | 报告 |
| --- | --- |
| 测试、原生检查、格式与Clippy汇总及验证边界 | [single-tab-verification.json](single-tab-verification.json) |
| 正常产品、签名、ZIP、配置保留及启动状态 | [single-tab-product-delivery.json](single-tab-product-delivery.json) |
| 未修复代码的标签边缘起拖误合并复现 | [single-tab-native-red.json](single-tab-native-red.json) |
| 两窗各3页，活动/非活动页、上下留白、重叠窗口及悬停 | [AppKit原生事件](single-tab-final-native.json)、[原生独立复验](single-tab-final-native-repeat.json)、[GPUI派发](single-tab-final-dispatch.json) |
| 普通整窗落点、取消、有效整窗合并 | [window-landing](single-tab-window-landing.json) |
| 标签重排、拆窗、模态拒收与所有权回归 | [tab-windows](single-tab-tab-windows.json) |
| 标准流程与界面回归 | [standard](single-tab-final-standard.json)、[polish](single-tab-final-polish.json) |

这些报告支持本批184项工作区测试与71项检查通过：5项向隔离进程自有窗口投递AppKit事件并经过生产monitor/poll/window_at_point，66项通过GPUI派发。二者均不替代真实硬件鼠标或双屏/全屏验收。整体迁移仍未完成；上游Material独立lib测试的既有缺失素材和类型错误边界保留。build 6菜单[汇总](menu-placement-verification.json)与build 7落点[汇总](window-landing-verification.json)保留为历史证据。

## 代表截图

| 观察对象 | 保留的实际渲染 |
| --- | --- |
| build 51 非拼音优化 | [大文件图标](plugin-platform/build51-large-file-icons.png)、[三视图滑条](plugin-platform/build51-grouped-view-sliders.png)、[终端 App 图标](plugin-platform/build51-terminal-application-icons.png)、[权限／诊断／初始设置](plugin-platform/build51-privacy-diagnostics-initial.png) |
| 设置数值滑块与连续分组 | [浅色 1200×800](settings-controls-captures/settings-controls-dimensions-light-1200.png)、[深色 900×600](settings-controls-captures/settings-controls-dimensions-dark-900.png) |
| 当前 HSL 拾色控件 | [浅色 900×600](settings-controls-captures/settings-controls-colors-light-900.png)、[深色 900×600](settings-controls-captures/settings-controls-colors-dark-900.png) |
| MD3 外观页主题与真实文件预览 | [浅色 1200×800](md3-settings-captures/md3-light-appearance-1200.png)、[深色 1200×800](md3-settings-captures/md3-dark-appearance-1200.png) |
| MD3 文件行为连续分组 | [浅色 1200×800](md3-settings-captures/md3-light-files-1200.png)、[深色 900×600](md3-settings-captures/md3-dark-files-900.png) |
| build 9目标选择浅深色与完整操作按钮 | [浅色1200×800](quick-transfer-final-captures/quick-transfer-light.png)、[深色900×600](quick-transfer-final-captures/quick-transfer-dark-compact.png) |
| build 9历史身份待确认与新标签结果 | [历史待确认](quick-transfer-final-captures/quick-transfer-legacy-confirmation.png)、[结果选区](quick-transfer-final-captures/quick-transfer-result-selected.png) |
| build 8双多标签窗口仅移动一页 | [源保留其余页](single-tab-final-native-captures/single-tab-source-siblings.png)、[目标插入一页](single-tab-final-native-captures/single-tab-target-inserted.png) |
| 历史build 7非标签区落点与真正标签栏合并 | [非标签区目标](window-landing-final-targeted-captures/non-strip-release-target.png)、[标签合并后](window-landing-final-targeted-captures/actual-strip-merged.png) |
| build 6贴顶长列表，浅深色 | [深色紧凑](menu-placement-final-open-with-placement-captures/cascade-top-dark-compact.png)、[浅色](menu-placement-final-open-with-placement-captures/cascade-top-light.png) |
| build 6贴顶短列表，管理入口完整可见 | [深色紧凑](menu-placement-final-open-with-placement-captures/cascade-top-dark-compact-short-list.png)、[浅色](menu-placement-final-open-with-placement-captures/cascade-top-light-short-list.png) |
| build 6真实应用图标 | [窄窗口管理框](menu-placement-final-open-with-icons-captures/app-icons-dialog-dark-compact.png) |
| 历史build 3分类与设置层次 | [分类](category-settings-delivery-captures/categories-images.png)、[设置](category-settings-delivery-captures/settings-light-appearance-1200.png) |
| 历史普通提示与终端恢复 | [倒计时](notice-final-captures/notice-countdown-middle.png)、[终端恢复后的产品窗口](terminal-reopen-product-native.png) |

上表之外还保留被历史Markdown报告直接引用的少量截图，具体以清单为准。截图支持其对应候选的观察，不以历史截图证明当前实现。

## 保留规则

[manifest.json](manifest.json) 的 `releaseTag`、`currentBuild`、`releaseCommit` 标识公开版本、macOS 构建号和打包源码；`implementationRef` 与 `implementationBaseCommit` 标识最近一次功能复验的分支和源码。未指定开发包或新候选时，相应构建号为 `null`。`currentReports` 是当前查阅入口，`historicalReports` 保留 2026-12-13 清单原有的报告分组，`assets` 枚举所有入库证据（含本页，不含忽略规则和清单本身）。

报告的版本、日期与验证方式决定它能证明什么。`IMPLEMENTATION-STATE.json` 是 2026-11-27 快照；build 51 的[完整检查](plugin-platform/build51-checks.json)与[原 48 项验收](../aegis/work/2026-12-10-build50-non-pinyin-optimization/80-item-acceptance.md)只适用于当时的范围。保留失败、诊断与交付快照，不能凭文件名中的 `passed` 判定现状。

build 57 拼音全场景直派发记录与 10k 测量见 [完整 runner 报告](plugin-platform/build57-pinyin-direct-dispatch-20261212.json) 和[测量 JSON](plugin-platform/build57-pinyin-direct-dispatch-20261212.measurements.json)，渲染快照见[报告图像](plugin-platform/build57-pinyin-direct-dispatch-20261212.png)。报告明确记录非激活窗口 GPUI 事件派发边界，不代表原生 AppKit 激活或系统 IME 候选窗验收。

build 58 是当时的本机交付包；其签名、ZIP、运行进程、profile 与 release `visual-test` 见[build58 交付证据](plugin-platform/build58-delivery.json)。拼音原生窗口 runner 的 13/13 markers、10k 测量与渲染快照见[报告](plugin-platform/build58-pinyin-native-20261212.json)、[测量](plugin-platform/build58-pinyin-native-20261212.measurements.json)及[快照](plugin-platform/build58-pinyin-native-20261212.png)；报告确认 native window activation。测试使用 `TestInput` 的 preedit／commit 协议，未自动化真实 macOS 系统 IME 候选窗。正式公证与权限连续性仍需单独验收。

原始截图流、AX树、日志、临时profile、数据库、应用包和下载物仍留在本机。`.gitignore`默认忽略新产物；保留JSON或图像时，先人工检查内容，再用`git add -f`明确加入，并同步清单。已有历史报告引用的原始日志以本地路径标注，不伪装成检出后可用的链接。本轮没有删除原始证据。

在项目根目录运行：

```sh
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
```

检查器只验证Git中的文档相对链接、证据清单完整性、JSON语法和Aegis索引路径；不访问外网、不启动应用，不判定报告结论是否充分。它使用Git索引识别入库内容，新增文档及证据须先暂存。本地`check.sh`和CI均在Cargo检查前运行这两条命令。
