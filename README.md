<p align="center">
  <strong>简体中文</strong> · <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="packaging/macos/icon.png" width="88" height="88" alt="Aether Explorer 图标">
</p>

<h1 align="center">Aether Explorer GPUI</h1>

<p align="center">
  面向 macOS 与 Windows 的原生文件工作台。<br>
  <strong>Windows x64 仍为预览版，部分功能存在兼容性问题或尚未完善。</strong>
</p>

<p align="center">
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml"><img src="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml/badge.svg" alt="构建与检查"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MITNC--1.1-167C6B" alt="MITNC-1.1 许可证"></a>
</p>

<p align="center">
  <strong><a href="https://haorangqi.github.io/aether-explorer-gpui/?lang=zh-CN">项目官网</a></strong> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#功能概览">功能概览</a> ·
  <a href="docs/README.md">文档</a> ·
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/issues">问题反馈</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/home-dark.png">
  <img src="docs/assets/readme/home-light.png" alt="Aether Explorer 首页：颜色标签、驱动器与最近使用" width="100%">
</picture>

Aether Explorer 使用 Rust、GPUI Kit 和 Material Design 3 构建，面向每天需要浏览目录、整理文件和预览媒体的用户。动态配色、浅深主题和可调密度贯穿整个工作台，文件、选区和操作结果始终是界面的重点。以下功能以 macOS 版为准，Windows 版的差异见 [Windows 开发说明](docs/windows.md)。

项目目前处于开发预览阶段。当前功能、开发包与整体验收进度见[当前状态](docs/STATUS.md)；此仓库是 GPUI 版本，使用独立的应用身份与数据目录。

## 功能概览

- **多视图与独立双栏**：列表、图片网格、Miller 分栏随时切换；左右栏分别保留目录、选区、搜索、历史与滚动位置。列表支持 9 种字段（含“上次打开”）的显隐、拖动排序与调宽；没有实际打开时间时显示 `—`。
- **标签与多窗口**：右键复制标签，保留当前位置与视图并独立导航；拖动标签重排，拖出标签栏成为独立窗口，再将窗口拖回目标标签栏合并，支持恢复已关闭标签。顶栏“＋”单击新标签，双击新窗口。
- **从常用位置开始**：首页用八块紧凑磁贴展示七色标签和“所有标签”，下方为驱动器和单行最近使用；成功打开的文件也会加入最近记录。`⌘K` 快速前往收藏、最近位置或已打开标签。
- **媒体预览与系统集成**：网格直接展示图片与视频缩略图，详情面板查看并复制文件信息；按空格使用 Quick Look，选中文件后可打开 macOS 系统共享面板或在终端中打开目录。
- **Finder 服务**：在设置 → 系统 → 访达服务安装并启用官方插件，打开“加入访达服务”后，可从 Finder 的“服务 → 在 Aether 中显示”把选区交给应用；关闭开关或禁用插件会移除服务。
- **文件整理工作流**：复制、移动、重命名、新建与归档操作配有冲突处理和操作历史。多个命名暂存区保存本地文件引用，便于分批收集、集中传送。
- **真实传输反馈**：复制、移动和粘贴进入统一任务列表，展示已完成项目、真实累计字节和未知总量状态；快速完成的任务仍可在“最近完成”中查看，不会伪造百分比。
- **中文文件定位**：文件区输入 `xiangmu` 或 `xm` 可定位“项目说明”，`chongqing`／`cq` 可定位“重庆”；中英数字混合名称也可从词段开头输入。原文前缀优先，1 秒内连续输入，重复同一单字母循环；定位会选中并滚动到文件，保留当前排序和筛选。
- **可调外观与自定义颜色**：主题模式默认跟随系统，也可固定浅／深色或按本地时间切换；浅色与深色分别绑定完整配色，主题切换不会重算所选颜色。列表／网格缩放范围为 50%–200%，分栏为 70%–200%。同时支持 Material Design 3 动态色、字体与字重、自定强调色、保存配色，以及细调文字、图标、背景等 15 项颜色与背景不透明度。文件区支持默认开启的 `⌘/Ctrl`＋滚轮缩放，并可在设置关闭。
- **壁纸与 Liquid Glass**：设置 → 外观 → 壁纸与背景可选择本地图片或图片网址，独立开关壁纸、调整模糊；关闭时保留图片和参数。按需安装“原生玻璃”或“壁纸折射”材质插件，再到表面材质开启 Liquid Glass、选择来源；原生效果取决于系统支持，壁纸折射需启用壁纸。
- **插件与语言**：默认图标内置常驻，轻彩等图标包按需启用和选择。“国风雅色 2.0”提供 10 组三色方案，茶白 · 绿灰 · 青磁使用黑字，其余 9 套使用白字。更多配色默认显示，没有可展示的主题时会提示开启相关主题插件。旧“中国色”安装数据保留，但不再显示或应用。中文、英文内置，法语、俄语、日语、韩语可安装官方语言包。第三方开发从[插件开发指南](docs/plugins/README.md)开始。
- **设置导航与工具栏**：设置侧栏默认收起子项，展开后按设置组浏览；搜索可直接定位某个控件。列表列和工具栏条目均可拖动排序，关闭工具栏条目会将其收进常驻“更多文件操作”。
- **快捷键与终端定制**：录制快捷键、检查冲突并恢复默认；宽窗两列，窄窗单列。自选终端保留为可删除的胶囊，启动脚本可逐行编辑、选文件、勾选启停和删除。
- **可选远程与 AI**：通过 macOS 连接 SMB 共享并在应用内浏览，也可只读浏览 SFTP、FTP、WebDAV 目录；AI 可生成文件操作计划，也可调整主题、字号、字重和壁纸。审阅差异并确认后执行，设置变更自动备份并可撤回。

