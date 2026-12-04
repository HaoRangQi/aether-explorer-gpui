<spec-entry category="coding" keywords="settings,terminalScripts,shortcuts,continuation" date="2026-12-04" source="crates/aether-gpui/src/views/settings/catalogs.rs:339;crates/aether-gpui/src/views/file_actions.rs:537">

# 设置定制续作

Goal：完成逐行终端脚本及此前已授权的设置定制、首页、README、原生验收、开发包与推送。

Architecture：沿用唯一 Settings、revision 保存、导入审阅和终端执行确认。脚本行编辑归 `settings/scripts.rs`；终端命令筛选归 core 现有 `settings/terminals.rs`。窗口内输入实体只持编辑状态，不引入第二份持久配置。

Tech Stack：Rust、GPUI、Material 3、SQLite。

Baseline/Authority Refs：`DESIGN.md`、设置定制和 AI 设置 implemented ADR、用户 2026-12-04 追加需求与截图。当前 staged/unstaged 都属于本任务续作；会话 cwd 的 UI-demo 保留。

Compatibility Boundary：旧 terminalScripts 对象和导入格式继续有效。空白行可编辑但不执行；全局开关关闭或 pendingReview 为 true 时跳过。原 customTerminalCommand、terminalArgs 顺序保留。用户最新授权 AI 设置完整实现，取代此前仅方案限制。

Verification：core settings_customization/settings_validation、GPUI settings-customization 与 reload、terminal-scripts 与 reload、受影响 settings-controls；原生浅深截图；格式、Clippy、默认构建、docs checker、实际开发包启动。

TDD Route：strict。ArchitectureReviewRequired：yes。新增原生场景先验证缺失行输入；核心用空行/启用顺序/全局开关/导入验证约束。

Plan Pressure Test：Settings 是持久化 owner，UI 仅输入实体和订阅。删除行后通过实体 ID 查找当前索引，异步文件选择不能写到位移后的其他行。旧 scripts 渲染移出 catalogs，原导入审阅弹窗保留。

Plan-Time Complexity Check：catalogs 已混合多种目录设置，抽出完整脚本编辑块；file_actions 不再重复命令筛选。已有文本、滑块、颜色订阅模式作为参照。

实施顺序：

1. 增加 `terminal-scripts` 原生场景，点击添加后检查行输入与勾选、文件、删除按钮；运行得到缺失探针的 RED。
2. 实现输入行、空白行、按行文件选择、独立启停/删除及待审阅路径。已有 Settings 校验/保存处理全部写入。
3. 检查快捷键场景真实复制链，修正实际问题；验证自定义替换、冲突、恢复默认及进程重启。
4. 运行脚本顺序、取消、导出及重启测试，检查浅深 900/1200 实际渲染。同步受影响旧场景。
5. 完成双列快捷键和标签复制。AI 增加文件／设置作用域；core 独立模块校验四项 typed patch，schema 4 原子保存设置、备份和差异记录，按字段冲突撤回；GPUI 独立模块负责审阅、持久壁纸准备和窗口广播。现有手动设置保留 CAS 合同，新增 AI 日志不替换文件历史，不重写凭据生命周期。记录和壁纸资源保留在 profile 内，不自动清理仍可回退的数据。壁纸生成用现有受限 Quick Look 下载链，确认前保存独立 PNG，回退离线加载。默认文件范围使用选区或当前目录已显示候选，明确条数。新增失败、重复确认、并发冲突、回退和重启测试，以及真实原生成功／取消／壁纸／两窗口测试。
6. 同步双语 README、截图、DESIGN、STATUS 和证据；将 AI 提案更新为实际实施决定，归档源文件。
7. 必要检查通过后构建默认 features 的 build 15，保留 build 14、沿用最新用户 profile。仅提交本任务文件，以中文 commit 并 push 原设计分支，读回远程 HEAD。

风险与回退：脚本配置保存不执行命令，打开终端前仍确认。原生测试仅用隔离 profile/fixture。开发包使用唯一备份路径；失败保留旧包和 profile，不清 target、不动其他应用。

</spec-entry>
