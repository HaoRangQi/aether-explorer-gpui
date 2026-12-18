# 玻璃胶囊局部试点

<spec-entry category="arch" keywords="glass,pilot,backdrop,Metal" date="2026-12-16" source="用户：可以，局部试点看看；crates/aether-gpui/src/views/chrome/toolbar/view_switcher.rs；docs/aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md">
目标：在 macOS 用真实 GPUI 背景做一组可操作的玻璃胶囊，提供普通表面与 GPU 光学的可运行对照及实图，决定是否值得推广。成功标准是背景边缘确实发生形变、动态更新不采入胶囊自身、前景清晰、点击和键盘功能保持。

架构：保留现有窗口材质与壁纸 GlassState。可选 `glass-pilot` feature 接入 vendored `gpui-fast-apple` 0.1.19 补丁；单独的 GPU 纹理 owner 只负责试点胶囊。背景取同一帧 marker 之前的场景，Metal 完成折射、轻微色散、雾化和边缘高光，无桌面捕获或 CPU 像素回读。默认构建不启用试点，插件 JSON 与 Settings 合同保持。ArchitectureReviewRequired: yes。

文件：Cargo manifest/lock、`vendor/gpui-fast-apple/src/backdrop_glass.rs` 与 `.metal`、renderer 的小型接入；`views/chrome/toolbar/glass_pilot.rs` 与 view_switcher；独立 `examples/glass_pilot.rs` 对照窗口。复用现有 GPUI Radio 与图标，支持深浅色及系统减少透明度回退。

步骤：先加背景过滤/光学 GPU 测试并验证失败，再实现渲染器和纹理释放；把它接入一个视图组；编译隔离试点，运行棋盘格、细线/文字、彩色背景的实图与动态场景；验证点击、方向键、重绘稳定和资源释放。TDD Route: strict（背景排序、GPU 像素与释放）；视觉样式用实际渲染验收。

校验入口：`cargo test --locked -p aether-gpui --features glass-pilot,visual-test glass_pilot`；`cargo build --locked -p aether-gpui --features glass-pilot --example glass_pilot`；`cargo fmt --all -- --check`。渲染器补丁测试通过其 manifest 运行。

复杂度：原 renderer 超过 800 行，光学与 owner 放在独立文件，入口只加字段和调用。备选是 CPU 每帧截图/处理，易引入延迟及自采样，放弃；原生窗口玻璃不能证明应用内部按钮的局部折射，保留其原职责。FlClash/prism_ui 只用于研究机制和视觉参考，算法由本项目独立实现，不复制外部 shader。

风险与退役：试点先采用额外一次背景绘制，记录真实代价，不能据此宣称已满足全工具栏性能；多层玻璃互相采样及 Windows 未在本次范围。若推广，先优化区域采样并明确批次边界。撤去 `glass-pilot` feature 即恢复原控件；未选择该 feature 时 renderer 无额外分配。原默认插件启用改动由上一轮持有。
</spec-entry>
