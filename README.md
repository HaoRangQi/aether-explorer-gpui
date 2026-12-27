<p align="center">
  <strong>简体中文</strong> · <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="packaging/macos/icon.png" width="88" height="88" alt="Aether Explorer 图标">
</p>

<h1 align="center">Aether Explorer GPUI</h1>

<p align="center">
  适用于 macOS 和 Windows 的原生文件管理器，支持双栏浏览、拼音定位和批量整理。<br>
  <strong>Windows x64 仍为预览版，部分功能存在兼容性问题或尚未完善。</strong>
</p>

<p align="center">
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft"><img src="https://img.shields.io/badge/preview-0.0.1--draft-176B87" alt="社区预览版 0.0.1-draft"></a>
  <a href="#快速开始"><img src="https://img.shields.io/badge/macOS_12%2B-Windows_x64-475569" alt="macOS 12+ 与 Windows x64"></a>
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml"><img src="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml/badge.svg" alt="构建与检查"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MITNC--1.1-167C6B" alt="MITNC-1.1 许可证"></a>
</p>

<p align="center">
  <strong><a href="https://haorangqi.github.io/aether-explorer-gpui/?lang=zh-CN">项目官网</a></strong> ·
  <a href="#快速开始">下载预览版</a> ·
  <a href="#功能概览">功能概览</a> ·
  <a href="docs/usage.md">使用指南</a> ·
  <a href="docs/README.md">文档</a> ·
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/issues">问题反馈</a>
</p>

![macOS 双栏工作台：左右两栏分别显示目录内容，底部箭头指向传送目标](site/assets/screens/feature-bigscreen-dual.webp)

## 快速开始

社区预览版 [v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) 对应源码 `35447fc`。首次安装 Mac 版推荐 **DMG**；Windows 请选 **x64 便携 ZIP**。下载时请一并保存同一行的校验文件。

| 平台 | 下载 | 校验文件 |
| --- | --- | --- |
| macOS 12+ | **[DMG 安装包](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-build4.dmg)** | [SHA-256](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-build4.dmg.sha256) |
| macOS 12+ | [ZIP 手动安装](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-build4.zip) | [SHA-256](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-build4.zip.sha256) |
| Windows x64 | **[便携 ZIP](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-windows-x64.zip)** | [SHA-256](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v0.0.1-draft/Aether-Explorer-GPUI-0.0.1-draft-windows-x64.zip.sha256) |

两端均为预览版。请对照[发行说明与校验值](docs/releases/0.0.1-draft.md)核实下载来源，校验不一致时不要打开。

### macOS · Apple Silicon 与 Intel

通用包 `0.0.1-draft / build 4` 使用 ad-hoc 签名，未使用 Developer ID，也未经过 Apple 公证。

在下载目录中校验 DMG，看到 `OK` 后打开它，将 `Aether Explorer GPUI.app` 拖入“应用程序”。

```sh
shasum -a 256 -c Aether-Explorer-GPUI-0.0.1-draft-build4.dmg.sha256
```

选择 ZIP 时，把命令末尾的 `.dmg.sha256` 换成 `.zip.sha256`，通过后解压再拖入“应用程序”。如果首次打开被拦截，确认来源和摘要无误后，再到“系统设置 → 隐私与安全性”允许打开。

> **处理重要文件前请先备份。** 公开的 build 4 尚未包含[废纸篓修复](docs/STATUS.md)（`1e38fdd`）。如果其他人也能重命名上级目录，系统收到的文件可能与选中的不同。请避免在这类目录中移到废纸篓、撤销新建或复制，以及替换已有文件。

在“设置 → 关于与更新 → 检查更新”获取社区更新。Sparkle 使用 Ed25519 验证更新包和更新源。已核对两种架构，尚未在 Intel Mac 上启动，也未用公开包实测 build 3 → 4 自动升级。

<details>
<summary>已有源码？从终端安装最新社区版</summary>

退出正在运行的 Aether，在仓库根目录执行：

```sh
bash scripts/install-community.sh
```

脚本下载最新社区 ZIP，验证摘要和应用签名，默认安装到 `/Applications`。替换前会备份旧应用，安装失败时可回退。用 `--dir` 指定安装目录，`--no-open` 跳过自动启动。

</details>

### Windows x64 · 便携预览版

需要 Direct3D 11 和 Microsoft Visual C++ 2015–2022 Redistributable（x64）。便携包未签名。在下载目录打开 PowerShell，运行以下命令，把 `Hash` 与同名 `.sha256` 文件中的摘要对照：

