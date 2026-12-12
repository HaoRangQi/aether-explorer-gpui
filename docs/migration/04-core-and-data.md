# 核心服务与数据迁移：独立实现，保留可核对的行为

本章是 `aether-explorer-gpui` 的实现规范。阅读顺序是 [共享契约](03-contracts.md) → 本章 → [C01–C16 任务卡](tasks/02-core-data.md)。旧代码基线为 `f59b1b5b836b52f37a72159c68c31f4481e65c93`；下文旧路径和行号都相对旧仓库。新路径都相对新仓库。当前交付是手册，文中 Rust 文件、夹具和测试均为**待创建的实现目标**，没有声称已经移植或运行。

新项目只复制并改造可用的 Rust 逻辑及其行为测试，不让旧项目依赖新 `aether-core`，不在旧壳增加 adapter，不共用可写配置、历史、缓存或 Keychain service。旧项目和其数据完整保留。

## 1. 三个 crate 的职责已经确定

| crate / owner | 负责 | 不应出现 |
|---|---|---|
| `crates/aether-core` | 路径与对象模型、同步文件算法、传输状态与实际结果、只读远程协议、AI 请求/计划、历史/撤销、SQLite 存储、设置与导入 | `tauri::*`、`gpui::*`、窗口、NSView、WebView store、运行时创建、UI locale 格式化 |
| `crates/aether-platform-macos` | core 小 trait 的 macOS 实现：Keychain、Trash、原子文件提交、系统目录、文件关联、原生预览/剪贴板等 | AI 计划执行器、第二套历史库、第二套传输事务 |
| `crates/aether-gpui` | 一个 `AppServices` 装配 core / platform；持有一个 Tokio runtime；队列与并发限额；GPUI entity 和 UI 显示 | 直接拼接 SQL、复制 fs 算法、根据 basename 猜 undo 路径、每任务创建 runtime |

`aether-core` 直接依赖 `serde` / `serde_json`、`rusqlite`、`reqwest`、`ssh2`、ZIP/XML/FTP 库等业务依赖；版本由新项目的依赖基线卡统一解析、固定并写入新 `Cargo.lock`。core 可以使用异步函数，但不调用 `Runtime::new`。同步 `std::fs` / `ssh2` / FTP / 阻塞 WebDAV 操作由 app 的受限 `spawn_blocking` 入口执行；AI 使用异步 `reqwest::Client`。不要把旧 `tauri::async_runtime` 文本替换成每处各自的 `tokio::spawn`。

### 1.1 新文件树与唯一维护者

```text
crates/aether-core/src/
  lib.rs
  domain/{mod,location,entry,identity,error,operation,task}.rs
  platform.rs                  # 只放跨边界 DTO / 小 trait，原生 handle 不进入 core
  secrets.rs                   # SecretId / SecretStore，C08 owner
  fs/{mod,list,metadata,preview,size,create,identity,atomic,hash}.rs
  operations/{mod,plan,execute}.rs # prepare/execute唯一计划边界，委托现有领域函数
  transfer/{mod,plan,copy,move_ops,transaction,registry}.rs
  archive/{mod,plan,compress,extract}.rs
  remote/{mod,model,config,path,sftp,host_key,ftp,webdav,limits,cache}.rs
  storage/{mod,schema,migrations}.rs
  settings/{mod,model,normalize,repository}.rs
  collections/{mod,repository}.rs
  import/{mod,legacy,plan,commit}.rs
  ai/{mod,provider,request,parse,plan,execute}.rs
  history/{mod,model,repository,undo}.rs
```

本章的文件名是任务交接接口。`mod.rs` 仅声明模块与必要导出；不把整份旧 `fs.rs` / `remote.rs` 填进新 `lib.rs`。`storage` 是 schema 与写入事务的唯一 owner；其他 repository 调用它，不能各建一份 SQLite 连接或 schema version。公开入口采用 [服务接口清单](references/api-contracts.md) 的 `prepare_operation/execute_operation`，由 `operations` 做薄编排并委托 `fs` / `transfer` / `archive`，不复制算法；AI、菜单、拖放和 undo 都调用这条唯一执行链。

### 1.2 旧实现的读取入口

| 功能 | 必读旧来源及符号 | 新目标 | 处理原则 |
|---|---|---|---|
| 注册面 | `src-tauri/src/lib.rs:106` `generate_handler!` | [commands.csv](inventories/commands.csv) | 恰好 78 个注册命令逐项有去向；新项目不保留 IPC 字符串作为内部总线 |
| 对象/错误 | `src-tauri/src/models.rs:4` `FileEntry`；`error.rs:5` `AppErrorKind` | `domain/*` | 大小/时间保留原值，错误类型稳定 |
| 列表与取消 | `commands/fs.rs:736` `list_directory_entries`；`:821` `list_directory` | `fs/list.rs`、`domain/task.rs` | 复用遍历/隐藏策略；替换 Tauri State / request map |
| 预览/详情/大小 | `fs.rs:1010`、`:1629`、`:1726`、`:2138` | `fs/{preview,metadata,size}.rs` | 列表轻元数据、详情懒加载、取消与统计保真 |
| 创建/命名 | `fs.rs:1049`、`:1219`、`:1257`、`:1302`、`:1354` | `fs/{create,atomic,identity}.rs` | 改造后复制；唯一名耗尽与实际创建必须安全 |
| 传输 | `transfer.rs:491`、`:531`、`:608`、`:647`、`:978`、`:1103` | `transfer/*` | 保留冲突策略和 EXDEV 语义，新增可审计每项结果 |
| ZIP | `fs.rs:1437`、`:1468`、`:2206` | `archive/*` | 重写写入边界和失败清理，不能复用旧预检即安全的假设 |
| 远程 | `remote.rs:290`、`:650`、`:897`、`:1157`、`:1249`、`:1387` | `remote/*` | 保留四种协议、只读浏览、缓存；重写身份与 worker 生命周期 |
| AI | `src/lib/ai-service.ts:46`、`:58`、`:84`、`:110`、`:161`、`:217`、`:264`、`:322` | `ai/*` | TS 逻辑翻译为 Rust；模型输出是低信任输入 |
| 统一历史 | `src/types.ts:200`；`operation-history.ts:15`、`:610`、`:635` | `history/*`、`storage/*` | 保留分页/筛选/保留期；事务替代多次独立 store 写入 |
| 撤销 | `operation-history-undo.ts:90`、`:184`；`operation-history.ts:750` | `history/undo.rs` | 读取真实 effect 与对象身份；不用请求路径构造反向操作 |
| 设置与导入 | `settings.ts:158`、`:280`、`:301`、`:527`、`:565`；`App.tsx:105`、`:331`、`:382` | `settings/*`、`import/*` | 新 schema、独立目录、显式只读导入 |

