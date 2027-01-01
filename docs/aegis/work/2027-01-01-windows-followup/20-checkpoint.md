# Windows 功能跟进，不做实机测试 - Checkpoint

- Task ID: 2027-01-01-windows-followup
- Current todo: 补齐语言包，完成 Windows 指南与菜单适配
- Active slice: initial
- Blocked on: none
- Next step: 回归、文档、快进同步和清理专属缓存

## Checkpoint Update

- Current todo: 本地源码与回归完成；归档文档、同步 Windows 工作区；原生 ZIP 等待 CI 授权
- Active slice: 文档、快进同步与专用缓存清理
- Completed todos:
- cfd6f8d：发现页皮肤与全目标兼容修复
- 4863cf1：Ctrl 目录、选区、缩放与拖放
- 63f0e7f：Windows 指南与五语、快捷键标点和皮肤回归
- Evidence refs:
- docs/windows.md
- docs/aegis/work/2027-01-01-windows-followup/90-evidence.md
- Blocked on: 原生 release ZIP 需 Windows runner；远端推送和 CI 授权已向用户询问
- Next step: 授权后推送当前 plugin 开发分支，运行现有 Windows workflow，检查原生 ZIP；不运行 GUI 实机验收

## DriftCheckDraft

- Scope status: Windows 功能与本地回归结束；新的原生可分发 ZIP 尚未生成
- Compatibility status: 保留 macOS 行为、用户快捷键覆盖和稳定指南锚点；默认不启用发现皮肤
- Retirement status: 删除 Windows 继续显示 Quick Look/Finder/钥匙串及误导撤销说明的呈现；不引入新平台后端或校验回退
- New risk signals:
- 缺少 Windows runner 与推送/CI 授权；已询问用户；仅此项阻塞原生制包，不包含用户明确排除的 GUI 实机测试
- Advisory decision: blocked
