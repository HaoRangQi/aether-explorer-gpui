# 代码插件 API 0.1

API 0.1 继续兼容。清单 v2 的准确贡献替代、包互斥，以及独立 API 0.2 压缩流见[压缩与替代指南](archive-and-overrides.md)。

更新日期：2026-12-28。本文仅说明 API 0.1；其他接口与所需 feature 见 [SDK 对照表](../../sdk/README.md)。本页对应 `aether-plugin-sdk = 0.1.0`、WIT `aether:plugin@0.1.0`、清单 `manifestVersion: 1`。[兼容约定](../../sdk/README.md#兼容约定开发分支)区分已有接口与新的能力。保存源码、`Cargo.lock` 与 SDK，升级前对已打包组件运行 `aether-plugin compat`。[快速开始](README.md)提供完整操作，[独立插件示例](../../examples/README.md)是可运行代码来源。

插件是 WebAssembly Component。它通过 SDK 接收选区快照、读取已授权的所选文件、发布进度和原生表格；无需链接 GPUI、Store 或应用内部 crate。当前不开放任意路径、网络、shell、凭据、文件写入、任意原生视图或 WebView。

组件线性内存上限 256 MiB，每次调用预算为 1000000000 fuel；超额会结束该实例，调用失败并由宿主保留诊断。fuel 衡量 Wasm 执行量，不等于字节数或毫秒；用 release 构建和真实输入验证预算。

## 清单决定入口与权限

包根目录需要 `aether-plugin.json` 与 `plugin.wasm`。以下结构来自[数据预览示例](../../examples/plugin-data-preview/aether-plugin.json)：

```json
{
  "manifestVersion": 1,
  "id": "example.data-preview",
  "name": "CSV / JSON 数据预览",
  "description": "有界读取 CSV 与 JSON，以原生表格分批显示至多 10000 行。",
  "version": "0.1.2",
  "apiVersion": "0.1.0",
  "capabilities": ["selected-files.read"],
  "contributes": {
    "commands": [{ "id": "preview-data", "title": "预览 CSV / JSON", "handler": "preview" }],
    "previews": [{ "id": "data-table", "name": "CSV / JSON 数据表", "extensions": ["csv", "json"], "handler": "preview" }]
  }
}
```

| 字段 | 合同 |
| --- | --- |
| `manifestVersion` | 整数 `1`；未知版本拒绝。 |
| `id` | 至多 128 个 ASCII 字节、至少两个点分段；每段 1～63 个小写字母、数字或 `-`，首尾是字母或数字。包的持久身份；名称不赋予官方来源。 |
| `version` | 插件 SemVer 版本；更新应递增。用户可以显式回退已保留版本。 |
| `apiVersion` | 本接口为 `0.1.0`。宿主检查 major/minor，清单、包版本、IPC 版本与数据版本各自独立。 |
| `name` / `description` | 非空 UTF-8 文本，分别至多 128 / 4096 字节，禁止 NUL。 |
| `capabilities` | 可为空；当前仅支持 `selected-files.read`，未知或重复能力拒绝。声明能力后仍需用户授权。 |
| `commands` | 至多 32 个，`id`、`title`、`handler` 必填。 |
| `previews` | 至多 16 个，`id`、`name`、`extensions`、`handler` 必填；扩展名不带点，1～16 个，仅小写字母/数字，每项至多 16 字节。 |
| 贡献 `id` | 1～48 个小写字母/数字/`-`，以字母开头，不能以 `-` 结尾；命令与预览共用包内命名空间。宿主完整 ID 为 `插件ID:贡献ID`。 |
| `handler` | 1～64 个小写字母/数字/`-`/`_`，以字母开头；传给 `Guest::invoke`，无需与贡献 ID 相同。 |

至少提供一个命令或预览；未知清单字段、重复贡献与无效字符会被拒绝。清单上限 128 KiB。`previews` 在“插件工作台”及文件信息面板按扩展名列出提供方；用户设置默认提供方后，“数据预览”动作读取该偏好并调用其 handler。停用、卸载或新版不再提供该贡献时使用内置文件信息。偏好不会自动取代 Quick Look 或系统默认打开方式，也不在文件选择变化时自动执行。

同一个 `handler` 不代表相同的选区条件。上例中，`data-table` 按清单里的 `extensions` 匹配预览；`preview-data` 命令另由包内的 [assets/aether-selection.json](../../examples/plugin-data-preview/assets/aether-selection.json) 限制为单个 CSV 或 JSON。详见[命令选区规则](README.md#限制命令适用的文件开发分支)。

## 生命周期由宿主调用

```rust
pub trait Guest {
    fn activate() -> Result<(), PluginError>;
    fn invoke(handler: String, request_id: u64, context: CommandContext)
        -> Result<(), PluginError>;
    fn cancel(request_id: u64);
    fn deactivate();
}
```

实现 `Guest` 后调用 `aether_plugin_sdk::export_plugin!(Implementation);` 导出组件。宏只在 `wasm32` 目标导出 Component ABI；本机 `cargo test` 可直接测试纯 Rust 逻辑。完整用法见[校验插件](../../examples/plugin-checksum/src/lib.rs)与[预览插件](../../examples/plugin-data-preview/src/lib.rs)。

- `activate` 在组件装载后、接收命令前调用。失败时本次激活失败，不继续执行命令。
- `invoke` 同步执行一次命令或预览。`handler` 来自清单；校验未知值并返回错误。返回 `Ok(())` 表示插件调用完成；表格完整性还由 `TableUpdate.complete` 表示。
- 当前每个组件实例串行调用；不要把请求 ID 或文件 token 缓存给后续调用。不同实例或窗口可能并存，插件不应假设全局只有一个选区。
- `cancel` 是生命周期接口，不能依赖它在任意长时间运行的计算期间及时抢占执行。长循环应持续进行有界 host 调用，传播 `Cancelled`。纯计算超额可被 fuel/监督机制中止；阻塞系统 I/O 的真实清理由宿主继续跟踪。
- `deactivate` 在正常关闭实例时调用。崩溃、强制停止或超额终止不能保证执行该回调；必要状态不能仅靠退出时保存。

停用先拒绝新调用并撤销入口；迟到结果受实例、请求与窗口上下文隔离。插件不得将进程退出等同于文件 I/O 已结束，也不得自行创建文件操作或历史事实。

## 上下文给出选区快照

```rust
pub struct CommandContext {
    pub pane_id: String,
    pub request_generation: u64,
    pub selected_files: Vec<SelectedFile>,
}
pub struct SelectedFile {
    pub token: String,
    pub display_name: String,
    pub size: Option<u64>,
}
```

`pane_id` 与 `request_generation` 标识请求来自哪个 Pane 及其代数；它们不是访问其他窗口或修改选区的 API。`token` 是本次选区对象的 opaque token，既不是路径，也不能由文件名推导。`display_name` 仅用于显示或扩展名选择。`size: None` 表示未知大小，不能据此报告确定百分比。

只使用 `display_name` 和 `size` 的插件可声明 `capabilities: []`，无需申请文件内容读取权限。token 本身不授予读取权限；`SelectedFileReader` 与原始读取接口仍要求插件声明并获得 `selected-files.read`。无权限组件的完整回验步骤见[元数据夹具](../../crates/aether-plugin-host/tests/fixtures/metadata-probe/README.md)。

宿主仅 broker 用户明确选择并允许访问的本地普通文件；目录、远程项、已失效对象或不满足权限的输入会拒绝。插件仍应检查自己支持的文件数量与类型，例如预览只接受单个 CSV/JSON，SHA-256 接受多选。

## 用有界 Reader 接入成熟解析器

```rust
// aether_plugin_sdk::host
pub fn read_selected_file(
    request_id: u64,
    file_token: &str,
    offset: u64,
    max_bytes: u32,
) -> Result<types::ReadChunk, PluginError>;

// aether_plugin_sdk::types
pub struct ReadChunk {
    pub bytes: Vec<u8>,
    pub end_of_file: bool,
}

impl SelectedFileReader {
    pub fn new(request_id: u64, file: &SelectedFile, max_bytes: u64)
        -> Result<Self, PluginError>;
    pub fn bytes_read(&self) -> u64;
}
pub fn reader_error(error: std::io::Error) -> PluginError;
```

每次原始读取的 `max_bytes` 必须在 1～65536 字节之间。偏移量以字节为单位；只有 `end_of_file` 表示 EOF。宿主校验 token、授权、请求和文件身份；读取中发生变化时返回 `FileChanged`，不要把先前结果称作当前文件结果。

`SelectedFileReader` 实现 `std::io::Read`，内部至多缓存一个 64 KiB host 块，向解析器提供连续字节。`max_bytes` 是本次插件自行选择的有限读取预算：已知大小超限时在首次读取前失败；未知大小到达预算且尚无 EOF 时返回 `ResourceLimit`。空非 EOF 块或超大 host 块是错误，不会造成无限读取循环。`bytes_read()` 只计已交给消费者的字节，不计缓冲预读。

```rust
use std::io::Read;
use aether_plugin_sdk::{SelectedFileReader, reader_error};

let mut reader = SelectedFileReader::new(request_id, file, 32 * 1024 * 1024)?;
let mut buffer = [0_u8; 64 * 1024];
loop {
    let count = reader.read(&mut buffer).map_err(reader_error)?;
    if count == 0 { break; }
    // 在这里增量计算或解析 buffer[..count]，不要无限追加到 Vec。
}
```

通过 `std::io::Error` 包装时，`reader_error` 保留原 `PluginError` 的 code。第三方解析器若只返回字符串或自己的错误类型，应单独保留原 Reader 错误，再优先返回它；[预览解析入口](../../examples/plugin-data-preview/src/parser.rs)演示了这一点。不要把用户取消降级成普通解析错误。

## 进度是单位明确的快照

```rust
// aether_plugin_sdk::host
pub fn publish_progress(progress: &Progress) -> Result<(), PluginError>;
pub struct Progress {
    pub request_id: u64,
    pub phase: String,
    pub completed: u64,
    pub total: Option<u64>,
}
```

同一阶段的 `completed` 与 `total` 必须使用相同单位；例如字节或已加载行数。`phase` 非空且至多 128 UTF-8 字节，`completed` 不大于已知 `total`。未知总量用 `None`。取消、撤权或传输失败时传播错误，不继续向失效请求发布。请求/任务身份由宿主维护，插件只报告当前工作。

## 表格使用增量行，不发送 UI 树

```rust
// aether_plugin_sdk::host
pub fn publish_table(request_id: u64, update: &TableUpdate)
    -> Result<(), PluginError>;
pub struct TableUpdate {
    pub title: String,
    pub columns: Vec<TableColumn>,
    pub offset: u64,
    pub rows: Vec<TableRow>,
    pub complete: bool,
}
pub struct TableColumn { pub id: String, pub title: String }
pub struct TableRow { pub id: String, pub cells: Vec<String> }
```

首批 `offset` 为 `0`，之后等于此前已发布总行数；后续批次重复同一份列定义。每行的 `cells` 数等于列数，行 ID 在本次表内唯一且稳定。最后一批设置 `complete: true`；空数据也要发送一批带列定义、零行且完成的更新。中途失败不能把已发布的部分表格标为完整。

| 预算 | 当前上限 |
| --- | --- |
| 单个 update | 128 行、64 列 |
| 单个 cell | 16384 UTF-8 字节 |
| 表标题 / 列标题 | 非空，256 / 128 UTF-8 字节 |
| 列 ID / 行 ID | 非空，64 / 128 UTF-8 字节 |
| 单个 IPC frame | 包含 JSON 转义、字段和换行，总计 1 MiB |
| 宿主累计结果 | 10000 行、16 MiB 表格数据预算 |

行数与 cell 都合规，不代表 frame 一定合规。示例额外把每批原文收紧到 96 KiB，并考虑 JSON 转义的最多 6 倍膨胀；预览还将总 cell 文本限制为 8 MiB。超限应返回明确错误，不能无限缓存或静默截断。

发送前的参数／单帧预算检查拒绝一次调用时，该批次没有进入结果流；组件可以缩小批次、修正数据，再以原 `offset` 提交。已成功发布的批次不能重发。累计结果超限、错序或重复行 ID 由 supervisor 终止调用，取消、撤权及传输 I/O 错误也应直接结束。可复现的公共 SDK 反例见[输出恢复夹具](../../crates/aether-plugin-host/tests/fixtures/stream-recovery/README.md)。

宿主投影为原生表格，提供本地筛选、点击列名排序、列宽调整、虚拟滚动、选中行与复制。每次打开另一项任务会重置筛选；本窗口的任务与结果可从工作台回选，数据继续由统一 TransferManager 持有。导航收起结果投影，迟到结果不会重新覆盖文件列表；窗口关闭时取消该窗口的全部未完成插件任务。筛选和排序针对已加载的有界结果；目前没有反向调用 guest 的 filter/page options。插件需要完整自定义界面、远端分页或额外输入时，应先扩展公开 typed contract，不能导入 GPUI 或绕过宿主直接操作窗口。

## 错误保留稳定类别

```rust
pub struct PluginError { pub code: ErrorCode, pub message: String }
pub enum ErrorCode {
    Cancelled, PermissionDenied, FileChanged,
    FileUnavailable, ResourceLimit, Failed,
}
pub fn failed(message: impl Into<String>) -> PluginError;
```

`failed` 构造 `Failed`；其他类别用结构体明确构造。错误消息上限 4096 UTF-8 字节，应指明用户能处理的原因，避免原始文件路径、凭据或整份文件内容。

| 类别 | 插件处理 |
| --- | --- |
| `Cancelled` | 立即结束本次调用；不要吞掉、当成普通文件失败后继续。 |
| `PermissionDenied` | 提示审阅所选文件读取授权；不得尝试其他路径绕过。 |
| `FileChanged` | 本次文件结果失效；提示重新选择/运行，不发布有效校验。 |
| `FileUnavailable` | 文件已消失、打不开或当前不可用；多文件算法可显示逐项错误并继续其他文件。 |
| `ResourceLimit` | 输入、内存或输出预算超限；说明限制，不能称为完整结果。 |
| `Failed` | 无更具体类别的参数、解析或执行失败。 |

## 开发、诊断与兼容检查

插件在应用外构建；SDK 包含公共 WIT，不要求复制或修改应用的 WIT。`cargo component` 可根据 SDK 生成的 Component metadata 组装组件，示例无需私有 binding 文件。固定 Rust 1.99.1、`cargo-component` 0.21.1、SDK 与 `Cargo.lock`，用 `--release --locked` 生成分享用组件。debug 编译包含较多指令，相同数据可能先触发 fuel 限额。

安装、重新安装、授权、撤权、停用、回退与卸载都使用[快速开始](README.md)所列界面。重新安装同 ID 走更新路径；“官方提供”只隐藏已安装的相同 ID、相同版本，异版本保留显示版本号的手动安装入口，不自动比较新旧或继承权限。用户安装／更新一次审阅准确权限、互斥影响并启用；回退仍停用，需重新审阅授权。底层 `review_install`／`install` 保留未授权 staging 合同，用户界面使用 `review_install_enabled` 将安装、授权和启用放入同一确认计划；新版本不复用旧授权或替代绑定。不要通过手工编辑数据库改变插件状态。出现问题时使用“设置 → 插件 → 刷新插件与诊断”查看最近错误；当前不承诺持久日志文件路径。

公开能力调整必须同步 SDK、示例、清单验证、参考文档与真实 helper 测试。主程序/插件之间的 IPC 是宿主实现细节；开发者只实现上述 SDK/WIT 语义，不自行输出 stdout 控制消息。组件构建、宿主运行和目标平台原生 GUI 是三项不同证据，Windows 原生桌面与辅助功能验收仍需目标设备。
