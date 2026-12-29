# 原版与岚：结构皮肤、颜色主题

<spec-entry category="arch" keywords="skins,shell,theme,layout" date="2026-12-29" source="用户：先做出来看看吧；4921b0c；crates/aether-core/src/skin_plugins.rs；crates/aether-gpui/src/views/mod.rs">

## 目标与边界

皮肤改变完整界面骨架，主题只改变颜色。产品交付原版与岚两套，岚以用户提供的山景深紫左栏设计为准。使用 Rust、GPUI Kit 与现有 Core 文件扫描和 Store；不增加渲染框架或第二套文件业务状态。

基线：`PRODUCT.md`、`DESIGN.md`、`docs/plugins/skin-plugins.md`、当前皮肤协议与标签／工具栏／详情组件。旧包没有结构字段时继续使用原版；不拒绝历史第三方 ID。停发简约样包，不删除用户已安装数据。选择颜色主题后跨皮肤保持颜色偏好，可明确恢复皮肤默认配色。

## 实施与验收

1. 协议与颜色：新增有默认值的 `layout.shell`（`classic`／`sidebar`）与注册表 `followTheme`。先在 `crates/aether-core/tests/skin_surfaces.rs` 加反例，运行 `cargo test -p aether-core --test skin_surfaces`；再实现协议。Appearance 测试先证明显式主题不再被皮肤覆盖、侧栏骨架固定竖标签而原版偏好不变，然后修复派生与设置入口。
2. 结构：`views/shell.rs` 只拥有 Shell 组合；原版保留既有布局，岚左栏贯穿全高，右侧独立两行工具区。继续使用原文件／详情组件和统一 root 事件。标签准备、窗口拖动保留原 owner。结构主路径由 `ui_test/runner/skins.rs` 断言几何和交互。
3. 真实目录树：在 `chrome/sidebar/` 新增导航树的显示／展开状态，复用 Core 的扫描、取消令牌和 FileEntry 身份；后台扫描，折叠丢弃过期结果，可导航、重试与刷新。测试展开、折叠、过期交付、目录过滤。不得在渲染中读文件系统。
4. 交付：岚包更新结构、深色导航、连续详情分栏，原版命名清楚；移除简约样包的产品入口与验收依赖，保留旧包解析兼容测试。缩略图表达两种骨架，更新开发指南、基线与检查点。
5. 验证：Core／GPUI 定向单测、`cargo fmt --all -- --check`、普通与 `visual-test` 构建、定向 Clippy；更新并运行 `scripts/check_plugin_ui.py --skin-directory … --output …`。仅用独立隐藏内屏进程，实际检查浅深色、窄窗、树与标签、主题切换及恢复截图。最后另开独立 profile 给用户看，不驱动或关闭旧预览 PID 89067。仅本地提交，不推送、不发布；Windows 暂缓。

## 复杂度、风险与退役

TDD Route：strict；先见到反例失败，再实现对应行为。已有三种相邻模式：Core 注册表兼容默认值、GPUI Appearance 派生、tabs/sidebar/toolbar 的共享组件组合。

Pre-Edit Complexity Check：`views/mod.rs` 保留事件 owner，仅替换布局尾部；`app.rs` 只接入主题偏好 helper；接近 800 行的 toolbar 不承载新组合，使用子模块；新 Shell 和目录树分开拥有组合与导航展示状态。无通用自由布局引擎，无按皮肤 ID 分派。

Plan Pressure Test：协议生产与消费、偏好重启、布局和真实操作均有相应验收；扫描与文件身份继续使用 Core，皮肤不接管文件行为。保留 classic 分支是产品原版能力，非临时 fallback。退役旧的三套样包交付口径、固定全宽顶栏假设和皮肤永久锁色路径；历史证据保留并明确属于旧合同。

完成时补 ADR／基线同步与复杂度差异记录。实际风险以定向测试与截图结果更新，不用旧合同通过记录替代新结构验收。

</spec-entry>