文件管理默认使用本地数据。移除暂存引用或最近记录会保留原文件；永久删除默认关闭，启用后仍需独立确认。当前跨磁盘“移动”会复制并保留源文件，操作结果会明确说明。

## 快速开始

### 社区版安装

[v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) 是当前唯一的社区预览发行版，同时提供 macOS `0.0.1-draft / build 4`（Apple Silicon 与 Intel 通用）与 Windows x64 便携包。两个平台都不是正式发行包，Windows 仍处于开发预览阶段。

[发行说明与摘要](docs/releases/0.0.1-draft.md)对应源码 `35447fc`。macOS 包已核对两种架构，但未在 Intel Mac 上启动，也未用公开包实测从 build 3 自动升级至 build 4。本地 `develop` 的[废纸篓交接与失败恢复修复](docs/STATUS.md)尚未进入此包。

**macOS 12+**：从[发行页](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft)或[项目官网](https://haorangqi.github.io/aether-explorer-gpui/?lang=zh-CN)下载 DMG 和同名 `.sha256`，放入同一目录。校验通过后打开 DMG，将应用拖入“应用程序”。另有 ZIP 供手动安装。

```sh
shasum -a 256 -c Aether-Explorer-GPUI-0.0.1-draft-build4.dmg.sha256
```

社区版使用 ad-hoc 代码签名，未使用 Developer ID，也未经过 Apple 公证。首次打开若被 macOS 拦截，请先确认下载来源和摘要一致，再到“系统设置 → 隐私与安全性”允许打开；不要忽略来源不明或校验失败的包。

已有源码时，也可在仓库根目录运行安装脚本。它下载最新社区版的稳定别名，校验摘要和签名，安装失败时可回退：

```sh
bash scripts/install-community.sh
```

脚本默认安装到 `/Applications`，可用 `--dir` 指定目录，`--no-open` 阻止安装后自动打开。社区版更新包由 Sparkle Ed25519 签名；更新签名不能替代 Apple 公证。

**Windows x64（便携预览版）**：部分功能存在兼容性问题或尚未完善。应用内的 PDF 和音视频预览仍有限制，请用系统默认应用打开这些文件；移除外置设备时，请使用 Windows 的“安全删除硬件”。

下载 `Aether-Explorer-GPUI-0.0.1-draft-windows-x64.zip` 及同名 `.sha256`，核对 SHA-256 后完整解压，运行 `aether-gpui.exe`。请保留同目录的 `aether-plugin-host.exe`、`plugins/`、`LICENSE` 和 `THIRD_PARTY_NOTICES.md`。运行需要 Direct3D 11 和 Microsoft Visual C++ 2015–2022 Redistributable（x64）。便携包未签名，不含安装器，更新时需手动下载并替换整个目录。

## 常用快捷键（macOS）

| 快捷键 | 操作 |
| --- | --- |
| `⌘T` | 新建标签 |
| `⌘⇧N` | 新建窗口 |
| `⌘⇧T` | 恢复已关闭标签 |
| `⌘K` | 快速前往 |
| `⌘Z` | 撤销最近的文件操作；不可撤销时说明原因，文本框中撤销文字 |
| `⌘L` | 编辑当前位置 |
| `⌘1` / `⌘2` / `⌘3` | 列表 / 网格 / Miller 分栏 |
| `⌘4` | 开关双栏布局 |
| `Tab` / `⇧Tab` | 文件区聚焦时切换活动栏 |
| `Space` | Quick Look 预览选中文件 |
| `⌘⇧.` | 显示或隐藏隐藏文件 |
| `⌘,` | 打开设置 |
| `⌘F` | 文件页搜索当前目录；设置页搜索设置 |

文件区聚焦时，`+` / `-` 调整当前视图缩放，也可使用 `⌘`＋滚轮；滚轮缩放默认开启，可在设置 → 外观关闭。外观设置按列表、网格、分栏分组，缩放与尺寸统一用滑条调整；列表密度滑条保留宽松、标准、紧凑、极致 4 档。三个视图分别保存比例，可单独恢复默认。“多窗口模式”在新安装时默认开启：`⌘N` 新建独立窗口，关闭该偏好后改为新建标签；已有配置保留原选择。顶栏“＋”的单击／双击行为不受此偏好影响。

`⌘`＋单击目录在新标签页打开，`⌘`＋双击目录在新窗口打开。单击会等待系统双击间隔，双击不会额外新建标签。列表、网格、Miller 分栏、侧栏目录及首页驱动器／最近目录均支持；多选目录请用勾选框或 `Shift` 范围选择，`⌘`＋单击文件仍用于多选。

设置 → 操作指南按 15 个主题介绍浏览、标签窗口、视图搜索、文件操作、撤销删除、双栏、暂存区、预览、网络、终端、AI、壁纸配色和备份权限等功能，可逐组或全部展开。末尾的“当前快捷键”读取实际配置，并提供修改快捷键入口。文件菜单将复制与传送操作放在打开组之后，全选／取消选择／反选放在下方，不再显示“选择”标题。

### 查找和调整设置

设置标题下可搜索“壁纸”“字体”等中英文关键词，结果显示所在分类。点击或用上下键选择后按 Enter，直接展开并定位到设置；Escape 清空搜索。同一窗口离开再返回设置时，保留分类、子项展开状态和滚动位置。

设置 → 插件 → 官方提供中的已安装语言包会显示当前版本。与随附版本不同时，点击“安装随附版本”才替换翻译；应用升级和批量启用不会自动替换。界面语言仍在“外观 → 文字与语言”中选择。

设置 → 功能与快捷键 → 工具栏可调整入口顺序。关闭某项开关会将它收纳到“更多文件操作”中，功能和快捷键继续可用；“更多文件操作”始终显示，不能关闭。

设置 → 外观 → 右键菜单可直接选择“MD 菜单（默认）”或“系统菜单”。安装或启用系统菜单插件只提供可用性，不替你切换样式。设置 → 系统 → 权限与诊断页面分别显示权限、诊断和“初始设置”卡片；“还原初始设置…”位于该页面底部，会先列明范围，确认后恢复软件偏好；磁盘文件、收藏、标签、历史、远程连接、已保存的工作台方案和代码插件保留。

设置侧栏默认收起子项，点击展开按钮后按设置组浏览，点击组名可跳到对应区域；查找“主要文字”“字体大小”等具体控件时使用搜索。列表列和工具栏都通过拖动左侧手柄调整顺序，文件列表表头也可拖动重排，修改会自动保存。macOS Dock 图标菜单提供新建窗口、标签、常用位置、快速前往和设置；文件菜单中“永久删除…”紧跟“移到废纸篓”，默认关闭并受独立确认保护。

设置 → 插件 → 工作台方案中的“恢复内置工作台”只切回默认组合；“还原初始设置…”重置的范围更广，包含外观、快捷键、终端、声明式插件和 AI 配置等软件偏好。

### 排列标签与分组

顶栏切换按钮或“外观 → 标签布局”可启用垂直标签，水平布局仍为默认。左侧标签栏可收起为图标；右键标签可创建分组、加入或移出分组，组头支持改名、颜色、折叠、组内新建标签与解散。解散只移除分组关系、保留标签，不删除文件。拖动成员可在组间重排，拖动组头可移动整组；拆窗、并窗及重新打开已关闭标签保留组关系。`Ctrl+Tab`／`Ctrl+Shift+Tab` 切换标签并展开所属组。布局偏好跨重启保存，分组与打开标签沿现有的进程内会话生命周期，不自动恢复到新进程。

标签切换快捷键只在非文本输入区域生效，不打断搜索、路径或设置输入。分组名称框支持按 Enter 保存；非法名称保留编辑框并显示错误，Escape 取消而不改变分组。

### 自定义快捷键与终端脚本

设置 → 功能与快捷键中，点击按键胶囊录制新组合，使用行末按钮恢复该项，或一次恢复全部。终端启动行按勾选顺序合并为一次启动，简单命令以分号连接，跳过空行；保存并启用后，打开所选终端就会显示并执行，结束后可继续输入。支持自选 Otty；选择脚本不限后缀，在同目录显示 `./脚本名`。macOS 上可执行文件直接运行，不可执行的文本脚本按 shebang 指定的解释器运行，无 shebang 时使用 zsh，不修改原文件权限。启用任何脚本前需自行审查内容和来源；导入脚本保持待审阅状态，程序不会判断其是否安全。

文件行为中的“自定义终端命令”和“终端参数”兼容旧配置，两项内容都会作为命令执行；顺序为自定义终端命令、终端参数、已勾选的启动脚本，均受“启用终端自定义命令”总开关控制。新配置建议在“功能与快捷键 → 终端启动脚本”逐行管理。

### 整理文件与撤销操作

多选文件后在空白处右键会保留选区，并显示新建、粘贴和刷新等空白菜单；右键文件才显示文件操作。Material 与 macOS 菜单均采用更紧凑的尺寸。列表全部 9 种列支持表头升降序；“上次打开”读取应用记录，没有记录时显示 `—`。时间排序混排文件与文件夹，大小未知的 `—` 在升降序中都排最后。文件剪贴板为空时，粘贴显示灰色且不可操作。预览和显示隐藏文件按钮在开启时显示选中胶囊。新建及压缩提供可编辑默认名称，单文件默认 `文件名.zip`，提交名称后直接执行。解压支持同时保留、跳过和替换。操作通知先显示成功结果，失败数和原因在最后以红色显示；鼠标停在关闭按钮上时暂停消失和进度，移开后按剩余时间继续。

侧栏“外置磁盘”按 macOS 设备属性显示已挂载的外置卷，提供打开与刷新入口；没有设备时显示空态。系统卷、恢复卷、本地快照、网络挂载和磁盘映像不会列为外置磁盘。“存储空间”继续提供全部卷的容量总览。

复制、剪切粘贴和拖放在检查后直接执行。同名时显示来源与目标，选择“同时保留”“跳过”“替换”或“取消”；选择只对本次操作生效。传输目标框是可选的目录筛选／路径入口，已经选中目标后可以留空，不需要填写文件名。移到废纸篓直接执行，永久删除每次单独确认。`⌘Z` 可撤销复制、新建、重命名、可恢复移动及带系统恢复回执的废纸篓操作；恢复前检查对象身份，原位置已占用时保留双方并说明失败。最近操作不可撤销时会说明原因，不会改撤销更早的操作。替换已有内容、永久删除和缺少恢复回执的旧废纸篓记录无法在应用内撤销。

### 连接 SMB 共享

侧栏“远程访问”中选择连接服务器，输入 `smb://server` 或 `smb://server/share`。macOS 负责认证、钥匙串和共享选择；多个共享在不同标签中打开，挂载后沿用应用的本地文件浏览与操作。连接记录保存地址和用户名，密码由系统管理；点击已保存连接可重新挂载。当前已通过隔离挂载测试，真实 NAS 的认证和网络兼容性仍待验收。

## 用 AI 调整软件

先在设置 → AI 提供商中配置并明确选择提供商，再打开工具栏的 AI 助手。默认“文件”作用域使用当前选区；没有选区时使用当前目录已显示的项目。

Ollama 固定首位，新增提供商默认选中它；第三方模型推荐使用“接入 Magpie 网关”。点击刷新获取服务实际提供的模型，在下拉列表中搜索并选择一个模型。刷新草稿不会提前保存配置；更换服务地址后需重新选模型。

切换到“软件设置”，例如输入“改成深色，字号 16，字体加粗”，生成后查看旧值 → 新值，再点击“确认执行”。当前支持主题模式、12–20px 字号、300–700 字重，以及 HTTP(S) 壁纸图片链接；修改输入或切换作用域会撤销旧计划。

输入框默认显示 3 行，Enter 换行，可拖动右下角调高或缩回。等待时显示一段从左端缓慢增长的波浪，约 8 秒循环，表示正在处理；启用系统“减少动态效果”后静止。

在 AI 助手的“设置记录”、操作历史的“设置记录”，或设置 → AI 提供商 →“设置记录与回退”中，可以导出变更前配置或撤回一次变更。每条记录单独展示状态、时间、版本和对齐的前后值，操作位于条目底部；高亮跟随当前页面。撤回只恢复该次涉及的字段，保留之后修改的其他偏好；字段已被再次修改时会报告冲突。

## 从源码运行（macOS）

安装 [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/)、[rustup](https://rustup.rs/) 和 Python 3.11+。仓库固定 Rust 1.99.1，随附插件还需 Wasm 目标和 `cargo-component`。Windows 请看[原生构建说明](docs/windows.md)。

```sh
git clone --branch develop https://github.com/HaoRangQi/aether-explorer-gpui.git
cd aether-explorer-gpui
rustup target add wasm32-wasip1
cargo install cargo-component --version 0.21.1 --locked
./scripts/run.sh
```

直接打开指定目录：

```sh
./scripts/run.sh --open /path/to/folder
```

`run.sh` 会构建开发应用包并启动。默认产物使用本机架构和 ad-hoc 签名，适合本机开发与体验；正式分发还需 Developer ID 签名、公证与目标系统验收。

### 构建独立应用

```sh
./scripts/build-app.sh
./scripts/make-dmg.sh
```

`build-app.sh` 会替换 `dist/Aether Explorer GPUI.app`，`make-dmg.sh` 会重新构建并生成 `dist/Aether Explorer GPUI.dmg`。只有完整检查脚本 `./scripts/check.sh` 会在检查前后清理 Cargo 缓存。社区版和正式版请按[发布流程](docs/release.md)选择独立输出目录与新的构建号。

应用显示名称为 `Aether Explorer GPUI`，Bundle ID 为 `com.aether.explorer.gpui`。

## 数据与测试隔离

| 内容 | macOS 默认位置 |
| --- | --- |
| 应用数据库 | `~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3` |
| 缓存 | `~/Library/Caches/com.aether.explorer.gpui/` |
| 日志 | `~/Library/Logs/Aether Explorer GPUI/` |
| 凭据 | macOS Keychain，服务名 `com.aether.explorer.gpui` |

Windows 默认将 `aether.sqlite3`、`cache/` 和 `logs/` 存放在 `%LOCALAPPDATA%\com.aether.explorer.gpui`，凭据使用 Windows 凭据管理器。

将 `AETHER_GPUI_DATA_DIR` 设为绝对路径可隔离应用数据。以下为 macOS 示例：

```sh
AETHER_GPUI_DATA_DIR=/tmp/aether-gpui-preview ./scripts/run.sh
```

偏好统一保存在数据库的一份 Settings 文档中；终端历史、逐行脚本和快捷键随同一个 JSON 导入导出。旧版本配置通过显式选择文件导入，源文件保留；密钥需要在新应用重新填写。设置 JSON 不包含暂存区和壁纸图片。离线备份时，先退出应用再复制整个数据目录，保留数据库、`plugins/` 和 `settings-wallpapers/`。后者保存 AI 变更与回退所需的图像。

当前数据库为 [schema 7](crates/aether-core/src/storage/migrations.rs)。迁移旧库前会创建一致性备份；回退时用旧版兼容的备份建立独立数据目录，不覆盖升级后的数据。设置日志和内部快照保留在 profile 内，界面显示最近 100 条；文件历史的保留天数不影响它们。迁移与旧版本恢复见[AI 设置与恢复说明](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)。

远程连接和 AI 服务按需配置。启用后，请求会发送至你配置的服务；密钥存入系统凭据存储，不写入设置 JSON。

## 开发与贡献

欢迎通过 [Issues](https://github.com/HaoRangQi/aether-explorer-gpui/issues) 报告问题或提出建议，也欢迎提交 Pull Request。界面问题请附截图、窗口尺寸与主题；文件操作问题请说明复现步骤和预期结果，并去除路径、密钥等私人信息。

应用的主要代码分布如下；公开插件 SDK、CLI 与示例见[插件开发指南](docs/plugins/README.md)：

```text
crates/
├── aether-core              # 文件、存储、任务与业务规则
├── aether-platform          # 平台统一入口
├── aether-platform-macos    # AppKit、Keychain 与系统集成
├── aether-platform-windows  # Win32、Shell 与凭据管理
├── aether-plugin-protocol   # 插件进程通信协议
├── aether-plugin-runtime    # Wasm 组件运行时
├── aether-plugin-host       # 独立插件宿主
└── aether-gpui              # 界面、状态与原生交互验收
```

`develop` 是默认开发分支。较大改动可从它创建临时 `feature/*` 或 `fix/*` 分支。复核公开包请使用[发行说明](docs/releases/0.0.1-draft.md)中的标签和提交；行为变更请同步[设计约定](DESIGN.md)及[对应文档](docs/README.md)。

常用检查命令：

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-docs.py
```

<details>
<summary>捕获真实原生界面</summary>

```sh
cargo build --locked -p aether-gpui --features visual-test
AETHER_GPUI_DATA_DIR=/tmp/aether-gpui-capture \
  target/debug/aether-gpui --capture /tmp/aether-home.png --capture-page home
```

也可指定 `--open /path/to/fixtures`，并使用 `--capture-mode grid|columns` 或 `--capture-page settings|history|storage`。这些入口仅在 `visual-test` feature 下可用。系统授权、输入法和安装包行为由对应集成场景验收。

</details>

## macOS 更新渠道

社区发行使用固定的 GitHub feed：

```text
https://github.com/HaoRangQi/aether-explorer-gpui/releases/latest/download/appcast.xml
```

更新包和 appcast 使用 Sparkle Ed25519 签名，私钥只保存在 Keychain，公钥在 `packaging/macos/community-release.json`。社区版不使用 Developer ID，也不做 Apple 公证；首次安装仍可能需要按系统提示允许打开。

维护自己的正式更新渠道时，同时设置 feed 与 Ed25519 公钥：

```sh
export AETHER_GPUI_FEED_URL='https://your-release-host.example/appcast.xml'
export AETHER_GPUI_SPARKLE_PUBLIC_KEY='your-base64-Ed25519-public-key'
export AETHER_BUILD_NUMBER="${NEXT_BUILD:?Set a new build number}"
export AETHER_SIGNING_IDENTITY='Developer ID Application: Your Name (TEAMID)'
./scripts/build-app.sh
```

请将示例替换为自己的发布配置。Sparkle 更新签名与 Apple 应用签名分别管理；签名工具位于 `vendor/Sparkle/bin/`。

## 文档

- [当前交付与验收状态](docs/STATUS.md)
- [文档索引](docs/README.md)
- [插件开发指南与公开 API](docs/plugins/README.md)
- [产品定位](PRODUCT.md)与[界面设计](DESIGN.md)
- [架构决策与实现记录](docs/aegis/README.md)
- [原生交互与验证证据](docs/evidence/README.md)

## 许可证与致谢

项目原创部分采用 [MIT + No Capture 许可证（MITNC-1.1）](LICENSE)。已按其他条款发布的版本仍适用原许可；上游代码、第三方组件和资源，以及另有独立许可的 SDK 与示例，保留各自的许可。详见 [第三方许可声明](THIRD_PARTY_NOTICES.md)。

感谢 [GPUI Kit](https://crates.io/crates/gpui-kit)、[GPUI Kit Material](https://crates.io/crates/gpui-kit-material) 与 [Sparkle](https://sparkle-project.org/) 提供的基础能力。