```powershell
Get-FileHash .\Aether-Explorer-GPUI-0.0.1-draft-windows-x64.zip -Algorithm SHA256
```

校验通过后，**完整解压到可写目录**，运行 `aether-gpui.exe`。请保留同目录的 `aether-plugin-host.exe`、`plugins/`、`LICENSE` 和 `THIRD_PARTY_NOTICES.md`。没有安装器或自动更新，升级时请退出应用后替换整个程序目录。

**部分功能存在兼容性问题或尚未完善。** PDF 和音视频请用系统默认应用打开，弹出外置设备请用 Windows 的“安全删除硬件”。已核对包内文件，独立桌面操作尚未验收。详见 [Windows 说明](docs/windows.md)。

## 功能概览

Aether Explorer 基于 Rust、GPUI Kit 和 Material Design 3 构建。日常浏览、整理和预览不需要配置 AI 或远程服务。以下以 macOS 为例，截图使用中文界面。

### 用双栏整理两个目录

比如把“下载”里散落的照片归入项目目录：

1. 按 `⌘4` 开启双栏，左栏打开“下载”，右栏打开目标目录。两栏各自保留视图、搜索、选区、历史和滚动位置。
2. 左栏按 `⌘2` 切到网格，查看图片和视频缩略图。选中文件后按空格用 Quick Look 预览，右栏仍可保持列表视图。
3. 在左栏底部点“复制”或“移动”，目标自动填为右栏目录。核对方向和路径后提交，在任务列表查看已完成项、传输字节和最近完成的任务。