上述旧文件是事实来源，不能把安全排班文档当作已经修好的代码。已确认缺陷依据为 复审（旧项目路径：`../../../security-audit/05-REVIEW.md`） 及 修复排班（旧项目路径：`../../../docs/aegis/plans/2026-11-25-security-remediation-schedule.md`）。本章采用复审后的边界：手动跨目录文件管理、FDA、NAS、内网 WebDAV、Ollama 是合法功能，不额外加“只能当前目录”或“一律禁止私网”的限制。

`commands.csv` 的 `source` 是旧命令定义行，顺序与注册表一致；`target_module` 是新项目相对路径，不代表该文件已经存在。`copy-adapt-core` 表示保留可用算法并按本章修正契约；`replace-core-service/rewrite-core-boundary` 表示新服务承接行为；`port/replace-platform` 表示交给平台能力；`replace-ui-service` 表示GPUI typed action消费；`omit-demo` 只用于无产品用途的greet。`open_devtools` 的 `replace-webview-specific-ui` 表示迁移诊断用途，旧浏览器控制台开关被报告为不适用。验收Cxx引用本页任务卡，PLATFORM/UI/BASELINE引用总验收组，不能凭CSV一行认为实际能力已完成。

## 2. 数据先保真，再用于显示

公共类型的定义以 `03-contracts.md` 为准。本章增加存储和执行不变量，不再另造同义 DTO。

| 数据 | 旧形态 | 新形态 / 规则 |
|---|---|---|
| 位置 | `/path`、`aether://favorites`、`aether://recent`、`aether://tags/...`、`aether-remote://...` 混在 `String` | `Location::Local(PathBuf)` / `Remote { connection_id, path }` / `Collection(Favorites / Recent / Tag)`；只有导入器解析旧 scheme |
| 名称 | `name: String`，遍历调用 `to_string_lossy` | 本地执行使用 `PathBuf` / `OsString`；显示名可有损，但不可再反拼执行路径。非 UTF-8 路径序列化采用 `PathRecord { platform, bytes_base64, display }`，按 macOS Unix 原始 bytes 往返，display 不参与执行 |
| 文件大小 | `"1.2 MB"` / `"--"` | `size_bytes: Option<u64>`；文件可为 `Some(0)`，目录未知为 `None`；排序不解析显示文本 |
| 时间 | 预格式化本地时间 `String`，未知空串 | 修改/创建/添加/访问时间分别为可选 UTC 时间点，保留秒与纳秒；SQLite 中可存结构 JSON。历史 `timestamp` 的旧值单位是毫秒，转换一次，不误当秒 |
| 文件类型 | `is_dir` 与 `file_type` | 分开 `FileKind`（文件/目录/symlink/其他/远程未知）和内容类别；symlink 不冒充目标身份 |
| 懒信息 | `childCount`、`openWith`、`iconPath` 混在行对象 | 基础 entry 加可选详情；未加载、不可用、权限拒绝分别表达。默认列表不执行逐行 `mdls`、应用图标导出或子目录计数 |
| 虚拟集合 | 字符串路径数组、标签字典 | 持久化 `Location`；集合条目保存目标位置，不把 Collection 当本地目录传给 fs |
| 选择/列视图 | 容易共享同一当前路径 | `SelectionState` 只存选择；列分支/导航归 UI。选择不隐式改变 core 目标，批量命令携带实际选中位置快照 |
| 错误 | `AppErrorKind` 加文本/path | 使用03的统一错误枚举与code；身份变化为 `SourceChanged`，网络超时为 `Network` + timeout code，凭据不可用提供独立稳定code。UI 用类型决定动作，不匹配英文错误字符串 |

`ObjectIdentity` 至少记录本地设备号、inode、对象种类、size / mtime / ctime 纳秒信息和可用的 birth time。下文的 identity/revision 校验均指这些对象身份和变化字段，不另外定义一套同义类型。它们来自 `symlink_metadata` 或已打开对象的 `fstat`，不是路径的 hash。不能通过“同路径仍存在”证明是本次产物。无法取得可靠身份时，操作仍可完成，但该项自动 undo 标为不可用并记录原因。

## 3. 一套取消与后台执行规则

core 的同步函数接收 `&OperationContext`。context 包含可克隆的 `CancelToken`（内部 `Arc<AtomicBool>`）和类型化进度 sink，不包含 GPUI entity 或窗口。sink 传不可变事件，不得在持文件/SQL/缓存锁时调用外部回调。app 把事件汇入 UI；worker 不直接访问 entity。

