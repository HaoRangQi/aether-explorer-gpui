# 设置页配色布局

实现范围：`crates/aether-gpui/src/views/settings/catalogs.rs` 的 `render_palette_settings`。未修改其它函数，未运行 Cargo 命令，未操作现有预览进程。

## 布局与状态

- 核对 `theme::LEGACY_PALETTES` 与旧版 `AppearanceSettings.tsx`：16 套推荐配色，前 8 套经典，后 8 套中国传统色。
- 两组使用同级小标题，不增加外层大卡。每组独立 `flex_wrap`，选项基准宽与最小宽 176dp，`flex_grow(1.)`，高 80dp，间距 12dp。
- 宽度模型：340dp 内容宽为 1 列，390dp 为 2 列，740–864dp 为 4 列。实际布局由 GPUI 负责。
- 每项显示四段真实色带、名称、seed hex；以 `self.seed` 判断选中，显示细边框与勾。非选中文字使用 `ON_SURFACE` / `ON_SURFACE_VARIANT`。
- 自定义名称输入、保存、重置与已保存配色集中在紧凑区域。输入使用 `TextField::w_full()`，外层支持换行。
- 推荐选项补充 `.accessibility_label(tr(name))`，保留受控 `selected` 状态。

## 检查与后续验收

- 已读 `PRODUCT.md`、`DESIGN.md`、原函数、旧版配色段，以及 `MaterialButton` / `TextField` 的相关构造与渲染实现。
- 独立提取该函数后运行 `rustfmt --edition 2024 --check /tmp/aether-palette-format.rs`，退出 0。
- 与修改前快照比较：函数外内容完全一致；5 个 listener 在忽略空白及 rustfmt 添加的单表达式块后相同；6 个已有组件 ID 相同。
- root 的原生预览已确认分组与色带布局。该次预览发现推荐选项缺少辅助功能名称，已补上显式名称并回读确认。
- 完整构建、更新后的 AX 名称与最终视觉验收由 root 统一执行；本记录不替代该验收。

## 复杂度

声明式视图展开与格式化使本函数由 69 行增至 257 行，文件由 639 行增至 827 行。新增内容主要是两组复用的视图样式、名称与 hex 的文字层次，以及紧凑自定义区域；未新增应用状态、依赖、持久化字段或业务路径。当前权限限定单函数，保留原 owner；后续若继续扩充配色展示，应在单独范围中提取配色选项视图。
