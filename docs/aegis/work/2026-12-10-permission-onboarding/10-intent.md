# 首次启动权限引导 - Intent

## TaskIntentDraft

- Requested outcome: 首次启动提示检查文件访问权限，点击后进入权限与诊断，升级和重启不重复提示。
- Goal: 在不重置用户 profile 的前提下，让首次使用者知道在哪里完成文件访问授权。
- Success evidence:
- Core 设置校验、首次启动隔离 UI 场景、重启隔离 UI 场景、GPUI/工作区回归、打包启动证据。
- Stop condition: 实现和验证完成；Developer ID、公证和 Windows 原生 GUI 继续作为外部环境边界。
- Non-goals:
- 不伪造 Developer ID、公证、Gatekeeper、Windows GUI 验收。
- Scope: aether-core 设置字段与 GPUI bootstrap/notice/权限页跳转及测试证据。
- Change kinds:
- feature
- Risk hints:
- 持久字段错误会重复提示或覆盖旧设置；权限提示不能误称授权一定缺失。

## BaselineReadSetHint

- plugins/cb9d804

## ImpactStatementDraft

- Compatibility boundary: 不修改现有权限探针、文件操作语义、用户 profile 数据和服务插件。
- Affected layers:
- settings persistence, GPUI bootstrap, notice action, isolated UI runner
- Owners:
- root
- Invariants:
- 仅首次显示；点击跳转设置；升级读取 true 后不再显示；UI smoke 不被提示干扰。
- Non-goals:
- 不伪造 Developer ID、公证、Gatekeeper、Windows GUI 验收。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