1. app 创建一个 Tokio runtime、一个长期 `reqwest::Client` 和共享 `AppServices`。UI handler 只提交任务并异步等待结果，不调用 `block_on`、`join`、同步目录遍历或网络请求。
2. 初始并发限额固定为：交互读取 4、传输/压缩/精确大小/显式哈希共 2、远程阻塞操作共 4 且每个 SFTP connection 最多 1。三类独立 semaphore，复制满载不能饿死目录点击。排队任务在拿 permit 前后都检查取消。
3. 目录扫描每项检查；复制/ZIP/显式哈希每个至多 1 MiB 块检查；大小计算每目录/项检查；同步网络每一步使用剩余 deadline 与 I/O timeout。纯排序/计划算法在大循环内设取消点。
4. 取消请求首先显示 `Cancelling`。只有 worker 已退出且本次未提交产物清理完毕，才发布 `Cancelled`；UI 超时、丢弃 future、`JoinHandle::abort` 都不能证明阻塞线程停止。
5. 新目录请求携带 `RequestKey { tab_id, pane_id, generation }`。UI 同时检查 token 与完整RequestKey：即使已完成的旧结果晚到，也不能覆盖新导航结果。窗口关闭取消其读取任务；应用级传输仍在任务中心运行。
6. app 关闭时先停止接新任务、取消排队和在途任务，异步等待任务登记表归零。OS 挂载卷上的内核 I/O 可能不及时返回，仍显示正在停止，不谎称即时取消；不得为了“退出成功”把在途任务终态写成完成。

core 的任务状态机：`Queued → Running → Succeeded | Partial | Failed`；`Queued/Running → Cancelling → Cancelled`。发生副作用后取消仍可有已完成 effects；快照显示已完成数和残留项，历史记录 `Cancelled` 或 `Partial` 对应事实。`Succeeded` 不能用于“一个成功、一个失败”的批次。终态事件发布一次，清除任务列表不等于删除历史，也不能移除 Running/Cancelling 任务。

## 4. 本地目录、详情与集合

`fs/list.rs` 接收 local 目录、隐藏项开关、context，按03返回 `Batch/Finished/Failed` 事件和明确的逐项读取错误。首批256条、有界通道容量8、进度最多50ms合并一次；所有Batch保持扫描顺序，Finished只含total/warnings，生产者不偷偷重排已发条目。排序/过滤/分组的唯一owner是UI的纯投影模块（U06）：收到完成事件后稳定排序，大数据投影经后台任务执行，不在view每帧重算。core不再维护另一份sort helper或比较器。根目录打不开返回顶层错误；某条 entry 在扫描中消失，可记录跳过数继续，不能把整个目录伪装为空。无权限和空目录必须可区分。

symlink 展示保留链接本身类型；导航可按用户动作访问其目标。遍历大小和复制目录不递归跟随 symlink，避免环；复制 symlink 创建链接副本。自动文本预览保留旧 8192-byte 上限及敏感文件策略（`fs.rs:978`），再检查解析后的目标，防止用普通文件名链接到自动预览禁止对象。截断遇到 UTF-8 尾部半字符时只去掉不完整尾部；真正二进制/非法 UTF-8 返回明确状态，不整份读入。显式“打开”仍走 OS 关联能力。

精确目录大小保留 `bytes/allocated_bytes/file_count/skipped_count/is_approximate`。快捷估算沿用旧 `fs.rs:1711` 起的边界：单批 64 目录、栈 128、文件 600、条目 1800、约 16 ms；这些是可测默认值，达到预算返回估算状态，不返回精确标志。精确遍历在条目边界更新累计值，由共用sink以最多50ms一次合并进度，完成另发终态。只在需要显示子项数时计算 `child_count`。

`get_directory_signature` 改成 core 可取消签名函数，供显式刷新和 watcher 事件合并后比对；新 app 不沿用固定 2.5 秒全目录轮询。这里的 fingerprint 只判断目录列表变化，不做完整性/安全身份判断，不对每个文件算 SHA-256。用户显式选择“计算哈希”才调用 `fs/hash.rs` 的流式 SHA-256，并显示可取消进度。

Favorites / Recent / Tags 由 `collections/repository.rs` 查询。收藏不因一次 `NotFound` 自动删除；缺失项保留并显示不可用。Recent 记录新 app 实际打开行为，最多 500 条，去重后最近优先；导入旧最近项无原始时间，保存导入顺序，不伪造逐项访问时间。每个位置最多 32 个标签，按精确标签值去重，标签删除仅改数据库，不删文件。

## 5. 每次写入返回真实结果

### 5.1 原子创建和名称冲突

`validate_child_name` 可复制其单段名称/控制字符检查，但执行路径必须用原始 parent 加已验证 basename。手动操作允许正常跨目录。创建新文件使用 `create_new` 等独占创建，遇 `AlreadyExists` 才尝试 `name copy.ext`、`name copy 2.ext` 至 `name copy 999.ext`；耗尽返回 `Conflict`，绝不能返回原名后覆盖。创建目录用原子 `mkdir` 的返回值决定是否成功。

复制、压缩和重命名的最终提交必须使用原子“不覆盖”语义；`exists()` 后 `std::fs::rename()` 有竞争窗口，不能作为这条保证。`core::platform::AtomicFs` 只负责目录句柄相对的安全创建/提交 primitive；macOS owner 在 `aether-platform-macos/src/atomic_fs.rs` 封装 no-follow 子目录打开及原子 no-replace rename。用户选择的正常symlink根可在 `open_root` 一次解析并锚定；约束只作用于锚定后的输出子链，不禁止正常浏览或选择symlink目录。core `fs/atomic.rs` 决定命名重试和事务状态。测试使用真实 macOS primitive 和可注入的故障实现两类证据。

操作返回 `OperationEffect`：请求来源、原对象身份、实际目标路径及提交后身份/revision、是否覆盖、来源是否保留、成功/失败/跳过/取消、错误、undo eligibility/reason。所有下游使用 `actual_destination`。`mkdir("foo")` 实际创建 `foo copy` 时，UI、AI 后续 move、历史、undo 一律引用 `foo copy`。

### 5.2 四种冲突策略和跨卷结果

