# Phase 5 续接检查点

<spec-entry category="quality" keywords="skins,checkpoint,verification" date="2026-12-29" source="76b13ff；Orca 续接时的工作区差异">

已完成：默认定义与外部包共用协议；GPUI 的导航、标签、工具区、文件行和详情消费同一 Appearance；外观预览选择、管理页启停/卸载、批量选择和搜索入口均接通。

验收：Core 53 项、GPUI 定向 47 项、Python 13 项通过；macOS 隐藏内屏 5 个进程、36 项检查通过。默认/简约/暮岚浅深色、窄窗与第三方改稿已检查实际截图。普通与 visual-test 构建、Clippy 和格式检查通过，详细命令与边界见 `90-evidence.md`。

交付：`docs/plugins/skin-plugins.md` 为开发入口，`plugins/skins/` 为独立源码；包、10 张原图及原始报告保存在 `target/plugin-samples/skins/`。源码和文档本地提交，不合并、推送或发布。Windows 继续暂缓。

Drift：目标已满足；无文件状态所有权迁移、皮肤 ID 专用分支或新增平台依赖。恢复时从本检查点和当前工作区继续，不重开历史 provider 会话。

</spec-entry>
