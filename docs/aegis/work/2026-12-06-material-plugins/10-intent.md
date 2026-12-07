# 声明式表面材质插件：任务边界

<spec-entry category="arch" keywords="material,plugins,settings,glass" date="2026-12-06" source="docs/aegis/plans/2026-12-06-material-plugins.md；docs/aegis/BASELINE-GOVERNANCE.md；docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md">

目标是将既有原生玻璃和壁纸折射分别交付为可安装、启用、停用、卸载的官方声明式材质包，第三方可以公开同一 JSON 安装。宿主已有渲染与无障碍回退保持原 owner。包不拥有原生代码、Wasm 或文件权限。

基线读取了 ThemePackage／ThemeRegistry、sidebar PluginPackage／PluginRegistry、代码 PluginWorkbench／安装入口，及 Settings 验证／CAS、Workbench 保存字段、Native WindowEffects 和 GlassState 实际工作调度。`settings.rs` 超过 800 行，因此仅做字段、验证和导入接线；材质状态与原始 JSON object 边界均落在新增 `material_plugins.rs`。

TDD Route：strict。ArchitectureReviewRequired：true。先观察 Core Settings/CAS/旧值/导入的真实 RED，再验证包合同与实际 native decision owner；真实 GUI 由 root 在统一候选运行。完成条件为合同、真实消费端、UI 生命周期、重启和公开指南均完成并有对应证据；若平台权限不可用，保留明确未覆盖范围。Windows、重启 app、打包与提交不在本切片权限内。

分工：`material_plugins` owner 写 Core 材质模块、GPUI 材质管理/消费端/runner、公开 JSON 与指南；theme owner 独占主题与外观布局；root 负责统一 ADR、基线、INDEX、macOS 包和真实交付。材质 freeze 后 `settings.rs` 已移交 theme owner，用于主题 surfaceSeed 的局部接线，不回滚材质变更。

</spec-entry>
