<spec-entry category="coding" keywords="theme,seeds,monochrome,compatibility" date="2026-12-09" source="user:前三项白色、黑色、豆芽绿，原有顺延保留，最新代码重启；crates/aether-gpui/src/theme/mod.rs；DESIGN.md:16">

# 基础配色前三项

目标：主题配色前置白色 `#FFFFFF`、黑色 `#000000`、豆芽绿 `#C7EDCC`，原 20 项名称、颜色和相对顺序保留。使用现有 accentColor 选择／保存／重启路径，浅深模式独立，不修改用户当前选择。

架构与技术：Rust／GPUI；`theme::SEEDS` 持有名称和颜色，`palette` 统一生成预览与工作台角色。仅白黑使用既有 Material Monochrome 变体及无彩表面，其他颜色保留原 Content 算法；无新配置或迁移。基线为 DESIGN、侧栏主题一致性 ADR、theme/plugin.rs、appearance.rs 与 SeedSwatch。

TDD Route strict；ArchitectureReviewRequired yes。新增数据与变体判断留在原主题 owner；新合同测试独立 seed_tests.rs，不拆现有流程。实施后 mod.rs 为 804 行，其中生产代码 381 行，其余为既有单元测试；越过 800 行的信号留在验收反思，当前只增加同一生成职责的有界分支，不以额外拆分扩大本轮范围。更新必要的索引测试、三语言标签与基线说明；原主题插件包和几何保持。

1. RED：`seed_tests.rs` 校验三项顺序和原 20 色完整保留；白黑在浅深模式下表面、文字、选中和强调角色为灰阶；豆芽绿保留绿色且预览与实际设置一致。执行 `cargo test -p aether-gpui --lib --locked theme::seed_tests`，确认失败来自新增项和灰阶合同缺失。
2. GREEN：前置三项；白黑选择 Monochrome，表面 chroma 为 0，深色固定文字按原 tone 转灰阶；白黑浅色基础 tone 最高 94、深色最低 12，保留表面差异和量化余量；旧 seed 代码路径保持。增加中英／法文／俄文标签。执行 `cargo test -p aether-gpui --lib --locked`；原彩色 hue 测试只对有彩 seed 比较来源与选中容器色相，灰阶由新测试覆盖。豆芽绿深色主强调色可按 Content 提亮到纯白，不以白色色相替代种子色相。
3. 真实交互：theme-sidebar 覆盖新三项与原绿色／紫色／橙色／蓝色，核对显示、模式、保存和绘制；md3-settings 遍历 23 项并可点击最后的月白。按颜色寻找原测试目标，避免新增项改变既有测试语义。运行 theme-sidebar、theme-sidebar-reload、md3-settings 与插件主题相关回归，查看新三色浅深及窄窗截图。
4. `cargo clippy -p aether-gpui --all-targets --features visual-test,ui-profiler --locked -- -D warnings`、`cargo fmt --all -- --check`，release／visual 构建，build 40 候选签名、隔离启动和 ZIP 校验。沿用户原 profile 重启并对比 Settings／Registry／Workbench，记录证据，精确提交正常推送。

风险与退役：白黑不应继承彩色最小 chroma；选中圆点保持原自适应勾选对比。退役测试中的固定第 20 项和旧色索引假设；旧默认薄荷及全部配色不退役。原 build 39 作为恢复包，Windows 和外部系统权限验收沿原范围暂缓。

</spec-entry>