| 策略/情况 | 执行规则 | 结果记录 |
|---|---|---|
| `Abort` | 预览发现任一冲突则整个批次未开始；执行期仍逐项原子提交，晚到冲突会形成明确部分结果 | 不把预览当目标预留锁；记录实际已提交项和晚到冲突 |
| `KeepBoth` | 按候选名独占创建/提交，已存在则重试下一个 | actual destination 记录最终名称 |
| `Skip` | 冲突项跳过，其他继续；不能覆盖；执行期晚冲突也转 skipped conflict | 分开 skipped-conflict 与 skipped-same-dir |
| `Replace` | 仅对本次已确认的目标身份替换；先保留原目标，再提交 staged 产物；失败恢复原目标 | `overwritten=true`；成功后若不再保留可验证备份，该项不可自动 undo |
| 同目录 move | 源父目录与目标相同则跳过 | `SkippedSameDirectory`，不是“移动 1 项” |
| `EXDEV` | **保持旧行为：复制到另一卷并保留源**（`transfer.rs:647`） | `CopiedCrossDevice`、`source_retained=true`；不可显示 Moved 或删除源；Cut token 不因此消耗该源 |
| 目标在源目录内 | 真实目录递归检查拒绝；symlink 作为链接本身另处理 | `InvalidPath`，不进入递归复制 |

旧 `duplicate_as_alias` 实际创建完整副本，见 `fs.rs:1368` 与 `lib_tests.rs:417/442`。新 API 叫 `duplicate`，保留“副本”行为和命名；不默默变成 Finder alias/bookmark。

### 5.3 失败与取消清理的状态表

每个顶层传输项登记一个 `TransferTransaction`，包含 staged path、备份 path、各对象身份及阶段。数据库记录意图和执行结果，但 SQLite 事务不能包住文件系统操作，不能声称跨文件系统 ACID。一个文件提交成功和其结果落库之间若进程退出，启动检查把未完成任务标为 `Failed`、原因code为 `Interrupted`，只对登记的本次临时对象做身份核对，不自动重放操作。

| 失败阶段 | 必须保留 | 允许清理/补偿 | 必须返回 |
|---|---|---|---|
| 尚未创建 staged | 源、现有目标 | 无 | 原始错误，无 effect 成功 |
| staged 写到一半/取消 | 源、现有目标 | 关闭句柄后仅删除本事务且身份匹配的 staged 项 | 失败/取消原因、清理结果 |
| Replace 已保留原目标，尚未提交新目标 | 源、原目标备份 | 原位置仍空且备份身份匹配时恢复原目标；不能删除后来出现的他人对象 | 主错误与恢复失败分别记录；保留可定位备份 |
| 新目标已提交，备份清理失败 | 新目标、未清理备份 | 不能把已成功副作用说成“未执行”；登记 cleanup warning | actual destination 与残留备份；undo eligibility 从实际事实计算 |
| 批次已有成功项，后续失败/取消 | 已提交成功项、所有未处理源 | 不自动撤销整批；逐项清理未提交 staged | Partial/Cancelled + 全部实际 effects |
| 临时项身份变了或处于未知状态 | 所有无法证明属于本次的对象 | 不猜路径删除 | `CleanupPending` 记录与可读路径 |

临时名字不可预测并独占创建，权限从创建时收紧（例如普通文件不宽于源所需权限）；不是先以宽权限写完再 chmod。检查 mode/ACL，复制不盲目继承 SUID/SGID。清理失败保留诊断信息，不能 `let _ = remove_path` 后向用户报告完全完成。

## 6. ZIP 只有一条受约束的写入路径

压缩允许用户明确确认 Replace；先写同目录 staged ZIP，finish/flush 成功后按冲突策略提交。输入文件、输出文件自身和重复条目名需在计划阶段检查；不要把正在写的 ZIP 又加入自身。取消/失败清理仅处理 staged ZIP。

解压先构建计划，再执行，但安全性来自实际创建点：

1. 条目必须是相对路径的普通段；拒绝绝对路径、任意 `..`、NUL、反斜杠歧义、驱动器前缀和 ZIP symlink 条目。`same` 与 `./same` 归一为同一目标并拒绝重复，大小写冲突以实际文件系统创建语义决定。
2. 只允许写到用户指定输出根的已打开目录句柄下；逐层 no-follow 打开/创建子目录，不能沿预先存在的 symlink 写到外面。单次 `canonicalize` 加稍后写入不足以满足要求。
3. 文件 `create_new`，目录检查确认为目录；遇已有文件不覆盖。任何 mkdir 错误向上传播。预检之后外部创建冲突也必须保留对方文件。
4. 默认预算：100,000 条目、累计实际解压 20 GiB、单文件实际 8 GiB；计划显示预算和预计声明量，超限需要新计划的明确预算，不静默扩大。读取过程中按实际字节累计，不能信任 ZIP 声明尺寸。测试使用小预算验证达限/超限，不生成数十 GiB 夹具。
5. 对已创建文件和目录记录实际身份。失败/取消按逆序清理本次创建且未改变的对象；目录只在仍为空时删除。外部加入内容的目录保留并报 `CleanupPending`；不 `remove_dir_all` 用户选中的整个输出目录。

必须覆盖复审具体夹具：目标已有 `victim.txt=original`，ZIP 为 `newdir/` + `newdir/../victim.txt`；以及输出根存在 `link -> ../outside` 后 ZIP 写 `link/new.txt`。两个夹具均不得改写既有内容/根外对象。旧测试仅验证部分 zip-slip 与重复路径，不能代替这些新证据。

## 7. 远程保持只读，认证与 worker 生命周期完整

### 7.1 配置、路径、凭据

