# 工具栏顺序与显隐设置 - Intent

## TaskIntentDraft

- Requested outcome: 截图常用工具栏逐项排序与隐藏；新增设置并交付可运行macOS版本
- Goal: 截图常用工具栏逐项排序与隐藏；新增设置并交付可运行macOS版本
- Success evidence:
- Core校验/Store/Workbench及真实Window排序隐藏恢复和独立重启通过，实际截图与macOS包启动
- Stop condition: 全部实现并验证后交付；真实外部权限阻塞则保留明确依赖
- Non-goals:
- 不将内置动作伪装为插件；不扩展WIT或任意UI注入
- Scope: 截图14项工具栏，Settings/Workbench局部接线，设置页与真实Window测试
- Change kinds:
- feature
- Risk hints:
- 布局设置不能更改功能启停与权限，全部隐藏不能失去设置入口

## BaselineReadSetHint

- DESIGN.md
- docs/plugins/README.md
- docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md

## ImpactStatementDraft

- Compatibility boundary: 无旧字段时原顺序全显示；旧包和快捷键兼容；Windows暂缓
- Affected layers:
- Core
- GPUI
- Owners:
- root
- Invariants:
- Settings唯一持久owner；动作和插件执行owner不变
- Non-goals:
- 不将内置动作伪装为插件；不扩展WIT或任意UI注入

These records are Method Pack drafts / hints, not authoritative runtime decisions.
