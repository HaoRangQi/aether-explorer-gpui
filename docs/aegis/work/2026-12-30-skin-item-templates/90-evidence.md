# P5.1 真实数据项模板 - Evidence

## 最终候选：2026-12-30

P5.1 首个可用切片已完成：原版和外部 JSON 共用真实标签、列表名称单元格及网格卡片模板绘制器。P5 总目标仍在进行，尚未开放通用集合节点、其余业务集合、完整画布或完成全窗口原版迁移。

### 行为与回归

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| `aether-skin` 全测 | 13 通过 | 协议白名单、深度/节点/尺寸上限、原子更新、默认模板及指南/外部样例安装解析 |
| `aether-plugin-cli` 全测 | 8 通过 | CLI 使用相同的皮肤解析器 |
| Core `--lib skin_plugins` | 5 通过 | 导入、设置和生命周期回归 |
| Core `--test skin_surfaces` | 10 通过 | 皮肤投影和兼容合同 |
| GPUI `--lib` | 433 通过、4 忽略 | `target/p5-templates-final/gpui-tests.log` |
| Python 门禁单测 | 18 通过 | `scripts/test_check_plugin_ui.py` |
| 原生 `skin-scenes` | 21 通过 | `target/p5-templates-final/skin-scenes.json` |
| 原生 `skin-scenes-reload` | 6 通过 | `target/p5-templates-final/skin-scenes-reload.json` |
| 原生 `skins` | 16 通过 | `target/p5-templates-final/skins.json` |
| 原生 `skins-reload` | 1 通过 | `target/p5-templates-final/skins-reload.json` |

原生合计 44 项，全部为内屏隐藏窗口中的 GPUI pointer/key dispatch，未验收操作系统窗口激活。脚本在编译后分配随机外部 ID，同一宿主消费 JSON 改稿，不存在按样例 ID 分派绘制。模板场景覆盖标签激活/关闭、真实列表与网格拖放、冲突取消、文件内容保持、热改、非法稿保留、取消及安装后冷启动。

已查看实际截图：`captures/skin-scenes/items-default-list.png`、`items-default-grid.png`、`items-list.png`、`items-grid.png`、`items-dark.png`、`items-revised.png`（均位于最终候选目录）。图片使用真实生成的 PNG 缩略图。网格固定勾选区与顶部名称不再重叠；多行列表名称使用独立行高。

### 反例与修正

- 初始原生反例确认原版标签没有共享模板边界，随后接入同一绘制器。
- `target/p5-templates-controls-red/skin-scenes.json` 捕获勾选区遮挡；模板内容顶部改为保留至少 36 dp，最终同一断言转绿。
- 拖放测试使用真实同名目标触发冲突确认；无冲突移动沿用原有直接执行语义，不为测试增加业务确认。
- GPUI 测试显式导入 `Condition, ItemState`，避免 glob 导入 GPUI `test` 宏。

### 构建、静态检查与交付

- `cargo clippy --locked --offline -p aether-skin -p aether-gpui --lib --bins -- -D warnings`：exit 0，见 `target/p5-templates-final/clippy-production.log`。
- `cargo clippy --locked --offline -p aether-skin -p aether-gpui --all-targets -- -D warnings`：exit 101，只剩两项既有测试 lint：`app.rs:1579` 的 `items_after_test_module` 与 `services/bundled_skins.rs:74` 的 `needless_borrows_for_generic_args`。两处与 HEAD 一致且不在本次改动范围，完整输出见 `clippy-all-targets.log`。本切片新增的 `grid.rs` `let_and_return` 已修正。
- `env CARGO_NET_OFFLINE=true AETHER_OUTPUT_DIR=target/p5-final scripts/build-app.sh --debug`：exit 0，普通 macOS arm64 应用完成打包与 ad-hoc 签名，见 `target/p5-templates-final/build.log`。Finder 服务现有 `NSFilenamesPboardType` 弃用告警保留。
- 本次 Rust 文件定向 `rustfmt --edition 2024 --config skip_children=true --check`、`git diff --check` 通过；未全仓格式化。
- `target/Aether-Skins-P5.1-macOS-arm64.zip` 包含应用、可编辑 `items.json`、隔离启动器、使用说明和真实示例文件。已解压核对严格签名、arm64 架构、启动器语法/可执行权限、样例内容和 PNG 尺寸；符号链接保留。
- 本机入口：`target/p5-final/隔离试用.command`。启动器隔离设置与 Finder inbox，并使用受支持的 `--open` 打开随包样例。文件操作仍真实生效。未启动该包，未操作用户现有预览。
- Windows 实机继续暂缓；无 Developer ID 公证、发布、推送或合并。未新测覆盖率，不宣称达到 80%。

### 架构与验收结论

架构对齐：`aether-skin` 拥有协议，`views/skin_templates.rs` 拥有递归绘制，标签/文件模块绑定真实只读字段；原宿主继续拥有文件身份、虚拟化、选区、拖放、关闭与确认。当前合同已同步 `DESIGN.md`、`docs/STATUS.md`、皮肤指南和既有架构 ADR。

本切片目标已满足。完整全目标 Clippy 因上述既有测试 lint 未全绿，生产目标检查和本切片行为验收通过；后续全目标 lint 治理需修复对应测试代码。旧文件项兼容绘制继续服务现有包，须等 P5.4 完整文件视图及迁移证据再退休；P5.5 才移除旧 Shell 专用分支。

## EvidenceBundleDraft

- Artifact key: protocol
- Type: test
- Source: cargo test --locked --offline -p aether-skin
- Summary: 首次协议实现时，遗留 2 项反例已先确认 RED；模板协议及默认模板实现后，当时 10 项单元/集成测试全部通过。最终扩展回归为 13 项，见上表。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: native-final
- Type: test
- Source: target/p5-templates-final
- Summary: 21 + 6 + 16 + 1 共 44 项原生检查通过；实际截图覆盖原版、外部模板、真实缩略图、深色及实时重排；普通宿主仅在最后删除等价 let 绑定。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: regression-final
- Type: test
- Source: docs/aegis/work/2026-12-30-skin-item-templates/90-evidence.md
- Summary: aether-skin 13、CLI 8、Core 5 + 10、GPUI 433（4 忽略）、Python 18 通过。生产 Clippy 通过；全目标 Clippy 留有 app.rs 与 bundled_skins.rs 两项既有测试 lint。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: delivery
- Type: artifact
- Source: target/Aether-Skins-P5.1-macOS-arm64.zip
- Summary: 普通 macOS arm64 应用完成打包，85.2 MiB ZIP 解压后严格签名通过；550 项、9 个符号链接，启动器权限/语法、样包内容、真实 PNG 均通过。未启动新窗口。
- Verifier: codex
