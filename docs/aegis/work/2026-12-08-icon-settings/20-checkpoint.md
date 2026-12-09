# 图标设置与内置默认图标 - Checkpoint

- Task ID: 2026-12-08-icon-settings
- Current todo: 合同RED和设置入口
- Active slice: implementation
- Blocked on: none
- Next step: 先测试默认非插件和旧profile，再实现选择UI

## Checkpoint Update

- Current todo: 真实Window与发布验收
- Active slice: verification
- Completed todos:
- Core默认非插件、旧ID兼容及设置选择实现
- Evidence refs:
- /tmp/aether-build39-core-red.log
- /tmp/aether-build39-core-green.log
- /tmp/aether-build39-icons-ui-red.json
- Blocked on: none
- Next step: 查看设置截图，验证重启、批量和搜索；build39打包

## DriftCheckDraft

- Scope status: 仅图标选择入口和默认身份
- Compatibility status: Settings owner不变，旧ID映射默认，原图标字节保持
- Retirement status: 移除原版插件分发和插件页使用/恢复路径；保留旧设置和Workbench兼容
- New risk signals:
- none
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 文档检查与精确提交推送
- Active slice: git-delivery
- Completed todos:
- 默认非插件与外观设置选择实现
- Core/GPUI/批量/搜索/真实Window与视觉验收
- build39签名ZIP、隔离双启动和原profile交付
- Evidence refs:
- docs/evidence/plugin-platform/build39-checks.json
- docs/evidence/plugin-platform/build39-ui.json
- docs/evidence/plugin-platform/build39-user-startup.json
- Blocked on: none
- Next step: 检查文档、Aegis和精确暂存范围，中文提交后正常推送origin/plugins

## DriftCheckDraft

- Scope status: 默认图标内置与设置选择已交付，仅余Git保存
- Compatibility status: Settings唯一持久owner保持；旧ID映射默认且读取零写入，原SVG与主题保持
- Retirement status: 默认包移出插件分发，插件页使用/恢复入口退役；旧ID兼容保留到旧格式结束支持
- New risk signals:
- 设置搜索首轮绘制超时未复现，保留原报告与诊断
- Advisory decision: continue
