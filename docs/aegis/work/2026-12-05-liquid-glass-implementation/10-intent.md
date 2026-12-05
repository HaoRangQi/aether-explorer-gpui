# 液态玻璃实际落地

<spec-entry category="arch" keywords="liquid-glass,owners,compatibility" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md;user-request-2026-12-05">

目标是按已有方案 T00 → T11 交付原生系统材质和应用自有壁纸折射。WindowEffects 继续独占 AppKit，VisualAssets/GlassState 独占每窗任务、图像与回收，theme 独占颜色，settings/numeric 独占 slider 注册。默认关闭，原设置、文件动作、文本、字号、布局、点击区、原生预览、广播、输入法与快捷键保持合同。

BaselineReadSetHint：Cargo.toml、Cargo.lock、DESIGN.md、docs/STATUS.md、BASELINE-GOVERNANCE.md、方案首屏列出的 settings/app/appearance/views/theme/numeric/platform/ui_test，以及相邻 settings-finish/review-fixes 的闭合记录。

ImpactStatementDraft：高复杂度，ArchitectureReviewRequired=yes；纯逻辑 strict TDD，视觉与原生使用实际运行证据；不捕获桌面，不 fork 或切换 GPUI，不发布或覆盖安装包。保留现有研究文件。

当前唯一偏差：T00 核实活动后端实际为 GPUI Fast 0.1.19，而非研究误判的 pre 0.3.14。保留正常 feature 合同，先重证同样的 T02 门槛。

完成条件包含构建、测试、clippy/fmt、真实截图、性能、资源回收和回归。原生系统捕获或硬件组合不可用时单列人工门槛；其余独立证据继续获取。未通过项保留 needs-verification，不宣称全部完成。

</spec-entry>
