<spec-entry category="arch" keywords="icons,settings,plugins,compatibility" date="2026-12-08" source="user:默认图标不是插件；crates/aether-gpui/src/views/settings/context_menu.rs；docs/aegis/adr/implemented/feature/2026-12-08-icon-plugins.md">

# 图标设置与内置默认图标

外观设置增加图标选择，始终包含“默认图标”，只为已安装并启用的插件增加选项，官方项显示“图标－轻彩”。沿 Material 选择按钮并展示真实文件图标预览。插件页仅负责安装、启停和卸载；启用不改变选择，禁用当前项恢复默认。

Settings.iconPlugins 继续作为唯一持久 owner，不增加偏好字段或数据库迁移。原版 SVG 数据转为 Core 内置资产，不进入官方目录和分发插件。旧 official.icons-original 注册项读取时移除，旧选择与 Workbench 引用解释为默认；保留其他包、偏好和历史数据，拒绝重新安装保留 ID。

TDD Route: strict。ArchitectureReviewRequired: yes。Pre-Edit Complexity Check: 设置选择新建 icons.rs 独立 owner，appearance 仅接线；Registry 的旧 ID 兼容集中在读取和 select，退役原版安装和插件页使用/恢复入口。

1. RED：默认不在 bundled 目录，旧注册/Workbench 可读，新安装保留 ID 拒绝；UI 新入口和动态选项测试。
2. GREEN：Core、设置选择、插件生命周期、搜索/指南/翻译/分发同步。
3. 相关 Core/GPUI、批量插件和真实 Window 设置选择、多窗、重启、窄窗验证；原图标字节和媒体/标签基线保留。
4. build 39 签名 ZIP、隔离启动和原 profile 重启；文档/证据/ADR更新，精确中文提交与正常 push。

</spec-entry>
