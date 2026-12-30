# P5.2：让皮肤遍历真实导航集合

## Goal / Architecture / Tech Stack

JSON 通过 `repeat` 节点选择 `favorites`、`devices`、`tags` 真实导航集合，以 `template` 排版每项，支持 `axis: row | column`。Rust/Serde 定义受限合同，GPUI 绑定现有 SidebarRow；sidebar 继续拥有导航、标签异步投影、点击语义及设置排序。

## Baseline / Authority Refs

用户在 P5.1 交付后要求继续 P5。基线为 `42fdd8f`、`DESIGN.md` 的界面皮肤、皮肤指南及 P5.1 工作记录。已读 UI 递归校验/绘制、数据项模板校验/绑定、sidebar catalog/projection/item 三种现有模式。MCP 语义搜索的 tree-sitter 不可用，本轮使用本地源码搜索，不安装工具。

## Compatibility Boundary

现有 `ui`、组件槽位、三种数据项模板和皮肤包不变。导航集合每个 source 最多一次，与 `sidebar` 槽位互斥，避免重复交互身份；既有标签槽位仍必须存在。只读来源不能指定路径、执行脚本或自定义点击动作。横排可放标题/工具区，竖排限工作区的行容器，沿用有限宽度和宿主滚动。

## Verification

TDD Route: auto / strict。ArchitectureReviewRequired: yes。先增加 `crates/aether-skin/tests/collections.rs` 验证有效收藏/设备/标签集合、重复/未知来源、隐藏主字段、越界尺寸、禁用属性与非法更新原子性，运行 `cargo test --locked --offline -p aether-skin --test collections` 确认 RED。

原生在 `ui_test/runner/skins/collections.rs` 使用当前测试夹具和 pointer/key dispatch 验证真实点击、标签状态、布局重排、错误恢复与冷启动。脚本编译后才生成样包随机 ID。继续 `cargo test --locked --offline -p aether-skin -p aether-plugin-cli`、GPUI 单测、Python 门禁、生产 Clippy、定向格式检查与文档检查。实际查看横竖/空状态截图。

## File Map / Tasks

1. **协议**：`aether-skin/src/collections.rs` 拥有 Source/Axis/Repeat；`templates.rs` 增加 Navigation 作用域并共用 6 层/32 节点校验；`ui.rs` 统计模板预算、来源唯一性和布局合法性。有效最小节点：`{"type":"repeat","source":"favorites","template":{"type":"field","bind":"title"}}`。默认 `axis: column`、`width: 208`、`gap: 4`；宽度 120–360、间距 0–16。测试先 RED 再实现。
2. **运行时**：`chrome/sidebar/collections.rs` 投影现有分组并绑定 `title/icon` 与 selected/unselected 条件。保留 `sidebar_item` 入口，新增带模板的内部调用，原按钮继续拥有激活/键盘/双击行为。`skin_tree` 和共用布局/缩略图接入 Repeat，不复制业务状态。标签继续显示读取、错误、空状态。
3. **验收与交付**：`examples/skins/collections.json` 提供可编辑真实集合布局。原生场景与 Python 门禁验证相同宿主仅改 JSON；补指南、DESIGN/STATUS/ADR、工作记录和独立试用包，再限定文件本地提交。不操作现有用户预览。

## Plan Pressure Test / Complexity

共享合同和导航原 owner 对齐。sidebar 原文件较长，只保留可选内容接缝，集合布局/绑定独立成模块；不把重复来源变成第二个导航状态机。单源唯一且不可嵌套，模板节点计入 UI 总预算。保留空集合容器/状态反馈，防止动态数据让文件区不可达。

## Repair / Retirement / ADR

修复皮肤只能消费预绘侧栏的问题，复用现有只读投影与命令入口；不退休仍被旧包使用的槽位。收藏来源指侧栏 Favorites 分组，不是收藏文件内容。标签/文件集合的容器迁移继续留给后续 P5，P5.4/P5.5 的旧文件项/Shell 退休条件不变。需在既有架构 ADR 增补集合协议及来源身份互斥，并同步现行基线。
