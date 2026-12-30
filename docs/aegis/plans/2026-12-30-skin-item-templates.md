# P5.1：让真实数据项由 JSON 排版

## Goal / Architecture / Tech Stack

在同一 GPUI 构建中，用原版和外部 JSON 排版真实标签、列表名称单元格、网格卡片。`aether-skin` 定义受限模板，GPUI 运行时绑定只读字段；原有标签与文件容器继续拥有身份、虚拟滚动、选择、拖放、关闭和无障碍。Rust、Serde、GPUI。

## Baseline / Authority Refs

- 用户续接授权；前会话已选定 P5.1，遗留 `crates/aether-skin/tests/templates.rs`。
- `0e72f31`、`DESIGN.md`、`docs/plugins/skin-plugins.md`、P4 工作记录。
- 已核对 `ui.rs` 的递归校验、`registry.rs` 的先校验后替换、`skin_tree/layout.rs` 的通用布局，以及标签与两种文件视图。

## Compatibility Boundary

模板可选，缺省项保留已安装皮肤原行为。默认 JSON 显式声明三种模板，不按 ID 特判。不得新增业务状态 owner 或任意脚本；行高、网格度量和命中容器保留宿主控制。全窗口自由画布、其余只读集合、目录树和预览详情属于后续 P5 切片，本次不声称 P5 全部完成。

## Verification / Risks

TDD Route: auto / strict。ArchitectureReviewRequired: yes。已确认协议测试 2 项 RED：缺少默认模板，协议拒绝 `templates`。

- `cargo test --locked --offline -p aether-skin`：非法作用域、重复或条件主字段、深度/节点/尺寸限制、原子更新与旧包。
- `cargo test --locked --offline -p aether-gpui --lib`，`cargo build --locked --offline -p aether-gpui --features visual-test`：生产者与消费者。
- `python3 scripts/check_plugin_ui.py --skin-directory <本轮外部夹具> --output <本轮报告目录>`：同构建默认副本、模板热改、选择/激活/关闭/拖放与旧皮肤回归；实际检查截图。
- 只清理本轮可重建临时副本，不操作已有预览，不推送或发布。

## File Map / Tasks

1. **协议**：新增 `crates/aether-skin/src/templates.rs`；扩展 `Skin`、默认 JSON 和遗留测试。先跑 RED，再实现限定字段、条件和布局，运行 crate 全测后提交。
2. **渲染**：新增 `views/skin_templates.rs` 通用递归渲染；接入 `tabs/item.rs`、`files/list.rs`、`files/grid.rs`，不改事件 owner。保留旧网格作为未声明模板包的兼容路径。增加真实原生反例，运行构建与相关测试。
3. **交付**：新增可独立安装的模板样例，扩展原生场景与脚本门禁。编译后生成随机外部 ID，实测 JSON 重排和回退。更新指南、`DESIGN.md` 与工作记录；查看原生截图，再本地提交。

## Plan Pressure Test / Complexity Check

协议、渲染和业务责任分离，只有原有 owner 执行命令。`files/list.rs` 已较大，仅替换名称内容拼装；新递归逻辑归独立模块。网格旧布局不宜在同一切片删除，兼容包仍实际使用。风险集中在文字溢出、媒体高度、玻璃标签前景和事件传播，原生测试必须覆盖它们。

## Repair / Retirement / ADR Signals

修复皮肤只能放置宿主预绘组件的边界，模板不持有状态。默认标签与列表名称迁入共享模板；未声明模板的旧网格继续沿用旧排版，待 P5.4 覆盖完整文件视图并有迁移证据再删除。P5.5 才移除原版 Shell 专用分支。本轮应记录模板与业务容器的责任边界，不复制既有文件管理 owner。

## 本切片结果

协议、渲染和交付三项均完成。最终原生 44 项、GPUI 433 项（4 忽略）及协议/CLI/Core/脚本回归通过；普通 macOS arm64 应用与隔离试用 ZIP 已打包并解压验证。生产 Clippy 通过，全目标 Clippy 仍有两项既有测试 lint，位置和影响见[证据记录](../work/2026-12-30-skin-item-templates/90-evidence.md)。

试用入口为 `target/p5-final/隔离试用.command`，外部样包为 `examples/skins/items.json`。P5 总任务仍进行中，下一步是通用集合/模板来源及其余业务集合，不把本切片视为全窗口自由画布已经完成。
