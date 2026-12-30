# 皮肤区域组合与独立交付 - Evidence

<spec-entry category="quality" keywords="skins,composition,live-preview" date="2026-12-30" source="e15311b；crates/aether-gpui/src/ui_test/runner/skins/composition.rs:1；scripts/check_plugin_ui.py:222">

同一宿主编译后才生成第三方 ID。先验证宽窗与窄窗的真实组件位置，再改写外部 JSON，将底部标签移到左侧。写入不完整 JSON 后仍显示上一版，取消时恢复原布局。再次试用并安装，标签身份、当前目录、选区、历史和标签方向偏好均保持；重启后已安装包与原始样包相同。

- 隔离配置、隐藏窗口：`skin-scenes` 14 项、`skin-scenes-reload` 4 项、`skins` 16 项、`skins-reload` 1 项。截图在 `target/scene-check-12/captures/skin-scenes/external-*.png`。复跑须指定新的输出目录。
- `cargo test --locked --offline -p aether-gpui --lib --features visual-test`：434 通过，4 忽略。独立皮肤组合测试 3 项、插件 UI 脚本测试 16 项通过。
- P3 改动的 50 个 Rust 文件通过 rustfmt。全仓格式检查仍报告基线的 `contextmenu.rs`、`files/grid.rs`、`settings/search_catalog.rs` 和 `tabs/mod.rs`，这些文件相对 `7030f63` 未变。
- macOS arm64 本地构建通过签名验证，应用仅随附暮岚、晴屿、夜航和竹序四个外部包。潮汐单独放在应用旁边，可编辑后直接试用。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: external-skin
- Type: test
- Source: target/scene-check-12/skin-scenes.json
- Summary: 构建后生成随机皮肤 ID，宽窄停靠、热改标签方向、错误回退和确认安装通过。四个报告共 35 项，含旧皮肤与冷启动。
- Verifier: python3 -B scripts/check_plugin_ui.py --skin-directory target/mulan-usability-fixtures --output target/scene-check-12
