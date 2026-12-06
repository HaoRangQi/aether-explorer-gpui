# 插件平台首版与真实开发闭环

<spec-entry category="quality" keywords="plugins,sdk,component,workbench,verification,packaging" date="2026-12-06" source="docs/aegis/plans/2026-12-06-plugin-platform.md；examples/DEVELOPMENT.md；plugin-platform/lifecycle.json；plugin-platform/reload.json；本轮构建与签名命令">

本地 `plugins` 分支从 `0a954ae` 继续完成基座、框架、SDK／CLI、真实插件与应用闭环，并继续以第三款独立插件检验权限边界。macOS 交付物为 `dist/Aether Explorer GPUI.app`，**0.1.0 build 22、默认 features、arm64 release、ad-hoc 签名**；两款官方代码包位于包内 `Contents/Resources/Plugins`。本轮没有推送、合并或改写用户真实 profile。

可直接取用的 ZIP 为 `dist/Aether Explorer GPUI-plugins-build22.zip`，49,218,962 字节、410 entries，使用 macOS `ditto --sequesterRsrc --keepParent` 保存应用包。已检查归档内的主程序、helper、两款插件、Info.plist 与 Sparkle。首版功能提交为 `e73d451`，本轮权限状态修正与交付记录用 `git log -1 -- docs/evidence/plugin-platform.md` 定位。

## 可以实际使用的版本

- 设置 → 插件：官方／本地包安装、明确读取授权、启停／撤权、卸载、版本回退与诊断。官方包没有额外权限。
- 插件工作台：运行独立 SHA-256 和 CSV／JSON guest；任务进入原 TransferManager，表格支持虚拟滚动、筛选、排序、列宽、键盘选择和复制；本窗口的旧结果可以回选。
- 数据预览：在文件信息页或文件动作中按扩展名消费已保存的提供方；提供方不可用时回到内置文件信息，系统 Quick Look 继续使用原入口。
- 工作台方案：保存外观、文件区域、命令顺序／快捷键、侧栏包与实际布局快照、预览偏好；可导入／导出、切换和恢复内置默认。方案不携带权限或可执行包。
- 独立开发：只用公共 SDK 与 WIT 编写 Component，经 CLI `validate → pack → inspect` 后本地安装。入口与限制见[插件指南](../plugins/README.md)和[API 0.1](../plugins/code-plugins.md)。

## 真实独立开发暴露的问题已回修

外部工程 `/tmp/aether-plugin-preview-cleanroom.Y8n27R` 只复制公开 SDK 和 guest 工程，没有应用内部 crate。它把插件改为 `cleanroom.data-preview` v0.1.1，并把 JSON 第二列改为 `Cleanroom value`。独立构建、CLI 包生成和安装后，应用显示了新列名；第二个进程重启后还实际调用了该提供方，排除了宿主内置算法或只读偏好的假闭环。

开发过程中修复了 native guest 导出宏链接失败、解析器吞掉 typed I/O 错误、真实 10,000 行输入 fuel 不足、ResourceLimit 被降级，以及重复 WIT／生成 bindings 干扰工程等问题。各项反例与 SDK／guest 检查见[独立开发记录](../../examples/DEVELOPMENT.md)。随后 runtime 的撤权、启动／取消、迟到事件与包回收测试又修复了生命周期问题；最终该 crate 共 18 项测试通过。

首次独立代码审查发现的 8 项缺陷均已修复并限定复审闭口：旧连接复活 `settings.plugins`；SHA 命令误匹配；多个任务结果被覆盖／关闭漏取消；保存期间丢多窗口更新；导航被旧结果覆盖；快捷键占用旧 override；方案只保存侧栏 ID；默认预览偏好没有实际消费者。修复保持 Core Store、TransferManager 与原快捷键 registry 的唯一所有权。

首版之后，又从仓库外的独立 SDK 工程开发 `cleanroom.selection-metadata` v0.1.0。它声明 `capabilities: []`，只显示选区名称和大小；另一个命令故意尝试读取内容。公开 `build → validate → pack → inspect` 产出 39,385 字节的真实 Component 包；包内签名 helper 的两项平台集成测试确认：零授权可以安装、启用和计算元数据，读取内容则由真实 broker 返回 typed `PermissionDenied`。可复现源码和命令保留在[metadata 验收夹具](../../crates/aether-plugin-host/tests/fixtures/metadata-probe/README.md)。

这次实际开发发现并修复了三个界面问题：无 capability 插件停用时误报“等待授权”；所有安装通知都要求读取授权；已有代码插件时，侧栏布局空态仍误称没有任何自有插件。生产修复只调整既有状态投影和文案，未扩展权限模型或 API。

## 应用交互和重启直接证据

