# 工具栏顺序与显隐设置 - Reflection

<spec-entry category="learning" keywords="toolbar,bulk-install,review,owners,retirement" date="2026-12-07" source="crates/aether-core/src/plugins/official.rs；crates/aether-plugin-runtime/src/reviewed/official.rs；docs/evidence/plugin-platform/build28-ui.json">

“全部开启”必须覆盖用户首次使用时的真实状态；只对已安装集合切换 enabled 会让空库的主操作不可用。最终由可信目录补齐缺失包，原 prepared bytes 和激活预检保持执行边界，全部成功后一次事务提交，取消和失败保留当前状态。

工具栏排序显隐只属于 Settings 布局，不复用插件 commandOrder，不把入口隐藏解释为撤权。真实多窗口和独立重启检查验证了持久状态的实际消费者，也找到了普通保存遗漏广播的旧问题。预览缺陷由实际视口几何定位；标题固定后可滚动区保持原所有权。

ADR Backfill：安装策略已由独立启用 ADR 替代旧步骤；平台 ADR 增补主题／材质和工具栏兼容边界，基线 DESIGN、指南同步。现有 Store、Registry、WindowEffects、GlassState 和任务 owner 保持。具体复杂度、保留原因和外部权限依赖见本任务 evidence。

本轮交付包含 build 26 至 28 的连续增量，提交和推送仅针对本任务源文件、文档及证据；5 个无关 `.DS_Store` 保持原状。Windows 暂缓与外部 AX 依赖由原独立待办承接。

</spec-entry>

Method Pack output does not grant completion authority.
