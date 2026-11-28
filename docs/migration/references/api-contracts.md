# 应用服务接口清单

本页把03的类型语义落实到UI可调用的入口。它规定方法名称、输入、输出、执行线程与失败行为；不是一个已经编译的SDK。实现者可以使用具体struct而非trait，只有需要替换系统/测试实现的边界才抽trait。所有名称在新工程中只有一个owner。

## 1. 目录和投影

`aether-core/src/fs/list.rs` 对外暴露本地扫描函数；`aether-gpui/src/services/directory_controller.rs`负责选择Local/Remote/Collection生产者。UI各view不能各自路由一次。

| 入口 | 输入 | 输出/终止 | 线程 |
|---|---|---|---|
| `scan_local_directory` | PathBuf、show_hidden、RequestKey、CancelToken、DirectorySink | Batch/Finished/Failed；取消不再Finished | blocking pool |
| `list_remote_directory` | ConnectionId、协议路径、RequestKey、context | 同一目录事件结构，read-only能力 | 每连接串行的blocking pool |
| `query_collection` | CollectionId、Store、RequestKey、context | 原始FileEntry集合+不可用条目状态 | DB/metadata后台 |
| `DirectoryController::navigate` | tab/pane、Location | 递增generation、取消旧scope、创建请求 | UI协调，I/O在后台 |
| `DirectoryController::cancel_scope` | tab/pane | cancel幂等，释放对应观察者 | UI协调 |
| `project_entries` | 不可变entries快照、SortSpec、GroupSpec、FilterSpec | `ProjectedEntryKeys`与组头索引 | UI纯投影模块的受限后台任务 |

`DirectorySink`接收事件，返回`Continue/Stop`；Stop使生产者尽快取消。它不是GUI回调，不能持有Entity引用。UI投影结果也带数据revision与query generation，迟到排序不能覆盖新的搜索条件。

`SortSpec`包含key（name/modified/size/type）、direction（none/asc/desc）；`GroupSpec`支持旧GroupBy中的none/name/kind/application/lastOpened/added/modified/created/size/tags。暂缺元数据的分组用明确“未知”组，不对全部目录逐项同步mdls补齐。`FilterSpec`至少含名称query和hidden规则，query使用统一大小写/Unicode处理，不修改真实名字。

## 2. 文件操作与任务

`aether-core/src/operations/`定义计划与结果；`transfer/`执行复制/移动；所有触发入口必须调用这套实现。

| 入口 | 输入 | 输出 | 关键规则 |
|---|---|---|---|
| `prepare_operation` | typed请求、捕获的selected entries、目标、冲突偏好 | immutable `OperationPlan`含每项路径/identity/冲突/风险 | 不写文件，不把预检当预留锁 |
| `execute_operation` | 已确认的plan revision、context、所需平台ports | 实际effects或结构化失败 | 执行点重新校验，非计划内路径拒绝 |
| `start_transfer` | copy/move计划、context | TaskId | TaskRegistry唯一注册，一次手势一次task |
| `cancel_task` | TaskId | 当前state | 不把取消已提交项伪装成未发生 |
| `task_snapshot` | TaskId | progress+terminal+item outcomes | 新窗口可补读，不只靠瞬时事件 |
| `subscribe_task` | TaskId、订阅ID | 有界进度和终态 | 终态有snapshot兜底，慢UI不无限积压 |
| `undo_session` | SessionId、当前revision、context | 逐项UndoResult+更新后session | 每项执行前identity复核，失败不抹掉成功项 |

新建、rename、Trash、duplicate、archive也经prepare/execute这条领域边界，允许内部直接调用具体函数；不要为了接口统一再套网络请求或字符串命令分发器。

`OperationPlan`最少含`id/revision/source/manual-or-ai/items/approved_inputs/conflict_strategy`。`PlanItem`引用真实Location或前步`StepOutput`；model给的字符串不能直接变成执行权限。确认对象绑定此计划版本，修改目标或冲突策略后生成新revision并重新显示。

## 3. 数据、凭据、远程与AI

| owner | 必需入口 | 说明 |
|---|---|---|
| `storage::Store` | `open`、`migrate`、`read_settings`、`save_settings(expected_revision)` | 事务与乐观revision统一，UI不执行SQL |
| `collections::Repository` | `list`、`set_favorite`、`assign_tags`、`record_recent` | Location去重、标签本地语义、源文件不因缺失而删除记录 |
| `import::Importer` | `inspect`、`plan`、`commit(plan_revision)` | 只读源、预览确认、DB事务、导入报告 |
| `history::Repository` | `append_effects`、`query_page`、`load_session`、`purge_expired` | 真分页、稳定顺序、日期范围、旧记录不可undo |
| `secrets::SecretStore` | `get(SecretId)`、`set(SecretId,value)`、`delete(SecretId)` | 只在Keychain实现，缺失/拒绝/失败分开 |
| `remote::ConnectionService` | `list`、`save(expected_revision,credential_change)`、`delete`、`test` | credential_change=Keep/Set/Clear；host/auth变更不能静默重绑secret |
| `remote::TrustService` | `inspect_host_key`、`accept_first_key`、`replace_key_explicitly` | key变化默认拒绝；显示实际host/port/algorithm/fingerprint |
| `ai::ProviderService` | `list_models`、`generate_plan`、`cancel` | timeout、响应限额、严格schema；不直接写文件 |
| `ai::PlanValidator` | `validate(proposed,approved_inputs)` | 数量、名字、类型、依赖、路径授权和冲突均明确 |

SQLite的完整表结构以04及`schema-v1.sql`为准；本页不另定义第二份settings/history结构。

## 4. 平台接口的调用约束

`platform-macos`不依赖GPUI。`aether-gpui/src/platform/native_host.rs`是两者的装配点。

- Clipboard：`write_files(paths)`、`read_snapshot()`、`write_text(text)`；主线程；文件URL与文本不能互相冒充。
- Native preview：`create_preview(request)`返回主线程handle，`update/close`也在主线程；具体NativeView附着由native_host完成。
- Permission：`observe_fda()`返回Granted/Denied/Unknown及probe证据；`open_settings()`仅显式用户动作；重试只针对捕获的失败操作。
- Window/menu：平台只承载native对象；ActionId、enabled状态和窗口会话来自应用状态，不能在平台层复制一套业务菜单条件。
- Watch：`watch(root,callback)`返回subscription；释放最后订阅unwatch，callback是失效事件；重新扫描与排序在后台。
- AtomicFs：只封装create_new/no-follow/exclusive rename；事务与恢复由core。叶参数不能是任意相对路径。

## 5. 更新和诊断的稳定接口

更新UI应在没有正式feed时也能诚实呈现状态。`UpdateStatus`：`NotConfigured / Idle / Checking / Available(version,notes) / Downloading(progress) / Installing / Failed(code,message)`；安装后由新版本启动证明成功，不提前写“已更新”。

`UpdatePlatform`最小入口：`status()`、`check()`、`install_available()`，返回/发出上述状态。生产实现由P11提供Sparkle持有者；U13只在测试使用fake覆盖状态。I01负责正式接线，I05负责真实新应用N→N+1。没有配置时UI显示NotConfigured并禁用安装，不虚构“已是最新版”。

诊断`DiagnosticSnapshot`包含新app身份、版本、OS/arch、功能能力和错误类别，敏感字段在构造时排除。P12提供真实收集与导出服务；U13仅显示/调用，不自己遍历profile或读取Keychain。
