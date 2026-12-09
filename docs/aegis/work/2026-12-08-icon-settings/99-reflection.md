# 图标设置与内置默认图标 - Reflection

<spec-entry category="quality" keywords="icons,settings,architecture,compatibility,complexity" date="2026-12-09" source="crates/aether-core/src/icon_plugins/registry.rs:40；crates/aether-gpui/src/views/settings/icons.rs:5；docs/evidence/plugin-platform/build39-ui.json">

图标选择由外观设置统一拥有，插件页仅管理生命周期。默认图标不依赖安装、启用或插件目录，轻彩和第三方包通过同一设置选择。新界面使用既有 Material 选择控件及真实包预览，安装、启用和选择继续分离。

架构对齐（Architecture Alignment）：aligned。`Settings.iconPlugins` 与 Store CAS 仍为唯一持久 owner；Registry 集中处理旧 ID 投影和安装拒绝，Workbench 继续保存可选包 ID；文件项继续消费每窗 `FileIconSet`，不新增解析、磁盘访问或持久状态。无依赖和数据库 schema 变更。

ADR 回填选择 amend：静态 SVG 包、Settings 与渲染所有权仍成立，现有[图标 ADR](../../adr/implemented/feature/2026-12-08-icon-plugins.md)补充 build 38 → 39 的默认身份和兼容变化，保留历史缘由。新建独立 ADR 的不可逆条件不足，不另设记录。DESIGN、插件指南、操作指南和打包脚本已同步。默认图标若继续作为插件，会允许生命周期管理误导用户；采用内置默认项和只读兼容投影，无需迁移用户数据库。

复杂度增量：新增设置 owner `icons.rs` 为 66 行，主要函数 60 行；Registry 从 159 到 173 行，插件页从 188 到 179 行。最大触及源文件 `appearance.rs` 从 786 到 787 行，仅接入设置分区；没有文件超过或新跨过 800 行。原插件渲染函数仍超过 80 行但本轮减少分支，沿同一横向条目 owner。新路径为旧注册、旧选择与保留 ID 的集中兼容；删除插件页“使用／恢复原版”和默认包的安装、分发分支。净复杂度 stable，建议 monitor 既有外观总装文件；本轮无需进一步拆分。

修复与退役：`plugins/icons/original.json` 移入 `aether-core/src/icon_plugins/default.json`，原 SVG 字节和生成源保持；官方目录仅留轻彩。旧 ID 只在内置数据和兼容测试中保留，直到旧 Settings／Workbench 格式不再受支持时才可删除其映射。历史 build 38 证据保留原语义，当前文档不再引导安装默认包。

失败与风险：设置搜索首次跳转绘制超时，诊断增强后的完整场景通过，原因未确认；记录为测试稳定性残余风险，未认定生产问题已修复。Window 真实事件、绘制、多窗与重启覆盖本轮行为，Windows 和外部系统权限依赖仍由原任务单独跟踪。

证据边界：以当前工作树、构建日志、JSON 报告和实际截图为依据，仅读取旧 transcript 的最近状态来恢复位置，未修改或恢复旧 provider 会话。验收目标 satisfied；产品交付完成，Git 保存由本轮收尾。详细命令、退出状态和边界见 [Evidence](90-evidence.md)，信心 B（内部窗口和 macOS 包直接验证，系统外部依赖与偶发测试超时保留）。

</spec-entry>
