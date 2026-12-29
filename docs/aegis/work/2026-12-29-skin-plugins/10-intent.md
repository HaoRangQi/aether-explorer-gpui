# 默认 UI 与第三方皮肤共用协议

<spec-entry category="arch" keywords="skins,plugins,appearance,layout" date="2026-12-29" source="76b13ff；crates/aether-core/src/skin_plugins.rs；用户要求默认 UI 同样插件化">

在 `plugin` 分支完成 Phase 5：默认 UI 的克制优化，以及独立 JSON 的暮岚、简约皮肤。三者使用同一套原生组件、布局槽位、样式角色和校验，不根据皮肤 ID 分派渲染函数。皮肤不拥有文件状态或文件权限。

读取基线：`PRODUCT.md`、`DESIGN.md` 的标签与主题合同、`docs/aegis/plans/2026-12-28-plugin-boundaries.md`，以及 Core 皮肤注册表、GPUI 主题、导航、预览和插件安装路径。TDD Route：strict。ArchitectureReviewRequired：yes。

验收：外部默认副本、暮岚、简约安装与切换；目录、标签和勾选身份不变；浅深色与窄窗口可用；重启、禁用、卸载恢复原偏好。补齐开发文档、独立包和可复跑证据。仅本地提交；不合并、推送、发布；Windows 暂缓。桌面验收只通过现有隐藏内屏入口。

</spec-entry>