[lifecycle.json](plugin-platform/lifecycle.json) 为当前候选的实际 GPUI 窗口事件，13 个场景全部通过，耗时 33.725 秒；[reload.json](plugin-platform/reload.json) 来自另一个独立进程，耗时 2.793 秒。前者覆盖：

1. 两个真实包初装停用、拒绝未授权启用、明确授权后运行。
2. 新插件快捷键可配置，旧 refresh override 保持。
3. 多选 SHA-256 经真实 helper／broker／任务返回表格并复制。
4. 导航回文件、历史结果回选，以及 16 MiB 文件的迟到真实 helper 结果不抢导航。
5. CSV 10,000 行、末行 9999、键盘／虚拟滚动与筛选。
6. 外部独立包的修改后 schema 在应用中显示；切文件后实际数据预览动作消费默认提供方；恢复内置文件信息。
7. 两窗口广播、本地 saving pending、真实 Store Conflict 后 settle，以及侧栏 A → B → 默认 → 应用 A 的实际布局恢复。
8. 真实窗口释放时取消两个自有未完成任务，另一窗口的任务保留；撤权、组合方案和重启持久化。此项任务取消使用 Core 注册的受控任务夹具，其余命令／预览使用真实 guest。

已查看并保留的画面：

| 场景 | 应用自有渲染 |
| --- | --- |
| 管理与授权 | [插件管理](plugin-platform/plugin-management.png) |
| 多选校验与结果 | [校验结果](plugin-platform/plugin-checksum-result.png) |
| 大表末行／筛选 | [10,000 行](plugin-platform/plugin-preview-10000.png)、[筛选](plugin-platform/plugin-preview-filtered.png) |
| 外部开发修改后的列名 | [Cleanroom value](plugin-platform/plugin-cleanroom-result.png) |
| 深色紧凑方案 | [900 × 700 工作台](plugin-platform/plugin-workbench-dark.png) |

这些是 GPUI 实际窗口的应用自有渲染。09:50 的最新 [Orca 观察](plugin-platform/native-observation.json)返回 `permission_denied`，提示需要 Accessibility；此前的 `screen_locked` 已不再是最新错误。系统合成截图、外部 AX 和真实系统文件选择器操作尚无本轮通过证据。

本轮追加的 [metadata.json](plugin-platform/metadata.json) 使用同一个生产 runtime、真实 helper 和 broker，4 个 markers 全部通过，耗时 11.493 秒。覆盖无授权安装／启用、原生表显示 `alpha.txt`／14 bytes、越权读取拒绝，以及停用／卸载后原文件保留。已实际检查[停用状态](plugin-platform/plugin-metadata-disabled.png)、[元数据结果](plugin-platform/plugin-metadata-result.png)和[停用后的管理页](plugin-platform/plugin-metadata-stopped.png)。场景的 picker 输入由测试夹具提供，真实系统文件选择器仍单列验收。

## 构建、测试与签名

以下检查均已执行且 exit 0。完整原始日志仍在本机 `/tmp/aether-plugin-platform-*.log`，不以其本地路径作为检出后的附件链接。

| 检查 | 结果与范围 |
| --- | --- |
| 首版 `cargo test --workspace --locked` | 83 suites，636 passed、0 failed、4 ignored；包含真实 checksum guest 以及包安装／坏更新／正常更新／回退／篡改拒绝／卸载。本轮新增 metadata 门控测试由下述定向命令执行。 |
| `cargo test -p aether-plugin-host --locked` | 最终 helper 结构清理后再次通过两个真实集成测试。 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过。 |
| `cargo clippy -p aether-gpui --features ui-profiler --all-targets --locked -- -D warnings` | 包括 `visual-test` 场景的 feature 组合通过。 |
| `cargo fmt --all -- --check` | 最后统一格式后通过。 |
| Python 边界／文档夹具 | `test_platform_boundaries.py` 3 passed；`test_check_docs.py` 12 passed；Git 索引级文档链接与 Aegis bundle／结构检查通过。 |
| SDK 与两个 guest | SDK 6 个 Reader tests＋1 doc-test，preview 10 个 parser tests，checksum 3 个 tests；三者 Clippy 和两个真实 release Component 构建通过。 |
| 正式包内 helper | 通过外部 cleanroom 工程的 3 个真实 Component tests，3.35 秒：CSV／JSON 各 10,000 行、超限 typed error 和修改后的 schema。 |
| build 22 包内 helper | 平台集成 2 passed，2.55 秒，含 metadata 无授权和越权读取反例；独立 cleanroom 预览 3 passed，1.90 秒。 |
| 本轮增量检查 | `cargo clippy -p aether-gpui --features ui-profiler -p aether-plugin-host --all-targets --locked -- -D warnings`、workspace fmt 和 diff check 通过；metadata fixture release Component、Clippy／fmt 通过。 |
| Windows 原生执行 | 真实 PowerShell 17 passed、Rust 78 passed；真实 checksum、独立预览和 metadata 权限测试在优化 helper 上运行；[完整记录](plugin-platform-windows.md)与[逐 suite 输出](plugin-platform/windows-native-tests.json)。 |

