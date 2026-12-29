# Phase 5 验收证据

<spec-entry category="quality" keywords="skins,tdd,evidence" date="2026-12-29" source="crates/aether-core/tests/skin_surfaces.rs:1">

## 反例与修复

`cargo test --locked --offline -j 4 -p aether-core --test skin_surfaces`：实现前 1 通过、2 失败，反例在未知 `previewInset` 字段处失败。增加可选字段和表面角色后转绿；非法颜色、低对比度与越界更新不替换活动包，旧包仍有效。指南中的独立 JSON 示例也通过真实 Core 解析。

首次原生运行的 6 项交互均通过，但场景报告未加入隐藏派发分类，`nativeWindowActivationExercised` 为 null；Python 门禁拒绝。修复报告分类后重新运行，最终所有报告明确为 false。

## 自动检查

| 检查 | 结果 |
| --- | --- |
| Core lib、official_plugins、settings_validation、skin_surfaces | 53 通过；含最终单独复跑的 5 项皮肤测试 |
| GPUI 的 app、tab_groups、sidebar、plugins、skin | 47 通过，1 项既有真实官方 Host 文件菜单测试因缺外部夹具而 ignored；不属于皮肤验收 |
| Python 插件 UI 门禁 | 13 通过，含缺检查、缺截图、隐藏屏和重启配置隔离的反例 |
| Core/GPUI all-targets Clippy，visual-test | 通过，`-D warnings`；新增指南解析测试另作定向 Clippy |
| 普通与 visual-test 构建 | 均通过 |
| 格式与文档检查 | 通过 |

主要命令：

```sh
cargo test --locked --offline -j 4 -p aether-core --lib --test skin_surfaces --test official_plugins --test settings_validation
cargo test --locked --offline -j 4 -p aether-core --test skin_surfaces
cargo test --locked --offline -j 4 -p aether-gpui --lib --features visual-test -- views::skin views::plugins views::chrome::sidebar state::tab_groups app::
python3 -B -m unittest scripts/test_check_plugin_ui.py
cargo clippy --locked --offline -j 4 -p aether-core -p aether-gpui --all-targets --features aether-gpui/visual-test -- -D warnings
cargo clippy --locked --offline -j 4 -p aether-core --test skin_surfaces -- -D warnings
cargo build --locked --offline -j 4 -p aether-gpui
cargo fmt --all -- --check
python3 -B scripts/check-docs.py
```

## 隐藏内屏的 36 项检查

| 独立进程 | 检查数 | 主要结果 |
| --- | --- | --- |
| skins | 7 | 安装不抢占；默认外部副本、简约、暮岚保留标签/目录/勾选；浅深色角色；900 × 600；每皮肤标签方向；后台任务继续并完成 |
| skins-reload | 1 | 重启恢复暮岚，禁用/再启用/卸载不抢占并回默认 |
| list-tree | 10 | 原生目录树交互回归 |
| dual-pane | 12 | 双栏与浏览身份回归 |
| active-tasks | 6 | 任务面板、取消与恢复回归 |

第三方改稿在宿主编译完成后生成，使用 `new.independent`：侧栏移到标签之前，导航改为绿色，替换 SVG，改变侧栏宽度、行圆角和详情内缩。导入后读取实际样式，核对原生截图，期间未重编译宿主。后台任务使用原 Services 提交路径，在切换期间保持 Running，释放后到 Succeeded；没有额外文件写入。

10 张原生图含默认、外部默认副本、简约、暮岚、第三方改稿，三套浅深色、窄窗与选择器。包、原图、辅助功能快照和五份原始报告保存在 `target/plugin-samples/skins/`。独立数据目录和报告先保留；本次临时运行时副本清理后不影响这些证据。

覆盖窗口内直接事件派发；系统文件选择器、原生输入法候选窗、VoiceOver 语音与 Windows 桌面不在本轮范围。Confidence：B，边界内证据完整。

## 架构与复杂度核对

架构对齐通过：`skinPlugins` 保持唯一持久 owner，`Appearance` 只派生外观；文件、任务与标签身份仍由既有 owner 管理。旧的分散方向读取和工作区布局分支已改为共享消费入口。没有按第三方 ID 分派的产品渲染函数，也没有新增权限。

新增消费层、选择器和原生场景各不足 300 行。既有大文件 `app.rs`、`runner.rs`、`search_catalog.rs` 分别净增 24、3、3 行；`files/list.rs` 从 778 到 802 行，增加的 24 行只处理选区形态与文件名字重，仍属于原行 renderer。复杂度增加集中在声明式适配层，未引入第二套文件交互；对现有列表 renderer 保持观察，本轮不另建状态或拆分业务 owner。

</spec-entry>
