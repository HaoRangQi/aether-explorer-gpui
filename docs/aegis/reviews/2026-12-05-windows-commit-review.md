# Windows 平台提交逐行审查

## 范围与结论

- 基线：`f3848ef`；审查提交：`e4b4c5d`（`feat: 接入独立 Windows 平台与共享文件操作`）。
- `git show --stat e4b4c5d` 与 `git diff f3848ef..HEAD` 确认提交范围为 146 个文件、增加 5,857 行、删除 489 行；所有差异文件均纳入逐文件覆盖台账，不抽样。
- 本次还覆盖审查期间形成的修复和新增测试；它们作为独立 review-fix 后续提交保存，不混入原功能提交行数。`lgp` 工作区不在审查范围。
- 静态审查记录 6 项未修问题及 1 项状态项线程异常残余；另有原生平台实机验证缺口。此前审查发现并在本轮修复的项目列于下文。当前不能给出“社区里懂行的人很难挑出毛病”的结论。

## 问题记录

### F-01 — 新建目录按名称重开存在对象替换竞态

- **文件与行**：`crates/aether-core/src/fs/windows.rs:109–113`（提交实现）。
- **问题**：`Dir::create_dir(name)` 与随后按名称 `child_directory(parent, name)` 是两次独立操作。拥有父目录写权限的并发进程可在间隙替换新目录；调用方会把非本次创建对象的 identity 当成 owned output，后续复制/解压/清理可能作用于错误对象。
- **严重度**：高。
- **建议**：Windows 原生相对父句柄原子创建并直接取得对象句柄（例如 `NtCreateFile` 的 `RootDirectory`/`FILE_CREATE`/`FILE_DIRECTORY_FILE` 语义）；无法验证创建对象 identity 时 fail closed，禁止创建后按名重开并宣称归属。
- **处置**：未修。现有创建 API 不返回刚创建对象句柄，事后再校验不能证明被重开的对象就是本次创建对象；需实现并在 Windows runner 验证原生句柄原语。

### F-02 — PrivateStage 暂存目录继承目标父目录 ACL

- **文件与行**：`crates/aether-core/src/operations/staging.rs:22–38`。
- **问题**：Unix 权限收紧路径在 Windows 不执行；新建 `.aether-UUID` 暂存目录继承父目录 DACL。暂存内容可能包含复制数据、待删除原件或恢复对象，放在共享/宽 ACL 目录时可能被其他主体读取或篡改。
- **严重度**：高；实际暴露取决于父目录 ACL。
- **建议**：在目录原子创建时应用明确的 owner/SYSTEM DACL，避免“创建后再收紧”的可见窗口；与 F-01 使用同一可靠 native create primitive。不要以 POSIX mode 或创建后的补设 ACL 冒充安全闭合。
- **处置**：未修。当前实现缺少创建时安全描述符与可验证 Windows ACL 回归；依赖 Windows 原生 API 和实机/CI 权限验收。

### F-03 — stage Drop 的 identity 检查与按名 unlink 之间仍可被替换

- **文件与行**：`crates/aether-core/src/operations/staging.rs:108–126`；按名删除实现位于 `crates/aether-core/src/fs/windows.rs:255–264`。
- **问题**：先检查 stage identity、再按路径 unlink 并非原子操作。可写父目录中的并发进程能在间隙替换 stage，导致 Drop 删除非本操作创建的空目录。
- **严重度**：中（需要窄时序及可写父目录）。
- **建议**：打开 no-follow/delete handle，核对该 handle 的 file identity 后，经 `SetFileInformationByHandle(FileDispositionInfo)` 删除同一对象；回归验证非空目录和 Windows 目录 disposition 行为。
- **处置**：未修。需新增经句柄删除原语并做 Windows 语义回归；identity-check-then-path-unlink 不能视为安全修复。

### F-04 — `allocated_bytes` 返回逻辑文件长度

- **文件与行**：`crates/aether-core/src/os.rs:61–70`。
- **问题**：以 `metadata.len()` 作为 allocated bytes；NTFS sparse/compressed 文件的逻辑长度会大于实际分配空间，界面或调用方看到的“占用空间”不准确。
- **严重度**：中（空间统计语义错误）。
- **建议**：从文件 handle 读取 `FILE_STANDARD_INFO.AllocationSize`；若此字段不可得，明确 API/UI 回退为逻辑大小并保留语义标签。
- **处置**：未修；需 Windows sparse/compressed 文件验证。

