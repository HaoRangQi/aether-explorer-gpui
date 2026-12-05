# Aether 插件平台：产品与运行边界

<spec-entry category="arch" keywords="plugins,component,sdk,workbench,store,permissions" date="2026-12-06" source="用户完整插件版本授权；docs/research/2026-12-05-plugin-architecture.md；docs/aegis/plans/2026-12-06-plugin-platform.md">

## 目标与验收

交付一个可使用、可恢复、可由外部开发者扩展的插件版本，而非演示原型：普通用户能组合工作台积木；代码插件可由独立 SDK 项目构建、验证、安装、运行、诊断、更新、停用和回退；官方功能与第三方扩展使用相同公共契约。实现后，必须以只依赖公开 SDK/文档的干净外部插件开发闭环，以及真实窗口应用路径继续找出并回修平台缺口。

主要验收：

1. 所有可选代码插件关闭时，核心浏览、任务、存储和恢复照常工作；静态配置积木不加载运行时。
2. 工作台方案能组合并持久保存布局、外观、入口和快捷键覆盖；切换、复制/导出、导入、缺包、无效配置、重启恢复均有用户可达路径。仅重排侧栏或更换配色不算完成。
3. 独立插件能注册版本化贡献，在授权范围内操作多选文件和异步任务，展示有类型的结果界面；禁用与崩溃不会泄漏贡献、替代文件操作的唯一 owner、抛弃真实运行中的操作或污染新窗口结果。
4. SDK 项目在应用仓库外构建并输出可验证包；宿主可本地安装、拒绝权限、启停、诊断、升级失败恢复与卸载；官方和第三方经过同一路由。
5. 至少开发并运行“文件校验”和交互式 CSV/JSON 预览两款独立功能插件。开发者从零开始的第二轮流程不依赖内部 crate、仓库特例或数据库捷径；遇到阻碍先修正确的框架 owner，再重跑闭环。
6. macOS 与 Windows 各有构建、包内 helper 路径和相关生命周期证据；没有实机/UI证据的平台限制必须明确保留，不能用一次跨目标编译宣称实机验收。

## 第一性约束与所有权

- 用户收到的是一个扩展平台，底下仍是完整可靠的文件工作台；插件不得复制浏览、文件身份、文件变更、任务、历史、Store 或撤销事实 owner。
- 文件读/写通过宿主向用户解释并授予的具体能力；插件只提出建议，核心仍预检、确认、执行和恢复有副作用的操作。
- 插件包声明请求，宿主记录安装来源，用户决定授权，代码签名/哈希（如后续引入）验证来源；任何一个不替代其他。`bundled` 分类不授予信任。相同 ID 的新来源不得继承先前授权。
- 一次插件激活及其全部贡献有唯一 instance/epoch；撤销、崩溃、重载必须能阻止迟到事件作用于新实例或已关闭窗口。任务属于 TransferManager/核心任务 owner；请求停用不伪造底层 I/O 已终止。
- 清单/API/WIT/IPC/数据 schema 版本分别管理。所有 IPC 消息有限长、校验、带请求关联；进程失败期间已提交操作可查询，不盲目重发。

## 方案选择

| 方案 | 价值 | 缺陷 |
| --- | --- | --- |
| 仅静态 JSON／内置 GPUI 扩展 | 轻量、无运行时依赖 | 不能承载独立算法与专属交互，也不能验证外部插件开发者闭环 |
| 插件动态库或应用内 Wasmtime | 直接集成、IPC较少 | 第三方代码与 UI 进程共享崩溃/资源边界，运行时与惰性启动拖累核心应用，停用的资源与能力边界难证明 |
| 静态积木 + 独立受监督的 Wasmtime Component 宿主 + GPUI 类型化 provider（采用） | 静态定制不启动运行时；插件代码独立构建并受能力、fuel、内存、IPC、进程和贡献撤销约束；GPUI 保持原生 | supervisor/WIT/IPC/包分发要额外验证两平台；终止进程不等于取消阻塞文件 I/O，必须由宿主任务 owner 跟踪并保留清理状态 |

### Decision Hygiene Review

- 新 owner：Core Store 持有可恢复的代码包元数据、授权、profiles 和 plugin data 的唯一记录；`aether-plugin-protocol` 定义公开契约；独立 helper 仅运行插件；GPUI 只投影贡献和 broker 用户能力。
- 既有 owner：工作台导航、Settings/Store 现有字段、TransferManager、文件 OperationPlan、平台文件读取不改为插件 owner。既有 sidebar JSON v1 仍由原 Settings/Store 路径读取；不让代码包伪装成 sidebar v1。
- 迁移与回滚：新增 Store schema v5 `plugin_registry` 表，并在一个 SQLite 事务中把 `settings.values.plugins` 导入表后从通用 settings payload 移除；通用 Settings 保存不写 plugin registry。public Settings import/export 仍呈现单一逻辑 `plugins` 字段，但 import/export 通过 Core 映射到表。新程序只有这一个可写 Registry；旧字段是一次性迁移输入，不永久双写。Store 已在迁移前备份，并继续做 foreign-key check；不支持新版 schema 的旧程序 fail closed。若迁移/包校验失败，原数据库和可工作包须保留。
- 反证场景：宿主不存在或 helper 启动失败时仍能浏览并管理卸载；恶意插件越权的 path/capability 被拒；断连时不重复提交副作用；两实例快速切换后旧结果不写新 view；升级请求更多权限或失败不覆盖可用版本/用户数据。
- Verdict：在已有用户明确授权完整实现及选定方向的前提下采用。稳定性仍受 Wasmtime/WIT bindings 实际构建、macOS helper 签名、Windows helper 打包、真实原生表格输入法/辅助功能验证限制；每个风险由实现/设备证据关闭后才扩大支持承诺。