**来源不止一个目录？** 选中文件，右键选择“加入暂存区…”。可以建多个命名暂存区，收齐后统一复制或移动。暂存区只保存引用，清空它不会删除原文件。[体验优化版 B](docs/usage.md#体验优化版-b) 也可直接从选区暂存，首次无需命名。点“完成”继续收集；到目标目录后，打开暂存区，勾选要传送的区并核对底部路径。

| 网格预览 | Liquid Glass 透出桌面 |
| --- | --- |
| ![深色网格中的文件夹和大小信息](site/assets/screens/hero-03-views-grid.webp) | ![半透明侧栏和文件列表下方的桌面背景](site/assets/screens/hero-05-glass-desktop.webp) |

### 找到文件，保留浏览位置

- **按名字定位**：聚焦文件区，输入 `xm` 或 `xiangmu` 定位“项目说明”，`cq` 或 `chongqing` 定位“重庆”。原文前缀优先，连续输入间隔不超过 1 秒，重复同一字母可循环定位。排序和筛选保持不变。
- **按层级浏览**：`⌘3` 切换到 Miller 分栏，单击目录在下一列展开。`⌘K` 跳到收藏、最近位置或已打开的标签，也可输入绝对路径或 `~/` 路径。
- **不离开列表看子目录（本机对照版 B4）**：按 `⌘1`，点文件夹名前的箭头。缩进行只能浏览；要选里面的文件，先双击进入文件夹。[展开与选择规则](docs/usage.md#在列表里展开文件夹b4)。
- **按标签归类**：从文件菜单分配颜色或自定义标签。首页提供七色标签、“所有标签”、驱动器容量和最近使用。移除最近记录不会删除文件。
- **分开处理多个项目**：右键复制标签，保留目录和视图。拖出标签栏可独立成窗，拖回另一窗口的标签栏可合并。标签还可以分组、折叠或改为垂直排列。

### 复制、压缩与撤销

复制、剪切粘贴和拖放通过检查后直接执行。同名时可选“同时保留”“跳过”“替换”或“取消”，选择仅对本次操作生效。**跨磁盘移动会复制并保留源文件**，请先核对结果。

**第一次压缩 ZIP**：

1. 在“设置 → 插件 → 官方提供”找到“ZIP 压缩”，审阅权限并安装启用。
2. 在“ZIP 压缩提供方”点“用于 ZIP 压缩”并确认。只安装插件还不能压缩。
3. 回到文件区重新打开压缩窗口，核对提供方和名称后提交。单文件默认追加 `.zip`。如果确认按钮不可用，点“选择压缩插件”检查提供方。

解压到当前目录时，同名项可以同时保留、跳过或替换。查看压缩包目录和制作 ZIP 是不同的功能。

**撤销与删除**：任务完成后在文件区按 `⌘Z`，可撤销最近的复制、新建、重命名、可恢复移动，以及有系统恢复回执的废纸篓操作。原位置已被占用时，恢复会停止，不会覆盖现有文件。

- 移到废纸篓会直接执行。永久删除默认关闭，开启后每次仍要单独确认。
- 被替换的旧内容、永久删除的文件和没有恢复回执的废纸篓记录不能在应用内撤销。最近一次操作不可撤销时，应用会说明原因，不会跳过它撤销更早的操作。

### 调整外观和工作台

- **主题与缩放**：默认跟随系统，也可固定浅色、深色或按时间切换。浅深模式分别保存配色。列表和网格支持 50%–200% 缩放，分栏为 70%–200%。
- **壁纸与玻璃**：在“设置 → 外观 → 壁纸与背景”选择本地图片或网址。按需安装“原生玻璃”或“壁纸折射”，再到“表面材质”开启 Liquid Glass 并选择来源。原生效果依赖系统支持，壁纸折射需要开启壁纸。
- **图标、配色与语言**：内置默认图标和中英文界面。“轻彩”图标、“国风雅色 2.0”的 10 组配色，以及法语、俄语、日语、韩语包可按需启用。
- **工具栏与快捷键**：在“设置 → 功能与快捷键”中拖动排序、录制快捷键或检查冲突。关闭工具栏上的入口后，仍可从“更多文件操作”找到它，快捷键继续生效。

### 从 Finder、终端和网络位置打开

- **Finder**：在“设置 → 系统 → 访达服务”安装并启用官方插件，开启“加入访达服务”。在 Finder 中选中文件，再选“服务 → 在 Aether 中显示”。
- **终端**：从文件菜单打开当前目录或所选文件所在目录。可自选终端和启动脚本，启用前请先核对脚本来源与内容。
- **快速切换终端（源码版）**：右键或长按工具栏的终端图标，点选另一个应用。每个终端可[单独设置启动命令和脚本](docs/usage.md#为终端添加启动脚本)。切换时不执行命令。
- **SMB**：在侧栏“远程访问”选择连接服务器，输入 `smb://server` 或 `smb://server/share`。macOS 处理认证和挂载，多个共享分别打开标签。真实 NAS 的认证和断线重连仍待验收。
- **SFTP、FTP、WebDAV**：目前仅可浏览，不能写入。连接后，请求会发往所选服务器。
- **快速重连（源码版）**：“连接服务器”优先显示已保存的连接，按最近使用或保存时间排序。搜索名称、地址、账号或协议，只有一个匹配项时按回车即可连接。详见[使用指南](docs/usage.md)。

## 常用快捷键（macOS）

| 快捷键 | 操作 |
| --- | --- |
| `⌘T` | 新建标签 |
| `⌘N` | 按多窗口偏好新建窗口（新安装默认）或标签 |
| `⌘⇧N` | 新建窗口 |
| `⌘⇧T` | 恢复已关闭标签 |
| `⌘K` | 快速前往 |
| `⌘⇧R` | 打开智能操作（源码版） |
| `⌘Z` | 撤销最近的文件操作；不可撤销时说明原因，文本框中撤销文字 |
| `⌘L` | 编辑当前位置 |
| `⌘1` / `⌘2` / `⌘3` | 列表 / 网格 / Miller 分栏 |
| `⌘4` | 开关双栏布局 |
| `Tab` / `⇧Tab` | 文件区聚焦时切换活动栏 |
| `Space` | Quick Look 预览选中文件 |
| `⌘⇧.` | 显示或隐藏隐藏文件 |
| `⌘,` | 打开设置 |
| `⌘F` | 文件页搜索当前目录；设置页搜索设置 |
| `+` / `-` 或 `⌘`＋滚轮 | 缩放当前文件视图 |

“设置 → 操作指南”有 15 个主题，末尾列出你实际使用的快捷键。更多示例见[使用指南](docs/usage.md)：从多选目录、标签分组到自定义终端和恢复设置。

**源码版新增，尚未发包：**右键本地目录空白处，可把剪贴板文字保存为 TXT；多个任务同时运行时，可在任务列表查看总进度或全部停止。窗口大小与位置、文件夹估算和诊断开关的变化见[封版前复核](docs/evidence/feature-coverage.md)。

## 智能操作与隐私

**源码版提供，公开 build 4 仍是旧界面。** 在文件区按 `⌘⇧R`，或在工具栏、macOS“文件”菜单选择“智能操作”。以下三类操作无需配置模型：

- **智能整理**：选中文件后打开，先看“整理后”的文件夹和保留原位的项目。点文件夹检查内容，或选“调整去向”改分组、修改新文件夹名称、取消整组或单个文件。按类型整理时，目标文件同名就跳过。不选文件时，整理范围包括当前筛选结果中可重命名的项目，含屏幕外的项目。
- **智能查找**：试试“上个月修改、超过 100 MB 的视频”。可点条件标签增删筛选条件。查找只看本地目录的当前列表，不递归；点“整理查找结果”会用全部匹配文件替换原整理范围，先预览，不会直接移动。
- **软件操作**：预览“左侧列表，右侧网格”或切换隐藏文件的显示，点“应用更改”才生效。“安装与管理插件”只打开插件管理页，仍需自行审阅权限。

想给照片编号？在“智能整理 → 批量重命名”中输入 `上海旅行_`、选择 `001`，点“预览变更”即可看到 `上海旅行_001.jpg`。按当前顺序从 1 编号，保留扩展名。可单独改名，取消勾选不会重排其余编号。重名时请换前缀或名称再预览。

核对路径、勾选项和按钮上的文件数再执行。每次最多纳入 5,000 个候选项，计划最多 500 步，新建文件夹也算一步。结果见“操作历史”，只有支持撤销的记录才能撤回。[查看操作示例](docs/usage.md#智能操作源码版)。

**需要模型时**，在“设置 → AI 提供商”中选择提供商和模型并保存。新增时默认选择 Ollama；第三方模型可通过“接入 Magpie 网关”配置。**点“发送并生成计划”就会发送请求**，之后的确认只控制本地变更。

- **智能整理 → 用 AI 描述**：发送你的要求、项目名称、类型、完整路径和目标目录路径，不附带文件正文。没有选区或从查找结果转入时，需额外同意发送该范围内全部项目的信息。若勾选移到废纸篓的步骤，还须单独确认数量。公开 build 4 没有上述全范围发送确认，使用前请先选中需要的文件。
- **软件操作 → 用 AI 调整外观**：发送你的要求及主题模式、字号、字重、壁纸链接的当前值，不发送文件清单。可试试“改成深色，字号 16，字体加粗”。仅这四项可改，支持 12–20 px 字号、300–700 字重和 HTTP(S) 壁纸链接。预览可能需要下载壁纸。

修改要求或切换场景会使原计划失效。AI 设置变更会自动备份。在“设置记录”可导出变更前的配置，或只撤回该次涉及的字段；同一字段后来又改过时会提示冲突。

如果启用了 [AI 编解码插件](docs/plugins/ai-codecs.md)，它也能读取提示词和成功响应。

## 数据、备份与测试隔离

**macOS 默认位置**

- 数据库：`~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3`
- 缓存：`~/Library/Caches/com.aether.explorer.gpui/`
- 日志：`~/Library/Logs/Aether Explorer GPUI/`
- 凭据：macOS 钥匙串，服务名 `com.aether.explorer.gpui`

Windows 默认将 `aether.sqlite3`、`cache/` 和 `logs/` 存放在 `%LOCALAPPDATA%\com.aether.explorer.gpui`，凭据使用 Windows 凭据管理器。

### 换机还是完整备份？

- **迁移设置**：在“设置 → 文件行为”导出 JSON。终端历史、脚本、快捷键、收藏、最近记录、标签及连接信息会随配置导出。JSON 不含系统凭据、暂存区或壁纸图片，但可能含私人路径和命令，分享前请检查。导入后需重新填写密钥。
- **离线备份**：先退出应用，再复制 `aether.sqlite3` 所在的整个目录，包括 `plugins/` 和 `settings-wallpapers/`。后者保存 AI 设置修改与撤回所需的图片。备份不包含工作目录中的原文件或系统钥匙串。
- **回退版本**：公开预览版 build 4 使用 schema 7，当前源码使用 [schema 9](crates/aether-core/src/storage/migrations.rs)。迁移旧库前会自动备份。用旧版兼容的备份建立独立数据目录，保留升级后的原库。详见[迁移与恢复](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)。

设置导出时会合并常规偏好和声明式插件配置。数据库中两者分别写入 [`settings` 和 `plugin_registry`](crates/aether-core/src/storage/settings_io.rs)，不要只备份其中一张表。

### 在独立目录试用

`AETHER_GPUI_DATA_DIR` 接受绝对路径，将数据库、插件、缓存和日志放在指定目录。**它不是沙盒**：仍可操作真实文件，也不会隔离 macOS 钥匙串。复制日常数据库后，副本可能仍引用同一批凭据。测试时请用空配置和文件副本。

## 从源码运行（macOS）

安装 [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/)、[rustup](https://rustup.rs/) 和 Python 3.11+。仓库固定 Rust 1.99.1，随附插件还需 Wasm 目标和 `cargo-component`。Windows 请看[原生构建说明](docs/windows.md)。

首次试用建议使用临时配置和空白测试目录：

```sh
git clone --branch develop https://github.com/HaoRangQi/aether-explorer-gpui.git
cd aether-explorer-gpui
rustup target add wasm32-wasip1
cargo install cargo-component --version 0.21.1 --locked
preview="$(mktemp -d)" &&
  mkdir "$preview/files" &&
  AETHER_GPUI_DATA_DIR="$preview/data" ./scripts/run.sh --open "$preview/files"
```

只在 `$preview/files` 中放测试副本。后续需要使用默认配置时，运行 `./scripts/run.sh`；也可以指定启动目录：

```sh
./scripts/run.sh --open /path/to/folder
```

`run.sh` 构建并启动本机架构的开发包，默认使用 ad-hoc 签名。它与社区版使用相同的 Bundle ID（`com.aether.explorer.gpui`）和默认数据目录。

### 构建独立应用

按需要选择一条命令。生成 DMG 时脚本会重新构建应用：

```sh
./scripts/build-app.sh
./scripts/make-dmg.sh
```

默认输出为 `dist/Aether Explorer GPUI.app` 和 `dist/Aether Explorer GPUI.dmg`，同名产物会被替换。维护自己的更新源或准备正式签名、公证时，按[发布流程](docs/release.md)使用独立输出目录和新构建号。

## 开发与贡献

欢迎通过 [Issues](https://github.com/HaoRangQi/aether-explorer-gpui/issues) 报告问题或提出建议，也欢迎提交 Pull Request。界面问题请附截图、窗口尺寸与主题；文件操作问题请说明复现步骤和预期结果，并去除路径、密钥等私人信息。

`develop` 是默认开发分支。较大改动可从它创建临时 `feature/*` 或 `fix/*` 分支。复核公开包请使用[发行说明](docs/releases/0.0.1-draft.md)中的标签和提交；行为变更请同步[设计约定](DESIGN.md)及[对应文档](docs/README.md)。

常用检查命令：

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-docs.py
```

完整检查脚本 `./scripts/check.sh` 会在 Rust 检查前后清理 Cargo 构建产物。需要保留构建缓存时，分别运行上面的命令。

<details>
<summary>源码目录与插件开发</summary>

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

</details>

<details>
<summary>捕获真实原生界面</summary>

```sh
cargo build --locked -p aether-gpui --features visual-test
profile="$(mktemp -d)" &&
  AETHER_GPUI_DATA_DIR="$profile" target/debug/aether-gpui --capture "$profile/home.png" --capture-page home
```

也可指定 `--open /path/to/fixtures`，并使用 `--capture-mode grid|columns` 或 `--capture-page settings|history|storage`。这些入口仅在 `visual-test` feature 下可用。系统授权、输入法和安装包行为由对应集成场景验收。

</details>

## 文档

- [日常使用指南](docs/usage.md) · [English guide](docs/usage.en.md)
- [当前交付与验收状态](docs/STATUS.md)
- [文档索引](docs/README.md)
- [插件开发指南与公开 API](docs/plugins/README.md)
- [产品定位](PRODUCT.md)与[界面设计](DESIGN.md)
- [架构决策与实现记录](docs/aegis/README.md)
- [原生交互与验证证据](docs/evidence/README.md)

## 许可证与致谢

项目原创部分采用 [MIT + No Capture 许可证（MITNC-1.1）](LICENSE)。已按其他条款发布的版本仍适用原许可；上游代码、第三方组件和资源，以及另有独立许可的 SDK 与示例，保留各自的许可。详见 [第三方许可声明](THIRD_PARTY_NOTICES.md)。

感谢 [GPUI Kit](https://crates.io/crates/gpui-kit)、[GPUI Kit Material](https://crates.io/crates/gpui-kit-material) 与 [Sparkle](https://sparkle-project.org/) 提供的基础能力。文件工作流也参考了 [Rustyfiles](https://github.com/gelenmedya/rustyfiles)，具体取舍见[调研记录](docs/research/2026-12-01-rustyfiles.md)。
