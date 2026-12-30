# P5.1 真实数据项模板 - Checkpoint

- Task ID: 2026-12-30-skin-item-templates
- Current todo: P5.1 首个可用切片已验收并交付；P5 总任务保持进行中
- Active slice: 真实标签、列表名称与网格卡片模板
- Blocked on: none
- Next step: 后续 P5 推进通用只读集合与模板来源，再扩展其余业务集合和完整画布。

## Checkpoint Update

- Current todo: 模板边界修正与最终回归
- Active slice: 固定勾选区避让
- Completed todos:
- 协议、共享运行时、外部样包和热改/冷启动原生场景
- Evidence refs:
- target/p5-templates-green2/skin-scenes.json
- target/p5-templates-green2/skin-scenes-reload.json
- target/p5-templates-controls-red/skin-scenes.json
- Blocked on: none
- Next step: 回读最终 4 组皮肤报告并跑 GPUI/Core/CLI 测试，打包隔离试用。

## DriftCheckDraft

- Scope status: 限定真实数据项模板；未扩展全窗口画布或通用集合。
- Compatibility status: P4 与数据项场景已通过；最终旧皮肤回归待读。
- Retirement status: 旧包缺省文件模板仍由原绘制处理；P5.4/P5.5 有迁移证据后退休。
- New risk signals:
- none
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: P5.1 可用切片验收与交付完成；P5 总目标仍进行中
- Active slice: P5.1 首个可用切片收尾
- Completed todos:
- 模板协议、共享绘制、真实标签/列表名称/网格卡片接入、外部样包、文档与隔离试用包
- 44 项原生检查、433 项 GPUI 单测和相关回归；生产 Clippy、普通打包、ZIP 解压验证
- Evidence refs:
- target/p5-templates-final
- target/Aether-Skins-P5.1-macOS-arm64.zip
- docs/aegis/work/2026-12-30-skin-item-templates/90-evidence.md
- Blocked on: none
- Next step: 后续 P5 推进通用只读集合/模板来源及其余业务集合，再完成画布和原版全窗口迁移；全目标 lint 的两个既有测试问题另行治理。

## DriftCheckDraft

- Scope status: P5.1 三种真实数据项模板已交付；未扩展通用集合或完整画布。
- Compatibility status: 44 项原生及对应单测通过；旧包继续使用原文件项绘制；生产 Clippy 通过。
- Retirement status: 旧包仍有消费者，P5.4 完整文件视图与迁移证据后退休；P5.5 迁移全窗口原版及旧 Shell。
- New risk signals:
- 全目标 Clippy 仍有两项既有测试 lint，具体位置已在证据记录；不影响本切片生产检查与行为验收。
- Advisory decision: continue
