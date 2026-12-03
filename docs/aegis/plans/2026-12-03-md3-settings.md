# MD3 设置页：主题效果、连续分组与页面动效

## 目标与依据

先把外观与文件行为做成完整的 Pixel / Material 3 设置样例：背景、形状、排版、配色和动效共同表达层级。用户已授权把其他会话的完成成果合入设计分支，再继续实施 UI 优化。

- 基线：`DESIGN.md`、[设置行为约定](../adr/implemented/feature/2026-11-29-category-settings.md)、[Astra 重评](../../research/2026-12-03-ui-demo-astra-review.md)、[动效补充](../../research/2026-12-03-ui-demo-motion-addendum.md)。
- 合并：`50dfe47` 设计文档与 `4cb9eb3` 功能交付已经合入 `a0d4b01`。源码与功能分支一致，正式文档检查通过。
- 架构：`Explorer` 与现有设置保存链继续拥有数据；页面局部状态只拥有披露和动效。复用 Material 的 `TokenTransitionState`，不增加计时任务或配置副本。
- 技术：Rust / GPUI / gpui-kit 0.11.0 / 项目内 Material 组件。只复用一套 scratch `gpui-build`，不更新正常安装包。
- 兼容：薄荷 seed、炭灰、20 个 seed、15 项自定义覆盖、输入 Enter 保存、即时开关、系统选择与确认流程、窗口和双栏行为均保留。
- 验证：真实隔离原生窗口检查浅深色 × 两种尺寸、改选与保存、连续切换、键盘、Reduce Motion，检查最终像素和中间动效样本；回归工作区与受影响消费者。

## 范围与分工

| 负责人 | 文件 | 完成条件 |
| --- | --- | --- |
| root | `views/settings.rs`、`settings/presentation.rs`、新增 `settings/files.rs` 与 `settings/motion.rs` | 稳定分类导航，清楚标题与画布，文件行为连续设置组，可打断的页面过渡 |
| appearance_md3 | `settings/appearance.rs`、新增 `settings/theme_preview.rs`、`settings/catalogs.rs` 配色局部 | 实际主题和当前文件预览先行；保留所有选择与输入；材质细节后置 |
| settings_native | `ui_test/runner/md3_settings.rs`、注册与测试样本容器 | 真实交互、几何和动效观察，结果按实际状态断言 |
| root | 文档、唯一构建、原生运行、视觉判断和最终集成 | 有实际浅深色截图与通过证据，未通过项继续修正 |

架构复核需要：是。中等跨模块 UI 变化，未新增持久化或业务 owner。TDD 路径：light；行为由原生场景先定义并覆盖，纯布局不编写重复实现的测试。公共保存/文件行为保留既有回归。

## 计划压力检查

- 现有设置模块约 500 行，文件行为从根 render 提取至 `files.rs`，页面动效由小模块持有，避免继续扩大分支函数。
- 背景保持已有语义角色；普通设置采用连续行与首尾轮廓，外观预览承担更强视觉分量。其他设置的原 helper 保持兼容。
- 只渲染当前分类；切换立即响应，不保留两份可交互表单。动画运行时改选复用当前进度，静止后换页重新入场。
- 页面位置使用空间 token、透明度使用 effects token；Reduce Motion 位置立即就位。调度与曲线仍由 Material/GPUI 控制。
- 不把缺少低负载性能验收当成本轮 UI 阻塞，不进行性能根因诊断；不以本轮截图宣称全局性能完成。

## 执行步骤

1. 核对双方工作树干净，合并功能分支；用 `git diff --exit-code feat/remaining-delivery-20261203 HEAD -- crates Cargo.toml Cargo.lock vendor` 与 `python3 scripts/check-docs.py` 检查合并。
2. 原生测试 owner 先建立 `md3-settings` 的交互与观察契约；布局 owner 分别完成外观和文件行为；root 接入页面动效与导航。
3. 统一使用 `CARGO_TARGET_DIR=/Users/macos/Library/Application Support/orca/chat-scratch/7bc691934c8e355e8b92badf024b177c/gpui-build`，`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2`。
4. 构建：`cargo +1.99.1 build --locked --offline -p aether-gpui --features visual-test`。验收进程设置独立 `AETHER_GPUI_DATA_DIR`、`AETHER_UI_SCENARIO=md3-settings`、`AETHER_UI_POLISH_CAPTURE_DIR`，调用二进制 `--ui-smoke <report.json>`。
5. 查看两页浅深色、900×600 与 1200×800 实际渲染，修复溢出、层级与可读性；读取初帧、连续切换和 Reduce Motion 样本。
6. 运行 `cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/visual-test`、`cargo +1.99.1 clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`、默认 feature check、fmt 与文档检查。原生复用 `category-settings`、`polish` 和 `dual-pane` 检查受影响消费者。
7. 同步 `DESIGN.md`、当前状态与证据；记录完成范围和其余视觉轮次。保留隔离候选及可复验入口，不重复生成产品包或构建缓存。

## 风险与退回路径

- 页面动画不能让按键命中旧分类；原生快速改选和即时操作验证最后选择及保存。
- 预览只读取当前已加载文件和现有主题，不做文件 I/O，不改变实际选区。空目录展示空态。
- 高级配色/终端/导入导出不能因整理视觉而消失；原有入口与保存语义逐项保留。
- 合并前两个提交仍是恢复锚点。UI 改动独立于已合入功能；只撤销本轮 UI 提交即可回到功能基线。
- 不引入旧/新设置双实现；移走的文件行为分支从原位置删除，保存与动作继续共用原 owner。

## 本轮完成结果

2026-12-03：合并 `a0d4b01` 后，外观、文件行为、共用导航与页面过渡已实施。8 张浅深宽窄基础图及高级配色、保存结果、空态和动效中间帧已实际检查；专项 9 项与原有分类设置 8 项、界面消费者 19 项、双栏 10 项，共 46 项原生检查通过。工作区 276 项通过、2 项既有忽略；最终构建、全 feature Clippy、默认 feature check、fmt、文档检查及其 12 项测试通过。

独立审查指出的按钮样式覆盖与配色库验收缺口已修正。后续原生失败分别来自空目录等待条件、缓存探针重采样、仅发送 KeyDown 和缺少辅助功能环境变量，按真实输入／渲染契约修正后通过，未删减原断言。样本、完整命令、维护边界与诊断轮次见[验收证据](../../evidence/md3-settings.md)。

本轮源码和隔离原生候选已完成，正常安装包未更新。工作台工具栏、文件网格、预览面板与其余设置内容仍属后续视觉轮次；性能残余验收由原任务继续负责。
