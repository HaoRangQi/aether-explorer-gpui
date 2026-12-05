<spec-entry category="quality" keywords="liquid-glass,visual,native-capture,accessibility" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md:T09;docs/evidence/liquid-glass.md:T06;crates/aether-gpui/src/ui_test/runner/liquid_glass_product.rs">

# T09 视觉与输入验收交接

前置：T08 的实现、规格和独立质量审查通过并提交。当前文件是验收输入，不能作为 T09 已执行的证据。完整任务与矩阵以主方案 T09 为准；不以本文件缩减要求。

## 先判定实际折射，再扩充截图

T06 已实看 Sidebar、Toolbar 的网格位移，ActiveTab 浅色图接近不透明 selected 底。曾有对比度扫描候选取 alpha=1 的实际记录。T09 必须逐 slot 保存实际 grade、tint、最终 alpha、最终前景最小对比度和 geometry key，并对照 range=0/60/100 的真实图像。存在 Visible cohort 只能证明接线，不能证明每个表面都能看出液态玻璃。

若可读性候选将目标表面变成实色，先在 `theme/glass.rs` 唯一材质 owner 内调整受控 tint，再验证 4.5 与实际折射。保留文字、图标与用户颜色覆盖，不能修改默认 transparency=100、放宽对比度、扩大前景域排除条件或换成另一份背景。最终 alpha=1 时按实色记录，不声称透明折射。

默认 fixture 使用应用自己的斜线、细网格和彩块 PNG，range=60、transparency=20。主图覆盖 900×600 与 1440×900、light/dark；当前只有 M1 Pro/macOS 27.0.1/2×，1×、最低 OS、Intel 和多 GPU 仍无设备证据。

## Scene 与系统合成各自证明什么

- `scene-*` 是 GPUI `render_to_image`：检查壁纸坐标、中心/rim、色散、AA、前景和正文布局。
- `os-native-*` 必须是系统合成截图：隔离真实 Explorer、可辨识标题、source/theme/opacity/OS，以及未裁改的原始图。2026-12-05 `CGPreflightScreenCaptureAccess()` 已返回 true，但仍要实际捕获并查看。
- 已有 `tabs::ns_view` → `window_drag::view_geometry` 可得精确 window_number。在场景退出前后台执行 `/usr/sbin/screencapture -x -o -l <window_number> <path>` 并 await；runner 返回即 quit。仅截测试窗，不以桌面截图作为产品输入。必要的彩块背景窗由测试应用自己拥有。
- 必须从 T07 实际 WindowEffects 单 owner 的快照核对 effect/contentView/firstResponder、same-parent z-order、最终 opaque/background；类存在或 attached 不能替代视觉。权限/可交互宿主确实不可用时保留人工门槛，并继续独立矩阵。

## 输入、偏好与回退

按主方案矩阵执行开关、来源、range/opacity、移除/重选/坏 PNG、晚回、主题/覆盖/导入、缩放、侧栏、tab 转移、路径、菜单、三种视图、双栏和原生 preview。默认 off 对照原基线布局与颜色，无新 lens job。记录每个状态的 requested/effective/reason，不能将 Loading 写成已生效。

系统 Reduce Transparency / Increase Contrast 用注入 policy 覆盖，然后在宿主真实设置切换并还原此前值；Reduce Motion 保留输入和几何更新。禁止用 defaults 永久改系统偏好。操作系统 GUI 前先交接唯一控制权，使用精确测试 PID/window；不触碰日常 PID 15525。硬件输入与 IME 候选交互必须有对应实测，不沿用 T02 的 GPUI 中文文本派发冒充。

生命周期、原生事件和系统截图等待使用真实 `on_next_frame`；普通 runner 的 draw/key/text/wait 含 `simulate_next_frame`。AppKit `window_drag::testing::post_pointer` 使用本窗口的真实 NSEvent；记录输入方法和证据边界。

## 交付边界

工作区、分支、唯一 target 与隔离 profile 继续沿用当前检查点。施工 owner 独占源码/Cargo/隔离 GUI，父代理维护整合 docs；你不是唯一协作者，不得回滚其他改动。仅在 T08 通过后接手；每个失败先定位修复，不用增加截图掩盖。

交付实际 JSON/原始图片/命令退出码、逐 slot 视觉结论与未测组合。父代理直接查看图片、核对原始结果，完成规格和独立质量审查后才进入 T10。

</spec-entry>