保留 SFTP / FTP / WebDAV HTTPS / WebDAV HTTP，以及端口默认值 22 / 21 / 443 / 80。新 `RemoteConnection` 保留 `id/name/protocol/host/port/username/base_path/created_at/updated_at/auth_method/private_key_path`，再保存凭据引用和状态；普通列表永远不包含密码/私钥口令。host 是结构化主机（支持 IPv6），拒绝把 `user@host/path?query` 当主机字段。远程路径分段编码一次；base path 合并一次，保留 `remote.rs:1751` 的不重复拼接测试。

`SecretStore` 在 `core/src/secrets.rs`，macOS 用 Keychain 实现。`SecretId` 由 namespace、稳定 connection/provider ID、secret kind 和版本组成；service 固定 `com.aether.explorer.gpui`，account用 `remote:<id>:<kind>:<revision>` 或 `ai:<id>:api-key:<revision>`，不得复用旧 `Aether Explorer Remote Access`。Keychain 读取返回 Missing / LockedOrDenied / Available 的不同结果。API 不把 secret 加回设置模型，不 `Debug` 输出 secret。

编辑凭据采用 `SecretChange::Keep | Set(secret) | Clear`，避免“空字符串意味着什么”漂移。写新秘密先在短SQL事务中登记 `credential_cleanup(new_id, reason=prepared-set)`，成功后才写新的版本化 account → read-back 确认 → SQL事务切换配置引用、删除new_id准备记录并登记old_id待清理 → 删除旧account。这样进程在Keychain写完而SQL尚未提交时退出，重启仍能定位孤儿account；初始SQL失败则完全不写Keychain。SQL切换失败时旧引用仍可用，新account按已登记条目清理；清理失败条目继续保留，不能因DB不可写又丢掉待清理ID。启动清理先排除当前配置仍引用的ID，只删除本项目明确登记的孤儿。Clear/删除也先把引用变更和待清理ID写入同一SQL事务，再删Keychain。禁用/删除连接先禁止新任务并使缓存失效；已有请求取消并等退出，再清理新项目自己的凭据。

远程只有 list/test/config 操作。对 Remote / Collection 位置提交 rename/copy/move/trash/compress/undo 返回 `Unsupported`，UI 相应禁用。不要顺手加入上传、下载、远程文件预览或写操作。

### 7.2 SFTP

执行顺序固定：TCP → SSH handshake → 取得 host key → 与应用信任记录比较 → 完成信任决策 → 读取所需凭据并认证 → 建 SFTP → list。未知主机返回结构化 `HostKeyUnknown`（host/port/algorithm/fingerprint），由 UI 显示并接收明确接受后重新发起；密钥变化返回 `HostKeyChanged` 并阻断，不能自动覆盖。只在已验证身份后发送密码；私钥口令用于本地解密，描述不能写成“SSH 向服务器发送私钥口令”。

连接缓存仍可用，idle TTL 初始保留旧值 600 秒。键包含 connection ID、配置修订、凭据修订、host-key trust 修订；任一变化失效。不在日志里写 secret 或其可复用派生物。一个缓存会话同一时刻一个操作，避免多个窗口对同一 ssh2 session 并发改 timeout / readdir。

### 7.3 FTP / WebDAV 与实际终止

旧 `run_remote_command_with_timeout`（`remote.rs:92`）只让接收方 5 秒后返回，线程仍可能运行；不能移植此实现。保留默认整体 deadline 5 秒、单步 I/O 2 秒作为起点，每步取两者中更短值并检查 cancel。DNS 解析也计入整个 deadline；使用 app runtime 的有界解析路径，不能无限阻塞 `ToSocketAddrs`。

FTP 库必须在新依赖基线中固定无已知 EOF 忙循环的版本；用本地可脚本化服务器测试不完整 multiline banner、EOF、CR/LF 参数、慢流和取消。EOF 必须退出并释放 permit；不能用 `drop(receiver)` 当证据。PASV data socket 默认绑定已连接服务器的对端地址与返回端口，测试服务器返回另一个地址时不会连接那里；显式配置的 NAS/内网主机照常可用。

WebDAV 使用结构化 URL，`Depth: 1`；关闭自动跨 origin 重定向，手动允许最多 5 次同 origin 重定向，拒绝 HTTPS 降为 HTTP。Basic auth 只绑定最初 origin。保留用户显式选择 `webdav-http` 的兼容功能并在界面显示明文协议状态。测试 A→B→B、A→B→A、同源与 HTTPS 降级分别观察实际请求和 auth headers，不重复原审计被否定的推论。

默认预算：WebDAV 响应实际读取 16 MiB、最多 100,000 个 response 条目；FTP 使用锁定的 suppaftp 13.0.0：单个控制响应由库限为 256 KiB；数据列表单行 64 KiB、累计 16 MiB、最多 100,000 条。对恰好上限和上限+1 都测，超限返回 `ResourceLimit`，已收集部分条目不能假装完整目录。XML 解析不启用外部实体能力。通过分块读取/受控解析及底层 socket 关闭确保 worker 终止，终止前 UI 只处于 Cancelling。

## 8. 新 SQLite 存储与 settings schema

### 8.1 目录与写入 owner

平台 `AppPaths` 返回新应用专用目录：`~/Library/Application Support/com.aether.explorer.gpui/`，数据库文件 `aether.sqlite3`。缓存和日志也用新命名空间，由平台章定义。不要直接拼 `HOME` 作为生产路径解析器；测试注入临时 `AppPaths`。

app 仅创建一个 `Store` 并共享给所有窗口。`Store` 内一个 `rusqlite::Connection + Mutex`；所有 SQL 通过 app 后台入口调用，锁只覆盖短 SQL/事务。不能持锁 await、读网络、算哈希、遍历目录或复制文件。启动开启 `foreign_keys=ON`、`journal_mode=WAL`、`synchronous=FULL`、`busy_timeout=5000`。`PRAGMA user_version` 是唯一 schema version owner。

