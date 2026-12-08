# MD 菜单选择与初始设置还原

<spec-entry category="arch" keywords="settings,menu,reset,initialization" date="2026-12-07" source="用户追加初始化与系统菜单难以切换反馈；crates/aether-core/src/settings.rs；crates/aether-gpui/src/views/settings/maintenance.rs">

目标：默认 MD 菜单，外观首屏明确选择 MD／系统菜单；菜单插件安装和批量启用只提供可用性，不替用户改变样式。设置侧栏常驻还原初始设置入口，明确确认后恢复软件偏好，不在交付时执行用户初始化。

架构与技术：沿 Rust Core Settings 的 `useSystemContextMenu` 保存显式选择，`menuPlugins` 只拥有提供方可用性，不新增第二个样式字段。选择系统可沿旧 setter 安装／启用已有提供方，选择 MD 保留插件记录；提供方禁用或卸载回到 MD。旧 profile 的显式 true 和导入选择保持。菜单消费者仍读取同一个 bool。

初始化沿现有 `Store::save_settings(Settings::default(), revision)` 和 AI 凭据清理路径，替换原生 prompt 为现有 Material 确认弹窗，取消／Escape 不写入；确认期间阻止重复提交，并复查活动任务和设置草稿。保存返回的完整 Settings 通过既有 apply_workbench_settings 与 broadcast_settings 更新本窗和其他窗口，包括壁纸、字体、快捷键及预览。收藏、历史、标签、远程连接、工作台保存记录与独立安装的代码插件保留，真实文件不受影响。确认文案列明范围。

基线：DESIGN.md、docs/STATUS.md、Core menu_plugins/settings/official、settings/maintenance/presentation/appearance、dialogs.rs、settings_search 和 native_menus Window 场景。已核对三类同级模式：材质插件与玻璃总开关、语言包与语言选择、主题包与活动配色。TDD Route: strict；ArchitectureReviewRequired: yes。

实施步骤：
1. 新增 Core menu_selection 测试，先验证安装后错误切系统菜单的 RED，再修 Settings setter／验证和导入归一化；更新旧断言，并运行 menu_selection、menu_plugins、official_plugins。
2. 新增小型 settings/context_menu.rs，首屏 MD／系统按钮沿原 setter，接搜索目录。实际 Window 验证初始 MD、插件安装不改样式、切换持久化和禁用回退。
3. 原维护入口增加全局侧栏按钮和 Material 确认，沿原 Store CAS 保存。实际 Window 覆盖取消、Escape、确认、默认值、壁纸释放、保留用户记录／文件和多窗口同步。
4. 中英法俄文案、指南、README 与设计同步；相关真实 Window、GPUI lib、Core tests、Clippy/fmt、默认 arm64 release、签名及隔离启动后交付 build 34。保留用户 profile；不主动执行初始化。

复杂度：menu 选择在独立小文件，维护仍在 maintenance.rs；大 app/dialog 文件仅加 enum 和分派，既有 Core Settings owner 原地修正，不新建配置系统。退役菜单插件启用强制改样式和藏在文件分类的唯一还原入口。无 schema／依赖变化；Windows、Finder Services 和外部 AX 原有边界保持。现有显式系统用户不被全局迁移覆盖。

</spec-entry>
