# Phase 5 验收证据

<spec-entry category="quality" keywords="skins,shell,theme,verification" date="2026-12-29" source="docs/aegis/plans/2026-12-29-structural-skins.md；crates/aether-gpui/src/ui_test/runner/skins.rs；target/structural-skin-final/skins.json">

## 最新结果：原版与岚的完整结构

岚已使用独立 sidebar Shell：全高品牌／山景／竖标签／真实目录树及底部工具，右侧独立标题、路径工具行、文件与详情分栏。原版维持 classic。主题显式选择后只改变颜色，不改变骨架；原版的标签方向偏好在来回切换后恢复。以下旧合同记录保留为历史，不用于证明这一新版结构。

### 反例与实际修复

- Core 反例覆盖旧包默认 classic、显式 sidebar、未知 Shell 原子拒绝以及 followTheme 跨更新／重启／停用保持；Appearance 反例覆盖主题优先、固定竖标签但不写原版偏好。旧实现失败后修复。
- `target/structural-skin-red/skins.json` 确认旧实现没有全高 sidebar Shell。新实现首次几何检查失败是断言把高度写死为 800，而实际 viewport 为 801；改为对照真实 viewport。
- 实际图中主题覆盖后品牌变黑，修为静态山景上的品牌字与菜单使用作者的前景色，装饰隐藏后跟随主题。浅深模式及主题截图已实际核对。
- `target/structural-skin-status-red/skins.json` 复现 900 × 600 时选区动作超出文件区，暂存动作右沿为 678.5 dp。状态栏改按窗口、侧栏和详情的有效宽度选择短摘要、带提示的图标操作及任务数量；数量和操作的几何检查、真实复制目标弹窗及取消均通过。

### 检查结果与命令

| 检查 | 结果 |
| --- | --- |
| Core lib、skin_surfaces、settings_validation、official_plugins | 55 通过 |
| GPUI 的 skin、sidebar、tabs、tab_groups、app | 29 通过，含真实扫描、目录身份与取消代际 |
| Python 插件 UI 门禁 | 13 通过 |
| Core／GPUI all-targets Clippy，visual-test | 通过，`-D warnings` |
| 普通与 visual-test 构建 | 均通过 |
| 格式、diff 与文档门禁 | `cargo fmt --all -- --check`、`git diff --cached --check`、`scripts/check-docs.py` 均通过 |
| 隐藏内屏 skins／skins-reload | 12 ＋ 1 项通过，均明确未激活原生桌面窗口 |

```sh
cargo test --locked --offline -j 4 -p aether-core --lib --test skin_surfaces --test settings_validation --test official_plugins
cargo test --locked --offline -j 4 -p aether-gpui --lib --features visual-test -- views::skin views::chrome::sidebar views::tabs state::tab_groups app::
python3 -B -m unittest scripts/test_check_plugin_ui.py
python3 -B scripts/check_plugin_ui.py --skin-directory target/structural-skin-samples --output target/structural-skin-final
cargo clippy --locked --offline -j 4 -p aether-core -p aether-gpui --all-targets --features aether-gpui/visual-test -- -D warnings
cargo build --locked --offline -j 4 -p aether-gpui
```

两个原始 GUI 报告及 10 张图位于 `target/structural-skin-final/`。已实际检查最终岚浅色、深色、900 × 600 和主题覆盖图；目录树、选择器及第三方图在此前同结构候选中检查。关键交互另覆盖更多中的原任务面板、列表／网格切换、真实搜索和清除、侧栏新建标签及关闭返回。外部 clone、独立 ID 改稿、重启及停用回退仍走真实安装链。

### 预览交付与边界

2026-12-29 新独立预览为 `/private/var/folders/ms/jmdzxw6d0jxg51dmkxf84wgw0000gn/T/aether-lan-preview-o1nfh68w/Aether 岚结构预览.app`，独立 profile 只安装岚，候选为内置原版与岚。复制本次已验证的 visual-test 构建，不传 `--ui-smoke`。PID 17542、窗口 1710，内屏 1200 × 801；Cua Driver 已确认精确窗口在前、无遮挡，实际截图已核对。旧 PID 89067 保留，未用于自动操作。

自动验收只使用独立隐藏内屏；用户预览是另开的可见实例。目录树通过读取及手动刷新更新，未增加实时 watcher。系统文件选择器、VoiceOver 语音、真实输入法候选窗与 Windows 实机仍未覆盖。Confidence：B。未新增平台依赖或文件权限。

### 架构、复杂度与退役闭环

架构对齐：Core 注册表持有协议与颜色优先级，Appearance 派生外观，Shell 只组合。Explorer／Tab、Core、AppServices 继续分别拥有浏览、文件身份和任务。新增目录树只拥有展示快照、展开与取消状态。无生产代码按第三方 ID 分派。ADR 已记录取舍，DESIGN、STATUS、插件指南已同步。

复杂度差异：`app.rs` 1723 → 1734（＋11）；`chrome/toolbar.rs` 798 → 802（＋4），新增逻辑仅为子模块派发，主体未扩大。Shell 157 行、新工具组合 154 行、导航树 407 行及模型 100 行、交互验收子模块不足 80 行。`chrome.rs` 243 → 298（＋55）；新增响应式状态栏和既有动作适配仍属原 owner。较长 render 块按界面组合保留，未引入布局引擎或业务 owner 副本。净复杂度因真实 Shell 与导航树增加，有明确产品原因；建议 monitor 新树与既有 toolbar，当前不再拆分状态机。

退役：删除旧主视图内重复布局，交给 Shell；停止交付简约样包并移为旧协议测试夹具；退役皮肤永久压过用户主题、固定全宽顶栏及全宽状态栏假设。classic 是持续产品能力；旧 JSON 省略 Shell 时仍为 classic，旧 stack／navigation 仅在 classic 中使用，保留至协议版本明确迁移。全仓已核对无失效的 simple.json 产品路径。

</spec-entry>

## 历史：首轮有限导航与样式合同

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
