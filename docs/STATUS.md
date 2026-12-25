# 交付与验收状态

更新于 2026-12-25 · [发行说明](releases/0.0.1-draft.md) · [逐项覆盖](evidence/feature-coverage.md) · [专项验收](evidence/2026-12-25-community-and-draft.md) · [历史交付](STATUS-history.md)

## 用户现在能下载什么

[社区预览 v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) 来自 `35447fc`。`-draft` 是公开版本名的一部分。两个平台都不是正式签名发行版。

| 平台 | 已交付 | 使用限制与验收边界 |
| --- | --- | --- |
| macOS 12+ | Universal build 4，DMG 与 ZIP；ad-hoc 签名、Sparkle Ed25519 签名 | 未经 Apple 公证。已核对两种架构，未在 Intel 实机启动。隔离测试包 1 → 2 已验证取消、安装重启和数据保留；公开包 3 → 4 未做端到端升级。 |
| Windows x64 | 未签名的便携 ZIP，含主程序、插件宿主和插件目录 | **部分功能存在兼容性问题或尚未完善。** PDF 和音视频请用系统应用，弹出设备请用系统的“安全删除硬件”。包级检查通过，桌面操作未验收；常规 CI 的目录句柄权限用例仍失败。见 [Windows 说明](windows.md)。 |

## 哪些修复进了安装包

- **已包含：**`6c25a9d` 修复 AI 操作批准目录与实际目标的身份核对（R2），并为“检查更新”按钮补上无障碍名称。具备名称不等于完整 VoiceOver 流程已通过。
- **仅文案：**`d7ee377` 已在中英文 README 和官网下载区提示 Windows 兼容性限制，没有替换安装包。
- **尚未发布：**本地 `develop` 的 `b2a21a8` 修正 macOS 侧栏 Clippy 报错，`1e38fdd` 修复废纸篓交接与失败恢复（R1）。直接移入、撤销创建或复制、替换后清理改用同卷受信位置；失败不覆盖后来出现的文件，仅提示已核实的取回路径。**公开 build 4 不含 R1**，处理重要文件前请先备份。

[本机复验](evidence/2026-12-25-community-and-draft.md)覆盖 Apple Silicon 上的真实废纸篓往返和定向回归。托管 macOS 作业未分配到机器，没有执行测试。当前没有另行指定的发布候选。

## 原迁移范围还有哪些差异

[170 项源码对照](evidence/feature-coverage.md)中，114 项找到主要实现、38 项部分实现、1 项未找到入口，另有 9 项原计划推迟、8 项原范围排除。唯一未找到的入口是把剪贴板纯文本直接粘贴成 TXT（F150）。文件夹大小开关和诊断开关仍需核对实际调用路径。这是旧需求的源码分类，不是测试通过率。

## 封版前还差哪些证据

| 范围 | 下一次验收与所需条件 |
| --- | --- |
| 文件操作 | 独立复核 [R1、R2 历史问题](evidence/core-security-rereview.md)在候选源码及实际调用方的处理。保留原始失败与修复后结果。 |
| 功能与性能 | 按[覆盖表](evidence/feature-coverage.md)核对未覆盖项；在选定候选上复测[大目录响应](evidence/directory-responsiveness.md)，区分首屏可用、操作延迟与完整加载。历史跑分不能代替新候选。 |
| macOS 桌面 | 在可中断会话验证锁屏恢复、VoiceOver 语音与焦点、真实输入法候选窗；在不同缩放的双屏用鼠标复测[拖出、遮挡、全屏和松手落点](aegis/work/2026-11-28-tab-window-drag/20-checkpoint.md)。 |
| 实际设备与服务 | 用授权 NAS 验证 SMB 认证、断连与重连，用独立外置盘验证插拔、刷新、打开和弹出；外部服务需按实际端点验收。挂载夹具和模拟设备编号只覆盖相应逻辑。 |
| 发布渠道 | 确定下一候选后按[发布流程](release.md)验证归档、签名、真实升级与回退。正式 macOS 发行另需 Developer ID、公证、Gatekeeper 及更新后系统权限连续性。Windows 和 Intel 实机结果保持未验收。 |

## 如何读旧记录

[开发包 build 62](evidence/plugin-platform/build62-delivery.json) 与更早的构建、测试总数、历史主题和进程快照属于旧开发序列，不与社区 build 4 比大小。原始证据按日期保存在[证据目录](evidence/README.md)，历史迁移要求见[迁移手册](migration/README.md)。
