# 终端启动与交互会话修复 - Intent

## TaskIntentDraft

- Requested outcome: 支持所选 Otty、可继续输入的终端启动命令及本地化；落实追加的 AI、选区、粘贴、排序、默认名称、首页与外置磁盘反馈，研究 Finder 服务复用。
- Goal: 日常操作少一步确认、状态清晰，终端一次打开执行全部启用命令；落实粘贴冲突、撤销、模型单选、单段波浪，以及空白菜单、AI 记录排版与高亮、首页间距和真实外置卷筛选，交付同 profile 的 build 18 并提交推送。
- Success evidence:
- 平台真实 PTY 与 Terminal／Otty 新窗口：命令可见、脚本真实执行、失败后继续输入、变量和目录保留。
- 原生终端及重启、追加 UI、名称历史、AI 设置和标准场景通过，检查真实文件与配置结果。
- 三种视图和系统菜单的空白命中、外置页真实入口和模拟设备、首页及 AI 记录的浅深宽窄画面通过；外置分类使用系统属性，未连接真实外置设备的边界明确。
- 默认构建、Clippy、格式、文档通过；签名开发包启动、设置保留、真实画面及远程 HEAD 读回。
- Stop condition: 所有上述交付证据满足后结束；实际权限或外部依赖阻塞时记录受影响项。
- Non-goals:
- 不实现 Finder 服务桥接，不替换正常安装包，不操作用户既有终端会话，不新增 Trash 恢复系统。
- Scope: 终端派发、交互 shell、配置脚本、本地化、AI 文本域和模型、设置记录、选区与菜单目标、文件操作、排序、首页、外置卷分类与导航、文档研究、原生验收、build 18、提交推送。
- Change kinds:
- bugfix
- Risk hints:
- 保留最新用户配置；原生测试使用隔离 profile，真实终端只创建本次验收窗口。

## BaselineReadSetHint

- DESIGN.md
- docs/aegis/adr/implemented/feature/2026-12-04-settings-customization.md

## ImpactStatementDraft

- Compatibility boundary: 旧 terminalScripts.script 和 Shell 扩展行为保留；配置终端、Trash 和已填写名称的新建／压缩直接执行；保留永久删除等既有独立确认，不改 schema 或用户脚本文件。
- Affected layers:
- macOS terminal
- GPUI terminal actions/i18n
- Settings script rows
- AI input and file actions
- directory projection
- macOS volume classification and GPUI storage navigation
- Owners:
- root
- Invariants:
- 保留用户终端和目录选择；导入脚本仍需审阅；普通扩展 confirm 配置保留；操作仍复用预检、任务和历史；MacTrash 恢复能力如实呈现。
- Settings／Store 和卷列表保持唯一数据源；可弹出性与外置分类分开，未知设备属性不推测；AI 已存记录与导出数据不改写。
- Non-goals:
- Finder 服务仅可行性研究；不扩大 AI 软件管控字段或另建设置源。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
