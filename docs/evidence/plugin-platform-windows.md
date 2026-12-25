# 插件平台 Windows 构建与包合同验收

> 以下是 12 月 6 日的候选与环境记录，不是当前便携包的实机验收。公开包检查与已知限制见[发行说明](../releases/0.0.1-draft.md)及 [Windows 说明](../windows.md)。

<spec-entry category="quality" keywords="plugins,windows,msvc,packaging,verification" date="2026-12-06" source="docs/aegis/plans/2026-12-06-plugin-platform.md；scripts/build-windows.ps1；scripts/test_windows_build.py；本轮 cargo-xwin 命令与 PE 检查">

本记录覆盖 `plugins` 分支 `44691db` 加 metadata 状态修正后的候选。2026-12-06 已在 Windows Server 2022 x64 实际运行 17 项 PowerShell／包合同和 78 项 Rust 测试，全部通过。源码由 macOS 的 MSVC 交叉工具链编译；执行发生在本任务独立的 Windows VM。用户随后要求清理该 VM，现已移除并保留导出证据；release 包和 GUI 尚未完成验收。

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
| `target/x86_64-pc-windows-msvc/debug/aether-gpui.exe` | 136,808,960 bytes | 2026-12-06 08:39:49 +0800 |
| `target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe` | 37,218,304 bytes | 2026-12-06 08:38:48 +0800 |

完整冻结候选构建后的产物检查命令如下，均 exit `0`；最后一次 lint 结构清理后的 helper 刷新另复核了 `file` 与文件大小／修改时间：

```sh
file target/x86_64-pc-windows-msvc/debug/aether-gpui.exe \
    target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe
/opt/homebrew/opt/llvm/bin/llvm-readobj --file-header --coff-imports \
    target/x86_64-pc-windows-msvc/debug/aether-gpui.exe \
    target/x86_64-pc-windows-msvc/debug/aether-plugin-host.exe
```

完整冻结候选的 `llvm-readobj` 对两个 exe 均确认 `COFF-x86-64`、`IMAGE_FILE_MACHINE_AMD64` 与 Windows CUI subsystem。两者都导入 Windows 系统 DLL、`VCRUNTIME140.dll` 和 UCRT API sets，因此独立运行机器仍须具备文档要求的 x64 Visual C++ Redistributable。最后一次 lint 结构清理未改变依赖或 Windows 平台分支，沿用这次 PE header／import 核对结果。

本次重编译覆盖 runtime 的 `cfg(windows)` helper 启动分支，其中 `crates/aether-plugin-runtime/src/lib.rs:84` 设置 `CREATE_NO_WINDOW` 对应的 `0x08000000`。原生平台集成测试已实际通过该启动路径；桌面应用运行时的窗口表现由 GUI 验收单列。

debug GPUI shader 仍有构建机路径依赖，两个 exe 仅用作编译／链接证据。没有把它们压成可分发包，也没有将交叉编译结果计作 Windows 原生运行。

编译复用共享 `target`。各轮精确文件清理与最新磁盘量值统一见[平台验收入口](plugin-platform.md)，不以旧构建时的剩余空间作为当前状态。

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

macOS 首版复验为 `8 passed`、`9 skipped`。本轮在 Windows Server 2022、PowerShell `5.1.20348.558`、Python 3.12 上再次运行相同命令，实际 **17 passed、0 skipped**，耗时 `373.857s`。原生夹具用真实 PowerShell 执行脚本，mock 编译器与插件构建器，覆盖成功包目录和 ZIP 的精确文件／字节、缺 exe/helper/任一插件、构建失败、旧包排除、含空格路径及 junction 拒绝。此项验证脚本合同，不代表真正 Rust release 编译或 GUI 通过。

`docs/windows.md` 已补齐 `cargo-component 0.21.1`、`wasm32-wasip1`、helper／两个外置包布局及插件 GUI 验收步骤；`windows.yml` 保留原生 runner 的公开 SDK 示例构建、测试、Clippy 和 release 打包入口。

