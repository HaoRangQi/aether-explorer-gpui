# 插件平台 Windows 构建与包合同验收

<spec-entry category="quality" keywords="plugins,windows,msvc,packaging,verification" date="2026-12-06" source="docs/aegis/plans/2026-12-06-plugin-platform.md；scripts/build-windows.ps1；scripts/test_windows_build.py；本轮 cargo-xwin 命令与 PE 检查">

本记录覆盖 `plugins` 分支 `0a954ae` 之后、主任务完成生命周期和兼容修复并明确冻结的插件平台工作区候选。2026-12-06 最终增量构建已在 macOS 上编译并链接最新 Windows x64 主程序与独立 Wasmtime helper，Windows 打包脚本的跨平台合同通过。当前没有 Windows 原生 PowerShell、release ZIP 或桌面运行证据。

## MSVC 交叉编译与链接

环境为 Rust `1.99.1`、`aarch64-apple-darwin` host、已安装的 `x86_64-pc-windows-msvc` target、`cargo-xwin 0.24.2`。复用已有 xwin CRT/SDK 缓存、Homebrew LLVM `clang-cl` 与 Rust toolchain 的 `rust-lld`。实际命令：

```sh
env PATH=/opt/homebrew/opt/llvm/bin:/Users/macos/Library/Caches/cargo-xwin:/Users/macos/.cargo/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin \
    LIBCLANG_PATH=/opt/homebrew/opt/llvm/lib \
    cargo xwin build -p aether-gpui -p aether-plugin-host \
    --target x86_64-pc-windows-msvc --locked -j 4
```

完整冻结候选构建曾等待主任务 workspace tests 的共享 Cargo 锁，随后重编译 Core、runtime、Windows 平台、主程序和 helper，exit `0`，Cargo 报告 `Finished dev profile [unoptimized + debuginfo] target(s) in 1m 31s`。

其后主任务仅将 helper 中被 Clippy `never_loop` 指出的循环改为等价 `match` 表达式。再次执行相同双包增量命令，实际只重编译 helper，exit `0`，耗时 `4.88s`；主程序复用已验收输出。以下为这次刷新后的最新产物，`file` 复核均为 `PE32+ executable (console) x86-64, for MS Windows`：

| 文件 | 大小 | 文件修改时间 |
| --- | ---: | --- |
| `target/x86_64-pc-windows-msvc/debug/aether-gpui.exe` | 136,808,960 bytes | 2026-12-06 06:58:06 +0800 |
| `target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe` | 37,218,304 bytes | 2026-12-06 07:00:12 +0800 |

完整冻结候选构建后的产物检查命令如下，均 exit `0`；最后一次 lint 结构清理后的 helper 刷新另复核了 `file` 与文件大小／修改时间：

```sh
file target/x86_64-pc-windows-msvc/debug/aether-gpui.exe \
    target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe
/opt/homebrew/opt/llvm/bin/llvm-readobj --file-header --coff-imports \
    target/x86_64-pc-windows-msvc/debug/aether-gpui.exe \
    target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe
```

完整冻结候选的 `llvm-readobj` 对两个 exe 均确认 `COFF-x86-64`、`IMAGE_FILE_MACHINE_AMD64` 与 Windows CUI subsystem。两者都导入 Windows 系统 DLL、`VCRUNTIME140.dll` 和 UCRT API sets，因此独立运行机器仍须具备文档要求的 x64 Visual C++ Redistributable。最后一次 lint 结构清理未改变依赖或 Windows 平台分支，沿用这次 PE header／import 核对结果。

本次重编译覆盖 runtime 的 `cfg(windows)` helper 启动分支，其中 `crates/aether-plugin-runtime/src/lib.rs:84` 设置 `CREATE_NO_WINDOW` 对应的 `0x08000000`。这证明该分支可在 MSVC 目标编译／链接；helper 启动时的实际窗口表现仍由 Windows 原生 GUI 验收确认。

