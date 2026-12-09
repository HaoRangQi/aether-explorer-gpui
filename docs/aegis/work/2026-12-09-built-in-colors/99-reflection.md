# 基础配色新增白黑豆芽绿 - Reflection

<spec-entry category="quality" keywords="theme,seeds,monochrome,architecture,complexity" date="2026-12-09" source="crates/aether-gpui/src/theme/mod.rs::palette；crates/aether-gpui/src/theme/seed_tests.rs；/tmp/aether-build40-hue-probe.log">

架构对齐：aligned。SEEDS 与 palette 继续持有基础配色和生成职责，Settings.accentColor 与 mode 仍为唯一持久来源，Material、Component 与 WorkbenchTokens 使用同一绘制方案。无新配置、依赖、迁移或主题插件格式变化。原 20 项及默认薄荷完整保留，旧 seed 的生成路径未改。

修复边界：仅白黑采用 Monochrome 并生成灰阶表面；浅色白色原基础 tone 96 与低层上限 96 重合，现限制为 94；深色黑色 tone 10 的 8-bit 量化会落到下界以下，现最低 12。豆芽绿保留 Content：探针显示深色 PRIMARY 为 #FFFFFF、SECONDARY_CONTAINER 仍是绿色（hue 153.30，chroma 12.19）。原测试将容器与纯白 PRIMARY 的数值色相比较，产生 56.19 度假偏色；改为直接与 seed 比较，继续约束实际选中颜色。

Patch-Shape／Ripple：修改 canonical palette owner，不在消费者补色，不新增 fallback 或并行解析器；预览、实时切换与重启都消费同一路径。修复轨为新无彩 seed 的角色生成及层次；退役轨为测试中的固定色索引、20 色长度和以白色强调色检查色相的假设。旧彩色 Content 分支因兼容要求保留。

复杂度增量：mod.rs 从 768 行增至 804 行，生产部分 381 行，新增 seed_tests.rs 80 行；palette 仍是既有超过 80 行的单一角色生成块。保留本 owner，避免本轮变体选择演变为独立生成系统；建议 monitor，后续增加另一套生成规则时再按完整 palette 职责提取。没有重复 owner、消费者补丁或兼容迁移路径。

ADR 选择 skip：新增可逆的预设与无彩变体，不改变持久合同或模块所有权，不满足难以撤销条件。当前行为说明同步 DESIGN.md，原侧栏主题 ADR 的单来源与统一应用路径仍有效，无需新建 ADR。

验收完成：GPUI 275、5 个真实 Window 场景 28 markers、release／visual、ad-hoc 签名 ZIP 与两次隔离启动通过；build 40 已于 2026-12-09 16:56 沿原 profile 启动 PID 49650，Settings／Registry／Workbench 未变。白黑灰阶端点和豆芽绿 Content 由实际浅深截图确认，未把单元测试通过当作产品交付。Git 保存由本轮收尾。详细命令、退出状态和边界见 [Evidence](90-evidence.md)，信心 B（内部窗口与 macOS 包直接验证，Windows 和外部系统权限依赖按原任务暂缓）。

</spec-entry>
