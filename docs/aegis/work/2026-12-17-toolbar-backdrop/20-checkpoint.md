# 工具栏折射玻璃正式接入 - Checkpoint

- Task ID: 2026-12-17-toolbar-backdrop
- Current todo: native verification and packaging complete
- Active slice: signed macOS package handoff
- Blocked on: none
- Next step: 用户决定是否提交／推送；不得改真实 profile 或结束运行中的 App

## Checkpoint Update

- Current todo: native verification and packaging complete
- Active slice: signed macOS package handoff
- Completed todos:
- 嵌套Scene差分与一次性GPU错误通知5/5通过
- 主窗口toolbar-layout原生22项通过，静止失败恢复及完整材质像素对照通过
- 定向独立审查无阻塞项，Clippy修复Copy等价克隆后通过
- 当前源码构建的 `plugin-materials` 与真实主窗口 `toolbar-layout` 均通过；壁纸浅／深视觉及资源回退证据已归档。
- Evidence refs:
- /tmp/toolbar-backdrop-notify-tests.log
- target/toolbar-backdrop-acceptance/layout-green/result.json
- /tmp/toolbar-backdrop-resume-clippy-green.log
- Blocked on: none
- Next step: 用户决定是否提交／推送；不得改真实 profile 或结束运行中的 App

## DriftCheckDraft

- Scope status: 原3胶囊接入，追加用户要求的壁纸环境视觉证据
- Compatibility status: 旧包、Windows、原输入与真实profile合同保持
- Retirement status: 不替换壁纸GlassState；未来扩大范围前优化整窗背景pass并测GPU时间
- New risk signals:
- 签名包沿用 build66；本轮未重建 release cache。
- 验收仅覆盖 macOS；Windows 与其他 renderer 保持原边界。
- Advisory decision: verified
