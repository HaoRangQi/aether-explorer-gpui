# 03 · 共享契约：先固定数据和责任，再写 UI

本文件是新项目 `aether-explorer-gpui` 的跨模块契约。现有项目仅是读取参考；没有旧 Tauri adapter，也不改旧 DTO。下列类型是新工程的设计规范，尚未编译为应用代码。字段可以按任务拆成多个文件，语义不得由各执行者自行改写。

应用服务方法名、输入输出和更新状态另见[服务接口清单](references/api-contracts.md)；数据库schema见04。

## 1. 依赖方向与字段 owner

| 对象 | 唯一 owner | 消费者 |
|---|---|---|
| 路径、元数据、错误、任务、操作效果 | `crates/aether-files/src/domain/` | 三个 crate |
| 文件扫描、名称筛选与路径历史 | `aether-files` | 应用服务和 GPUI |
| 皮肤包解析、布局与注册表 | `aether-skin` | 设置适配、GPUI 和插件开发工具 |
| 传输、归档、远程、AI、历史、设置 | `aether-core` 的领域模块 | 应用服务 |
| SQLite schema、迁移和事务 | `aether-core/src/storage/`，详见 [04](04-core-and-data.md) | settings/collections/remotes/history/import |
| `SecretId`、`SecretStore` | `aether-core/src/secrets.rs` | 远程、AI、Keychain 实现 |
| 跨系统 DTO 与窄 trait | `aether-core/src/platform.rs` | macOS 实现、mock |
| NSView、窗口句柄、原生预览实例 | `aether-platform-macos`，主线程使用 | GPUI 应用装配 |
| 标签、选择、焦点、滚动位置 | `aether-gpui/src/state/` | UI 各视图 |
| Material Scheme 与字体覆盖 | `aether-gpui/src/theme/` | 所有窗口和控件 |

`aether-core` 不导入 Tauri、GPUI、NSView；`aether-platform-macos` 依赖 core；`aether-gpui` 装配两者。平台实现不引用 UI crate。不要引入第四个消息代理、HTTP 本地服务或全局“万能 manager”。

## 2. 路径与文件身份

目标文件：`core/src/domain/location.rs`、`entry.rs`、`identity.rs`（这里 `core/` 简写为 `crates/aether-core/`）。

```rust
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConnectionId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TagId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CollectionId { Favorites, Recent, Tag(TagId) }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Location {
    Local(PathBuf),
    Remote { connection: ConnectionId, path: String },
    Collection(CollectionId),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EntryKey(pub Location);
```

约束：

1. Local 内用 `PathBuf`/`OsString`，显示时才 `to_string_lossy`；不能拿显示字符串执行文件操作。macOS 非 UTF-8 文件名必须可浏览、选取、复制；遇到只能接受 UTF-8 的外部接口，明确报不支持该操作，不替换名字后执行。
2. Remote path 使用协议的路径语义；服务器返回不能无损表示的名字要显示可解释错误，不伪造同名本地文件。连接 ID、host、port、base path、secret 引用分离；不要以拼接 URL 代替连接身份。
3. Collection 是查询位置。它不是可以传给 `std::fs`、终端或远程客户端的路径；用户在收藏中选择的真实条目仍有 Local/Remote key。
4. `EntryKey` 仅是当前定位键，不是长期对象身份。重命名后更新 key，并依据实际返回的目的路径更新收藏/选择/历史。
5. 用 Unix dev+ino、种类、长度、mtime（精度保留）等构成 `ObjectIdentity`。这些字段用于并发变更和 undo 前置校验，不声称提供文件内容的密码学真实性。不要为普通浏览全盘计算哈希。
6. 持久化本地路径用显式的 `PathRecord { platform: "macos", bytes_base64: ... , display: ... }`；`display` 是辅助显示，读取操作只使用解码字节。导入旧 String 路径按 UTF-8 转为字节。解析器拒绝 NUL，叶名称拒绝 `/`、`.`、`..`。

`FileEntry` 必须包含：`key: EntryKey`、`name`（保留本地原始名字）、`display_name`、`kind: FileKind`、`size_bytes: Option<u64>`、`allocated_bytes: Option<u64>`、`modified/created/added/last_opened: Option<Timestamp>`、`is_symlink`、`capabilities: EntryCapabilities`、`identity: Option<ObjectIdentity>`。`Timestamp` 用带符号 Unix 纳秒（内存 i128）；DB 可拆 seconds+nanos，不能以本地格式化日期作为排序键。目录大小未计算为 None，不能写“0 B”。文件类型可以保持扩展名分类，但 UI 不得称它为内容检测后的可信 MIME。

## 3. 错误与动作能力

目标：`core/src/domain/error.rs`。

