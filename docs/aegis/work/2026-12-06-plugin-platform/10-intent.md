# 插件平台基座、框架与独立开发闭环 - Intent

## TaskIntentDraft

- Requested outcome: 在plugins分支实现可正式使用的插件平台：完成稳定的基座与框架，再以外部插件开发者身份完整开发、运行并迭代真实插件，按真实问题修复平台与公开合同。
- Goal: 让Aether用户可以安装、定制与使用官方及第三方插件；让独立开发者只用公开SDK与文档构建并维护有用插件，系统不会因插件运行而破坏文件操作事实或工作区恢复。
- Success evidence:
- 经用户评审的设计规范与分层实施计划；完整的安装/来源/启停/卸载/更新/回退/诊断、公开SDK/独立构建和有边界的执行宿主；工作台定制框架与恢复闭环；至少一款真实官方功能插件由独立公开开发流程完成且不使用内部crate或数据库；首次开发者外部闭环验证、实际应用验收、对应问题回修及全量回归。平台声明支持的每个OS提供对应构建和必要原生证据，不以未测平台编译通过冒充实机验收。
- Stop condition: 只有公开API/SDK、平台边界与恢复策略经用户评审后，再分阶段实现；无已知阻断工作流的关键缺口、开发者闭环和已声明平台的验收达成时完成；遇到缺少用户权限/平台访问时如实外化为待验证，不谎称完整。
- Non-goals:
- 未有具体需求不建设云市场/账户、多个不相关runtime与通用低代码/任意GPUI注入；不假定一次迁出所有现有功能。
- 仅写实验、静态设计原型、封装现有内置行为调用或只在应用仓库内开发都不算完成。
- Scope: 在本地plugins分支完成插件平台设计、框架、SDK/运行时、开发工具、公开文档、独立开发插件与真实应用验证；根据开发障碍改进框架，重复独立开发验收直到通过。
- Change kinds:
- architecture
- Risk hints:
- 架构/信任边界/API版本、可选插件对安装与运行资源的影响、macOS/Windows动态代码签名和进程治理、与现有settings/Store/profile及侧栏v1兼容。

## BaselineReadSetHint

- 0a954ae
- DESIGN.md
- docs/research/2026-12-05-plugin-architecture.md
- docs/plugins/README.md
- docs/plugins/sidebar-layout.md
- docs/aegis/adr/implemented/architecture/2026-12-05-sidebar-layout-plugins.md
- Cargo.toml

## ImpactStatementDraft

- Compatibility boundary: 保留现有sidebar schema v1导入数据、origin/provenance和按ID覆盖语义；原设置与profile升级需可恢复；仅加核心入口/管理恢复能力所必需者留在基座。
- Affected layers:
- aether-core、AppServices/GPUI、platform facade及macOS/Windows平台实现、插件安装/包分发、外部SDK/CLI/示例与CI、插件/API文档。
- Owners:
- root
- Invariants:
- 文件身份、现有文件操作/提交与撤销、唯一任务/历史事实、profile Store、配置并发和平台服务各保留单一canonical owner；官方与第三方只可走同一公开能力协议。
- Non-goals:
- 未有具体需求不建设云市场/账户、多个不相关runtime与通用低代码/任意GPUI注入；不假定一次迁出所有现有功能。
- 仅写实验、静态设计原型、封装现有内置行为调用或只在应用仓库内开发都不算完成。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
