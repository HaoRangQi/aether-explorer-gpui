# 壁纸独立开关

<spec-entry category="arch" keywords="wallpaper,settings,toggle,compatibility" date="2026-12-07" source="用户最后截图：关闭壁纸功能又不用移除壁纸；crates/aether-core/src/storage/settings_io.rs；crates/aether-gpui/src/views/appearance.rs">

目标：在外观的“壁纸与背景”增加“启用壁纸”开关。关闭保留图片和模糊度，停止普通壁纸及壁纸折射；重新开启恢复。空图片时仍可选择图片，关闭期间修改图片不隐式开启。沿用 MaterialSwitch、Settings CAS、多窗口广播和工作台保存，不新增状态 owner。

架构与技术：Rust／GPUI。Settings 新增布尔 wallpaperEnabled，默认 true，使旧 profile 和旧导入行为保持。load_wallpaper 在关闭时清空运行时 source、递增 generation 丢弃旧完成结果，并沿原 refresh_glass_material 撤销折射缓存。configured_glass 仅在 Wallpaper 来源检查开关，Native 保持原合同。工作台安全字段包含该开关；旧方案缺失时用默认 true。

基线：[玻璃 ADR](../adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)、[设计约定](../../../DESIGN.md)、Settings 默认值合并及共享 setting_switch。原有 enableGradient、enableLiquidGlass、showPreviewPanel 三种开关均沿同一设置保存模式。

兼容与备选：单独的布尔字段完整表达启用状态；不采用清空 URL 或把 URL 移入另一个备份字段，以免图片丢失、AI 撤回及导入导出出现双 owner。保留现有 URL、blur、显式颜色和材质插件启用记录。SQLite schema 无须迁移。Windows 全部验收继续暂缓。

验证计划（TDD Route: strict；ArchitectureReviewRequired: yes）：

1. Settings 先 RED：默认 true、旧 profile 缺字段、关闭后保存／重新打开／导入、错误类型原子拒绝。工作台导出导入检查关闭状态和图片参数。命令：`cargo test -p aether-core --test settings_validation --test workbench_profiles --locked`。
2. 原地加入字段、工作台安全键和设置开关；load_wallpaper 与 configured_glass 只加必要条件。原生仲裁单测覆盖 Wallpaper 关闭和 Native 保持。命令：`cargo test -p aether-gpui --lib --locked`。
3. 真实 Window 点击开关检查普通壁纸像素退回主题色、恢复原图、模糊值保留、折射内存释放、关闭期间切换来源以及独立进程重启。使用隔离 AETHER_GPUI_DATA_DIR、现有 visual-test runner；实看浅深／窄窗截图。继续回归 wallpaper-panel、plugin-materials、appearance-transparency 和操作指南。
4. 同步中英和官方法俄开关文案、操作指南及原玻璃 ADR；执行 `cargo clippy -p aether-gpui --all-targets --features visual-test,ui-profiler --locked -- -D warnings`、`cargo fmt --all -- --check`、`python3 scripts/check-docs.py`。生成 build 32 签名包，在隔离 profile 启动验证后替换用户当前应用，保留设置，中文提交并正常推送 origin/plugins。

复杂度：Settings、app 和玻璃仲裁仍在原 owner 接线，不新增 loader、cache、adapter 或派生持久状态。新增测试放在现有 Settings／Workbench 与壁纸 runner；开关专项旅程独立成 runner 文件，避免扩大已有长主场景。退役“关闭只能移除壁纸”的入口限制；移除仍明确清空图片，语义不变。

</spec-entry>
