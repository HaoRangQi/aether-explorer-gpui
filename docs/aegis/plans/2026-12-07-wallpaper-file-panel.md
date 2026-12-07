# 文件区壁纸连续显示

<spec-entry category="debug" keywords="wallpaper,panel,opacity,glass" date="2026-12-07" source="用户文件区壁纸截图；crates/aether-gpui/src/views/appearance.rs:350；crates/aether-gpui/src/views/glass/integration.rs:507">

目标：选壁纸后，普通文件区直接显示与侧栏连续的背景；开启壁纸玻璃时，未单独设置颜色的面板跟随表面不透明度。最新截图对应 enableLiquidGlass=false、transparency=100、colorPanelBg=null，壁纸源已正常加载。

架构与技术：Rust／GPUI 的 Explorer::panel_background 已拥有有效面板颜色。修正它的运行时解析，再让现有 GlassState 的 Palette 与中部槽几何消费同一颜色。Settings 不保存派生 alpha，不新增图片层、玻璃槽、调度器或持久字段。

基线：[玻璃 ADR](../adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)、[透明度计划](2026-12-05-appearance-transparency.md)、[DESIGN](../../../DESIGN.md)。当前阶段从研究推进到用户要求的实际修复。

兼容：无壁纸、原生玻璃、图像失败和辅助功能的实体表面保持；手动 #RRGGBB／#RRGGBBAA 始终优先。普通壁纸只撤下默认面板遮挡，既有根图 18% 混色和 2048 缓存不改。壁纸玻璃采用现有全局 0–100 不透明度，100 仍明确表示不透明。主题切换不写入新的颜色覆盖。

修复路径：

1. 在 `ui_test/runner/wallpaper_panel.rs` 添加真实窗口场景 `wallpaper-panel`，生成有左右色差的壁纸。用文件区空白处像素差验证默认壁纸可见，在生产修复前运行并保留失败报告。覆盖浅深、列表／网格／Miller、显式实色与半透明、移除壁纸及辅助功能；使用原隔离 profile runner。
2. `views/appearance.rs::panel_background` 在透明效果允许且有已加载壁纸时解析默认 alpha：普通模式 0；壁纸玻璃采用 surface_opacity；显式颜色和原生模式保持。`views/glass/integration.rs` 的 Palette 和 probe 读取该有效色；既有 reading_background 与单次着色逻辑自然跟随。
3. 同一窗口场景检查玻璃中部槽覆盖完整文件面板、0／50／100 的实际着色，以及显式 alpha 不叠加。执行 `cargo test -p aether-gpui --lib --locked`、`cargo clippy -p aether-gpui --all-targets --features visual-test,ui-profiler --locked -- -D warnings`、`cargo fmt --all -- --check`；真实场景加跑 `appearance-transparency`、`liquid-glass-port` 和 `plugin-materials`。
4. 更新应用内中英操作指南、玻璃 ADR／材质指南／DESIGN。法俄语言包未包含这些长指南段落，沿用现有回退，不为此重发插件。默认 features 构建 macOS build 30，签名、包内 helper 定向验证、隔离启动后替换当前窗口；保留用户刚重置后选择的壁纸与插件设置。归档截图和检查，中文提交并正常推送 `origin/plugins`。

复杂度与退役：在现有颜色解析 owner 原地修复。appearance 为 515 行；既有 integration 从 820 增至 822 行，仅接入有效颜色，不为两行接线拆分 owner。退役“文件区默认不透明、降低全局透明度也无效”的规则和指南。系统偏好及失败回退继续有明确用途。

验收：普通壁纸文件区左右像素差大于 8；移除壁纸后回到主题色；显式不透明颜色精确覆盖，显式半透明色及全局玻璃不透明度只消费一次。画面实看确认文件、选中项、文字和控件仍清楚。Windows 与外部 Accessibility 继续独立暂停。

</spec-entry>

<spec-entry category="arch" keywords="wallpaper,blur,tint,glass" date="2026-12-07" source="用户17:13追加：模糊0无底色、随模糊增加底色；crates/aether-gpui/src/views/glass/backdrop.rs">
build 30 已运行后，用户将验收扩展为模糊度驱动底色。继续同一背景链：普通壁纸与玻璃 Backdrop 的图像强度从 blur=0 的 100% 连续降至 blur=100 的 18%，底色由 0% 连续增至 82%，最高值仍保留壁纸轮廓。壁纸玻璃默认表面 alpha 为 globalOpacity × blur/100；显式颜色独立 alpha、自动对比度显式选项与系统辅助功能优先保留。原生玻璃不变。BackdropSpec 新增派生图像强度并参与现有请求/缓存相等判断，不另存设置、加缓存或图层。

补 blur=0 原图像素 RED，检查 0/50/100 单调混色及回零、两种模式与显式覆盖；更新旧 18% 说明和 100% 上限语义。交付推进到 build 31，保留 build 30 的实际运行记录。缓存 2048 与折射 1× 仍独立，不扩展本轮分辨率范围。
</spec-entry>