数据库损坏或 schema 高于程序支持版本时返回明确错误并保留原文件，禁止静默清空重建。迁移在事务中执行，失败保持原版本；写入失败不把 UI 里未保存的新值显示为已持久化。多窗口同一设置编辑带 `revision`，陈旧 revision 返回 Conflict，再重新读取，不用最后写入静默覆盖。

### 8.2 schema v1 的最小表

完整可执行DDL见 [schema-v1.sql](references/schema-v1.sql)，这是新项目设计参考，尚未用于任何应用。C11将它移入新core迁移模块；只能在空的新数据库执行。使用STRICT表和JSON约束，依赖基线固定支持JSON的SQLite（至少3.37；使用rusqlite bundled避免依赖系统库版本）。本轮仅对参考SQL做内存数据库结构/约束检查，应用迁移、磁盘WAL和并发行为仍由C11验证。

| 表 | 必须字段/索引 | 使用方式 |
|---|---|---|
| `settings` | `id=1`、`schema_version`、`revision`、`payload_json`、`updated_at_ms` | 一份 settings，不再为 theme/localStorage 各存一份 |
| `collection_items` | `collection_kind`、`collection_key`、`location_key`、`location_json`、`position`、`opened_at_ms nullable`；PK(kind,key,location_key)，按(kind,key,position,location_key)索引 | Favorites/Recent/Tag；location_key是排除display的稳定无损定位键，local使用`local:<base64 raw bytes>`，Remote用固定字段顺序的connection/path记录；不是hash |
| `remote_connections` | `id PK`、`revision`、`payload_json`、`updated_at_ms` | JSON 只含公开配置和 SecretId 引用 |
| `host_trust` | `host`、`port`、`algorithm`、`public_key_bytes`、`revision`、`accepted_at_ms`；host/port/algorithm 唯一 | 信任记录变化使 SFTP 缓存失效；首次接受的真实 key 存这里 |
| `operation_sessions` | `id PK`、`timestamp_ms`、`source`、`category`、`status`、`origin`、`can_undo`、`search_text`、`payload_json` | 索引 `(timestamp_ms DESC,id)`、`(source,timestamp_ms DESC)`；排序稳定 |
| `operation_effects` | `session_id FK`、`ordinal`、`status`、`undo_state`、`payload_json`；PK(session_id,ordinal) | 实际路径/身份和逐项 undo 结果；与 session 写入同一事务 |
| `active_operations` | `id PK`、`kind`、`phase`、`updated_at_ms`、`payload_json` | 在途写入的事务产物身份与恢复事实；不是可自动重放的命令队列 |
| `import_runs` | `id PK`、`source_descriptor`、`source_revision`、`status=completed`、`completed_at_ms`、`report_json`；索引(source_descriptor,source_revision) | 只记录确认后成功提交的计划，与业务数据同事务；失败预览/事务由调用方获得报告，不留下虚假成功记录 |
| `credential_cleanup` | `secret_id PK`、`reason`、`created_at_ms` | 仅 SecretId、不含 secret；重试清理新项目的孤儿 account |

`payload_json` 对未知字段采用按 schema 明确忽略/报错的策略；AI 操作 schema 用严格字段校验。`operation_sessions.payload_json` 放标题/摘要/meta 等，不重复存整份 effects；读取时组装，以免两处明细漂移。派生 `search_text` 可重建，历史明细是事实来源。删除 session 和其 effects 在一个事务内完成。

schema使用历史状态 `success/partial/failed/cancelled/undone/undo_partial/undo_failed`，与live TaskState分开；origin为Native/LegacyImport，后者在DB约束中强制can_undo=0。effect的聚合status为ok/fail/skipped/cancelled，细分Moved/Copied等实际outcome留在typed payload；undo_state单独保存。原始时间按03保留，数据库检索列的历史时间明确为毫秒。

### 8.3 设置字段逐组映射

| 旧字段（`src/types.ts:106` 起） | 新 settings owner / 转换 |
|---|---|
| `mode/accentColor/customColorPalettes` 与 15 个 `color*` | `appearance`；mode=light/dark/auto/schedule。保留颜色和自定义覆盖值；浅深配色快照与本地时间调度由 Settings 持久化；具体 Material token 映射由 UI 章执行 |
| `blurIntensity/transparency/enableMica/enableLiquidGlass/wallpaperUrl/wallpaperBlur/enableGradient` | `appearance.effects`；读取值但只有平台声明支持时应用。`enableMica` 标记为 legacy preference，不能假称 macOS 有 Mica；wallpaper 仅存 location/受控 URL，不搬旧 asset URL |
| `fontFamily` | `appearance.font_family`；旧 `system-ui, sans-serif` 转为系统默认枚举；用户指定字体保留名称，不可用时 UI 显示未安装 |
| `gridSize/gridWidth/gridHeight/gridGap/mediaGridWidth/mediaGridHeight/mediaGridLinked/columnWidth/columnHeight/listDensity` | `layout`；缺 width/height 时用旧 gridSize。拒绝 NaN/无穷/负值，按 UI 章范围夹取并记录导入提示，不藏掉不支持值 |
| `showHiddenFiles/showPreviewPanel/enableSpacePreview/showFolderSizeInList/useSystemContextMenu` | `browser`；默认值来自旧 DEFAULT_THEME：false/false/true/true，系统菜单按平台能力 |
| `enableMultiWindow/crossWindowDropDefault` | `windows`；默认 false / copy；保留 copy/move/ask 枚举 |
| `defaultHomePath` | `startup.location: Location`；缺省 Favorites；实际本地路径与用户主页不得互相替换 |
| `language/followSystemLanguage/languageOptions` | `locale`；保留语言选择、跟随系统标志；包内容由语言资源导入规范处理，不能只存 label 声称已安装 |
| `contextMenuExtensions/terminalApp/terminalArgs/terminalScripts/customTerminalCommand` | `actions`；用户自己配置保留；外部导入执行类项全部 disabled/pending-review，不因旧 enabled=true 自动激活 |
| `aiProviders/aiActiveProvider` | `ai.providers/active_provider_id`；id/name/type/base_url/model/enabled 可存，apiKey 不进 DB；凭据单独 SecretId |
| `aiProvider/aiApiKey/aiModel/aiOllamaEndpoint` | 仅导入器认识的旧单 provider 形态；生成一个稳定导入 provider ID；普通运行只用多 provider 模型 |
| `aiOpsHistoryRetentionDays` | `history.retention_days`；默认 7，允许 1–90；名称不再局限 AI。`max_sessions` 默认 500，硬上限 1000 |
| `enableDevTools` | 旧 WebView 开关无原生等价；保留在导入报告的 unsupported 列表；新诊断能力按新 UI 章配置，不伪造浏览器 DevTools |