### F-05 — 卷枚举遗漏无盘符挂载卷，外置盘分类不完整

- **文件与行**：`crates/aether-platform-windows/src/volumes.rs:22–37, 106`。
- **问题**：只枚举 drive-letter bitmap，会遗漏仅挂载到目录或无盘符的卷；仅以 `DRIVE_REMOVABLE`/CD-ROM 判定外置，会把不少报告为 `DRIVE_FIXED` 的 USB SSD/HDD 错分。
- **严重度**：中。
- **建议**：用 `FindFirstVolumeW` 与 `GetVolumePathNamesForVolumeNameW` 枚举卷 GUID 和挂载点；外置性基于 storage bus/topology，而非仅驱动器类型。
- **处置**：未修；卷类别必须在 Windows 设备矩阵上验收。

### F-06 — 混合 DPI 屏幕上的绝对坐标使用不同缩放基准

- **文件与行**：`crates/aether-platform-windows/src/window_drag.rs:71–83, 167–212`。
- **问题**：虚拟桌面屏幕点/矩形分别按鼠标下 HWND、目标 HWND、foreground HWND 的 DPI 换算；跨屏窗口命中、落点裁剪与拖动在不同 DPI 缩放下可能错位。
- **严重度**：中；取决于进程 DPI awareness 及 GPUI 坐标合同。
- **建议**：全链路统一为物理虚拟桌面坐标，或统一 96-DPI 虚拟坐标并结合显示器原点显式变换；不要对绝对原点按各 HWND 独立缩放。
- **处置**：未修；静态风险明确，需在混合缩放多显示器 Windows 桌面验收。

### F-07 — 通知区线程在两种关闭消息都投递失败时可能脱离 owner 存活

- **文件与行**：`crates/aether-platform-windows/src/status_item.rs:58–73`。
- **问题**：单靠窗口 `WM_CLOSE` 投递失败时，消息循环可能永久等待，原先无条件 `join()` 会让 Drop 卡死。当前实现增加 `PostThreadMessageW(WM_QUIT)` fallback；若两种投递都失败，则丢弃 JoinHandle 以避免永久阻塞，但 worker 可能晚于 owner 存活并留下线程/图标。
- **严重度**：低（仅双投递失败异常路径，但生命周期未能保证）。
- **建议**：改用可独立唤醒消息循环的 shutdown event/消息等待合同，并保证无论窗口失效与否都清理 HWND、Shell 图标和 sender。
- **处置**：已缓解但未完全闭合；补了三项投递策略单测，仍需 Windows 原生故障注入验证，双投递失败仍是明确残余。

## 本轮已修复的问题

以下问题均有明确文件/行、严重度、修改建议和处置；行号按当前工作树：

### R-01 — 隐藏属性读取错误不应中止目录扫描

- **文件与行**：`crates/aether-core/src/fs/mod.rs:42–88`。
- **问题**：隐藏属性读取的单个 I/O 错误此前可能终止整个目录枚举。
- **严重度**：中（目录结果不完整）。
- **建议**：记录该 entry 的诊断并继续扫描后续条目。
- **处置**：已修；失败转换成 warning，扫描继续。

### R-02 — Windows reparse point 类型和 `FileEntry` 身份应来自同一 handle

- **文件与行**：`crates/aether-core/src/fs/windows.rs:115–181`、`crates/aether-core/src/domain/entry.rs:59–68,134–160`。
- **问题**：只看 `FILE_ATTRIBUTE_REPARSE_POINT` 无法区分 symlink、junction/mount point 等；分开按路径读 metadata 和 identity 也会出现对象替换窗口。
- **严重度**：高（错误的对象类型会影响链接操作/文件动作；身份错配破坏并发校验）。
- **建议**：在 no-follow handle 上读取 `FILE_ATTRIBUTE_TAG_INFO`，并用同一 handle 派生元数据和 ObjectIdentity。
- **处置**：已修；按 reparse tag 分类并复用已打开 handle。

### R-03 — Windows ZIP 名称冲突与非法组件必须在写入前拒绝

