# 声明式皮肤组件树 - Evidence

<spec-entry category="quality" keywords="skins,ui-tree,native-controls,live-preview" date="2026-12-30" source="0db6162；1ae2146；crates/aether-gpui/src/ui_test/runner/skins/tree.rs:5；scripts/check_plugin_ui.py:261">

宿主编译完成后才给砚台分配随机 ID。用隔离配置在 macOS 内屏的隐藏窗口派发 GPUI 指针和键盘事件，检查实际控件位置、命令效果和应用状态。

- 宽窗（1280 × 800）点击网格、列表、重命名并取消。取消勾选后操作组消失，重新勾选后恢复；窄窗（990 × 720）工具上移、标签下移，文件区和预览不重叠。
- 试用时只改 JSON，工具列移到右侧、网格与列表交换位置。写入非法动作 `runScript` 后保留上次有效布局并阻止安装。修正后安装，隐藏侧栏也能进入设置并返回。标签、目录、选区、历史和方向偏好保持不变，重启后核对已保存的整份改稿。
- `target/scene-check-15/` 的 `skin-scenes`、`skin-scenes-reload`、`skins` 和 `skins-reload` 分别通过 18、5、16、1 项。已查看 `captures/skin-scenes/tree-*.png` 与选择器截图。复跑请换用新的输出目录。
- `cargo test --locked --offline -p aether-skin -p aether-plugin-cli` 通过 16 项，含指南片段替换、断点和原子更新。作者工具 `skin check` 确认样包为 `studio.inkstone 1.0.0`。`aether-core` 的 `skin_surfaces` 通过 10 项，插件 UI 脚本测试通过 16 项。
- `cargo test --locked --offline -p aether-gpui --lib --features visual-test` 通过 435 项，4 项默认忽略。变更的 Rust 文件通过 rustfmt。全仓格式检查另有基线差异：`views/contextmenu.rs`、`views/files/grid.rs`、`views/settings/search_catalog.rs` 和 `views/tabs/mod.rs`。
- `target/Aether-Skins-P4-macOS-arm64.zip` 用 ditto 解压，主程序和插件宿主均为 arm64，应用通过 `codesign --verify --deep --strict`。隔离启动器可执行，砚台与仓库样包一致且位于应用外部。随包皮肤仍只有暮岚、晴屿、夜航和竹序。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: external-tree
- Type: test
- Source: target/scene-check-15/skin-scenes.json
- Summary: 编译后随机分配第三方 ID，在同一宿主上验证原生按钮、宽窄换版、热改工具列、错误恢复、安装与重启，四份报告共 40 项通过。
- Verifier: python3 -B scripts/check_plugin_ui.py --skin-directory target/mulan-usability-fixtures --output target/scene-check-15
