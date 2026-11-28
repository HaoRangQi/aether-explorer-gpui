# 主导航层次候选

日期：2026-11-27。范围：`crates/aether-gpui/src/views/chrome.rs` 的 `render_tabs`、`render_sidebar`、`sidebar_item`；运行构建与视觉验收由 root 统一负责。

已读取 `PRODUCT.md`、`DESIGN.md`、原版 `../src/components/Sidebar.tsx`，并查看用户提供的旧版截图。参考中采用的是系统、收藏、位置的扫描顺序和明确的当前项；候选继续使用 GPUI 既有 Material 3 roles 与主题 token。

## 已实现的候选

- 主侧栏宽度由 196dp 调整为 216dp。设置放在顶部“系统”组；现有位置分为“个人收藏”和“位置”，设备与远程访问分别标注。保留原有全部入口；不加入尚不存在的标签导航。
- 行高维持 36dp，标签为 13px，分组标题为 11px。普通行使用透明背景与中性图标；选中行使用既有 `selected_bg` / `selected_fg` 和半粗体，悬停时继续保留选中容器。
- AI 文件助手与操作历史固定在底部“工作台” tonal surface 中，和目录导航形成清楚边界。
- 标签栏高由 44dp 调整为 48dp，当前标签采用主题选择容器；普通标签使用低层 surface 和次要文字。标签 strip 可横向滚动，侧栏开关留在外侧。120dp–220dp 标签宽度范围、标题省略与所有拖放/点击事件保留。

## 局部检查

- `rustfmt --edition 2024 --check /tmp/aether-navigation-visual-rustfmt.rs`：退出 0。该临时文件只含拥有范围内的三个函数及闭合 `impl`，避免格式化无关 toolbar/status。
- 静态对照：`render_toolbar` 及其之后的内容与修改前逐字相同。原有 `.on_click`、`.on_drag`、`.on_drop`、`cx.listener`、navigate/dialog/history/storage/tab 操作和 probe 调用数量一致。
- 原 `("place", 0)` 到 `("place", 9)` 的位置含义保留，应用程序仍使用 `("place", 9)`；其他现有 IDs 未改名。
- `chrome.rs` 由 709 行变为 799 行，增加局部分组和样式表达式；没有新增状态、事件或服务依赖。`expressive.rs` 未修改。

## 待 root 验收

未运行 cargo/check/build/test，也未关闭或重启 PID53441。候选尚需统一构建后在 1200 与 900 宽度检查：分组与工作台不挤压文件区、完整导航标签可读、中文/英文标签与多标签横向滚动、浅/深色默认/悬停/选中对比。以实际渲染结果决定最终接受。
