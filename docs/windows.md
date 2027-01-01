# Windows 开发与验证

Windows 使用现有共享 GPUI UI，由 `aether-platform` 选择 `aether-platform-windows`。Windows 系统服务集中在 Windows crate；代码插件通过同目录的独立 `aether-plugin-host.exe` 运行。macOS 实现及打包脚本继续独立维护。

**Windows x64 仍为预览版，部分功能存在兼容性问题或尚未完善。** 与 macOS 版相比，使用时请注意：

- 应用内的 PDF 和音视频预览仍有限制，请使用系统默认应用打开这些文件。
- 应用内暂不支持安全弹出设备，请使用 Windows 的“安全删除硬件”。
- 目前只提供便携 ZIP，没有安装器或自动更新。升级时请手动下载并替换完整目录。

[1.0.1-beta 发行说明与校验值](releases/1.0.1-beta.md)对应 `a313ed9`。完整解压后运行 `aether-gpui.exe`；数据与程序目录分离，默认保存在 `%LOCALAPPDATA%\com.aether.explorer.gpui`。共享源码和原生包的验证范围见[交付状态](STATUS.md)，不含独立桌面 GUI 验收。

## 2027-01-01 开发分支跟进

**Windows 功能、兼容性和打包流程继续跟进，仅不做 Windows GUI 实机测试；Intel Mac 继续暂停。** 本节对应本地开发源码，不是公开版 `1.0.1-beta` 的更新公告。

- **共享新功能**：12 种窗格布局与可恢复工作集、目录对比／去重／智能文件夹、本地整理规则、插件发现与组合包、JSON 皮肤与皮肤工作室、通用材质与壁纸折射、列表序号、历史日期筛选、代码高亮、SFTP 凭据管理、内置指南与多语言均沿用同一套共享实现。Apple 原生玻璃、macOS 服务与嵌入式媒体预览仍按平台能力区分。
- **Windows 输入**：`Ctrl+F`／`Ctrl+K` 输入 `s::壁纸 模糊` 定位设置，`s::恢复误删` 打开指南；兼容 `set:` 与全角冒号。`Ctrl+L` 输入路径，`Ctrl+单击`／`Ctrl+双击` 保持目录打开规则，`Ctrl+滚轮` 缩放，`Ctrl` 拖放强制复制，`Shift` 强制移动。默认快捷键映射到 `Ctrl`，不改用户自定义绑定。
- **平台文案**：空格按实际行为写为“用默认应用打开”，不称为 Quick Look；菜单使用文件资源管理器和回收站。指南说明 Windows 回收站需在系统中还原、SMB 共享名与端口 445、Windows 凭据管理器及安全删除硬件。中文、英文和五个随附语言包使用相同平台语义，搜索仍保留原来的稳定锚点。
- **打包资源**：Windows 包增加 `plugins/Discover/finder-classic.json`，供发现页按需安装；不混入四套随包皮肤，也不默认启用。11 个官方代码插件继续由公开 SDK 重建并校验。语言与轻彩图标等数据仍嵌入程序。

本轮编译、回归与缓存清理记录见[跟进证据](aegis/work/2027-01-01-windows-followup/90-evidence.md)。本机可以检查 Windows 全目标并交叉链接 PE，但没有原生 Windows PowerShell 与 SDK `fxc.exe`。**新的可分发 release ZIP 尚未生成**；需要将本提交送到 Windows runner，通过现有工作流原生制包。本轮没有推送、触发 CI 或发布，也不把 GUI 测试列为制包前置条件。

## 两个平台能做什么

- **共用**：列表、网格、Miller 分栏、双栏、暂存区、智能操作、地址补全、设置搜索和最近使用。公开版 `1.0.1-beta` 首次使用不会启用任何插件；升级保留已有选择。
- **展开文件夹**：Windows 只在可验证的本地固定盘普通目录显示展开箭头。UNC 共享、映射盘、回收站、重解析点和云占位目录不展开。缩进行只供浏览，先进入子目录再勾选。macOS 使用内置盘规则。
- **终端**：工具栏支持切换和独立配置。Windows 系统终端为 PowerShell；PowerShell 与 pwsh 可以运行启动命令，其他自选程序只打开目录。图标读取失败时保留所选程序并显示通用图标。
- **系统集成**：按实际盘符导航，回收站交给 Windows Shell。访达服务、iCloud 入口、macOS 原生菜单和 Sparkle 不是 Windows 功能。

## 原生构建

在 x64 Windows 上安装 Rust MSVC toolchain、Visual Studio Build Tools 的 **Desktop development with C++** 工作负载、Windows 10／11 SDK，以及 Python 3.11+。仓库的 `rust-toolchain.toml` 固定 Rust 1.99.1。从 Visual Studio 的 Developer PowerShell／x64 Native Tools 环境进入仓库后运行：

```powershell
rustup target add x86_64-pc-windows-msvc
rustup target add wasm32-wasip1
cargo install cargo-component --version 0.21.1 --locked
./scripts/build-windows.ps1
& "./dist/windows/Aether Explorer GPUI/aether-gpui.exe"
```

