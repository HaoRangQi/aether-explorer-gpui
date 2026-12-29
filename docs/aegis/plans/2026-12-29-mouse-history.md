# 鼠标侧键使用标准路径历史

<spec-entry category="coding" keywords="mouse,navigation,history,dual-pane" date="2026-12-29" source="用户澄清：简单的前一个和后一个路径，与关闭无关；crates/aether-gpui/src/app.rs:1029；crates/aether-gpui/src/views/mod.rs:164">

## 目标与已有 owner

后退／前进侧键与顶部箭头、Back／Forward action 使用同一份当前标签、当前分栏的访问历史。A → B → C 后退到 B，前进回 C；后退后访问 D，清除原来的前进分支。边界无操作。关闭／恢复标签不参与侧键语义。原版与暮岚一致。

基线：DESIGN.md 的共享 root 输入与单一浏览 owner；views/shortcuts.rs 的 navigation_shortcuts_allowed；app.rs 的 navigate_history；ui_test/runner/dual_pane.rs 的每栏独立历史。已核对 Back／Forward action、标签按钮的 action 派发、runner 的分帧指针事件三类模式。macOS GPUI 已把按钮 3／4 映射为 Navigate(Back／Forward)，不改依赖或平台层。

范围：仅本地实现、提交与独立隐藏内屏验收；不修改用户正在使用的预览／profile，不推送发布，Windows 实机继续暂缓。ArchitectureReviewRequired：yes；TDD Route：strict。

## 实施顺序

1. 增加独立 ui_test/runner/mouse_history.rs 场景，在 runner.rs 注册并列入已核对的 hidden_dispatch。分帧派发侧键 down／up，覆盖两套皮肤、一次一步、两端边界、新导航截断 forward、标签和双栏隔离，以及路径编辑、搜索、对话框／工作台的输入边界。先构建 visual-test 并运行，确认当前应用未消费侧键导致回退失败。
2. 在 views/mod.rs 的统一 root 捕获两种 Navigate 按下事件，派发既有 Back／Forward action，沿用其导航门禁；抬起不再导航。不添加历史、恢复标签逻辑或持久字段。
3. 同一原生场景转绿，运行相关 dual-pane 与 skins 回归、普通构建、Clippy、格式／文档检查；生成包含所有修复的新独立预览，核对实际渲染后交给用户。将可重现命令和证据追加本计划。

## 复杂度与退役

Pre-Edit Complexity：views/mod.rs 442 行，root 渲染已有较长 action 组合；只在输入 owner 添加一个按按钮分派的短适配器，不搬动状态。runner.rs 超过 800 行，仅加模块／场景注册；所有新测试放在独立文件。Owner fit：正确；不重建导航 owner。

Plan Pressure Test：标准历史合同明确；访问记录、截断和每栏隔离全部复用现有实现；以真实事件消费验证，不用直接调用 navigate_history 冒充侧键。files.rs:154 的现有 capture_any_mouse_down 会按指针位置激活分栏，因此侧键必须在统一 root 的 capture 阶段截住，避免先把当前栏换成悬停栏；同时保留编辑焦点和导航门禁。不修改普通左／右／中键的行为。

Retirement：没有已实现的“前进恢复关闭标签”分支需要删除；不引入此分支。保留原箭头、键盘与 Browser 历史 owner；侧键适配器随该输入能力保留，不设额外回退。

## 反例与可重现入口

`python3 -B scripts/check_plugin_ui.py --mouse-history --output target/mouse-history-red`：测试版编译成功；隐藏内屏场景在第一次 Back 后未到达前一路径，6.8 秒失败，completed 为空，报告明确 nativeWindowActivationExercised=false。应用当时未消费 Navigate 事件。新门禁的 Python 反例也先失败：缺失两套皮肤／边界检查时旧脚本误判为通过；加入 8 项检查和 2 张截图要求后，15 项脚本测试通过。

脚本的 `--mouse-history` 可独立重跑上述场景，输出目录必须尚不存在。新输入代码只在 root capture 阶段将 Navigate 转为 Back／Forward，防止下游提前改变焦点或激活分栏。普通鼠标事件立即返回，不改其传播。

## 最终验证与交付

- `python3 -B scripts/check_plugin_ui.py --mouse-history --output target/mouse-history-green`：exit 0；8 项通过，18 秒，双皮肤各有一次一步／边界、新分支／键鼠共享／标签保持、编辑及模态边界、双栏隔离检查。实际查看两张双栏原图，当前栏的高亮与路径一致。
- 同一份 `target/mouse-history-green/MacOS` 二进制调用 check_plugin_ui.smoke 的 dual-pane 场景和 check_plugin_ui.skins：exit 0；dual-pane 12 项、skins 16 项、skins-reload 1 项通过。37 项原生检查全部明确 nativeWindowActivationExercised=false；报告与截图均在 target/mouse-history-green。
- `cargo clippy --offline -p aether-gpui --all-targets --features visual-test -- -D warnings`、`cargo build --offline -p aether-gpui`：exit 0。Python 门禁 15 项、格式、差异空白、文档与 Aegis 结构检查通过。
- 已启动「Aether 暮岚侧键预览.app」，独立 profile，PID 86776、window 2265，内屏 1200 × 801；实际渲染见 target/mouse-history-green/preview.png。定位记录 target/mouse-history-preview.json。旧预览保持运行，Cua 会话已结束；新预览保留供用户查看和用真实鼠标尝试。

覆盖的是 GPUI 真实事件派发与本机原生窗口；硬件侧键、鼠标驱动自定义映射和 Windows 实机未自动测试。置信度 B：macOS 应用内直达和相关回归证据完整，硬件层交给预览实测。

架构对齐：aligned，当前标签／pane 的 Browser 继续唯一拥有访问历史；没有新增历史或标签恢复路径。ADR 动作：skip，现有共享 root／导航 owner 基线仍有效，输入映射用本计划与 usage 记录即可。Retirement Closure：未实现过的关闭恢复语义不落地；原箭头／键盘／历史实现全部保留为共用路径，没有重复 fallback。

Complexity Delta：生产输入增加 11 行单一 capture 适配器，views/mod.rs 为 453 行；不新增状态字段或业务分支。runner.rs 1108 行仅增加模块、场景和白名单注册，新用例独立在 265 行文件中；无新文件跨过 800 行。建议 monitor 原有长 root 组合，不为两个输入映射另建导航层。Goal Closure：satisfied；本地实现、验证和可操作预览完成，未推送或发布。

</spec-entry>
