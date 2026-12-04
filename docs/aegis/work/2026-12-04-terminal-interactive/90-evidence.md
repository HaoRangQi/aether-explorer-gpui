# 终端启动与交互会话修复 - Evidence

原生报告、实际终端和截图入口见 [UI 验收](../../../evidence/ui-feedback.md)。所有检查使用本任务隔离文件；打包保留用户最新 profile。

## EvidenceBundleDraft

- Artifact key: native-ui
- Type: native-interaction
- Source: docs/evidence/ui-feedback.md
- Summary: 终端及重启 6 项、追加 UI 10 项、名称历史 13 项、AI 设置 5 项、standard 15 项，共 49 项原生通过；包含工具栏两个开关的浅深画面、隐藏文件显隐和侧栏关闭状态同步。
- Verifier: GPUI native runner and observed captures

## EvidenceBundleDraft

- Artifact key: real-terminal
- Type: platform-runtime
- Source: docs/evidence/ui-build16-otty.json
- Summary: Otty和系统Terminal经生产入口执行startup-demo.sh，命令可见且false后shell存活；PTY验证后续输入、变量、cwd、别名及历史路径。平台31项、GPUI113项、ui_state18项、核心配置7项通过。
- Verifier: cargo tests, opt-in real terminals and captured windows

## EvidenceBundleDraft

- Artifact key: build18-native-ui
- Type: native-interaction
- Source: docs/evidence/ui-feedback.md
- Summary: 8份有效原生报告73项通过：AI6、Home9、外置4、终端5、名称历史13、标准15、追加UI13、主题菜单8。平台33和GPUI117项、Clippy、fmt、默认构建通过；浅深宽窄和三视图截图已实看。默认包最初因锁屏未完成实看，2026-12-04解锁后已核对同一进程并实看完整首页，依赖关闭，见docs/evidence/ui-build18-package.json。
- Verifier: GPUI native runner, cargo checks and observed fixture captures
