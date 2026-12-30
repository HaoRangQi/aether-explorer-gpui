# 皮肤区域组合与独立交付 - Checkpoint

- Task ID: 2026-12-30-skin-composition
- Current todo: P3.1 区域组合
- Active slice: initial
- Blocked on: none
- Next step: 检查协议和原生渲染

## DriftCheckDraft

- Scope status: 只做皮肤独立开发，用户明确无需终端操作，保留既有插件制作工具。
- Compatibility status: 兼容原版及已有四个外部包；登记 ID 只用于随包升级。
- Retirement status: 独立文件 CLI 入口已移除，文件模型与展示协议分别归属 aether-files 和 aether-skin。
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 第三方 JSON 接入
- Active slice: 同一个构建中消费新包和更新
- Completed todos:
- 独立协议、共享组件停靠和预览会话
- Evidence refs:
- target/scene-check-12/captures/skin-scenes/external-revised.png
- Blocked on: none
- Next step: 完成旧皮肤回归和本地交付

## Checkpoint Update

- Current todo: 独立皮肤验收通过
- Active slice: 第三方 JSON 交付
- Completed todos:
- 独立协议与工具、区域组合、实时预览、取消回退和冷启动
- Evidence refs:
- target/scene-check-12/skin-scenes-reload.json
- e15311b
- Blocked on: none
- Next step: 制作皮肤从 examples/skins/tide.json 开始
