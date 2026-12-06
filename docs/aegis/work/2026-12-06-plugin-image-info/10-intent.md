# 图像信息插件与真实输入开发回验 - Intent

## TaskIntentDraft

- Requested outcome: 继续plugins版本，以公共SDK独立开发有用功能并修复真实应用暴露的问题，完成macOS build24
- Goal: 继续plugins版本，以公共SDK独立开发有用功能并修复真实应用暴露的问题，完成macOS build24
- Success evidence:
- BOM CSV RED/GREEN；图像纯算法与权限错误tests；外部SDK-only构建和CLI/host；真实GPUI安装授权运行卸载；签名包内helper与启动；相关tests/lints/docs和精确清理
- Stop condition: 本切片交付与验证完成后汇报；系统AX权限依赖单列，Windows继续暂缓；不声称穷尽全部可能缺陷
- Non-goals:
- Windows构建与验收、真实用户profile、通用UI/API平台扩展、push/merge
- Scope: 图像信息guest、CSV parser、官方目录、host/UI场景、macOS build24及证据
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- a989e68
- docs/plugins/code-plugins.md
- docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md

## ImpactStatementDraft

- Compatibility boundary: 现有六包与主题保留；CSV只放行文件起始UTF8 BOM，不放宽错误引号
- Affected layers:
- 公开SDK guest与现有官方分发消费路径
- Owners:
- root
- Invariants:
- API0.1/WIT、权限、Store/任务/文件身份的唯一owner保持
- Non-goals:
- Windows构建与验收、真实用户profile、通用UI/API平台扩展、push/merge

These records are Method Pack drafts / hints, not authoritative runtime decisions.
