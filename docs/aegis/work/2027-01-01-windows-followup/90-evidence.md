# Windows 功能跟进，不做实机测试 - Evidence

## 当前结论

2027-01-01，Windows 功能与本地构建检查已跟进到 `63f0e7f`。上两次提交为 `cfd6f8d`（发现页资源及全目标兼容）和 `4863cf1`（Ctrl 交互）。[Windows 说明](../../../windows.md)列出共享功能与平台差异。

**新的原生 release ZIP 尚未生成。** 本机为 Apple Silicon macOS，缺少原生 Windows PowerShell 和 Windows SDK `fxc.exe`。需要用户授权推送当前 `plugin` 分支，再使用现有 Windows workflow 自动测试和制包；授权已询问，未推送、未运行远端 CI、未发布。Windows GUI 实机测试按用户要求不做，不列为该制包动作的前置条件。Intel Mac 保持暂停。

## 本轮有效结果

| 范围 | 命令／输入 | 结果 |
| --- | --- | --- |
| Windows 全目标 | `cargo xwin clippy --workspace --exclude aether-platform-macos --all-targets --target x86_64-pc-windows-msvc --locked --offline -- -D warnings` | 最终退出 0，无警告；包含 Windows 条件分支与测试的编译检查。 |
| 主程序与 helper | `cargo xwin build --target x86_64-pc-windows-msvc --locked --offline -p aether-gpui -p aether-plugin-host` | 退出 0；两个产物均由 `file` 确认为 PE32+ x86-64 console EXE。它们是 debug 链接检查产物，不分发。 |
| 共享 GPUI | `cargo test --locked --offline -p aether-gpui --lib` | 487 通过，4 默认忽略；包含中英 Windows 指南、五个语言包与 Ctrl 分隔符回归。 |
| Core 与 Windows 可移植合同 | `cargo test --locked --offline -p aether-core -p aether-platform-windows --no-fail-fast` | 543 通过，0 失败；其中 Windows 可移植测试 18 项。macOS 主机不执行 Windows 原生 API 测试。 |
| 官方插件调用 | 指定本轮 `AETHER_OFFICIAL_PLUGIN_DIR` 与 `AETHER_PLUGIN_HOST`，单独补跑 `file_menu_runs_the_exact_official_command_after_a_registry_reload -- --ignored` | 1 通过；验证注册表重载后菜单调用准确的官方命令。 |
| 组件与独立作者流程 | 公开 SDK 重建 `plugins/official.json` 的 11 个包并逐个 CLI validate；独立生成的 `studio.summary` 走 starter 集成测试 | 11 个包均生成、校验成功；starter 1 通过。复用本轮原会话 `guest.log` 和 `starter.log` 的有效结果。 |
| Windows 打包脚本 | `python3 -B -m unittest discover -s scripts -p test_windows_build.py` | 14 通过；10 个原生 PowerShell 用例因没有原生 Windows 而跳过。覆盖 Discover 与 Skins 分离的合同；实际 Windows ZIP 内容测试仍属这 10 项。 |
| 平台隔离 | `python3 -B -m unittest discover -s scripts -p test_platform_boundaries.py` | 4 通过。 |
| 文档回归 | `python3 -B -m unittest discover -s scripts -p test_check_docs.py` | 34 通过；最终链接与迁移门禁命令见下方。 |
| 格式与差异 | `cargo fmt --all -- --check`、`git diff --check` | 退出 0。 |

GPUI 的 4 个默认忽略项中，已补跑官方菜单 1 项。其余 3 项本轮未重跑：2 项需要独立第三方材质组件，1 项为大目录计时探针。不将 macOS 的回归结果当作 Windows 原生执行证据，也未测量新的全仓覆盖率。

## 修复依据

- 语言字典新增 25 个 Windows 文案键。德语包更新至 `1.0.2`，法、日、韩、俄包更新至 `1.0.20`，每包 1,747 键。已有安装不会自动覆盖，需选择“安装随附版本”。
- 默认 Space 操作仍调用现有 Windows 默认应用服务，菜单、详情和指南按真实能力命名；文件资源管理器、回收站、SMB、凭据与玻璃说明同步。指南原始标题继续作展开、滚动和搜索锚点，只替换呈现。
- `windows_shortcut_copy_preserves_readable_separators` 先实际失败于 `Ctrl+ + 单击`，修复后随库测试通过；翻译后的普通指南再转换 Cmd 标记，不处理文件名、路径或用户输入。
- Core 全量检查发现两个旧测试前提过期：`skin_surfaces.rs` 错拿文档第一个局部 JSON 当完整包，以及用当前暮岚的 `skin-sidebar` 样式模拟没有该目标的 classic 布局。改为寻找文档中可解析的 `new.my-skin`，并复用真实 `legacy-skin-v1.json`。生产校验和未知目标拒绝规则未放宽。

## 复跑环境与最终门禁

Rust/Cargo `1.99.1`、cargo-xwin `0.24.2`；复用现有 MSVC SDK／CRT 缓存。以下环境只影响本轮临时构建：

```sh
export CARGO_TARGET_DIR=/tmp/aether-winfollow.mrHvXtcT/build
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=6 CARGO_PROFILE_RELEASE_LTO=false
```

主日志保留在 `/tmp/aether-winfollow.mrHvXtcT/`：`msvc-final2.log`、`link-final.log`、`host-final.log`、`core-windows-final2.log`、`official-menu-final.log`、`guest.log`、`starter.log` 和各 `*-python-final.log`。跨平台检查不依赖启动任何 Windows 桌面。

交付门禁为：

```sh
python3 -B scripts/check-docs.py
python3 -B docs/migration/tools/check_docs.py
python3 /Users/macos/.codex/aegis/scripts/aegis-workspace.py bundle --root . --work 2027-01-01-windows-followup
python3 /Users/macos/.codex/aegis/scripts/aegis-workspace.py check --root .
git diff --cached --check
```

## 资源与后续动作

本轮专用 target 已用 `cargo clean --offline --target-dir /tmp/aether-winfollow.mrHvXtcT/build` 清理，退出 0，删除 22,426 个文件，共 11.6 GiB。临时根仅余约 1.7 MiB 的日志、插件包与小夹具；仓库内没有生成 `target`。不清理相邻 Windows 工作区已有的 `dist` 和 profile。

源码及文档以具名文件提交；相邻干净的 detached Windows 工作区只允许 `merge --ff-only` 同步，不切分支或覆盖改动。唯一外部依赖由 Windows 跟进工作表维护：用户授权后推送当前分支，运行现有 Windows workflow，核对原生自动测试、release shader 和实际 ZIP 清单，保留制包结果；不做 GUI 实机、不创建 Release。

## EvidenceBundleDraft

- Artifact key: windows-local-followup
- Type: regression
- Source: /tmp/aether-winfollow.mrHvXtcT
- Summary: 63f0e7f：GPUI 487 通过、官方菜单宿主补跑 1 通过；Core 与 Windows 可移植 543 通过；Windows 全目标严格 Clippy 和两个 PE 链接通过；11 个官方插件重建验证。原生 Windows release ZIP 需要 runner，GUI 实机按要求不做。
- Verifier: root；本机命令日志与退出码
