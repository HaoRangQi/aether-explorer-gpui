# 工具栏折射玻璃正式接入 Implementation Plan

> **For agentic workers:** 使用 executing-plans 按切片执行。用户已认可原生试点并要求接入现有项目；不重复视觉设计、不提交或推送。

**Goal:** 将同帧 GPU 折射接入现有工具栏材质插件覆盖的常用动作胶囊、目录视图胶囊和双栏按钮，保留原布局与输入合同。

**Architecture:** 复用试点 GlassPane 和 Metal 背景采样。ToolbarStyle 增加向后兼容的可选布尔字段 `backdropRefraction`，旧包默认 false，官方包 1.1.0 请求 true；不按包 ID 分支。macOS 正常构建包含能力但仅在有效材质和系统策略允许时分配纹理。换行的常用动作组仍用原材质圆角，不改变布局。Windows 保留声明式材质。

**Tech Stack:** Rust、GPUI、Metal、现有 Settings/MaterialRegistry、macOS 本地签名打包。

---

### Task 1：先建立协议与失败回归

**Files:** `crates/aether-core/tests/material_plugins.rs`、`crates/aether-gpui/src/glass_pilot.rs`。

- [x] 添加公开材质 JSON 的 `backdropRefraction=true` 解析测试；旧包不含字段仍解析，非布尔字段被拒绝。
- [x] 添加真实 Metal 回归：9,000,000 像素 viewport 超过背景预算时，主场景仍返回原底色，不因玻璃失败中断整帧。
- [x] 运行 `cargo test --locked -p aether-core --test material_plugins toolbar_backdrop` 和 `cargo test --locked -p aether-gpui --features glass-pilot,visual-test --lib glass_pilot_backdrop_failure -j 2`，保留 RED。

### Task 2：最小安全正式接入

**Files:** `material_plugins.rs`、`plugins/materials/toolbar-glass.json`、`crates/aether-gpui/Cargo.toml`、`lib.rs`、`glass_pilot.rs`、`views/chrome/toolbar/{material.rs,view_switcher.rs}`、`views/chrome/toolbar.rs`、vendor `backdrop_glass.rs`、`metal_renderer.rs`。

- [x] 在 ToolbarStyle 添加 `#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub backdrop_refraction: bool`（若属性签名不适用，使用普通 default；不引入第二份设置）。官方包升 1.1.0 并置 true。
- [x] 默认启用 `toolbar-glass` Cargo feature；`glass-pilot` 复用它并仅用于示例/test-support。macOS 目标依赖保持可选，Windows 不调用 Apple owner。
- [x] GlassPane 记录失败状态；renderer 准备失败清退本场景玻璃输出并继续普通场景，不传播至主帧。失败实例不热循环重试。
- [x] underlay 保持无命中区，在尺寸/主题变化重建，预算/分配/准备失败回到原主题底板；初次准备安排一次后续绘制，用于取得准备失败状态，不常驻动画。
- [x] 只有有效 toolbar style 的 `backdrop_refraction` 为 true 且系统允许时使用透镜。常用动作组仅未换行时使用；原 Radio、按钮及键盘处理不替换。
- [x] 复跑 RED 用例和当前 GPUI/核心回归、Clippy、fmt。

### Task 3：真实主窗口与交付

**Files:** 原生 `ui_test/runner/toolbar_layout.rs`（按需增加光学 owner 数量和禁用清退断言）、`docs/aegis/work/2026-12-17-toolbar-backdrop/`。

- [x] 在独立 `AETHER_GPUI_DATA_DIR` 运行 `toolbar-layout`、`plugin-materials`；截图目录用 `AETHER_UI_POLISH_CAPTURE_DIR`，验证 Radio/方向键、换行/大字号、开关与主题恢复。
- [x] 查看主窗口浅深截图，不以独立示例代替主窗口。记录动态/提交代价，不能宣称全平台验收。
- [x] 使用当前正常 release app 构建/本地签名（保留此前正式成品备份，不触碰运行中的旧主程序）；更新本机可打开交付，明确插件升级/启用通过原 UI。
- [x] 归档测试、截图、签名和未完成项。独立 review 用明确模型，不将模型服务失败混为产品失败。

## 真实备选与边界

沿用 GPU owner 能直接复用已认可的效果；原生 NSGlassEffectView 不能证明同帧应用内部背景折射；每帧 CPU 回读成本和延迟更高，均不选。正常包只增加能力，不自动覆盖已有用户的插件选择。旧 1.0.0 包保持旧画法，升级/安装官方 1.1.0 使用现有插件流程。GPU 异常可有一次过渡重绘，但文字/图标与主帧不能消失。Windows 和层叠玻璃不在本轮新增实现范围。