debug GPUI shader 仍有构建机路径依赖，两个 exe 仅用作编译／链接证据。没有把它们压成可分发包，也没有将交叉编译结果计作 Windows 原生运行。

编译复用共享 `target`，未执行 `cargo clean`、未删除目录。检查时 Windows target 约 `4.57 GiB`，文件系统约有 `44.85 GiB` 可用空间。

## Windows 包合同

`scripts/build-windows.ps1` 先执行公开 SDK/CLI 插件构建，再以 `--release --locked` 同时构建 `aether-gpui` 与 `aether-plugin-host`。原生发行目录和 ZIP 应包含：

```text
Aether Explorer GPUI/
  aether-gpui.exe
  aether-plugin-host.exe
  LICENSE
  THIRD_PARTY_NOTICES.md
  plugins/
    checksum.aether-plugin
    data-preview.aether-plugin
```

脚本另复制 release 目录实际生成的 DLL。此轮将插件的通配复制改为逐项检查并复制两个明确包名：任一包缺失则失败，不发布 Windows 半成品，旧的其他 `.aether-plugin` 文件不会混入发行目录。原有固定输出目录和 junction／symlink 拒绝规则继续保留。

新增合同先在旧脚本上失败，原因为缺少两个固定包名；最小修改后通过。最终命令：

```sh
python3 -B -m unittest discover -s scripts -p test_windows_build.py -v
git diff --check -- scripts/build-windows.ps1 scripts/test_windows_build.py \
    .github/workflows/windows.yml docs/windows.md docs/evidence/plugin-platform-windows.md
```

冻结候选上的 Python 复验共 `17` 项，`8 passed`、`9 skipped`，exit `0`；9 项均明确要求原生 Windows PowerShell。原生夹具用真实 PowerShell 执行脚本，mock 编译器与插件构建器，覆盖成功包目录和 ZIP 的精确文件／字节、缺 exe/helper/任一插件、构建失败、旧包排除、含空格路径及 junction 拒绝。本机只执行其跨平台合同，未执行这些原生夹具。

`docs/windows.md` 已补齐 `cargo-component 0.21.1`、`wasm32-wasip1`、helper／两个外置包布局及插件 GUI 验收步骤；`windows.yml` 保留原生 runner 的公开 SDK 示例构建、测试、Clippy 和 release 打包入口。

文档检查首次执行因本轮新增文档与 Aegis 索引目标尚未加入 Git 而失败，涉及 `docs/plugins/code-plugins.md`、示例 README 和插件平台 spec/plan/work 文件；主任务负责将最终文档与本记录一并收录、同步 evidence manifest 后复验。

## 仍需 Windows 原生证据

本机没有 `pwsh`／`powershell`，已连接 Cua Spaces 清单为空。本轮没有创建机器、调用历史 provider 会话、启动远程 workflow 或修改真实凭据。

- 在 Windows runner 执行上述 9 项 PowerShell 夹具与 `scripts/build-windows.ps1`，确认实际 release 目录和 ZIP。
- 在带桌面会话的独立 Windows 机器解压运行，检查 Direct3D、DPI、输入法、系统文件选择器，以及 helper 启动／退出、权限拒绝、停用、升级失败和恢复。
- 按 `docs/windows.md` 验证多选 checksum、10,000 行 CSV/JSON、过滤／排序／键盘复制、方案切换与重启、第三方包安装及缺 helper 时基本浏览可用。

架构对齐：主程序通过既有 runtime 定位同目录 helper，外置插件使用公共 SDK／包格式，Windows 打包脚本只负责产物组合。此轮修复退役了通配复制路径，没有引入第二套插件注册或运行时 owner。完整插件平台 ADR／基线同步由主任务统一处理。

复杂度增量限于一个固定两项循环与对应夹具；生产脚本未跨过 800 行，未增加 fallback 或适配层。置信度 B：MSVC 编译／链接与跨平台包合同有直接证据，Windows 原生包和 GUI 仍待目标系统验证。

</spec-entry>