- **文件与行**：`crates/aether-core/src/archive.rs:73–135`。
- **问题**：Windows 大小写不敏感卷上，大小写不同的 archive entry 可映射到同一输出名；保留设备名和尾随点/空格等名字会令解压语义不明确。
- **严重度**：高（数据覆盖/解压中途失败）。
- **建议**：按平台文件系统语义生成 collision key，并在每个组件落盘前使用统一 Windows 名称校验。
- **处置**：已修；冲突检测仅在 Windows 大小写折叠，非法组件提前以 `archive.unsafe_path` 拒绝。

### R-04 — 复制 symlink 时需保留 link 本身而非跟随目标

- **文件与行**：`crates/aether-core/src/operations/copy.rs:21–32`；Windows `AtomicFs` symlink 原语位于 `crates/aether-platform-windows/src/atomic_fs.rs` 与 `crates/aether-core/src/fs/windows.rs`。
- **问题**：链接目录/文件类型应由 no-follow source handle 确认；按路径跟随目标会改变链接语义并可能越出源目录边界。
- **严重度**：高（链接内容/权限边界错误）。
- **建议**：从已锚定链接 handle 解析目标与类型，按目标原样创建 link，不打开或复制 link target。
- **处置**：已修；当前分支按 link source handle 确定目录标志并保留 link 内容；加入链接合同覆盖。

### R-05 — Windows watcher 注册期间不能持有回调所需的 roots 锁

- **文件与行**：`crates/aether-platform-windows/src/watcher.rs:25–58`。
- **问题**：notify Windows 后端可能同步等待回调；订阅路径若持有 roots mutex 调用 `watch()` 会死锁，先 watch 后加 listener 又会丢首个事件。
- **严重度**：高（目录监听卡死/首事件丢失）。
- **建议**：先注册 bounded listener，再释放 roots 锁调用后端 watch；失败时移除 listener/root。
- **处置**：已修；新增同步回调与注册失败回滚测试。事件使用容量为 1 的 invalidation channel，满队列时合并通知，消费方按状态重新扫描。

### R-06 — Shell 回收站交接前应锁住暂存目录位置并复核目标 identity

- **文件与行**：`crates/aether-core/src/operations/staging.rs:95–106`、`crates/aether-core/src/fs/windows.rs:50–71`。
- **问题**：按路径交给 Shell 前父目录可能被移动/替换，导致回收站操作触及错误对象或失败。
- **严重度**：高（数据完整性/删除目标错误）。
- **建议**：在 handoff 整段持有由已开 parent handle 派生的路径 guard，并在交接前复核 child identity。
- **处置**：已修；guard 由 RAII handle 释放，handoff 前再次校验目标 identity。

### R-07 — 缩略图解码与缓存必须有确定的输入/内存/总量上限

- **文件与行**：`crates/aether-platform-windows/src/thumbnails.rs:138–194,202–260`。
- **问题**：远端/本地图像输入可很大或像素尺寸异常；无界 decode/cache 会推高内存并填满用户目录。
- **严重度**：高（资源耗尽）。
- **建议**：对输入字节、维度、分配量和 cache entry/bytes 同时设上限；仅清理本服务生成的缓存文件。
- **处置**：已修；输入限 20 MiB、宽高限 4096、decoder allocation 限 64 MiB，缓存最多 512 项/128 MiB，且只删除命名空间内完成的 PNG。

### R-08 — Credential Manager 错误不能统一映射成认证失败

- **文件与行**：`crates/aether-platform-windows/src/keychain.rs:12–43`。
- **问题**：权限拒绝、条目不存在与内部错误被混为一类会误导设置界面并掩盖存储故障。
- **严重度**：中。
- **建议**：分别保留 PermissionDenied、Missing 和 Internal 语义。
- **处置**：已修；`NoStorageAccess`、`NoEntry` 与其他 keyring errors 分别映射。

### R-09 — PowerShell 文件路径不得以 lossy UTF-8 替换 UTF-16 code units

- **文件与行**：`crates/aether-platform-windows/src/terminal/commands.rs:5–23`；合同测试 `crates/aether-platform-windows/tests/terminal_commands.rs`。
- **问题**：Windows 路径可能含无法构成有效 UTF-8 的 UTF-16 unit；`to_string_lossy()` 会用 replacement character 改变路径。
- **严重度**：中（脚本文件无法执行或指向错误路径）。
- **建议**：有效 UTF-8 使用安全单引号转义；否则基于原始 UTF-16 unit 构造 PowerShell char array。
- **处置**：已修；新增 unpaired-surrogate 合同测试（仅 Windows 原生执行）。