文档检查首次执行因本轮新增文档与 Aegis 索引目标尚未加入 Git 而失败，涉及 `docs/plugins/code-plugins.md`、示例 README 和插件平台 spec/plan/work 文件；主任务负责将最终文档与本记录一并收录、同步 evidence manifest 后复验。

## 原生插件、迁移与恢复测试

本任务使用过的独立 VM 名为 `aether-plugins-win-acceptance`，Windows Server 2022 Standard Evaluation、AMD64、QEMU TCG（4 CPU／6 GiB）。宿主为 arm64，Windows 系统为 x86-64 模拟运行，并非 ARM Windows。Cua 的现代 guest 服务与镜像内旧服务不匹配，原生测试通过 QMP 控制台启动，COM1 返回完整逐 suite 输出。[保留证据](plugin-platform/windows-native-tests.json)包含 18 个测试 exe 的输出和最终结果，实际 **78 passed、0 failed**：

- Core 方案／快捷键／Store／插件存储／迁移／侧栏：44 项。
- runtime／broker／包／manifest／IPC／预览 parser：28 项。
- 真实 Component：6 项，包含安装／授权／坏更新／更新／回退／篡改／卸载、无读取权限 metadata 成功及越权拒绝、独立 checksum，以及 cleanroom CSV／JSON 各 10,000 行、typed 超限和 `Cleanroom value` schema。

VM 初始缺少 `VCRUNTIME140.dll`，真实 helper 出现 Windows loader 对话框并导致 6 项 guest 测试失败／超时。安装 Microsoft 官方 `vc_redist.x64.exe`（Authenticode `Valid`，Microsoft Corporation，exit `0`，DLL `14.44.35211.0`）后，只复验这 3 个受影响 suite，使用与分发一致的优化 release helper，全部通过。空环境、仅 SystemRoot、继承环境三种 helper preflight 均正常进入自己的用法校验，未新增环境变量继承或权限 fallback。

Unix 专属 lifecycle exe 在 Windows 上为 0 tests，不算 Windows 生命周期覆盖；上面的真实平台安装与运行测试才是此次原生执行证据。没有启动远程 workflow 或读取真实凭据。

## release shader 与分发验收

macOS 上的 `cargo xwin build --release` 因上游 GPUI build script 只在 Windows host 生成 `shaders_bytes.rs` 而失败。Windows 原生 `d3dcompiler_47.dll` 已按 `gpui-pre-windows` 的 entry points、`vs_4_1`／`ps_4_1` 和 O3 编译 16 项 shader，共 70,616 bytes。随后发现 `gpui-fast-windows` 使用不同的 rounded-clip 生成源，必须另行编译；此前临时复用 pre 字节的尝试已停止，错误生成文件和失败主程序构建残余已清理，不作为有效 release 结果。没有修改 registry 源码。

该步骤仅用于本轮 release 交叉构建调查。成功的优化 release helper 为 20,205,568 bytes，已用于上方 6 项真实 guest 测试；主程序尚无有效 release 产物。日常构建继续使用 `scripts/build-windows.ps1` 的 Windows 原生 Rust／MSVC／SDK `fxc.exe` 路线。pre shader 输入与逐项编译记录见[原生 shader 证据](plugin-platform/windows-release-shaders.json)。

2026-12-06 10:03 按用户要求清除受管 VM、直接 QEMU 实例、专属镜像／ISO 和运行时缓存；专属 daemon 已停止，共享 Cua 服务保留，原生结果已导出仓库。清理范围与空间量值见[VM 清理记录](plugin-platform/windows-vm-cleanup.json)。不再自动重建本地 Windows VM。

release ZIP 与桌面场景留待后续可用目标环境，尚未计为通过。Direct3D、DPI、输入法、真实系统文件选择器、应用内插件启停／运行／升级／重启，需要实际桌面结果。

架构对齐：主程序通过既有 runtime 定位同目录 helper，外置插件使用公共 SDK／包格式，Windows 打包脚本只负责产物组合。没有引入第二套插件注册或运行时 owner。生产增量仅为既有状态投影和文案修正；native 工具与 shader 编译属于临时验收输入。置信度 B：原生测试有直接输出，GUI 和真正原生 release 工具链尚有独立验收范围。

</spec-entry>
