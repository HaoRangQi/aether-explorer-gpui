# Windows 功能跟进，不做实机测试 - Intent

## TaskIntentDraft

- Requested outcome: 共享功能、Windows 输入与指南、构建打包同步，不做 Windows 桌面测试
- Goal: 共享功能、Windows 输入与指南、构建打包同步，不做 Windows 桌面测试
- Success evidence:
- Windows 全目标严格 Clippy、PE 链接、共享回归和插件包校验、文档一致；原生 release ZIP 若缺目标 runner 如实保留待制包
- Stop condition: 本地功能与检查完成后交付；原生制包外部依赖单独登记
- Non-goals:
- Windows 实机测试、Intel macOS、发布和触发远端 CI
- Scope: 当前 plugin 与干净的 Windows detached 工作区；共享 UI 文案、官方插件与原生打包入口、文档和回归
- Change kinds:
- 跨平台兼容修复
- Risk hints:
- none

## BaselineReadSetHint

- docs/windows.md
- docs/STATUS.md
- crates/aether-gpui/src/views/settings/guide.rs
- .github/workflows/windows.yml

## ImpactStatementDraft

- Compatibility boundary: 保留 macOS 行为、用户快捷键覆盖、稳定指南锚点和插件协议；不推送或发布
- Affected layers:
- Core 默认快捷键、GPUI 交互与指南、内嵌语言包、Windows 打包脚本。
- Owners:
- 现有平台快捷键映射和 Windows 系统服务；指南按平台替换呈现，不更改导航锚点。
- Invariants:
- macOS 行为、用户配置及快捷键覆盖保持；插件发现资源不默认启用；debug PE 不当作可分发 release。
- Non-goals:
- Windows 实机测试、Intel macOS、发布和触发远端 CI

These records are Method Pack drafts / hints, not authoritative runtime decisions.

## 实施与验证顺序

- Complexity: medium；ArchitectureReviewRequired: yes。沿现有 owner 原地适配，无新增平台框架或协议。
- TDD Route: strict；已有语言包完整性失败为文案补齐的 RED；新增快捷键分隔符反例先失败后修复。
- 原会话已提交打包资源和 Ctrl 交互；先接续 10 个在途文件，再补五语和指南分隔符。
- 运行 GPUI 库、Core 默认快捷键、Windows 可移植合同、Windows 全目标严格 Clippy 与主程序/helper 链接。
- 复用本轮已成功的 11 个组件重打包及 starter 宿主证据；检查 Python 打包／平台／文档门禁。
- 更新 Windows 说明和双语用法，具名提交后仅快进干净的 Windows detached 工作区，清理本次专用缓存。
- 原生 release 制包需要 Windows runner 和 SDK fxc.exe；未授权推送或触发远端 CI，单独登记。