## 产品结构

1. **基座**：沿用文件身份、能力范围、核心计划/确认/操作、任务/历史、Settings/Store、平台服务。必要的新插件任务种类纳入既有任务事实源；不另造插件任务列表。Store schema v5/v6 保存侧栏 Registry、代码包版本／来源／grants 和 workbench profiles；插件目录从 platform `AppPaths.data` 派生。首批只读计算 guest 不需要任意持久数据 API，不预建通用 scoped-data/migration 平台。
2. **声明式积木**：保留 sidebar schema v1 的读入兼容；新工作台方案只引用稳定的主题/布局/命令贡献 ID 和用户覆盖，不含可执行代码。方案不复制当前窗口的目录/选区。配置不存在、缺包或不兼容时显示缺失贡献并可切回内置默认工作台。
3. **代码积木**：首版公开一套 Rust `aether-plugin-sdk`、WIT Component 合同、独立 package/validate 工具以及版本化 manifest。激活贡献为 manifest/menu/toolbar/shortcut 声明加受限 table/document provider。不公开 GPUI Entity、内部 crate、任意 GPUI 节点树或第二条文件操作入口。
4. **宿主与安全**：主程序按需启动随平台打包的 `aether-plugin-host`，每个启用的组件对应受监管实例；helper 与主应用通过版本握手、有最大长度、单请求唯一 ID 的 stdio JSON-lines 控制协议通信。WIT host API 不绑定任意 filesystem/network/WASI；资源访问由主程序 broker 允许对当前用户明确选择的稳定文件 ID 作流式读取。禁止任意 shell、凭据读取和联网，直到各能力另行经证据开门。
5. **生命周期**：installed → permission review → enabled → starting → active → quiescing → disabled/failed。每次激活分配新的 epoch。禁用先撤入口/拒绝新请求，再取消可取消的插件计算、请求 broker I/O 停止并保持任务/资源直到真实清理，最后退出/释放 helper；已经确认的核心文件操作保留其状态和查询能力。
6. **贡献 UI**：命令按稳定 namespaced ID 多方共存，用户排序/快捷键覆盖优先；主题/layout 对每个作用域有明确提供者/合成规则；preview provider 按用户文件类型偏好选择，有内置 fallback。结果 provider 至少含空/错误/加载/受限表格、键盘可达焦点/选中/复制及大文件分批/虚拟化；GPUI 实现原生滚动、主题和输入。
7. **团队/真实使用**：官方内置插件与第三方被当作同种来源包，管理视图分来源仅作标签；包签名缺位时本地安装始终明确展示权限，无官方额外授权。首批真实插件为 SHA-256 多文件校验和 CSV/JSON 预览。插件内代码路径须通过 SDK 与 Host RPC，不复用主程序现有单项校验实现。

## 兼容边界与明确非目标

- 保持已有 Settings 普通字段、public import/export 逻辑形状、官方/我的 sidebar UI 分类、安装更新/卸载保留覆盖、折叠身份和默认侧栏行为；对 Settings JSON 导入的 `plugins.bundled` 不信任来源，所有导入包按用户安装处理。
- Schema v1 作为静态布局导入路径保留。平台 v2 的迁移采用新 Core Store schema 备份+单次复制；旧二进制见 Store 高版本明确失败且用户可备份恢复，不在旧新进程间双写。
- 不自动联网、不做商店/账户/云同步；不开任意 shell/网络/秘密/后台文件系统；不实现通用 UI DSL、插件间任意调用、任意 GPUI 注入、插件化核心文件操作。
- 不在本版顺便迁出 AI、Remote 或 Terminal；继续保留原入口/owner。大规模多文件写入留在核心实现，插件不能逐个调用单项写 API 并声称原子。

## 必须同步的架构记忆

此工作影响 public API、Store schema、插件来源/权限、运行时 owner、helper 打包和双平台边界，属于 ADR signal。实施结束须依据实际代码/测试新建或更新 architecture ADR，并同步 `DESIGN.md`、SDK reference、developer guide 与插件包 README；任何删除的旧读写路径、保留的 v1 importer 与退役触发条件须可见。

</spec-entry>