保留现有 `PermissionDenied/NotFound/DiskFull/Busy/InvalidPath/Conflict/Cancelled/TrashUnsupported/Internal`，新增 `Unsupported/Authentication/HostKeyUnknown/HostKeyChanged/ResourceLimit/SourceChanged/Network`。错误携带稳定 `code`、可选 Location、脱敏 detail、可选建议动作；UI 根据 code 翻译。日志不得含密码、token、Keychain value 或完整 AI 请求正文。

`EntryCapabilities` 明确 open/preview/copy/move/rename/trash/read_children 等动作可用性。当前远程协议迁移范围为连接与只读浏览，Remote 禁用本地写入、AI 文件修改、Quick Look 本地调用。磁盘挂载后的 `/Volumes/...` 属 Local，不能因其来自网络盘就误归 Remote。

“本机文件管理器可以操作用户选择的任意可读写路径”是产品能力。操作授权来自用户实际选择和明确计划，不新增一个只能访问某根目录的全局 sandbox 来破坏功能。AI、归档输出和外部输入各有自己的受限契约。

## 4. 目录请求、取消与任务线程

目标：`core/src/domain/task.rs`；`gpui/src/services/runtime.rs`、`directory_controller.rs`。

- 一个应用进程持有一个 Tokio runtime 和共享 `AppServices`。GPUI 主线程只修改 entity/UI 状态；不调用 read_dir、blocking SSH、SQL 或 `Command::output`。
- `CancelToken` 为可 clone 的 `Arc<AtomicBool>` 包装；`cancel()` 幂等。阻塞操作在条目循环、分块复制、网络读写可中断边界检查它；不能把“UI 停止等待”写成“底层工作已取消”。
- `OperationContext` 包含 token 和类型化进度 sink；sink 不直接捕获 GPUI entity。应用通过有界通道消费消息，再在 UI context 更新视图。
- 初始资源预算：目录/metadata 4 路、缩略图 4 路、文件传输 2 路、远程每连接 1 路且全局 4 路。它们是待基准调优的默认值，不是实测最佳值。Semaphore 在提交 blocking job 之前获取；不得无限 spawn 后排队。
- 每个 `RequestScope { tab_id, pane_id }` 的 generation 单调递增；事件携带 `RequestKey { tab_id, pane_id, generation }`。只接收当前scope和generation。Miller每列有独立scope，展开一列不能取消其他列；移除后代列取消对应scope，根导航取消该Tab原有各列及preview。取消旧请求后释放观察者和任务句柄。
- 首批目录事件 256 条；进度最多每 50 ms 合并一次，通道容量 8。扫描暂存模型与最终排序分离，首批可按扫描顺序显示“正在读取”；扫描完成后一次稳定排序。点击排序/搜索期间必须保持选择按 key，而不是按旧 index。
- 同一个目录存在多个窗口订阅时共享 watcher/目录源，UI 状态各自保存。不可在每窗口复制一套传输队列或数据写入 owner。

目录事件为 `Batch { request, entries }`、`Finished { request, total, warnings }`、`Failed { request, error }`。错误发生在已返回部分条目之后，保留已得条目并显示 incomplete；不要把不完整目录伪装成完整成功。

## 5. 传输、操作结果和撤销

目标：`core/src/transfer/`、`operations/`、`history/`。

`TaskState`：Queued → Running → Cancelling → Cancelled，或 Running → Succeeded/Partial/Failed。取消与完成竞争时，以已提交效果为事实；不得为了显示 Cancelled 撤销已提交的用户目标。任务可含零个或多个 item outcome。

每个 `OperationEffect` 至少包含：操作 ID、item ID、动作类型、原始 source、实际 destination、source_before/after identity、destination_before/after identity、结果、是否保留源、错误、可逆性及其原因。`keepBoth` 必须记录真实生成名字；AI 后续步骤与 undo 消费实际结果。

结果必须区分：Moved、Copied、CopiedCrossDevice、Renamed、Created、Trashed、SkippedSameDirectory、SkippedConflict、Failed、Cancelled。保留当前跨设备语义：EXDEV 降级只复制且源保留，结果为 CopiedCrossDevice，不显示“移动完成”。要改变为复制后删源必须另立产品任务，本迁移不改变。

冲突策略 Abort/Replace/KeepBoth/Skip 由用户明确选择。Replace 需要 staging、旧目标保留和提交失败处理；同目录 move 是 skipped，不删源。普通新建必须原子 create_new；不能先 exists 后 truncate。旧 `duplicate_as_alias` 实际复制，迁移后名称为“制作副本”，不伪称 Finder alias。

新项目 undo 仅针对具备完整 effect 与当前身份校验的可逆操作。请求执行时再检查，不依赖预览时的检查。无法证明为本次创建且未被用户修改的文件不做删除式 undo；给出拒绝原因。导入旧历史一律是只读记录，不继承 `canUndo/canRollback`。压缩覆盖旧目标不能宣称通过删除输出完整撤销。Trash 的可恢复标识没有可靠取得时，不生成假的恢复动作。

## 6. 平台边界

