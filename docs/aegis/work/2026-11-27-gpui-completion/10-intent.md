# 完成独立GPUI文件工作台 - Intent

## TaskIntentDraft

- Requested outcome: 保留既定首版功能，完成Material3 Expressive原生文件管理器并交付可启动app/DMG
- Goal: 保留既定首版功能，完成Material3 Expressive原生文件管理器并交付可启动app/DMG
- Success evidence:
- 真实窗口与文件效果；针对性及workspace测试lint；外部模型review问题关闭；独立开发app/DMG实际启动
- Stop condition: 已验收交付；或真实外部依赖阻塞相关操作并留明确责任与继续条件
- Non-goals:
- 公开发布、旧应用替换、远程写入、云同步
- Scope: 仅独立子仓库实现、测试、平台、设置与打包；父Tauri项目只读
- Change kinds:
- implementation
- Risk hints:
- high

## BaselineReadSetHint

- docs/migration/03-contracts.md
- docs/migration/tasks/05-integration.md
- docs/evidence/ui-feature-audit.md
- DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: 旧项目保留；独立bundle与数据；planned/excluded不扩展；EXDEV保留源
- Affected layers:
- none
- Owners:
- root
- Invariants:
- 文件动作仅作用于确认对象；实际结果记账；secret不落设置；真实界面消费者
- Non-goals:
- 公开发布、旧应用替换、远程写入、云同步

These records are Method Pack drafts / hints, not authoritative runtime decisions.
