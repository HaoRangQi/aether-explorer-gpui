# 设置快速搜索与定位跳转 - Reflection

<spec-entry category="learning" keywords="settings,search,anchor,verification" date="2026-12-07" source="crates/aether-gpui/src/views/settings/search.rs；docs/evidence/plugin-platform/build33-checks.json；docs/evidence/plugin-platform/build33-user-startup.json">

结果：build 33 已于 22:19 沿用户原 profile 经 LaunchServices 启动。GPUI lib 268 项、7 个实际 Window 场景 62 markers、110 个可用入口逐项定位与零 Settings 写入通过；Clippy、fmt、release、签名、ZIP 和隔离双启动通过。既有壁纸开关及用户设置、代码插件和工作台完整保持。

原因与修正：输入组件先消费 Escape，使用 InputState 原生 clean_on_escape；首次跳转在父滚动区布局前同步写 offset 会丢定位，改为 prepaint 收集坐标、下一帧提交并验证可视；键盘选择只触发一次结果揭示，避免每帧强拉而破坏滚轮。快捷键录制在搜索获得焦点时退出。旧主题测试按已交付的“明确选主题清旧细节色”合同修正，恢复细调和重置仍验证。滑块 43% 失败完整回归未复现，保留几何诊断，不猜测生产修复。

架构审阅：Settings／Store 仍唯一保存 owner，新增目录和交互分别为 370／352 行；原分类编号、控件、折叠与插件可用性保持。生产定位不依赖测试探针，无新数据库、schema、API、依赖或持久 owner。ADR Auto Backfill 判断 skip：此项为既有设置 UI 的可逆增强，设计与实施计划足以记录约束，无独立持久架构决定。

复杂度：现有 app.rs 1498→1508 行，仅增加字段、输入及订阅接线；搜索行为留在独立文件。现有 appearance.rs 758→785 行，仅目标展开与锚点。未新增超过 800 行文件；查询目录和搜索结果渲染的长块继续按单一用途监控，不为本轮增加通用搜索框架。退役无效 raw Escape 和持续强拉结果；保留原分类入口。

证据边界：图片缓存 2048 像素、折射 1× 未改；外部 AX／系统合成／真实 picker 的既有权限依赖保持，Windows 继续暂停。Finder Services 只完成可行性评估。本轮未重跑的 Core／Workbench／helper 使用 build 32／31 已有证据。

目标状态 satisfied，停止条件 done：可体验新版已运行，源码与证据完成后沿现有交付授权正常提交推送，不合并其他分支。置信度 B：本轮内部窗口、包与启动有直接证据，外部系统检查仍按原范围保留。

</spec-entry>

Method Pack output does not grant completion authority.