所有设置保存和导出都走同一个序列化出口，编译类型中不含 apiKey/password/passphrase 字段。导出包含 schema_version、app version、时间和公开设置/集合/公开连接，原生 secret 不导出。

## 9. 旧数据是只读输入，导入有预览和结果

### 9.1 旧数据清单与读取规则

四份可直接用于C12的合成参考输入和逐项预期见 [旧数据夹具README](fixtures/legacy/README.md)。它们保留旧真实schema，但没有secret；其中重复history ID和旧可撤销标记用于验证去重及只读导入。

旧 bundle identifier 为 `com.aether.explorer`（`src-tauri/tauri.conf.json:5`），但不据此硬猜或自动扫描用户数据目录。用户显式选择旧配置目录或导出的 JSON，导入器以 read-only 打开；不得读旧 WebKit/localStorage 数据库硬搬，也不得启动旧 app 帮忙自动写一个新格式。

| 旧数据 | 实际入口/键 | 新处理 |
|---|---|---|
| `settings.json` | `App.tsx:105`；`theme/favorites/fileTags/recentItems` | 导入公开 settings 和集合；键缺失不清空新项目已有值 |
| 设置备份 JSON | `settings.ts:527/565`；schemaVersion=1，可带 exportedAt/appVersion，旧 version 也读取 | 接受 schema 1 和文档规定的旧无 version 形态；未来未知 schema 直接拒绝，保留原文件 |
| `remote-connections.json` | `remote.rs:21/405`；`connections` 是数组，兼容包一层 `{connections:[...]}` | 导入公开连接，生成/映射新 ID；所有凭据标 Missing，用户在新 app 重新填写 |
| `operation-history.json` | `operation-history.ts:16/21`；`sessions:index:v1` + `session:<id>` | 导入为 `origin=LegacyImport`；强制 `can_undo=false`，忽略旧 true 标记的执行权限 |
| `ai-ops.json` | `ai-ops-log.ts:7`；`sessions:index:v2` + `session:<id>`，更旧 `sessions` 数组 | 统一为历史展示模型；与 operation-history 同 id 时优先统一历史版本，不重复显示 |
| localStorage | `theme-settings/favorites/aether-file-tags/aether-recent-items` | 只支持用户经旧 app 导出后的 JSON；不读取 WebKit 数据目录 |
| 旧远程 Keychain | service `Aether Explorer Remote Access` | 不自动读取/迁出/删除；新项目重新设置自己的凭据 |
| 旧日志、缓存、拖拽状态、2秒去重状态、在途任务 | 运行态或派生数据 | 不导入，报告说明忽略原因 |

旧 settings.json 可能包含明文 AI key（`App.tsx:388` 写完整 theme）。导入器识别后从普通数据对象立即移除，不把 key 写到 report、数据库或临时 JSON。默认不导入 secret；界面仅提示该 provider 需要在新项目重新设置。输入源字节始终不变，不在旧目录执行脱敏或删除。用户重新填写凭据时按 C08 的新 Keychain 流程存储。

### 9.2 导入事务

`inspect → normalize → plan → explicit confirm → commit → report` 六阶段。inspect 只读文件并记录 source size/mtime/格式；normalize 生成干净内存模型；plan 包含将新增/覆盖/跳过的数量、无效项、敏感字段已忽略、不可撤销历史数、未启用执行项。confirm 接受该计划；commit 前再次核对源 revision，改变则重新预览，不提交混合版本。

默认合并：收藏/标签/最近项按 Location 去重；同位置标签求并集且遵守上限；连接按来源 ID 映射新 ID，已存在的同 ID 不覆盖凭据；同次导入的Remote Location使用这份ID映射，缺少对应连接时保留可解释的不可用引用，不伪造Local路径；settings 只写用户勾选的组；历史按 import namespace + legacy session id 去重。覆盖设置组必须在预览中列出新旧值并确认。导入计划内的所有可写数据在一个短 SQL 事务提交，失败则新项目业务数据零变化；`import_runs` 成功标记与数据同事务提交。

source descriptor + size/mtime + 格式 revision 用于重复提示；它不是密码学完整性证明。导入行级 key 保证重复执行不新增副本，不为常规导入额外计算全文件 hash。部分坏条目只在预览列明且用户确认“跳过”时允许有效条目提交，不能静默吞掉后报告全部成功。

## 10. AI：请求生成计划，确认后才执行

### 10.1 Provider 行为

保留 Claude `POST /v1/messages`、OpenAI-compatible `POST /v1/chat/completions`、Ollama `POST /api/chat`；模型列表分别 GET `/v1/models`、`/v1/models`、`/api/tags`。基础 URL 解析后拼接路径；自定义 API、localhost Ollama、用户配置内网 endpoint 可用。只允许 HTTP(S) endpoint，SecretStore 在发请求前提供对应 secret，日志和错误脱敏，响应错误体截断。

