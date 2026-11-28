# 设置导航左对齐

2026-11-27。范围：`crates/aether-gpui/src/views/settings.rs` 中 `render_settings` 的导航末段。

- 导航固定为 244dp，不参与横向收缩，给英文标签留出宽度。
- 七个导航项统一整行宽度、48dp 行高、12dp 水平内边距与图文间距；使用 `justify_start` 对齐到同一左边界。
- 继续使用 `MaterialButton::icon` 的 20dp 固定且不可收缩图标槽，因此图标与标签各自成列。
- 标签保持单行；自定义字体过宽时省略，完整本地化标签通过 `accessibility_label` 保留。
- 现有选择配色、点击处理、键盘焦点、波纹和主题行为沿用 Material 组件。未修改 vendor 或设置内容区。

检查：`rustfmt --edition 2024 --check crates/aether-gpui/src/views/settings.rs` 退出 0；导航源代码的几何、标签与原点击处理 12 项断言通过。

root读回：debug应用已统一编译/签名并启动，CUA实际AX与截图确认简体中文设置导航左对齐、图标/文字分别成列和等宽选中背景。窗口留给用户查看；英文运行时切换未执行。详见`preview-alignment.md`。
