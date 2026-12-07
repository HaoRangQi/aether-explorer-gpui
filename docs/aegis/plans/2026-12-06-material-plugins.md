# 独立声明式表面材质插件

<spec-entry category="arch" keywords="plugins,material,native-glass,wallpaper,settings,cas" date="2026-12-06" source="crates/aether-core/src/theme_plugins.rs；crates/aether-gpui/src/views/appearance/native.rs；crates/aether-gpui/src/views/glass/integration.rs；docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md">

沿现有主题、侧栏和代码插件模式，将两种已有材质作为独立公开 JSON 包安装。`MaterialPackage` schema 1 只贡献 `material.source`（`native` 或 `wallpaper`），不增加原生代码、Wasm、文件或系统权限。`MaterialRegistry` 是材质安装状态唯一 owner，沿 `Settings.materialPlugins` 和原 CAS 保存；安装与更新默认停用，同来源的两个 provider 不能同时启用。官方身份仅宿主传入，设置导入撤销官方来源。

执行顺序：Core/CAS/旧设置/导入 RED → 严格包与 Registry GREEN → GPUI 实际玻璃 decision 与后台调度 gate RED/GREEN → 官方页和本地 JSON 安装生命周期 → 隔离真实 Window 场景与重启场景 → 公开指南和交接。TDD Route 为 strict，ArchitectureReviewRequired 为 true。

原 `enableLiquidGlass`、来源、范围、透明度与文字对比度偏好保留。实际使用须同时满足安装、启用和总开关，缺包或停用恢复实体表面；壁纸后台工作和纹理随原 GlassState 生命周期撤销。Workbench 不携带或启用包。平台玻璃和壁纸折射 owner 保持原位，不复制 shader。

职责：本切片新增 Core 材质合同、GPUI 材质管理与真实消费端、`plugins/materials/native-glass.json`、`plugins/materials/wallpaper-refraction.json` 和公开文档；root 负责外观 section gate、包内公开源 JSON 分发、统一 ADR／基线和最后 macOS 交付。主题 worker 的文件保持独占。Windows 按用户要求暂停；AX 实际权限和 OS 合成不以内部测试替代。

</spec-entry>