### R-10 — 外观状态不能将失败的 DWM HRESULT 报告为成功

- **文件与行**：`crates/aether-platform-windows/src/appearance.rs:28–83,148–181`。
- **问题**：原实现忽略暗色标题栏 DWM HRESULT，可能 backdrop 成功但 dark-mode 应用失败，状态仍显示成功；backdrop 失败原因还会被错误描述成 Windows 版本缺失。
- **严重度**：低/中（状态误报）。
- **建议**：分别捕获两种属性 HRESULT；保留各自成功语义与真实错误码。
- **处置**：已修；`AppearanceStatus.applied` 保持 backdrop 语义，两个 HRESULT 各自返回 reason/code，并新增纯逻辑测试。

### R-11 — Windows UI profiler 编译路径误引入 macOS-only runner hooks

- **文件与行**：`crates/aether-gpui/src/ui_test.rs`、`src/ui_test/runner_windows.rs`、`app.rs`、`app/directory.rs`、`views/chrome/sidebar.rs`、`views/files/zoom.rs`、`views/mod.rs`、`views/settings.rs`、`views/settings/{appearance,diagnostics,motion}.rs`、`views/tabs/mod.rs` 及 `src/ui_test/runner/**`。
- **问题**：启用 `ui-profiler` / `visual-test` 时，Windows all-targets 会编译仅适用于 macOS 的测试 runner、埋点/API 与 Unix 权限调用。
- **严重度**：高（feature 下 Windows 构建失败）。
- **建议**：平台专用 instrumentation 在调用点和 helper 定义两端一致使用 target cfg；Windows unsupported runner 明确标识为 unsupported，不伪报通过。
- **处置**：已修；macOS 专用埋点收窄至 macOS target，Windows smoke runner 用显式 unsupported 路径；Windows feature check 与 Clippy 均通过。

## 文件覆盖台账与最终验证

### 最终验证证据

| 命令 | 结果与覆盖 |
|---|---|
| `cargo test --workspace --locked` | 退出码 0；workspace 默认测试通过。包含 1 项 opt-in UI test 忽略项。|
| `cargo test --workspace --locked --features aether-gpui/ui-profiler --quiet` | 退出码 0；feature-enabled 宿主测试通过，1 项 opt-in UI 测试及 2 项需要桌面/外部 terminal 的测试被 ignore。|
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 退出码 0；host workspace 全 target、零 warning。|
| `cargo clippy --workspace --all-targets --features aether-gpui/ui-profiler --locked -- -D warnings` | 退出码 0；feature-enabled host 全 target、零 warning。|
| `cargo xwin check --workspace --exclude aether-platform-macos --all-targets --features aether-gpui/ui-profiler --target x86_64-pc-windows-msvc --locked` | 退出码 0；Windows target 的 core、windows platform、facade、GPUI 与全 targets 通过类型检查。|
| `cargo xwin clippy --workspace --exclude aether-platform-macos --all-targets --features aether-gpui/ui-profiler --target x86_64-pc-windows-msvc --locked -- -D warnings` | 退出码 0；Windows 全 target/feature `-D warnings` 通过。|
| `cargo xwin test -p aether-platform-windows --target x86_64-pc-windows-msvc --locked --no-run` | 退出码 0；Windows crate 的 9 个测试 harness 编译成功；未在 Windows 上执行。|
| `cargo fmt --all -- --check` | 退出码 0。|
| `python3 -m unittest scripts.test_platform_boundaries scripts.test_windows_build` | 15 项：9 通过、6 项 PowerShell Windows-only 用例在 macOS host 跳过。|
| `git diff --check` | 退出码 0。|

### Windows 原生验收边界

当前宿主是 macOS，Windows 目标仅通过交叉类型检查、Clippy 与测试 harness 编译，不能替代运行时行为。原生 GUI/COM/STA、通知区线程生命周期/Explorer 重启、文件选择/分享对话框、DWM/backdrop、PowerShell 的 6 个 Windows-only 行为用例、混合 DPI、多卷/USB/ACL/NTFS-ReFS-SMB、设备安全弹出及原生媒体/PDF 预览均**需 Windows 实机环境，静态审查到此为止**。安装器、代码签名、自动更新、嵌入式 PDF/媒体预览和设备级安全弹出目前未实现；它们是产品缺口，不应记成“待实机验证后自然通过”。

