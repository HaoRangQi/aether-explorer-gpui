# 整窗拖动非标签区落点修复 - Checkpoint

- Task ID: 2026-11-30-window-drop-target

- Current todo: 无剩余产品改动；执行用户授权的本地提交
- Active slice: verified_commit
- Completed todos:
- 未修复代码RED复现、唯一owner落点分类修复及7项定向原生回归
- 184项workspace测试、Clippy、格式和61项最终原生派发检查
- 正常build7签名ZIP、配置/旧包备份、安全替换启动并保留47项设置
- 同步README/STATUS、F116、既有ADR/spec、迁移检查点及精选证据清单
- 12项文档门禁单测、文档/证据清单、9篇Note、Aegis工作区与暂存空白检查通过
- Evidence refs:
- docs/evidence/window-landing-verification.json
- docs/evidence/window-landing-product-delivery.json
- Blocked on: none
- Next step: 本地提交已校验的变更；提交后等待用户新指令，不推送

## DriftCheckDraft

- Scope status: 仅既有落点owner及对应测试、文档和本地交付；用户另已授权本地提交
- Compatibility status: 保留单标签内容区拒收、Escape/失效恢复、模态保护及所有权；61项原生派发通过
- Retirement status: 替换over_app无目标统一拒收；保留真正strip拒收和失败恢复，不新增owner/adapter/fallback
- New risk signals:
- 真实鼠标/跨屏/遮挡/全屏仍待实机验收；本次未绕过AX权限拒绝
- Advisory decision: continue
