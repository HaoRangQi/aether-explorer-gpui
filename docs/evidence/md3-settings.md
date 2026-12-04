# 首轮 MD3 设置页：外观与文件行为

2026-12-03，`design/ui-demo-review-20261202`。功能交付 `4cb9eb3` 与设计文档 `50dfe47` 已合入 `a0d4b01`，包含最近关闭标签、第四模式双栏、多个持久暂存区和 macOS 系统分享。本轮在该基线上实施设置页优化，正常安装包和日常 profile 保持原状。

后续[设置控件修订](settings-controls.md)已用滑块、拾色器和选择器替换普通页面手填项，并再次验收背景层次、动效与保存链。本文保留首轮候选的截图、输入方式和验证数据。

## 已落地的背景、层次与动效

外观页以当前配色和真实文件预览为首屏重点，模式控制紧随其后；20 个 seed 保持直接可选，更多配色和 15 项高级颜色分别展开。预览只读取活动 Pane 已加载的最多 3 个条目与真实选区，不触发额外文件 I/O。空目录显示明确空态，返回有文件目录后恢复显示实际文件。

浅色使用连续的浅底和淡色分组，深色使用炭灰之间的明度差，薄荷集中表达选中与操作。普通设置的组标题移到表面外，文件行为使用 24dp 外轮廓、2dp 行间隔的连续行；32dp 页标题、15dp 开关文字与 13dp 辅助文字拉开阅读层级。Enter 保存提示移到相关输入旁，材质和壁纸置于常用设置之后。

分类切换共用 Material 的空间和效果 token，只挂载当前分类。静止后从 12dp 位移和透明状态入场，连续改选沿用当时进度；Reduce Motion 将空间位置直接就位，透明度保持有界。未增加计时任务、持久化字段或配置副本。

本轮包含两页的完整样例及所有分类共用的导航与过渡。工作台工具栏、文件网格、预览面板和其余设置页的内容重排仍属后续轮次；玻璃风格探索后置。性能低负载验收继续由原性能任务负责。

## 实际画面检查

原生窗口覆盖浅色／深色 × 900×600／1200×800，两页共 8 张基础图。实际检查确认：预览与模式按钮在窄窗口完整可见，长文件名省略后仍保留类型；宽窗口可直接看到 20 个 seed 与自定义色输入；连续设置行的间隔、开关与文字对齐稳定。下方内容按正常滚动延续，无横向溢出。

高级颜色、已保存配色、空态及切页中间帧另外取样。截图按 Retina 2× 像素保存，窗口尺寸以 dp 表示。

| 查看内容 | 实际截图 |
| --- | --- |
| 外观页完整首屏 | [浅色 1200×800](md3-settings-captures/md3-light-appearance-1200.png)、[深色 1200×800](md3-settings-captures/md3-dark-appearance-1200.png) |
| 文件行为连续分组 | [浅色 1200×800](md3-settings-captures/md3-light-files-1200.png)、[深色 900×600](md3-settings-captures/md3-dark-files-900.png) |
| 深层设置操作组 | [15 项高级颜色](md3-settings-captures/md3-advanced-colors.png)、[更多配色与保存结果](md3-settings-captures/md3-saved-palette.png) |
| 内容与过渡状态 | [空目录](md3-settings-captures/md3-settings-empty-preview.png)、[切页中间帧](md3-settings-captures/md3-settings-in-flight.png) |

基础图、空态与中间帧来自 `native-3`，两张深层设置图来自 `native-4`；两轮产品源码相同，后者只修正测试输入和取景。每张保留图均已实际查看。

最终[动效样本](md3-settings-motion.json)按 `[分类、位移 dp、透明度、是否运行]` 保存，来自 `native-4`：

| 时点 | 分类 | 位移 | 透明度 | 运行中 |
| --- | --- | --- | --- | --- |
| 首次切入 | 文件行为 | 12.000 dp | 0.000 | 是 |
| 动画中改选 | 外观 | 9.212 dp | 0.522 | 是 |
| 最后一次切页完成 | 文件行为 | 0.000 dp | 1.000 | 否 |
| Reduce Motion 切入 | 外观 | 0.000 dp | 0.000 | 是，仅效果 |
| Reduce Motion 完成 | 外观 | 0.000 dp | 1.000 | 否 |

连续改选没有回到初始位移或透明度，最终分类与应用状态一致。中间采样阶段不做同步截图 I/O；截图在改选采样之后获取。数值用于确认行为，不是低负载帧率或延迟结论。

## 验证结果

