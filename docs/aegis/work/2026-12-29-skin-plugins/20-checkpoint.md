# Phase 5 续接检查点

<spec-entry category="quality" keywords="skins,shell,checkpoint" date="2026-12-29" source="用户最新授权：先做出来看看吧；docs/aegis/plans/2026-12-29-structural-skins.md">

当前目标已扩大为两种完整结构，不再以旧合同的通过记录作为完成证据。已授权实施。Core 的旧包默认 classic、显式 sidebar、未知结构拒绝、followTheme 跨更新／重启／停用保持已通过 7 项测试；Appearance 的主题优先和固定竖标签反例已确认失败后修复，4 项通过。真实隐藏内屏反例已确认旧实现缺少整窗 sidebar Shell。

当前实现和验收已完成：`views/shell.rs`、独立右侧工具区、共享竖标签／拖动准备、Core 扫描的真实目录树及底部工具均已接通。最终 Core 55 项、GPUI 29 项、Python 13 项通过；隐藏内屏 skins／skins-reload 为 12 ＋ 1 项通过。普通与 visual-test 构建、Clippy 通过。修复了主题覆盖后品牌低对比度和窄窗状态栏溢出，并检查最终实际截图。旧简约样包移到兼容测试夹具，不删除已安装数据。

新版可操作预览已另开：`Aether 岚结构预览.app`，独立 profile 只安装岚；2026-12-29 PID 17542、window 1710，内屏 1200 × 801，精确窗口已确认在前且无遮挡。完整路径和原始报告见 `90-evidence.md`。旧预览 PID 89067 保留，未参与自动操作。下一步交给用户查看并反馈；仅本地交付，不推送／发布，Windows 暂缓。

</spec-entry>

<spec-entry category="quality" keywords="skins,checkpoint,verification" date="2026-12-29" source="76b13ff；Orca 续接时的工作区差异">

已完成：默认定义与外部包共用协议；GPUI 的导航、标签、工具区、文件行和详情消费同一 Appearance；外观预览选择、管理页启停/卸载、批量选择和搜索入口均接通。

验收：Core 53 项、GPUI 定向 47 项、Python 13 项通过；macOS 隐藏内屏 5 个进程、36 项检查通过。默认/简约/暮岚浅深色、窄窗与第三方改稿已检查实际截图。普通与 visual-test 构建、Clippy 和格式检查通过，详细命令与边界见 `90-evidence.md`。

交付：`docs/plugins/skin-plugins.md` 为开发入口，`plugins/skins/` 为独立源码；包、10 张原图及原始报告保存在 `target/plugin-samples/skins/`。源码和文档本地提交，不合并、推送或发布。Windows 继续暂缓。

以上为旧合同历史：当时只覆盖有限导航样式，未满足后来确认的岚完整骨架。无文件状态所有权迁移、皮肤 ID 专用分支或新增平台依赖。恢复时从本文件顶部最新检查点和当前工作区继续，不重开历史 provider 会话。

</spec-entry>