### 审查期修复变更逐文件清单（独立后续提交）

| 文件 | 增删行 | 目的与处置 |
|---|---:|---|
| `Cargo.lock` | +1 / −0 | 依赖/feature 锁文件同步；workspace locked 测试已验证。 |
| `crates/aether-core/src/archive.rs` | +17 / −3 | R-03 ZIP Windows 名称/冲突校验修复。 |
| `crates/aether-core/src/domain/entry.rs` | +12 / −3 | R-02 同 handle 元数据与 identity。 |
| `crates/aether-core/src/fs/mod.rs` | +6 / −2 | R-01 隐藏属性错误改为 warning 并继续扫描。 |
| `crates/aether-core/src/fs/windows.rs` | +61 / −7 | R-02 reparse tag / identity；F-01、F-03 仍存在。 |
| `crates/aether-gpui/src/app.rs` | +4 / −4 | R-11 profiler instrumentation 改为 macOS target cfg。 |
| `crates/aether-gpui/src/app/directory.rs` | +10 / −10 | R-11 profiler instrumentation 改为 macOS target cfg。 |
| `crates/aether-gpui/src/ui_test.rs` | +27 / −14 | R-11 runner/hooks target cfg 与 Windows 明确不支持路径。 |
| `crates/aether-gpui/src/views/chrome/sidebar.rs` | +3 / −3 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/files/zoom.rs` | +2 / −2 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/mod.rs` | +2 / −2 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/settings.rs` | +1 / −1 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/settings/appearance.rs` | +1 / −1 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/settings/diagnostics.rs` | +11 / −7 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/settings/motion.rs` | +2 / −2 | R-11 profiler hook target cfg。 |
| `crates/aether-gpui/src/views/tabs/mod.rs` | +1 / −1 | R-11 profiler hook target cfg。 |
| `crates/aether-platform-windows/Cargo.toml` | +1 / −0 | feature/test dependency 接线；Windows target checks 通过。 |
| `crates/aether-platform-windows/src/appearance.rs` | +103 / −29 | R-10 保留 dark/backdrop HRESULT 与错误码。 |
| `crates/aether-platform-windows/src/clipboard.rs` | +148 / −36 | 隔离剪贴板合同测试输入；避免测试读取宿主全局 clipboard。 |
| `crates/aether-platform-windows/src/diagnostics.rs` | +50 / −6 | 诊断记录替换/错误处理强化，避免部分写入留下损坏状态。 |
| `crates/aether-platform-windows/src/keychain.rs` | +13 / −6 | R-08 Credential Manager 错误分类。 |
| `crates/aether-platform-windows/src/lib.rs` | +3 / −0 | 导出 feature-gated Windows thread timing helper。 |
| `crates/aether-platform-windows/src/paths.rs` | +8 / −1 | Windows app/data path 解析边界修正。 |
| `crates/aether-platform-windows/src/smb.rs` | +16 / −2 | SMB 凭证清理及取消路径收敛。 |
| `crates/aether-platform-windows/src/status_item.rs` | +88 / −13 | F-07 关闭消息 fallback 和 HWND/sender 清理；双投递失败仍可能 detach。 |
| `crates/aether-platform-windows/src/terminal/commands.rs` | +16 / −0 | R-09 保留非 UTF-8 表示路径的 UTF-16 code units。 |
| `crates/aether-platform-windows/src/thumbnails.rs` | +47 / −19 | R-07 有界解码与命名空间缓存淘汰。 |
| `crates/aether-platform-windows/src/workspace.rs` | +48 / −8 | Shell open-with/default-app 的成功语义与路径处理强化。 |
| `crates/aether-platform-windows/tests/terminal_commands.rs` | +13 / −0 | R-09 PowerShell quoting/order/UTF-16 合同测试。 |
| `scripts/test_platform_boundaries.py` | +7 / −6 | 平台依赖方向与边界回归断言。 |
| `crates/aether-gpui/src/ui_test/runner_windows.rs` | 新文件 | R-11；Windows runner 显式返回 unsupported，不以空测伪报通过。 |
| `crates/aether-platform-windows/src/appearance_policy.rs` | 新文件 | R-10；独立可测试 backdrop policy。 |
| `crates/aether-platform-windows/src/test_timing.rs` | 新文件 | Windows GetThreadTimes 实现 ui-profiler CPU 时间 helper。 |
| `crates/aether-platform-windows/tests/appearance_policy.rs` | 新文件 | R-10 backdrop/accessibility policy 纯逻辑测试。 |
| `crates/aether-platform-windows/tests/clipboard_named.rs` | 新文件 | 命名 clipboard payload 的宿主可执行隔离测试。 |


