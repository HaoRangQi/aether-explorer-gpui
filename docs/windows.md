# Windows 开发与验证

Windows 使用现有共享 GPUI UI，由 `aether-platform` 选择 `aether-platform-windows`。Windows 系统服务集中在 Windows crate；macOS 实现及打包脚本继续独立维护。

当前仍是开发版本。嵌入式 PDF／媒体原生预览、设备级安全弹出、Windows 安装器及自动更新尚未完成；完整预览暂交给系统默认应用，安全移除使用 Windows 系统入口。Windows 原生测试和桌面 GUI 尚未取得实际执行证据。

## 原生构建

在 x64 Windows 上安装 Rust MSVC toolchain、Visual Studio Build Tools 的 **Desktop development with C++** 工作负载、Windows 10／11 SDK，以及 Python 3。仓库的 `rust-toolchain.toml` 固定 Rust 1.99.1。从 Visual Studio 的 Developer PowerShell／x64 Native Tools 环境进入仓库后运行：

```powershell
rustup target add x86_64-pc-windows-msvc
./scripts/build-windows.ps1
& "./dist/windows/Aether Explorer GPUI/aether-gpui.exe"
```

脚本只接受原生 `x86_64-pc-windows-msvc` host，使用 `Cargo.lock` 和 release profile。输出为 `dist/windows/Aether Explorer GPUI/` 及同目录下的 `aether-explorer-windows-x86_64.zip`。这是可解压运行的开发包；签名、安装器与自动更新发布流程尚未接入。

release 入口使用 Windows GUI subsystem，正常启动不附带控制台窗口；debug 保留控制台用于诊断。macOS 上产生的交叉 debug exe 仅用于编译／链接检查，不能代替上面的原生 release 开发包。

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

`windows.yml` 在 Windows runner 执行这些检查。排除的 macOS crate 直接使用 AppKit；共享 core、平台门面、Windows crate 与 UI 仍参与测试和 Clippy。脚本回归还会在临时仓库 mock Cargo，检查含空格路径、旧包替换、失败清理、缺失 exe、错误 host 与 junction 拒绝；macOS 上只执行其跨平台约束部分。CI 不保留历史开发包。

## GUI 实机验收

原生回归还覆盖父目录重命名后的句柄定位、临时路径锁、私有 stage 清理、Shell 回收站交接，以及绝对符号链接和 dangling 目录链接的复制。Windows watcher 的同步回调合同可在 macOS 用同一源码单独运行；这只能验证锁顺序和注册／回滚规则，不能替代 Windows notify 后端的实际事件验证。

macOS 上运行 `cargo test -p aether-platform-windows --locked` 会执行 Windows 终端命令准备、SMB 地址和 watcher 注册合同，Windows 原生 API 测试由目标系统条件排除；原生测试是否通过仍以 Windows runner 为准。

交叉编译与 CI 单元测试不能替代 Windows GUI 验收。首次原生构建通过后，在有桌面会话的 Windows 机器解压 zip，逐项记录实际结果：

1. 从资源管理器启动 exe；检查主窗口、图标、字体、缩放、暗色模式与多窗口。
2. 在临时测试目录浏览本地盘和 UNC 路径；复制／移动／重命名／删除与撤销，确认同名目标不被静默覆盖。
3. 检查剪贴板复制／剪切、原生文件选择、回收站、打开方式、分享和终端启动。
4. 检查 watcher 刷新、卷变更、预览、网络服务与凭据存储；保留失败信息和复现步骤。
5. 关闭实例后重新运行构建脚本，确认 `dist/windows` 只剩最新目录与 zip，再在独立机器启动新包。

本说明定义验收路径，不代表已获得 Windows 原生构建或 GUI 验收证据。
