# 迁移功能覆盖 · 2026-12-25

[逐项对照表（CSV，F001–F170）](feature-coverage-2026-12-25.csv)按 `1e38fdd` 的源码与已有证据整理。**114 项能找到实现入口，38 项仅覆盖部分需求，1 项未找到入口，另有 9 项原计划推迟、8 项原范围排除。** 这些数字说明旧需求在源码中的去向，不是测试通过数，也不是当前全部产品功能数。

判断用户能下载什么，请看[交付状态](../STATUS.md)和[社区预览版发行说明](../releases/0.0.1-draft.md)。公开 `0.0.1-draft / build 4` 来自 `35447fc`，不含 `1e38fdd` 的废纸篓修复。表中平台集成以 macOS 为主，Windows 的限制见 [Windows 说明](../windows.md)；本轮没有运行应用或新增平台实测。

## 封版前优先看哪些差异

| 入口 | 已有行为 | 限制与待验项 |
| --- | --- | --- |
| F060、F085、F093、F146 · 废纸篓与撤销 | 本机已验证[同卷交接、失败恢复和冲突重试](2026-12-25-community-and-draft.md)。撤销依赖可核对的操作回执。 | 公开 build 4 不含 R1。撤销不提供清空废纸篓或恢复任意项目的能力。 |
| F125、F129–130 · 更新与无障碍 | 检查更新按钮有可访问名称；隔离包 build 1 → 2 已完成取消、安装、重启与数据保留。 | 公开包 build 3 → 4 的端到端升级和 VoiceOver 全流程未验收。 |
| F141–143、F148 · AI 文件操作 | [历史交互](ui-build17-standard.json)覆盖确认、共享任务、历史与撤销；批准目录的身份校验 R2 已进入公开包。 | 仅部分操作可撤销。现有风险提示未覆盖完整分级。 |
| F074、F166 · 文件夹大小 | [列表粗算与详情精算](folder-size.md)有分开的运行记录。 | [设置页](../../crates/aether-gpui/src/views/settings/files.rs)有 `showFolderSizeInList`，但[目录交付](../../crates/aether-gpui/src/app/directory.rs)与[估算启动](../../crates/aether-gpui/src/app/directory_sizes.rs)未见读取该开关，不能确认关闭后停止粗算。 |
| F126–127、F164 · 诊断 | 可打开日志目录及复制诊断；[平台层](../../crates/aether-platform-macos/src/diagnostics.rs)有崩溃记录接口。 | 未找到启动时展示上次崩溃、状态栏读取[诊断开关](../../crates/aether-gpui/src/views/settings/diagnostics.rs)的调用路径。 |
| F150–151 · 导入 | [导入文件或文件夹](../../crates/aether-gpui/src/views/chrome/toolbar.rs)会调用系统选择器并准备复制。 | 未找到把剪贴板纯文本直接粘贴成 TXT 的入口。F150 是本轮唯一归为 `missing` 的条目。 |

真实跨屏拖拽、锁屏恢复、VoiceOver、NAS、外置盘和正式签名渠道分别需要对应环境。即使源码列为 `implemented`，已有派发场景、设备夹具、旧包记录仍只覆盖各自条件。具体待验项集中在[交付状态](../STATUS.md)。

## 如何读逐项对照表

按 `id` 搜索同一需求，`feature` 保留原名。先读 `scope` 的实现范围，再看 `source_ref` 指向的源码或原始范围依据。非空 `existing_evidence` 指向相关场景、报告或发布记录；空白只表示这里未挂接独立证据。路径相对仓库根目录，多条以分号分隔。历史报告中一部分用例成功，不代表整份报告通过。

| 分类 | 12 月 1 日 `previous_status` | 12 月 25 日 `source_status` | 本次判断依据 |
| --- | ---: | ---: | --- |
| `implemented` | 82 | 114 | 找到所列主要行为的入口及实现；是否实测另查证据。 |
| `partial` | 55 | 38 | 仅部分接通、与原需求有差异，或尚未确认完整调用链。 |
| `missing` | 5 | 1 | 原范围内未找到可用入口。 |
| `planned` | 20 | 9 | 原计划推迟，现有相邻能力不能替代；不代表排期承诺。 |
| `excluded` | 8 | 8 | 原规格排除在迁移范围外。 |

两次分类有 42 项不同。33 项改列 `implemented`，8 项由推迟或缺失改列 `partial`；F153 从 `implemented` 调为 `partial`，因为[缓存与请求上限](../../crates/aether-gpui/src/views/appearance.rs)不足以证明批量合并刷新。分类变化不等于同一时期新增或删除了同样数量的功能。例如 F034、F038 的虚拟化在旧表说明中已有记录，当时保留了规划标签。

## 追溯原需求与采样时点

- **2026-11-26**：[原项目功能清单](../migration/inventories/features.csv)中的 `current_status` 描述旧项目。其 119 项已实现、19 项部分实现、4 项已知问题、20 项推迟、8 项排除，不是 GPUI 的实施结果。查原验收用例和任务编号见[迁移手册](../migration/README.md)。
- **2026-11-27**：[源码审计](ui-feature-audit.md)记录了 81 项已实现、56 项部分实现及当时的 60 个设置字段；[交互验收](ui-acceptance.md)另记 Miller 焦点崩溃与修复。字段表不代表现行设置总数。
- **2026-12-01**：[历史覆盖表](feature-coverage.csv)保留原始 `baseline_status`、当时的 `current_status` 和验证状态。本轮 `previous_status` 逐行取自这份表的 `current_status`，不覆盖旧结论。
- **2026-12-25**：[本次对照表](feature-coverage-2026-12-25.csv)按同一组 ID 追溯。新增能力不强行挤入旧编号，例如[插件开发](../plugins/README.md)和[永久删除](../../crates/aether-gpui/src/views/permanent_delete.rs)另有入口。公开包、源码修复与已执行场景见[专项验收](2026-12-25-community-and-draft.md)。