### 逐文件覆盖矩阵

下表按 `git diff --numstat f3848ef..e4b4c5d` 自动核对提交的每个差异文件与增删行；所有行都已逐文件审阅。`F-*` 指向未修风险，`R-*` 指向已处置问题，其余表示未发现额外需列项。

**审查期修复变更**：30 个 tracked 文件修改、5 个新增源代码/测试文件；本报告作为审查记录随同独立后续变更集保存。此清单与原功能提交的 146 文件覆盖矩阵分别统计。Python 测试生成的 `scripts/__pycache__` 已移入回收站。修复文件清单见下方附表。

| 文件 | 新增/删除行 | 发现/处置 |
|---|---:|---|
| `.github/workflows/windows.yml` | +45 / −0 | 已逐文件审阅；无额外发现 |
| `Cargo.lock` | +153 / −1 | 已逐文件审阅；无额外发现 |
| `Cargo.toml` | +2 / −1 | 已逐文件审阅；无额外发现 |
| `DESIGN.md` | +6 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/Cargo.toml` | +9 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/archive.rs` | +4 / −8 | 已逐文件审阅；R-03 |
| `crates/aether-core/src/domain/entry.rs` | +35 / −2 | 已逐文件审阅；R-02 |
| `crates/aether-core/src/domain/error.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/domain/location.rs` | +40 / −14 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/fs/anchored_windows.rs` | +173 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/fs/mod.rs` | +23 / −4 | 已逐文件审阅；R-01 |
| `crates/aether-core/src/fs/windows.rs` | +261 / −0 | 已逐文件审阅；F-01、F-03；R-02 |
| `crates/aether-core/src/import.rs` | +1 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/lib.rs` | +1 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/operations/copy.rs` | +14 / −8 | 已逐文件审阅；R-04 |
| `crates/aether-core/src/operations/plan.rs` | +2 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/operations/staging.rs` | +9 / −5 | 已逐文件审阅；F-02、F-03；R-06 |
| `crates/aether-core/src/os.rs` | +100 / −0 | 已逐文件审阅；F-04 |
| `crates/aether-core/src/platform.rs` | +36 / −10 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/settings.rs` | +1 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/settings/shortcuts.rs` | +14 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/settings/shortcuts_windows.rs` | +9 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/settings/terminals.rs` | +22 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/storage/migrations.rs` | +6 / −8 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/src/storage/mod.rs` | +2 / −5 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/archive.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/contracts.rs` | +2 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/file_trays.rs` | +4 / −7 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/filesystem.rs` | +10 / −10 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/operation_races.rs` | +16 / −13 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/operations.rs` | +7 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/permanent_delete.rs` | +5 / −4 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/permanent_delete_review.rs` | +8 / −4 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/recent_destinations.rs` | +3 / −7 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/settings_customization.rs` | +22 / −7 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/settings_validation.rs` | +20 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/support/mod.rs` | +26 / −137 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/support/unix.rs` | +144 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/support/windows.rs` | +77 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-core/tests/windows_paths.rs` | +69 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/Cargo.toml` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/app.rs` | +12 / −12 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/app/directory.rs` | +8 / −9 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/main.rs` | +2 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/services/mod.rs` | +11 / −12 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/services/task_execution.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/state/categories/scan.rs` | +5 / −5 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/phase_timing.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/ai_settings.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/dialog_history.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/directory_gestures.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/directory_responsiveness.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/home.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/native_experience.rs` | +5 / −5 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/native_menus.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/native_pickers.rs` | +12 / −12 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/native_share.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/open_with.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/polish.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/quick_jump.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/quick_transfer/regressions.rs` | +6 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/review_fixes.rs` | +4 / −4 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/storage.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/tab_windows.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/terminal_scripts.rs` | +4 / −4 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/ui_test/runner/ui_followups.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/ai_settings.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/ai_settings/assets.rs` | +10 / −8 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/appearance.rs` | +10 / −12 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/chrome/toolbar.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/contextmenu.rs` | +4 / −10 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/contextmenu/open_with.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/dialogs/name_operation.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/extensions.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/file_actions.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/file_actions/terminal.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/file_tasks.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/home.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/interaction/directory_open.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/mod.rs` | +1 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/native.rs` | +5 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/native_handle.rs` | +12 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/network.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/network/smb.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/operations.rs` | +4 / −4 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/operations/history.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/permanent_delete.rs` | +2 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/preview.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/preview/actions.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings.rs` | +5 / −5 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings/appearance.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings/catalogs.rs` | +5 / −7 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings/diagnostics.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings/maintenance.rs` | +3 / −3 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/settings/scripts.rs` | +20 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/share.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/tabs/gestures.rs` | +1 / −1 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/tabs/mod.rs` | +2 / −6 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/tabs/transfer.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/src/views/transfer_target.rs` | +2 / −2 | 已逐文件审阅；无额外发现 |
| `crates/aether-gpui/tests/ui_state.rs` | +18 / −11 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/Cargo.toml` | +43 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/appearance.rs` | +136 / −0 | 已逐文件审阅；R-10 |
| `crates/aether-platform-windows/src/atomic_fs.rs` | +62 / −0 | 已逐文件审阅；R-04 |
| `crates/aether-platform-windows/src/clipboard.rs` | +276 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/diagnostics.rs` | +112 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/dialogs.rs` | +142 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/keychain.rs` | +37 / −0 | 已逐文件审阅；R-08 |
| `crates/aether-platform-windows/src/lib.rs` | +44 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/menu.rs` | +92 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/metadata.rs` | +17 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/paths.rs` | +61 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/permissions.rs` | +83 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/preview.rs` | +52 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/share.rs` | +123 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/shell.rs` | +32 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/smb.rs` | +53 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/smb/address.rs` | +37 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/status_item.rs` | +222 / −0 | 已逐文件审阅；F-07 |
| `crates/aether-platform-windows/src/terminal.rs` | +309 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/terminal/commands.rs` | +103 / −0 | 已逐文件审阅；R-09 |
| `crates/aether-platform-windows/src/thumbnails.rs` | +340 / −0 | 已逐文件审阅；R-07 |
| `crates/aether-platform-windows/src/trash_service.rs` | +18 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/updater.rs` | +19 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/volumes.rs` | +122 / −0 | 已逐文件审阅；F-05 |
| `crates/aether-platform-windows/src/watcher.rs` | +189 / −0 | 已逐文件审阅；R-05 |
| `crates/aether-platform-windows/src/wide.rs` | +17 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/src/window_drag.rs` | +224 / −0 | 已逐文件审阅；F-06 |
| `crates/aether-platform-windows/src/workspace.rs` | +168 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/tests/filesystem.rs` | +126 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/tests/operations.rs` | +267 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/tests/smb_address.rs` | +34 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/tests/terminal.rs` | +74 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform-windows/tests/terminal_commands.rs` | +113 / −0 | 已逐文件审阅；R-09 |
| `crates/aether-platform-windows/tests/watcher_contracts.rs` | +5 / −0 | 已逐文件审阅；R-05 |
| `crates/aether-platform/Cargo.toml` | +14 / −0 | 已逐文件审阅；无额外发现 |
| `crates/aether-platform/src/lib.rs` | +21 / −0 | 已逐文件审阅；无额外发现 |
| `docs/STATUS.md` | +2 / −0 | 已逐文件审阅；无额外发现 |
| `docs/aegis/INDEX.md` | +2 / −0 | 已逐文件审阅；无额外发现 |
| `docs/aegis/adr/implemented/architecture/2026-12-05-windows-platform-isolation.md` | +21 / −0 | 已逐文件审阅；无额外发现 |
| `docs/aegis/plans/2026-12-05-windows-platform.md` | +43 / −0 | 已逐文件审阅；无额外发现 |
| `docs/windows.md` | +62 / −0 | 已逐文件审阅；无额外发现 |
| `scripts/build-windows.ps1` | +103 / −0 | 已逐文件审阅；无额外发现 |
| `scripts/test_platform_boundaries.py` | +33 / −0 | 已逐文件审阅；无额外发现 |
| `scripts/test_windows_build.py` | +194 / −0 | 已逐文件审阅；无额外发现 |