`cargo-component` 与 Wasm target 只需安装一次。脚本先通过公开 SDK 和 CLI 重建 `plugins/official.json` 中的可选插件，再使用 `Cargo.lock` 和 release profile 构建主程序及 Wasmtime helper；只接受原生 `x86_64-pc-windows-msvc` host。输出为 `dist/windows/Aether Explorer GPUI/` 及同目录下的 `aether-explorer-windows-x86_64.zip`。这是可解压运行的开发包；签名、安装器与自动更新发布流程尚未接入。

公开 ZIP 没有独立 DLL。开发构建仅在编译产生 DLL 时将其一并复制到程序目录。固定内容如下：

```text
Aether Explorer GPUI/
  aether-gpui.exe
  aether-plugin-host.exe
  LICENSE
  THIRD_PARTY_NOTICES.md
  plugins/
    catalog.json
    checksum.aether-plugin
    data-preview.aether-plugin
    selection-report.aether-plugin
    text-analysis.aether-plugin
    file-compare.aether-plugin
    archive-preview.aether-plugin
    image-info.aether-plugin
    zip-archive.aether-plugin
    refraction.aether-plugin
    ai-codec.aether-plugin
    remote-visibility.aether-plugin
    Materials/
    Skins/
    Themes/
    Discover/
      finder-classic.json
```

`Skins/` 是开发分支新增的[皮肤目录](plugins/skin-plugins.md)，不在公开版 `1.0.1-beta` 中。构建时复制 `mulan.json`、`qingyu.json`、`yehang.json`、`zhuxu.json`。原版嵌在主程序里，不依赖这四个文件。`Discover/` 的访达 · 经典只提供给发现页，用户确认安装后才应用。

`catalog.json` 列出的 `.aether-plugin` 文件是“官方提供”分类的可选安装源，使用同一公开包格式与权限流程。用户在设置中审阅后启用。helper、目录或所列包缺失时构建失败，旧目录中未列出的包不会混入。插件开发流程见[代码插件指南](plugins/code-plugins.md)。

release 入口使用 Windows GUI subsystem，正常启动不附带控制台窗口；debug 保留控制台用于诊断。macOS 上产生的交叉 debug exe 仅用于编译／链接检查，不能代替上面的原生 release 开发包。

资源管理器、任务栏和通知区域共用嵌入主程序的 Aether 图标。侧栏「设备」、标签和地址栏按 Windows 的实际盘符显示（如 `C:`、`D:`）；「位置 → 回收站」打开 Windows 自带的回收站。macOS 专用的「应用程序」目录和 iCloud 云盘入口不显示。

每次有效构建开始时替换 `dist/windows` 的旧 Windows 产物，并在结束时删除专用临时目录 `target/windows-package`。失败时不保留旧包或半成品。脚本不清理共享 `target`、其他平台产物或用户设置；若输出父目录或旧输出树包含 junction／symlink，会拒绝清理。运行中的 exe 可能阻止替换，请先关闭旧实例。

## Shader 与运行依赖

当前锁定的 GPUI Kit 0.11 使用 `gpui-pre-windows` 0.3.14。它的 Windows release 构建通过 Windows SDK 的 `fxc.exe` 编译并嵌入 HLSL shader；若自动发现失败，在构建前将 `GPUI_FXC_PATH` 设置为已安装的 `fxc.exe` 完整路径。debug renderer 会从构建机的 Cargo registry 读取 shader，因此脚本不打包 debug 产物。GPUI Kit 图标与本项目内置 SVG 已嵌入，无需复制源码资源目录。

运行机器需要可用的 Direct3D 11 图形环境及 Microsoft Visual C++ 2015–2022 Redistributable（x64）。脚本复制 release 目录实际产生的 DLL，不打包系统 DLL、显卡驱动或 Visual C++ runtime；缺少 runtime 时安装 Microsoft 官方 Redistributable。请在独立于开发环境的 Windows 机器检查 zip，确认不存在开发机路径依赖。

## 自动检查

core 的符号链接测试还需要启用 Windows Developer Mode，或授予运行账户 **Create symbolic links** 权限；这些原生测试不会因权限不足而跳过。CI runner 也必须具备此权限，以首次原生执行结果确认。

在同一 Windows 开发环境运行：

```powershell
python -B -m unittest discover -s scripts -p test_platform_boundaries.py -v
python -B -m unittest discover -s scripts -p test_windows_build.py -v
python -B -m unittest discover -s scripts -p test_check_docs.py
python scripts/check-docs.py
cargo fmt --all -- --check
cargo test --workspace --exclude aether-platform-macos --locked
cargo clippy --workspace --exclude aether-platform-macos --all-targets --locked -- -D warnings
./scripts/build-windows.ps1
```

[Windows 工作流](../.github/workflows/windows.yml) 的 push／PR 路径在 Windows runner 安装固定版本的 `cargo-component`，构建公开 SDK 示例并执行这些检查。排除的 macOS crate 直接使用 AppKit；共享 core、平台门面、Windows crate 与 UI 仍参与测试和 Clippy。脚本回归还会在临时仓库 mock Cargo，检查含空格路径、旧包替换、失败清理、缺失 exe/helper/插件包、两个插件包和 ZIP 的实际内容、旧插件排除、错误 host 与 junction 拒绝；macOS 上只执行其跨平台约束部分。push／PR 不保留历史开发包。

