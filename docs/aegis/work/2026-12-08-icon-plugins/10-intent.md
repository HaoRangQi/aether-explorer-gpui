# 文件图标插件与轻彩图标包 - Intent

## TaskIntentDraft

- Requested outcome: 保留原版文件图标，新增轻彩图标包，支持插件安装选择和恢复，macOS打包重启
- Goal: 保留原版文件图标，新增轻彩图标包，支持插件安装选择和恢复，macOS打包重启
- Success evidence:
- Core合同与持久回归、真实Window切换和重启、release签名ZIP、原profile启动、提交推送
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 操作图标、Windows构建、Finder Services、冻结配色、原5个DS_Store
- Scope: Core图标包、Settings/Workbench、统一文件renderer、插件管理与macOS资源分发
- Change kinds:
- feature
- Risk hints:
- high

## BaselineReadSetHint

- e388ef5
- crates/aether-core/src/menu_plugins.rs
- crates/aether-core/src/material_plugins.rs
- crates/aether-core/src/language_plugins.rs
- crates/aether-gpui/src/views/appearance/file_icons.rs

## ImpactStatementDraft

- Compatibility boundary: 原版字节和默认不变；缩略图、标签和主题独立；复用Settings CAS，无数据库schema变更
- Affected layers:
- Core 图标包、Settings、Workbench 与官方批量计划
- GPUI 文件 renderer、插件管理与设置搜索
- macOS 应用资源与打包
- Owners:
- root
- Invariants:
- 原 SVG 字节与文件类型映射默认可用；安装／启用不改变图标选择
- 禁用或卸载活动包恢复原版；缩略图和颜色标签沿原消费者保持
- Settings 与既有 Store CAS 保持唯一持久化 owner
- Non-goals:
- 操作图标、Windows构建、Finder Services、冻结配色、原5个DS_Store

These records are Method Pack drafts / hints, not authoritative runtime decisions.
