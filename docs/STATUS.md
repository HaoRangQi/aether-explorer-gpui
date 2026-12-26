# 交付与验收状态

更新于 2026-12-26 · [发行说明](releases/0.0.1-draft.md) · [逐项覆盖](evidence/feature-coverage.md) · [专项验收](evidence/2026-12-25-community-and-draft.md) · [历史交付](STATUS-history.md)

## 用户现在能下载什么

[社区预览 v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) 来自 `35447fc`。`-draft` 是公开版本名的一部分。两个平台都不是正式签名发行版。

| 平台 | 已交付 | 使用限制与验收边界 |
| --- | --- | --- |
| macOS 12+ | Universal build 4，DMG 与 ZIP；ad-hoc 签名、Sparkle Ed25519 签名 | 未经 Apple 公证。已核对两种架构，未在 Intel 实机启动。隔离测试包 1 → 2 已验证取消、安装重启和数据保留；公开包 3 → 4 未做端到端升级。 |
| Windows x64 | 未签名的便携 ZIP，含主程序、插件宿主和插件目录 | **部分功能存在兼容性问题或尚未完善。** PDF 和音视频请用系统应用，弹出设备请用系统的“安全删除硬件”。包级检查通过，桌面操作未验收；常规 CI 的目录句柄权限用例仍失败。见 [Windows 说明](windows.md)。 |

## 哪些修复进了安装包

- **已包含：**`6c25a9d` 修复 AI 操作批准目录与实际目标的身份核对（R2），并为“检查更新”按钮补上无障碍名称。具备名称不等于完整 VoiceOver 流程已通过。
- **仅文案：**`d7ee377` 已在中英文 README 和官网下载区提示 Windows 兼容性限制，没有替换安装包。
- **源码已修复，尚未发包：**`b2a21a8` 修正 macOS 侧栏 Clippy 报错，`1e38fdd` 修复废纸篓交接与失败恢复（R1）。直接移入、撤销创建或复制、替换后清理改用同卷受信位置；失败不覆盖后来出现的文件，仅提示已核实的取回路径。**公开 build 4 不含 R1**，处理重要文件前请先备份。

[本机复验](evidence/2026-12-25-community-and-draft.md)覆盖 Apple Silicon 上的真实废纸篓往返和定向回归。托管 macOS 作业未分配到机器，没有执行测试。当前没有另行指定的发布候选。

**工作区动效仅在源码版提供。** 预览、任务列表、操作提示与双栏焦点跟随系统“减少动态效果”偏好。鼠标关闭预览或切换双栏后，文件快捷键可以直接接着用。见[原生窗口验收](evidence/README.md#工作区动效2026-12-26)。

## 原迁移范围还有哪些差异

[12 月 25 日的 170 项源码对照](evidence/feature-coverage.md)保留当时的 38 项部分实现和 1 项未找到入口。12 月 26 日逐项复核后，源码版已支持把剪贴板文字保存为 TXT，接通文件夹估算与诊断开关，并补上窗口恢复、多任务汇总和全部停止、预览详情及连接管理。[使用指南](usage.md)列出操作方式。以上改动未进入公开 build 4。

## 封版前还差哪些证据

| 范围 | 下一次验收与所需条件 |
| --- | --- |
| 文件操作 | 独立复核 [R1、R2 历史问题](evidence/core-security-rereview.md)在候选源码及实际调用方的处理。保留原始失败与修复后结果。 |
| 功能与性能 | [本地复测](evidence/directory-responsiveness.md)覆盖千、万、十万项列表和网格、240 轮窗口开关、批量撤销与插件回收。滚动仍有少量长帧；选定打包候选后需在该版本核对并延长持续运行时间。 |
| macOS 桌面 | 在可中断会话验证锁屏恢复、VoiceOver 语音与焦点、真实输入法候选窗；在不同缩放的双屏用鼠标复测[拖出、遮挡、全屏和松手落点](aegis/work/2026-11-28-tab-window-drag/20-checkpoint.md)。 |
| 实际设备与服务 | 用授权 NAS 验证 SMB 认证、断连与重连，用独立外置盘验证插拔、刷新、打开和弹出；外部服务需按实际端点验收。挂载夹具和模拟设备编号只覆盖相应逻辑。 |
| 发布渠道 | 确定下一候选后按[发布流程](release.md)验证归档、签名、真实升级与回退。正式 macOS 发行另需 Developer ID、公证、Gatekeeper 及更新后系统权限连续性。Windows 和 Intel 实机结果保持未验收。 |

## 如何读旧记录

[开发包 build 62](evidence/plugin-platform/build62-delivery.json) 与更早的构建、测试总数、历史主题和进程快照属于旧开发序列，不与社区 build 4 比大小。原始证据按日期保存在[证据目录](evidence/README.md)，历史迁移要求见[迁移手册](migration/README.md)。