手动触发的 `workflow_dispatch` 在打包前运行平台、文档、格式检查和 core、Windows 库测试，另测目录锁释放与重命名后的原对象定位。它不代替 push／PR 的全工作区测试或 Clippy。原生 ZIP 保留 14 天，不自动创建 Release。文档维护使用[离线检查](README.md)。

## GUI 实机验收

**本轮按用户要求不执行以下 GUI 检查。** 清单供将来恢复桌面验收时使用，不阻塞当前功能跟进或原生 release 制包；未执行不记作通过。

原生回归还覆盖父目录重命名后的句柄定位、临时路径锁、私有 stage 清理、Shell 回收站交接，以及绝对符号链接和 dangling 目录链接的复制。Windows watcher 的同步回调合同可在 macOS 用同一源码单独运行；这只能验证锁顺序和注册／回滚规则，不能替代 Windows notify 后端的实际事件验证。

macOS 上运行 `cargo test -p aether-platform-windows --locked` 会执行 Windows 终端命令准备、SMB 地址和 watcher 注册合同，Windows 原生 API 测试由目标系统条件排除；原生测试是否通过仍以 Windows runner 为准。

交叉编译与 CI 单元测试不能替代 Windows GUI 验收。首次原生构建通过后，在有桌面会话的 Windows 机器解压 zip，逐项记录实际结果：

1. 从资源管理器启动 exe；检查主窗口、图标、字体、缩放、暗色模式与多窗口。
2. 在临时测试目录浏览本地盘和 UNC 路径；复制／移动／重命名／删除与撤销，确认同名目标不被静默覆盖。
3. 检查剪贴板复制／剪切、原生文件选择、回收站、打开方式、分享和终端启动。
4. 检查 watcher 刷新、卷变更、预览、网络服务与凭据存储；保留失败信息和复现步骤。
5. 关闭实例后重新运行构建脚本，确认 `dist/windows` 只剩最新目录与 zip，再在独立机器启动新包。
6. 从设置的“插件 → 官方提供”分别安装文件校验和数据预览包；先拒绝文件读取权限，确认命令不可运行，再授权并对多选文件执行 SHA-256 校验。确认停用后贡献入口撤回，运行中的任务保留真实状态。
7. 使用含 10,000 行的 CSV 和 JSON 检查预览、过滤、排序、键盘选择及复制；快速切换选中文件或关闭结果窗口，确认旧结果不会写入新视图。切换工作台方案并重启，确认方案和授权恢复。
8. 在临时解压副本中移走 helper 后启动应用，确认基本浏览和插件卸载仍可用、激活错误可诊断；恢复 helper 后重新启用。另用本地第三方 `.aether-plugin` 走“我的插件”的安装、升级失败保留旧版及卸载路径。
9. 用独立数据目录启动开发包，确认默认原版，在“设置 → 外观”逐个切换四套随包皮肤。保存一套深色方案，禁用或卸载另一套皮肤，再重启检查方案可应用、禁用状态保留、卸载项只提供“重新安装”。用旧配置副本另验同 ID 手动包和当前选择不被覆盖。

## macOS 上的 MSVC 目标检查

2026-12-10 的本机续作已复用现成 `cargo-xwin 0.24.2` 和缓存的 Windows SDK／CRT，关闭此前直接调用 Cargo 缺 `windows.h` 的阻塞。以下命令编译 Windows 平台、共享 UI 及 helper 的全部目标，不运行 Windows 程序，也不替代原生 release 包中的 `fxc.exe` shader 或 GUI 验收：

```sh
cargo xwin check --target x86_64-pc-windows-msvc --locked --offline \
  -p aether-core -p aether-platform-windows -p aether-platform \
  -p aether-gpui -p aether-plugin-host --all-targets \
  --target-dir target/windows-local-check -j 4
cargo xwin clippy --target x86_64-pc-windows-msvc --locked --offline \
  -p aether-core -p aether-platform-windows -p aether-platform \
  -p aether-gpui -p aether-plugin-host --all-targets \
  --target-dir target/windows-local-check -j 4 -- -D warnings
```

目标检查发现并修复了 3 个真实源码缺口：Windows anchored Source 补齐归档 `mode` 合同；访达服务 renderer、分类导航和设置搜索使用相同平台可见性；Windows 三灯测试使用明确导入，避免引入 GPUI `test` 宏递归。Windows 归档权限只映射可移植 ZIP 权限，不表示 ACL；普通文件为 `0644`，只读文件为 `0444`，目录为 `0755`，符号链接为 `0777`，不修改源权限。macOS 归档原权限保持，24 项归档回归通过。

检查与 Clippy 均已通过，相关 Windows 单元测试只编译、没有在 macOS 执行。独立 `target/windows-local-check` 在检查结束且没有构建使用后移入回收站，最新 macOS 运行包及 profile 保留；不清空回收站，不将 workspace 减量解释为物理磁盘回收。原生 Windows 构建入口及平台边界保持不变。
