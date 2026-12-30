# 声明式皮肤组件树 - Checkpoint

- Task ID: 2026-12-30-skin-ui-tree
- Current todo: P4 组件树
- Active slice: 协议与运行时
- Blocked on: none
- Next step: 第三方样包验证

## DriftCheckDraft

- Scope status: 通过单个 JSON 编排界面，文件操作沿用宿主命令；不引入脚本或终端文件管理。
- Compatibility status: 旧版布局、五区停靠和随包皮肤原生场景通过。
- Retirement status: 保留已安装包和旧协议；无需迁移设置。
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: P4 组件树验收通过
- Active slice: 单个外部 JSON 交付
- Completed todos:
- 树协议、原生动作与布局、砚台样包、实时预览和冷启动、作者指南与本地打包
- Evidence refs:
- 1ae2146
- target/scene-check-15/skin-scenes-reload.json
- target/Aether-Skins-P4-macOS-arm64.zip
- Blocked on: none
- Next step: 从 examples/skins/inkstone.json 复制个人皮肤，在外观设置中实时预览。
