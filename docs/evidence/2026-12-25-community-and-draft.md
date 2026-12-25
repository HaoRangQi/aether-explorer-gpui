# 社区升级与 Windows 草稿验收 · 2026-12-25

## macOS：在隔离配置下通过 Sparkle 升级

[测试 1 → 测试 2](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/qa-upgrade-0769291) 两包使用同一提交 `0769291`。测试在 Apple M1 Pro、macOS 27.0.1 上完成；应用与数据库均位于本轮独立临时目录。

1. 在 build 1 里打开「显示隐藏文件」、收藏测试目录、安装并启用「轻彩」插件，将夹具改名并确认操作历史可撤销。
2. 打开更新提示，按 Esc 关闭；原应用进程仍运行，应用的构建号仍是 1。再次检查，点击「安装更新」。
3. Sparkle 原地替换测试包并自动启动新进程，`CFBundleVersion` 为 2。新进程打开的是同一个隔离 SQLite 文件。升级前后读出的设置、收藏、插件启用状态、重命名记录 ID 和可撤销状态一致，改名后的文件仍在。
4. 从 build 2 再次检查，Sparkle 提示「您使用的就是最新版」。

这轮验证的是测试 feed 和配置连续性，公开社区版仍是 `v0.0.1 / build 3`。Intel、正式签名及签名身份变化后的系统授权不在本轮范围内。

## Windows：原生 ZIP 单独构建

草稿来自 [Windows x64 原生构建](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/51737638510)，源码为 `11e546e`（应用源码与 `a4fa4fe` 一致，不含下文的专项修复）。`aether-explorer-windows-x86_64.zip` 共 51,318,142 字节，归档完整性、两个 x64 PE32+ 可执行文件、11 个插件包与目录清单对应关系均已核对。GitHub 中的资产已上传到独立 Release 草稿，未发布；Latest 仍指向 macOS 的 `v0.0.1`。

草稿构建与 push／PR 的全量门禁分开；[常规 CI 的目录句柄权限错误](https://github.com/HaoRangQi/aether-explorer-gpui/actions/runs/51728839545/job/159912824295) 仍需在 Windows 修复并复验。桌面启动和文件操作只在专用 Windows 机器上用夹具验收。

## 专项复核

- **官网 Safari 27.0.1：**在[已部署主页](https://haorangqi.github.io/aether-explorer-gpui/)切换中英文、分别打开第 05 组「玻璃材质」和第 08 组「多窗口」，确认两组独立，第 08 组同时渲染两个窗口，英文状态播报为 “Slide 8 of 8, Multiple windows”。下载区的 DMG、ZIP 及两个校验文件链接均指向公开社区版。
- **「检查更新」无障碍名称：**补齐按钮原先缺失的 macOS AX 名称。隔离开发包中已通过名称定位并激活该按钮，实看得到「此构建尚未配置更新渠道」提示。完整 VoiceOver 流程仍需单独验收。
- **旧安全记录 R2：**AI 显式批准的目录现在把解析后的身份带入执行计划，与准备阶段捕获的目标父目录核对。新回归在修复前因无批准身份失败，修复后通过；覆盖普通目录和显式选中的目录符号链接，并连同 AI 边界、归档、提供商测试共通过 21 项。见 [AI 执行计划源码](../../crates/aether-core/src/ai/plan.rs)。
- **旧安全记录 R1：**macOS 现用 `NSFileManager.trashItemAtURL`，仍从路径创建 URL。持有目录句柄不等于把系统 Trash 请求绑定到同一对象。R1 继续开放；关闭条件是证明路径交接依然指向已批准对象，或在无法保证时安全拒绝并保留文件。见[历史复核](core-security-rereview.md)和[当前 macOS 桥接](../../crates/aether-platform-macos/src/trash_service.rs)。
- **历史覆盖表：**[旧覆盖表](feature-coverage.csv)保留原采样状态；本页记录本轮实际复验的路径。锁屏／解锁及 VoiceOver 需可中断的 macOS 会话；跨屏拖拽需用真实输入复验；NAS 和外置盘需使用授权测试共享及独立测试盘。
