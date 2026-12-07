# 主题插件双分类与真实撞色小卡片 - Evidence

<spec-entry category="quality" keywords="theme,strict-tdd,gui,contrast,snapshot" date="2026-12-06" source="/tmp/aether-theme26-ui-red.json；/tmp/aether-theme26-snapshot-red.log；crates/aether-gpui/src/ui_test/runner/plugin_themes.rs">

## 本切片已观察的 RED

- `cargo build -p aether-gpui --features visual-test --locked --message-format=json` 退出 0。构建图 `/tmp/aether-theme26-visual-red.jsonl`，stderr `/tmp/aether-theme26-visual-red.log`。
- `AETHER_GPUI_DATA_DIR=/tmp/aether-theme26-red-profile AETHER_UI_SCENARIO=plugin-themes target/debug/aether-gpui --ui-smoke /tmp/aether-theme26-ui-red.json` 的实际 Window 报告 `passed=false`，346 ms，错误 `uninstalled theme plugin still exposes More palettes`。自有 GPUI 事件派发，不代表 OS 合成截图或外部 AX。
- `cargo test -p aether-gpui --lib saving_a_contrast_palette_snapshots_every_effective_color --locked` 退出 101。唯一目标测试实际断言失败，保存颜色数 `left: 1`，期望 `right: 15`，证据 `/tmp/aether-theme26-snapshot-red.log`。

## 最终实现与验收

生产代码已移除经典八色常量和 UI、安装 CTA；分类使用 ThemeCategory。所有安装包可预览，停用包卡片禁用。官方页按 ID 与版本判断显式随附安装入口。预览和实际应用共用双色 Scheme；保存当前撞色除原 15 色快照外，保留显式可选 `surfaceSeed`，因此能重建完整 Scheme。原 Settings 是唯一持久 owner；手动基础色、旧方案与显式 accent-only 导入清除旧背景种子，无 accent 的局部导入保留当前值。

最终 build 28 工作区 776 项和默认 GPUI 库 260 项均通过；主题真实 Window 12 项及独立重启 1 项通过，传统／撞色各 12 款已在最终包内核对。完整 Scheme 与基础 seed 选中态、真实导入兼容三项独立审查 finding 均已修复并回验。见[本轮整合证据](../2026-12-07-toolbar-layout/90-evidence.md)。下述首次编译失败仅保留开发历史，不再是当前阻塞。

`cargo test -p aether-gpui --lib --locked views::settings::` 第一轮在并发材质切片的 `views/appearance/native.rs` 测试宏展开报错退出 101，尚未达到主题测试。材质 owner 后续修正该宏；主题 owner 未修改该文件。最终 GREEN 交 root 的统一构建处理，不能用此日志声称主题通过。

运行场景：`plugin-themes` 与同 profile 的 `plugin-themes-reload`；分别使用新隔离 profile 的 `theme-coherence`、`theme-coherence-layout`、`md3-settings`。启用 `AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-theme26-captures` 后，场景会保存传统色／撞色的浅深小卡片与实际工作台预览，以及 900×600 英文两类布局。

原有探针 `theme-palette:{packageId}:{paletteId}` 保持；新增 `theme-category:{packageId}:traditional|contrast` 和 `theme-preview-app|panel|selected|accent:{packageId}:{paletteId}`。所有 PALETTES／legacy-palette 的 GPUI 消费者已改到包 fixture；md3_settings 只修改 palette_library 授权函数。工作树 diff whitespace 与 scoped rustfmt 在冻结前检查；root 负责集成后最终检查。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build28-delivery
- Type: verification
- Source: docs/evidence/plugin-platform/build28-checks.json；build28-ui.json；build28-macos-package.json；build28-user-startup.json；artifact-cleanup-build28.json
- Summary: 本连续任务已统一交付默认macOS build28；详细命令、范围、截图、原始证据及外部权限依赖见工具栏90-evidence.md
- Verifier: root 2026-12-07：直接读回报告、执行签名helper和独立启动、最终GPUI测试与清理