| 检查 | 结果与依据 |
| --- | --- |
| 工作区测试 | 34 套，276 通过、0 失败、2 项既有忽略；`workspace-tests.log`。本轮启用 `visual-test`，未启用 `ui-profiler`，与旧 279 项记录的 feature 集不同。 |
| MD3 设置专项 | [9 项全部通过](md3-settings-native.json)：浅深宽窄、连续换色、Enter／草稿、配色库保存应用删除、颜色覆盖、空态、动效／Reduce Motion、鼠标／Space、返回文件与第四双栏入口。 |
| 分类设置回归 | [8 项全部通过](md3-settings-category-regression.json)，包含类型筛选、流式投影、窄侧栏键盘与原设置导航。 |
| 双栏回归 | [10 项全部通过](md3-settings-dual-pane.json)，包含独立选区／搜索／历史／滚动、复制移动确认和关闭恢复。 |
| 界面消费者回归 | [19 项全部通过](md3-settings-polish.json)，包含快捷键、对话框、侧栏动效、滚动条、预览操作的辅助功能名称、Miller 拖宽与磁盘摘要入口。 |
| 编译与静态检查 | 最终 `visual-test` 构建、全工作区／all-targets／all-features Clippy（警告作错误）、默认 feature 的 all-targets check 均退出 0。对应本机 `build-4.log`、`clippy.log`、`default-check.log`。 |
| 格式与文档 | `cargo fmt --all -- --check`、暂存差异检查、正式 `check-docs.py` 均退出 0；文档检查器 12 项测试通过。新增报告及图片已显式暂存并登记 manifest。 |

四组原生场景共 46 项通过。输入通过隔离窗口的 GPUI 事件派发，Space 使用完整 KeyDown/KeyUp。所有通过报告均已核对 `passed: true`、`error: null` 和完整检查清单；相关进程退出码为 0。

首轮两页的功能与视觉验收完成，可信度为 B：直接渲染、交互和相邻消费者均有证据，范围是本机隔离 profile。硬件输入、低负载性能以及后续 UI 轮次保持各自验收边界。当前记录不改变正常安装包的交付状态。

## 验收中发现并修正的问题

1. 主题色按钮的固定背景与圆角覆盖了组件自身选择／按压状态。移除覆盖，改用组件的 `toggle`、`selected`、`tone` 和 `shape`，保留其动效。
2. 空目录场景使用共享 `go()` 等待非空投影，导致目录已加载后仍超时。该场景改用真实路径输入，并等待目标路径和 `Ready`，保留空态及旧行消失断言。
3. 清空测试探针后仅调用绘制，缓存可能不重新执行 probe。重新采样前通知视图更新，保留可见几何与卸载断言。
4. `runner::key` 只派发 KeyDown；Switch 的键盘点击在 KeyUp 完成，导致 Space 验收失败。专项改用 `window.press("space")` 派发完整按键，并检查鼠标点击及保存后焦点仍在开关。产品保存和键盘逻辑保持不变。
5. 第一轮 `polish` 已完成 12 项后提示缺少 `GPUI_A11Y_ACTIVE=1`。后续回归显式开启该环境变量，不将这轮记录为通过。

所有诊断轮次留在本机 scratch 中；最终入库报告见“验证结果”。

## 架构与维护

`Explorer`、现有输入实体和保存链继续持有设置；活动 Pane 持有文件与选区。新增 `files.rs` 仅承接移出的文件行为视图，`theme_preview.rs` 负责只读预览，`motion.rs` 持有窗口局部动画状态。旧的内嵌文件行为分支已删除，没有新旧表单双轨或兼容 fallback。

本轮没有产品文件新跨过 800 行。最大触及文件 `catalogs.rs` 从 854 行增至 861 行，仅添加 4 类测试探针；设置根模块从 581 行降至 493 行。外观文件从 469 行增至 587 行，新增预览、折叠配色库与模式呈现；约 180 行的声明式外观组装仍按展示职责归属同一模块。新预览为 200 行、文件行为为 120 行、动效为 73 行。最大触及函数仍是约 388 行的 `render_settings`，本轮已移出文件行为分支，其余分类继续使用既有 owner。新增维护量主要来自有独立职责的视图和原生验收，状态所有权保持稳定；后续整理剩余分类时继续缩小根渲染函数，扩展配色库时再提取既有 `catalogs.rs`。

`DESIGN.md` 与现有[设置 ADR](../aegis/adr/implemented/feature/2026-11-29-category-settings.md)已同步布局、动效和活动 Pane 预览边界。复用同一 ADR，未创建重复的设置 owner。实施步骤见[计划](../aegis/plans/2026-12-03-md3-settings.md)。

## 本机复验入口

本轮共用 scratch 根目录：`/Users/macos/Library/Application Support/orca/chat-scratch/7bc691934c8e355e8b92badf024b177c/`。原始日志、AX、隔离 profile 与未选用截图位于其 `md3-settings-20261203/`；唯一 Cargo target 为 `gpui-build/`。未修改或删除旧 provider transcript。

构建环境为 `CARGO_TARGET_DIR=<scratch>/gpui-build`、`CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`、`CARGO_BUILD_JOBS=2`。构建与原生运行串行。

```sh
cargo +1.99.1 build --locked --offline -p aether-gpui --features visual-test
cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/visual-test
cargo +1.99.1 clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo +1.99.1 check --workspace --all-targets --locked --offline
cargo fmt --all -- --check
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
git diff --check
```

原生运行设置 `GPUI_A11Y_ACTIVE=1`、独立 `AETHER_GPUI_DATA_DIR`、`AETHER_UI_SCENARIO=md3-settings` 与 `AETHER_UI_POLISH_CAPTURE_DIR`，调用 `<scratch>/gpui-build/debug/aether-gpui --ui-smoke <report.json>`。回归分别将场景设为 `category-settings`、`polish`、`dual-pane`，每个场景使用自己的 profile 和报告目录。退出码不足以证明原生通过，须读取报告中的 `passed`、`completed` 和 `error`。