目标：`core/src/platform.rs` 和 `platform-macos/src/`。

| DTO / trait | 约定 |
|---|---|
| `TransferIntent` | Copy / Cut；只在应用内部拥有Cut语义，向Finder发布文件URL代表Copy |
| `ClipboardSnapshot` | paths: Vec<PathBuf>、intent、change_count、可选internal_token；paste前核对change_count和source identities，外部改剪贴板立即作废内部Cut |
| `WatchEvent` | root、Changed/Renamed/Removed/RescanRequired、可选相关路径；事件是失效提示，重新scan确认，不从事件直接编造磁盘真相 |
| `PreviewRequest` | entry key、identity/mtime、目标像素尺寸、kind、request scope+generation；旧scope/generation或不同entry结果不可覆盖新选中 |
| `PreviewMetadata` | kind、尺寸、duration、缩略图缓存文件或结构化错误；不含NSView |
| `TrashService` | 移入废纸篓，返回成功或TrashUnsupported/PermissionDenied；无永久删除fallback |
| `AtomicFs` | 最小写入原语：锚定目录句柄、no-follow子目录遍历、独占新建、原子no-replace提交。具体职责见下文 |

`PreviewHandle/NSView/AVPlayerView/PDFView` 留在macOS主线程对象，不能塞进 `Send`任务、core DTO或数据库。剪贴板和窗口API遵守AppKit主线程约束；耗时图像生成/元数据读取排后台，最终原生view创建回主线程。

`AtomicFs` 由C01/P01协作固定签名，采用关联目录句柄类型，叶名称为 `&OsStr`，文件句柄为 `std::fs::File`。必需操作：`open_root`、`open_child_no_follow`、`create_new_file`、`create_new_dir`、`rename_no_replace`。应用允许用户选择正常symlink目标目录，`open_root`一次解析并锚定；归档内部路径和锚定目录之后的子链不跟随现有symlink。平台只封装 openat/no-follow 与 macOS exclusive rename 系统调用；事务、冲突策略、EXDEV、产物清理归core。不要用 `canonicalize + starts_with + exists` 冒充竞态安全。

`SecretStore` 在 `core/src/secrets.rs`，以 `SecretId` 执行 get/set/delete；macOS实现Keychain，测试用内存mock。plaintext只短暂传入网络客户，禁止Serialize。新服务命名 `com.aether.explorer.gpui`，旧app凭据不自动继承。

## 7. UI状态、命令与主题

- `AppState`：共享settings、connections、transfer registry、store、窗口目录；没有每窗口一份的持久化owner。
- `WindowState`：tabs、active_tab、焦点路由、dialogs；仅当前焦点窗口处理菜单/快捷键。
- `TabState`：Location、back/forward、display_mode、sort/group/filter、entries、selection、scroll、column branch、load generation。
- `SelectionState`：选中 EntryKey 集合、anchor、focused key；Miller展开branch独立，点祖先普通文件裁掉后代列；preview依据最后真实选中及其来源列。
- 菜单、快捷键、工具栏、上下文菜单调用同一个typed `AppAction` 路由；文本输入聚焦时Cmd+C/X/V/A属于文本编辑，IME composing时Enter/Escape先交输入框，不能触发文件重命名提交或全局导航。
- 一个app的Material Scheme是单一真源，Light/Dark/Auto、seed、contrast、自定义15色覆盖、font、scale组成偏好。先更新Material与Kit theme bridge，再通知所有窗口；表格hover/active/stripe等额外角色显式映射。
- 不能让 `init_component_theme` 重写字体后再由页面各自硬盖；字体覆盖统一由theme owner及必要的最小Material补丁承担。细节见[05](05-ui-and-material.md)。

## 8. 契约验收最小用例

| 输入 | 必须观察到的结果 |
|---|---|
| 收藏位置点击一项，再复制 | 发给core的是真实Local条目，绝不传aether://favorites |
| 10MB与2MB按大小升序 | 2MB在前；不按“10”字串排在“2”之前 |
| 导航A后立即B，A慢返回 | B保留，A结果丢弃，A工作收到取消 |
| 网格选第1与第100项后排序 | 同两个key仍选中，index改变不改变对象 |
| 同名keepBoth复制 | effect/UI/历史均指向实际新名称 |
| EXDEV模拟 | CopiedCrossDevice + source_retained=true |
| 操作后替换目标inode，再undo | SourceChanged，目标不被覆盖/删除 |
| 从旧JSON导入canUndo=true | 历史可查看，undo不可用，源JSON不变 |
| 复制文件后外部应用改剪贴板 | 内部Cut token失效，不移动旧文件 |
| 后台完成时窗口已关 | 任务服务记录结果，UI weak handle失效即退出，不panic |

这些用例在C/U/P任务卡落为测试。其他章节需要改变本文件语义时，先修同一个契约和所有消费者，再执行后续任务；不要增设兼容分支掩盖不一致。