保留 30 秒请求 timeout，并区分用户取消、连接错误、超时、HTTP 状态、schema 错误。AI 响应正文默认 2 MiB 上限；模型列表最多 10,000 条；不从任意长文本做贪婪正则提取。允许一层完整 Markdown JSON fence，随后必须完整解析一个 JSON 值；拒绝额外前后命令文本、缺字段、错误字段类型、未知 op 和超过 2000 ops 的计划。

单纯重命名返回名数组时，数量必须等于选中项，所有元素必须是字符串且是合法 child name；不把任意 JSON 值 `String(...)`。重命名冲突在预览中显示。请求只包含文件名/路径/类型和用户意图，不读取文件内容；隐私说明应保持这一事实。

### 10.2 计划和执行链

`ai/plan.rs` 接收选中对象的不可变快照 `ApprovedInputs`，包含真实 `Location` / identity 和用户确认的目标目录；模型 `path` 必须绑定其中某个已选对象。允许合法跨目录选择，不能通过当前目录字符串一刀限制。模型可提出新目录，但必须作为 typed `PlanStep` 被确认，后续操作用 `StepOutput(id)` 引用实际创建结果，不能把预测路径当已经存在。

操作仅为 rename/mkdir/move/trash/compress，保持旧助手功能集。计划预览逐项显示完整 source、destination、冲突策略、覆盖和不可自动 undo 原因。执行前重新校验计划 revision、授权集合和对象身份，再调用唯一 fs/transfer/archive 服务；执行过程中前置 step 失败，其依赖项标 `SkippedDependency`，独立项可以继续。取消不撤销已成功项，但清理未提交产物并保存真实 history。

已确认 `mkdir foo` 实际得到 `foo copy` 时，后续 StepOutput 自动指向 `foo copy`。任何 result 缺少 actual destination / identity 的成功项不能生成可执行 undo。Trash 不改为永久删除，无法使用废纸篓返回 `TrashUnsupported`。

## 11. 历史与撤销以真实产物为依据

历史同时覆盖 manual 和 AI；保留类别 rename/create-file/create-folder/copy/move/trash/compress/decompress/batch/other，默认 7 天、最大 90 天、默认 500 session、硬上限 1000；每页默认 20，最大 100。搜索标题/摘要/操作名/源与目标显示路径和 AI 指令，支持来源及日期闭区间；相同 timestamp 用 id 作稳定排序。

历史写入在业务提交点之后从 `OperationEffect` 构造，不能从 UI 请求构造。保存 session 和 effects 同事务。落库失败需要显示“文件操作完成，历史保存失败”，保留待写内存结果并允许重试，不能因为历史写失败重复执行文件操作。活动操作记录辅助重启识别未知完成状态；未知项不可自动 undo。

`history/undo.rs` 按逆依赖顺序执行，每一步先检查 identity + revision、目标冲突、必要目录状态，并使用同样原子不覆盖 primitive 提交。通过本次 undo 引起的路径/ctime 变化应更新后续依赖的预期状态；外部变化仍拒绝。每个 effect 的 undo outcome 独立落库，防止一个 effect 成功后再点撤销又执行一次。

| 新 effect | 默认可自动 undo 条件 | 实际动作 |
|---|---|---|
| Rename | 当前对象身份和 revision 与本次产物一致，原名称未占用 | 原子 no-replace 改回原名 |
| 同卷 Move | 当前对象一致，原目录可用且原路径未占用 | 原子 no-replace 移回，记录实际结果 |
| `CopiedCrossDevice` | 源仍保留，副本身份/revision 未变，无覆盖 | 仅把本次副本移至废纸篓；不动源 |
| 新建普通文件/副本/压缩包 | 本次唯一创建，未覆盖，身份/revision 未变 | 通过 TrashService 移至废纸篓 |
| 新建目录 | 本次目录身份一致，当前为空 | 移至废纸篓；非空时拒绝，不递归删除新加入内容 |
| 目录复制/解压多产物 | 完整产物清单不超过2000项、每项身份可校验且目录未加入外来内容；任一条件不满足明确不可自动 undo | 先校验完整清单，再逐项逆序处理已证明产物，执行每项仍复核；不直接对根递归删除 |
| Replace / Trash / 旧导入历史 / 缺身份项 | 无可靠恢复依据 | `can_undo=false` 并说明具体原因 |

存在任何失败，返回 UndoPartial 或 UndoFailed 和每项原因；已成功项不再被执行。并发两次 undo 同 session 由 session 状态锁/数据库条件更新阻止。撤销前“预览可行”不等于执行时仍可行，执行点重复检查且原子提交。历史删除、保留期到期只删除记录，不能触发文件删除或自动 undo。

## 12. 完成判据与实现顺序

按 `C01 → C11 → C02/C03/C04 → C05 → C06 → C07` 建本地路径；`C08 → C09 → C10` 建远程配置和协议；`C08+C10 → C13` 建AI网络请求；`C11+C05 → C15 → C12` 先建历史模型再建旧数据导入；`C07+C13+C15 → C14 → C16` 接计划执行与撤销。任务卡首页给出无需自行解依赖的完整串行顺序；C14在实际运行前必须接好C15，不能先造无历史的AI执行入口。

每张卡先创建指定测试文件和 fixture，再按小步骤写实现。`cargo test --test <name>` 报“no test target named”说明尚未创建测试，不是可忽略失败；报告零测试也不合格。core 所有测试使用临时根或本地可控协议服务器，不接触真实用户目录/Keychain/NAS。平台真实 Keychain、原子 syscall、废纸篓集成证据由平台任务负责，mock 通过不替代它们。

验收必须能回答：78 个命令是否逐项有归宿；目录取消是否丢弃晚结果；每次写入是否保留实际路径和身份；失败能否说明已完成副作用与残留；远程超时后 worker 是否退出；旧数据是否只读输入；新 secret 是否仅入新 Keychain；旧历史是否全部不可执行；AI 与手动操作是否共用执行服务。对应证据在 C01–C16 卡中给出具体输入与预期。