workspace 的 4 项忽略分别为合成性能 benchmark、宿主 root volume protocol 和两个需要独立桌面终端的原有检查。它们没有被当作通过。

macOS 本轮构建命令为 `env AETHER_BUILD_NUMBER=22 CARGO_BUILD_JOBS=3 scripts/build-app.sh`，release 编译耗时 3m36s。`codesign --verify --deep --strict` 再次通过；主程序与 helper 均为 arm64，helper 签名读回包含 `com.apple.security.cs.allow-jit=true`。这是 ad-hoc 本地开发签名，未执行 Developer ID 签名或 notarization。

[包清单](plugin-platform/macos-package.json)确认 `example.checksum` 和 `example.data-preview` v0.1.0，目录只有两个明确官方包。包内 helper 使用该 release 签名产物运行上述外部测试。默认 features 主程序以全新隔离 profile 启动，[build 22 启动记录](plugin-platform/package-startup.json)确认 schema 6、首帧、原生窗口创建和持续存活，空闲时无 helper 子进程；该启动证据没有代替上方独立交互构建的 UI 场景。

## 本轮构建产物清理

2026-12-06 10:06 的最新清理以 13 份成功 Cargo JSON 产物清单保护各用途的最新构建、测试和检查结果，包含调试 UI／工具、workspace tests／Clippy、macOS release、Windows MSVC 与原生测试所用 exe。失败的 Windows release 主程序构建不作为保留依据；成功的 release helper 及其依赖保留。根二进制的 deps 副本按 inode 或完整内容比对保护，不按文件年龄推断旧依赖。

在无 Cargo／rustc 和 target 文件占用时，按精确路径、inode、mtime 和大小复核，仅 unlink 5,124 个过期文件。`target` 从 27.575 GiB 降至 24.559 GiB，减少 3.016 GiB；8,777 个保留文件的 inode／大小／mtime 未变，全部 7,629 个目录结构未变。当前仍有多 profile／target 的有效依赖，时间戳较早的复用文件继续保留。macOS build 22 应用／ZIP、最新 debug／release／MSVC 二进制和 guest 构建均保留，没有执行 `cargo clean`。逐轮量值及本地逐文件清单入口见[清理记录](plugin-platform/artifact-cleanup.json)。

同日按用户要求清除本任务的 Windows 验收环境。该环境为 **AMD64／x86-64 Windows**，在 arm64 宿主通过 QEMU TCG 模拟，并非 ARM Windows。先退出直接 QEMU 实例，再由 Cua CLI 删除受管实例和专属镜像缓存；停止专属 daemon 后核对无占用，精确删除任务磁盘／ISO／运行时缓存文件，剩余目录结构保留。VM 清理释放约 11.641 GiB；连同 target 清理后，系统可用空间约 35.8 GiB。已导出的原生测试证据保留，共享 Cua 服务未受影响；[清理证据](plugin-platform/windows-vm-cleanup.json)记录本次范围。后续不自动重建该 VM。

## 架构、兼容与剩余平台依赖

[平台决定](../aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md)、`DESIGN.md` 与公开参考已同步。旧物理 `settings.plugins` 写路径已由 v5 迁移和数据库写屏障退役，v1 parser／public Settings JSON 映射保留；方案以双 CAS 同事务写入。没有新增文件操作、历史或任务事实 owner，也没有开发者私有绕行 API。

新增手写生产 owner 均少于 800 行。既有 `app.rs` 从 1,408 行到 1,468 行，增加服务／释放／保存完成回调适配；runtime、安装、broker 与结果投影留在独立模块。维护建议是监控该既有入口体积，新增插件行为继续归对应 owner；本轮没有为拆文件改变成熟入口。

最大的新增渲染块是 `render_plugin_results`，约 290 行，集中组合结果控制区、表头与虚拟列表；行投影已单独持有，任务聚合和 broker 位于其他 owner。复杂度治理建议为监控该视图和原 app 入口体积。净复杂度增加用于真实执行监督、公开协议和可恢复数据模型；同时退役旧存储双写、快捷键旁路和迟到结果重开路径，未增加平行事实 owner。

macOS build 22 开发预览可用，外部 AX、系统合成观察和真实 picker 仍待解决最新 Accessibility 权限阻碍。Windows 原生 PowerShell 17 项合同与 Rust 78 项测试已通过；release 主程序／ZIP 和桌面插件场景仍需后续可用的目标环境，本任务 VM 已按用户要求移除，不再自动创建。正式外部分发的 Developer ID／notarization 留在发行阶段。

</spec-entry>
