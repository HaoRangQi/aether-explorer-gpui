# 材质插件证据边界

<spec-entry category="quality" keywords="material,build28,delivery" date="2026-12-07" source="docs/evidence/plugin-platform/build28-checks.json；docs/evidence/plugin-platform/build28-ui.json">

最终已整合交付 build 28：工作区 776 项全通过；材质真实 Window 9 项及独立重启 1 项通过；最终包内两份材质 JSON、签名、helper 与用户 profile 启动通过。此前 Reduce Motion fixture 修复在 build 26 的平台定向测试、md3-settings 9 项和 polish 19 项已通过；本轮沿用其适用证据。安装／替换默认启用由后续启用 ADR 明确变更，同源冲突仍原子拒绝。完整结果见[build 28 收尾](../2026-12-07-toolbar-layout/90-evidence.md)。外部系统合成仍待权限，以下为开发过程的历史反例与交接记录。

</spec-entry>

<spec-entry category="quality" keywords="material,tdd,consumer,json-shape" date="2026-12-06" source="/tmp/aether-material26-core-red.log；/tmp/aether-material26-core-green.log；/tmp/aether-material26-consumer-red.log；/tmp/aether-material26-consumer-green.log；/tmp/aether-material26-shape-red.log">

- `cargo test -p aether-core --test material_plugins --locked`：首轮 `/tmp/aether-material26-core-red.log`，退出 101，3 项因 Settings 未识别材质字段／旧设置无空库／导入来源未处理而失败。
- `/tmp/aether-material26-contract-red.log`：新 public API 和两份公开 JSON 尚不存在时退出 101，确认缺失合同；该编译 RED 不替代上一项实际断言 RED。
- 同 Core 定向命令第一轮 GREEN 为 `/tmp/aether-material26-core-green.log`，退出 0，9 passed。覆盖包边界、生命周期、来源冲突、替换更新、旧设置、导入和原 CAS／重启。
- `cargo test -p aether-gpui --lib material_provider_must_be_installed_and_enabled_before_real_decision_can_request_glass --locked`：`/tmp/aether-material26-consumer-red.log` 为实际 decision owner 的缺包请求 Native 反例；`/tmp/aether-material26-consumer-green.log` 为修复后的 1 passed，退出 0。测试使用显式平台输入，仅证明决策 gate，不证明 OS 合成。
- `cargo test -p aether-core --test material_plugins json_arrays_cannot_impersonate --locked`：`/tmp/aether-material26-shape-red.log`，退出 101，发现 Serde struct 允许 JSON 数组伪装 material object。修复已在 Core 独立 owner 中，最后 11 项总套件待 root 的 workspace GREEN。
- owned `rustfmt --config skip_children=true` 和 `git diff --check` 在 freeze 前退出 0；随后 runner 只更正固定 64 KiB 账本断言，交 root 统一编译/格式回归。

首次交接时真实 UI 尚待 root 统一候选：新 `plugin-materials`／`plugin-materials-reload` 及旧 `liquid-glass-port`、`appearance-transparency`、`settings-controls`；后续结果以上方最终记录为准。普通 wallpaper 背景保留；取消资源断言针对折射图像/缓存/GPU，允许原 64 KiB 每窗账本。

随后 root 真实 `md3-settings` 反例保存于 `/tmp/aether-build26-md3-settings.json`：6 个 marker 通过后失败 `Reduce Motion retained spatial movement or invalid opacity: (0, 12.0, 0.0, true)`。完整追踪证据是 `views/mod.rs` 每帧调用 `update_window_effects`，该函数从 `appearance::system_appearance` 读取真实 OS 后 defer 同步 `App.reduce_motion`；旧 `md3_settings.rs`／`polish.rs` 只改 App 投影。已写平台 test-support 源注入和真实 render 同步 fixture，保留原空间与 alpha 断言；该修复尚待 root 后续精确命令和真实 Window GREEN，不能将格式检查替代运行证据。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: material-independent-review
- Type: review
- Source: crates/aether-core/src/material_plugins.rs；crates/aether-gpui/src/views/appearance/native.rs；crates/aether-gpui/src/views/glass/integration.rs
- Summary: 独立review先规格再质量均PASS；同源冲突、JSON边界、真实gate、取消和迟到结果、Workbench不带安装状态均检查；未运行Cargo或GUI
- Verifier: /root/theme_material_review 2026-12-06只读审查

## EvidenceBundleDraft

- Artifact key: build28-delivery
- Type: verification
- Source: docs/evidence/plugin-platform/build28-checks.json；build28-ui.json；build28-macos-package.json；build28-user-startup.json；artifact-cleanup-build28.json
- Summary: 本连续任务已统一交付默认macOS build28；详细命令、范围、截图、原始证据及外部权限依赖见工具栏90-evidence.md
- Verifier: root 2026-12-07：直接读回报告、执行签名helper和独立启动、最终GPUI测试与清理
