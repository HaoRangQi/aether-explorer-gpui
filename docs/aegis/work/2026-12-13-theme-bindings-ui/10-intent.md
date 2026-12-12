# 配色绑定与 UI 优化

<spec-entry category="quality" keywords="ui,theme,bindings,contrast,zoom" date="2026-12-13" source="用户浅深配色绑定、文字颜色与列表 50% 要求；docs/aegis/plans/2026-12-13-theme-bindings-ui.md">
请求结果：界面主次清楚，浅深分别绑定完整配色，操作简洁，实际背景决定默认文字，列表可缩至 50%。

BaselineReadSetHint：`DESIGN.md`，`settings.rs` / `settings/colors.rs`，`theme/mod.rs` / `theme/plugin.rs` / `theme/exact.rs`，`views/settings/{appearance,palettes,catalogs,numeric}.rs`，`views/plugins/themes.rs`，`app.rs::apply_theme`，`storage/settings_io.rs`，`workbench.rs`。现有仓库工作树干净，基线 `plugins@53be4e0`；无活动 `.workflow` 目录冲突。

ImpactStatementDraft：Settings 唯一持久 owner，绑定使用既有颜色快照格式；旧 profile/旧调用语义、原 CAS、真实用户数据、插件显式升级、雅色三色不变量和现有文件行为保持。ArchitectureReviewRequired=yes，TDD Route=strict。实施与验证由 root 直接负责。
</spec-entry>
