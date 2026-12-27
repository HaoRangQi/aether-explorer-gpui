# 社区升级与 Windows 草稿验收 · 2026-12-25

前两节记录当时的测试包和草稿，随后由[双平台社区预览版](../releases/0.0.1-draft.md)取代。下文的 macOS 废纸篓修复晚于 build 4，已随 [1.0.1-beta / build 5](../releases/1.0.1-beta.md) 发布。

## macOS：在隔离配置下通过 Sparkle 升级

测试 1 → 测试 2 两包使用同一提交 `0769291`。测试在 Apple M1 Pro、macOS 27.0.1 上完成；应用与数据库均位于本轮独立临时目录。

1. 在 build 1 里打开「显示隐藏文件」、收藏测试目录、安装并启用「轻彩」插件，将夹具改名并确认操作历史可撤销。
2. 打开更新提示，按 Esc 关闭；原应用进程仍运行，应用的构建号仍是 1。再次检查，点击「安装更新」。
3. Sparkle 原地替换测试包并自动启动新进程，`CFBundleVersion` 为 2。新进程打开的是同一个隔离 SQLite 文件。升级前后读出的设置、收藏、插件启用状态、重命名记录 ID 和可撤销状态一致，改名后的文件仍在。
4. 从 build 2 再次检查，Sparkle 提示「您使用的就是最新版」。

这轮验证的是测试 feed 和配置连续性，该测试进行时的公开社区版是 `v0.0.1 / build 3`。Intel、正式签名及签名身份变化后的系统授权不在本轮范围内。

## Windows：原生 ZIP 单独构建

草稿来自 [Windows x64 原生构建](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/51737638510)，源码为 `11e546e`（应用源码与 `a4fa4fe` 一致，不含下文的专项修复）。`aether-explorer-windows-x86_64.zip` 共 51,318,142 字节，归档完整性、两个 x64 PE32+ 可执行文件、11 个插件包与目录清单对应关系均已核对。GitHub 中的资产曾上传到独立 Release 草稿，未公开；当时 Latest 指向 macOS 的 `v0.0.1`。

草稿构建与 push／PR 的全量门禁分开；[常规 CI 的目录句柄权限错误](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/51728839545/job/159912824295) 仍需在 Windows 修复并复验。桌面启动和文件操作只在专用 Windows 机器上用夹具验收。

## 双平台公开预览与后续变更

`v0.0.1-draft` 对应 `35447fc`，不是前两节的测试包。macOS Universal build 4 的两个版本归档、两个稳定别名、四个摘要及签名 appcast，加上 Windows x64 ZIP 和摘要，共 11 个资产。发布时 GitHub 记录的大小与摘要和本地产物一致，公开更新源与签名原件一致；网页链路超时，未通过该链路重新下载全部大包。逐包验证与限制见[发行说明](../releases/0.0.1-draft.md)。没有用公开包重跑 build 3 → 4 自动更新。

`6c25a9d` 的 R2 与无障碍名称已进入公开包。`d7ee377` 后续更新了双语 README 和官网下载区的 Windows 提示。以下 R1 验收在本机使用 `1e38fdd` 完成。

## 专项复核

- **官网 Safari 27.0.1：**在[已部署主页](https://haorangqi.github.io/aether-explorer-gpui/)切换中英文、分别打开第 05 组「玻璃材质」和第 08 组「多窗口」，确认两组独立，第 08 组同时渲染两个窗口，英文状态播报为 “Slide 8 of 8, Multiple windows”。下载区的 DMG、ZIP 及两个校验文件链接均指向公开社区版。
- **「检查更新」无障碍名称：**补齐按钮原先缺失的 macOS AX 名称。隔离开发包中已通过名称定位并激活该按钮，实看得到「此构建尚未配置更新渠道」提示。完整 VoiceOver 流程仍需单独验收。
- **旧安全记录 R2：**AI 显式批准的目录现在把解析后的身份带入执行计划，与准备阶段捕获的目标父目录核对。新回归在修复前因无批准身份失败，修复后通过；覆盖普通目录和显式选中的目录符号链接，并连同 AI 边界、归档、提供商测试共通过 21 项。见 [AI 执行计划源码](../../crates/aether-core/src/ai/plan.rs)。
- **历史覆盖表：**[旧覆盖表](feature-coverage.csv)保留原采样状态，逐项对照见[功能覆盖](feature-coverage.md)；本页记录本轮实际复验的路径。锁屏／解锁及 VoiceOver 需可中断的 macOS 会话；跨屏拖拽需用真实输入复验；NAS 和外置盘需使用授权测试共享及独立测试盘。

## R1：macOS 废纸篓交接与失败恢复

[历史复核 R1](core-security-rereview.md)指出：系统按路径接收文件。如果上级目录允许其他账户改名，只把暂存目录设为私有仍不足以保证系统收到用户选中的项目。

直接移入废纸篓、撤销创建或复制的输出、替换后清理旧文件，现统一使用[同卷暂存](../../crates/aether-core/src/operations/staging.rs)。macOS 从根目录逐层[检查目录权限](../../crates/aether-platform-macos/src/trash_service/namespace.rs)，不跟随目录符号链接。原位置不满足条件时，只有同卷且通过检查的用户主目录可用于暂存。找不到合适位置就停止，不跨卷复制删除，也不改为永久删除。

[调用系统废纸篓](../../crates/aether-platform-macos/src/trash_service.rs)前再次核对目录链与项目身份。移入失败时，只有同一项目才会被放回，且不覆盖后来出现的同名文件。若原位置被占用，操作历史给出已核实的取回路径。替换已经生效但清理失败时，保留新文件并报告旧文件的暂存位置；无法确认身份时不提示取回未经核实的文件。

本机 Apple Silicon 验收：

- [系统废纸篓往返](../../crates/aether-platform-macos/tests/trash_restore.rs) 2 项：中文文件名、非空目录、共享目录下的符号链接；同名占位时撤销停止，移开占位后重试成功，链接目标保持原样。
- [交接与失败恢复](../../crates/aether-platform-macos/tests/trash_handoff.rs) 7 项、目录检查 2 项：共享祖先、扩展 ACL、符号链接、不同设备编号、交接前身份变化、撤销创建、替换清理及恢复冲突。修复前回归曾观察到共享路径仍被交接、同名占位被误认成原文件、恢复路径缺失及错误退回其他文件，修复后均通过。
- 原子文件操作与 AI 执行 7 项，核心文件操作、历史记录与删除回归 47 项，双语错误提示 6 项。范围为本机定向验证；不同设备编号使用夹具，未接入真实外置盘或 NAS，也未模拟同一账户下的恶意进程。

上述定向用例合计 71 项。另在修复侧栏初始化问题（`b2a21a8`）后通过 9 项侧栏与标题用例；本地格式、Clippy 和原生构建通过。托管 macOS 作业 [#51765851918](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/51765851918) 因未分配到 ARM64 运行器而取消，执行了 0 个步骤，不计为通过或代码失败。
