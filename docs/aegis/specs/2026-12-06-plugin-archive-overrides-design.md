# 压缩插件与显式功能替代

<spec-entry category="arch" keywords="plugins,archive,zip,overrides,conflicts,permissions,cas" date="2026-12-06" source="用户要求压缩插件化及第三方覆写/互斥；237e33b；crates/aether-core/src/archive.rs:269；crates/aether-plugin-runtime/src/installation.rs:101；crates/aether-core/src/plugins/code.rs:135">

状态：**按用户在路线说明后的继续指令进入实施，尚未交付**。当前可运行交付仍是 macOS build 24（`237e33b`）。本文固定所说明的真实 Wasm 编码、Core 事务、显式替代与无静默回退路线及其兼容变化；不把设计或文档检查视为功能交付。

## 要交付的行为

1. 官方 ZIP 压缩是可安装、授权、选用、停用、更新、回退和卸载的独立 Wasm 包；ZIP header、Deflate、central directory 和 ZIP64 编码实际在插件中完成。
2. 第三方可用公共 SDK 实现另一个 ZIP 编码器，也可声明替代具体命令／预览贡献，或与某些代码包互斥。用户能在生效前看到并确认影响。
3. 同 ID 更新、同功能提供方选择、精确贡献替代、整包互斥和重载自身各有明确语义；插件不能通过名称、安装顺序或声明自行抢占。
4. 手工、快捷键、菜单、跨窗口及 AI 压缩共用解析和执行边界。停用提供方后，不暗中调用旧 Core 编码器。
5. 完成第一版后，从仓库外独立开发替代压缩与命令插件，在真实宿主和应用中使用，并修复发现的平台问题；以 macOS 新包和证据交付。

本轮不迁移解压算法，不开放通用内部函数 hook、前后置拦截链、任意 GPUI／文件系统／网络／shell，也不恢复 Windows 构建或 VM。现有主题／布局的选择模型保持；本次包互斥作用域为代码插件。

## 当前事实与设计驱动

| 当前事实 | 对设计的约束 |
| --- | --- |
| Core `archive.rs:281–399` 同时枚举源与编码 ZIP；`operations/execute.rs:435–544` 持有暂存和提交 | 只迁编码，不能复制事务或把临时路径交给 guest |
| 压缩 PlanItem 的 source 为空；GPUI `views/file_tasks.rs:80–85` 只汇总 PlanItem 路径 | 新链路必须补齐压缩源任务路径，不能只接一个插件按钮 |
| AI `ai/plan.rs:627–638` 直接调用 Core 执行 API | 必须同时迁移 AI 消费端，避免绕过用户提供方选择 |
| API 0.1 只读普通文件并要求完整表格；TransferManager 区分文件和表格任务 | 压缩采用独立 archive 调用，仍由文件任务执行，不能伪装成表格结果 |
| 贡献 ID 已限定命名空间，handler 可被 command／preview 共用 | 替代以准确贡献身份为单位，不能匹配标题、扩展名或 handler |
| Runtime change 在执行时取最新 revision，再 CAS 保存 | 新确认必须绑定用户看见的 revision 和包内容身份，不能仅防写丢失 |
| Runtime 撤销只检查包 enabled／hash／grants | 精确替代还要撤销失效贡献和提交权，不能只隐藏旧入口 |

现有七包的 v1 清单、0.1 WIT、普通文件读取和表格合同不变。旧设计中的“本版不插件化核心文件操作”在**压缩编码实现**这一处提出修订；文件身份、预检、确认、变更、恢复、任务和历史继续属于 Core。

## 路线选择

| 路线 | 最强理由 | 判断 |
| --- | --- | --- |
| 插件声明按钮，仍调用 Core ZIP 编码 | 改动最少，直接保留现有算法 | 不能替换压缩行为，无法验证写入型公开 SDK，不能满足本次要求 |
| guest 获目录／临时文件路径，自行枚举与写盘 | 容易接入现成库，表达能力广 | 破坏锚定身份、授权、清理与提交边界；泛化文件系统权限超出需求 |
| **Core 控制输入流与唯一暂存输出，guest 真正编码** | 可复用成熟 ZIP 库，同时保留现有文件事务 | **推荐**；增加有界 archive 合同、输出校验和提供方撤销检查 |

全量返回 ZIP `Vec<u8>` 也不采用：其内存随归档增长，违反现有 256 MiB guest 隔离边界。现用 `zip = 9.8.2` 的 `ZipWriter::new_stream(Write)` 已支持顺序输出，无需暴露 Seek。

## 版本与依赖边界

| 层 | 提议合同 |
| --- | --- |
| 清单 v1 | 继续严格接收现有字段、API 0.1 和 capabilities；不猜测替代关系 |
| 清单 v2 | 增加 `archiveEncoders`、贡献级 `replaces` 和包级 `conflicts`；未知字段仍拒绝 |
| API 0.1 | 保留原 WIT world 和现有 SDK 顶层导出；v2／0.1 可声明命令和预览关系，不能声明 archive 能力 |
| API 0.2 | 独立 `aether:plugin@0.2.0` world，保留读取／表格并增加 archive 接口；v2／0.2 才可声明 archive |
| SDK | 保留当前 0.1 导出与示例构建合同；新增 `archive` feature 和独立 `v02` 导出，归档示例显式选用，不给旧示例换 ABI |
| Host IPC | 版本升级为 2，支持显式 API 协商和 archive 消息；旧 guest 经新版 helper 的 0.1 bindings 运行。主程序／helper 版本不匹配即报告，不能降级执行写操作 |
| Store | schema 7，先备份再事务迁移；沿用唯一 `code_plugin_registry` 行及其 CAS，不新增第二份插件配置 |

清单版本、包 SemVer、guest API、IPC 和数据库 schema 分别验证。新包至少有一个 command／preview／archive contribution；v1 的原约束保留。

Core 只定义 `ArchiveEncoder`／受限流和提供方事实，不依赖 Runtime／Host。Runtime 实现调用适配器；Host 只执行对应 WIT；SDK 只依赖公开 bindings。压缩插件仅依赖公共 SDK 与 ZIP 库。

## 声明与冲突语义

### 1. 命名功能提供点

首个受管提供点固定为 `archive.create.zip.v1`。`archiveEncoders` 每项具有 `id`、`name`、`handler`、`slot`；本版一个包最多 4 个，贡献 ID 与 commands／previews 共用现有命名空间。未知 slot 或 API 不兼容拒绝安装。

同 slot 的包可以同时启用，但同一作用域最多选择一个提供方。启用不等于选用；用户显式“启用并用于 ZIP 压缩”或单独选择。没有选择时显示“请先选择压缩插件”，绝不按官方身份、最高版本、安装时间或枚举顺序自动决定。失效选择保留诊断，不自动选择另一包。

提供方替换只改变受管压缩入口；旧包的其他贡献继续可用。插件不需要为普通同 slot 竞争声明整包互斥。

### 2. 精确贡献替代

每个 v2 贡献可有最多 16 项 `replaces`，目标包含 `{kind, pluginId, contributionId}`，kind 为 `command`、`preview` 或 `archive-encoder`。本版只允许同 kind 替代；archive 还须同 slot，preview 须支持目标的全部扩展名。目标包未安装时显示待满足诊断，不自动安装或提前激活替代。

例如第三方 command 可声明替代 `example.checksum` 的 `command/calculate`；声明只进入影响候选。用户确认后才建立“目标贡献 → 替代贡献”的 binding，绑定双方实际 package hash。相同标题始终允许共存；v1 包可作为被替代目标，但不会被推断成替代者。

直接调用、命令排序引用、预览偏好和已有入口均向 Core 解析准确贡献。已绑定目标的调用路由到明确的替代贡献；UI 显示原入口及“由 X 提供”，避免两个同功能按钮。第三方自己的贡献保留其独立 ID。准确目标 alias 仅在目标包仍启用、获授权且内容身份匹配时生效；目标停用不会被替代关系重新启用。取消或失效替代可以恢复原贡献，前提是原包仍启用且获授权。

本版不做隐式传递替代：拒绝活跃的自环、环、链和同目标多替代者。A 声明替代 B，不获得 B 原先替代 C 的资格。出现链时，影响预览要求先解除旧 binding，或新包另行直接声明并由用户确认 C；不暗中展平。未来需要组合中间件时另立执行合同。

归档 slot 选择与精确替代分开：任意兼容编码器都可在宿主选择器中被用户手动选为 ZIP 提供方；`replaces` 只提供对具体目标的替代意图和可审阅快捷操作，不限制用户主动更换兼容提供方。它绝不把对 B 的声明自动应用到 C。

### 3. 整包互斥

v2 根级 `conflicts` 是至多 16 个准确插件 ID，不使用通配符。任一方声明即构成对称“不能同时启用”约束；拒绝自身和重复 ID。A 声明与 B 互斥，无论先启用谁都要检查。

影响预览列明必须停用的包、将丢失的其他入口、失效的 ZIP 选择／预览默认及将取消的调用范围。用户可以取消，或明确“停用 B，并启用 A”。声明本身不能执行停用；guest 没有管理其他插件的 API。包级互斥不清除对方已授予的权限，除非用户另行撤权。

### 4. 不同冲突分别处理

| 场景 | 行为 |
| --- | --- |
| 同 ID 新版本／同版本不同字节／手动降版 | 明确展示被替换包；安装后停用、清权、保留一个 previous；不继承替代同意 |
| 同内容重新安装 | 仍展示会停用并清权的现有安装行为；无静默授权续用 |
| 同标题命令 | 独立贡献并存，以插件名称／ID 区分 |
| 同扩展名预览 | 保留既有多提供方及每扩展名显式默认；普通重叠不是包冲突 |
| 精确贡献替代 | 仅批准的目标被路由替代，其他贡献保持 |
| 整包互斥 | 只有用户批准的停用集合与新启用一起提交 |
| 停用／卸载替代者 | 清除其生效权；不重新启用曾因互斥而停用的包；ZIP 不自动回退 |
| 更新／回退 | 新 hash 不继承 grants 或替代 binding；必须重新审阅；目标包更新也使旧精确 binding 失效 |

无法从任意 Wasm 算法判断两个未声明功能是否相同。可靠保证限于受管 slot、准确贡献、声明关系和宿主所有入口的统一解析。

## 审阅计划、原子生效与重载

Core 生成纯数据 `PluginChangePlan`：`expectedRegistryRevision`、操作种类、候选与受影响包 ID／版本／hash、授权差异、明确的 binding／停用变化和丢失入口。运行任务数量是展示时快照；确认覆盖准确的贡献范围，之后新启动的同范围调用也会被撤销。

提交时 Runtime 在既有 updates 锁内读取最新 Registry，要求 revision 和包 hash 与审阅计划相符，并重新计算稳定影响。过期则返回 Conflict 并重载，不自动把用户同意应用到新包。Core 在 clone 上完成变更，验证整份最终状态，一次 CAS 提交。不能先停旧包再另写启用新包，也不能持有数据库锁等待 UI。

安装新 ID 默认停用，安装前可展示未来启用冲突；同 ID 安装的停用／清权副作用必须在确认前列出。安装激活探测只能使用无文件 token 的受限上下文；失败或确认过期不能改旧 Registry。

Registry 持久化包括 format 2、一个 ZIP 选择和至多 128 个准确替代 binding。binding 记录双方内容身份；它不是授权。关系不满足时形成可展示的 dormant 状态，不使所有插件管理失效，也不能继续调用失效目标。结构错误、越权启用、活跃冲突／环仍拒绝保存。schema 7 迁移为空选择／空 binding，不自动启用新压缩包。

旧 v6 二进制打开新库明确拒绝；还要在迁移事务中建立 INSERT／UPDATE／REPLACE 写屏障，防止已打开的旧连接覆盖不含 format 2 的 Registry。备份、外键与完整性验证沿原迁移路径。

“重载”是宿主管理动作：当前实现每次调用已启动独立 helper，不增加驻留实例池。重载某包取消其旧调用、使运行代失效，等待真实退出后下一次调用新实例；字节与已审阅 hash 一致才保留 grants 和 bindings。磁盘字节改变则要求重新安装。插件自身不能以此修改自己的包、续权或重载别的插件。

Profile 仍只保存布局／外观／入口顺序；导入、恢复和方案切换不能携带执行授权、精确替代同意、停用列表或 ZIP 生效选择。

## 压缩输入、输出与事务

### 调用和权限

新增独立 `archive-input.read` 与 `archive-output.write`，二者均需声明并获用户授权。前者仅允许本次确认输入树的有界流，后者仅允许本次 Core 私有暂存输出；旧 `selected-files.read` 不能获得目录递归或任何写入权。

名称对话框冻结来源、输出位置和提供方 ID／hash／贡献／解析代数，沿原预检执行。UI 在名称窗展示提供方，不为每次正常压缩新增重复确认；缺包／未授权时引导管理。大小写无关识别 `.zip`，不把 `ARCHIVE.ZIP` 再补一个后缀。AI 计划审阅同样显示将使用的提供方；执行前变化须重审，不能临时换人。

Provider identity 进入现有文件任务的独立 provenance，不占用当前“表格任务种类”含义的 `plugin_id`。仍经 `operation_slots`、`OperationResult`、history 与 undo；压缩任务 paths 包含全部顶层 sources 和 output。来源继续为 manual／ai，provenance 另存包 ID／版本／hash／贡献／slot；旧历史缺失该字段仍能读取。

### 受限顺序流

Core 递归、安全地打开输入，guest 接收展平条目：opaque entry token、相对成员名、kind、size、mode，链接另附 UTF-8 target 文本。Core 保留 anchored Source、前后身份检查、重复成员名拒绝和本次 output／stage 排除；不跳过其他合法 `.aether-*` 内容。不向 guest 暴露路径、目录句柄、任意 child name、最终输出位置或系统文件 API。

最小 guest host 接口为：

- `next-entry(request)`：返回下一个 descriptor 或迭代结束；上个条目尚未 finish 时拒绝。
- `read-entry(request, token, expected-offset, max-bytes)`：只读当前普通文件，1～65536 字节，严格顺序；不能用链接 token 读取目标。
- `finish-entry(request, token)`：普通文件须已读 EOF，再校验身份、完成该条目；目录／链接无普通文件读取。不能跳过、二次 finish 或重用 token。
- `append-output(request, output-token, expected-offset, bytes)`：只写 Core 创建的一个暂存文件，单块 1～65536 字节，校验精确偏移并回 ack；没有 Seek、rename、delete 或提交接口。

SDK 提供 `EntryReader` 和 `ArchiveWriter: Write`，使用成熟流式编码库。一次 guest 完成只有在枚举结束、所有条目 finish、ZIP 编码器 finish 成功后才有效。IPC 每个动作保持 instance／epoch／sequence／request 关联及 1 MiB frame 上限；无字节隐藏进 table cell 的旁路。

目录树仍为**执行时安全枚举**，不声称确认时获得完整内容快照。取消、授权／提供方撤销、源身份变化、IPC 错序、资源超限或 guest trap 均中止归档。

### 资源和输出完整性

归档独立预算：100,000 条目、深度 128、成员名 4096 UTF-8 字节、单普通文件 8 GiB、累计输入 20 GiB、输出 24 GiB；guest 内存仍 256 MiB。宿主 archive wall deadline 初值 30 分钟、fuel 初值 `10^12`，不继承只读表格的 120 秒／1024 文件限制。guest 不能调大预算；超限明确失败，绝不静默截断。实现时用注入的小预算测试边界，并测实际压缩耗时，未测量前不宣称可在时限内完成最大输入。

源流逐项记录实际大小与 SHA-256，作为归档**无损完整性**校验用途。guest 返回后，Core 在私有 stage 内顺序解码 ZIP，核对成员集合、名称／kind／大小和解码内容摘要；拒绝重复、多余、遗漏、不可解码、路径穿越、错误链接文本及额外未消费数据。链接仅校验链接文本，不跟随／落盘。沿用 Core 解码库并增加独立校验模式，不能误用当前拒绝所有 symlink 的解压预检。

校验受同一取消／字节／成员预算约束，哈希清单不超条目数上限。此处多一次暂存读取和解码是验证无损压缩的成本；不在 UI 或 guest 内复制整个归档。所有校验成功后才 `sync_all`、记录 staged journal 并进入原 commit。

### 撤销与提交的竞态

调用绑定**准确贡献／slot／包 hash 和有效授权**，不仅绑定整包 enabled。排队起跑、每次 broker I/O、结果投递及提交前均检查；Registry 变化后取消失效范围内所有调用，包含同包其他仍有效贡献时只撤相关调用。

仅“提交前查询一次”仍有检查后撤权竞态。最终检查和 Core commit 临界段必须由同一 Store 立即事务与插件 Registry 写入串行化：先读取并验证当前 lease，再执行现有最终文件提交，相关 journal 更新使用该事务或已持久阶段，禁止嵌套 Store 锁。编码／完整性扫描不持有长数据库事务。

撤权先于该临界段生效则不能提交；提交先完成则保留已完成结果，后续停用不撤销用户文件。helper 终止并 wait、实际 I/O 和 cleanup 完成之前，文件任务不报告终态或释放 operation slot。崩溃恢复保持 interrupted，不自动重放写入。

## 旧入口的明确迁移决定

`FileOperation::Compress`、Plan／ConfirmedPlan 和其他文件操作语义保持。新增显式带归档执行服务的 Core 执行入口，手工与 AI 全部迁到它。

**为杜绝无声绕过，提议退役生产 Core ZIP encoder。** 旧 `execute_operation`／`execute_recorded_operation` 及旧 AI 执行函数保留签名，其他操作照常；用于 Compress 且未注入 provider 时返回可诊断的 `archive.provider_required`，不生成 ZIP。公开 `archive::write_zip` 同样不能再成为内置编码旁路，保留弃用包装并返回该错误。直接调用这些 experimental Rust API 的压缩调用者需要迁到 provider-aware 入口；这是本次需用户审阅的兼容变化，不能标成完全行为兼容。

既有 Core 事务／race 测试改为显式注入测试 encoder；官方功能的正确性必须另外由真实 Wasm 集成验证。不能保留一个面向产品的隐藏 native fallback，或用 test fixture 冒充插件交付。Core 解压和 ZIP 读取保留，不属于被退役的编码 owner。

## 官方包与使用体验

官方包 ID `example.zip-archive`，贡献 `zip`，API 0.2，默认 Deflated，算法在独立示例工程。随 catalog 提供，首次安装／授权／选用均显式；升级旧 profile 不静默启用新能力。管理页展示“已启用／用于 ZIP／替代中／与 X 互斥／待满足／失效需重审”。

操作菜单和命名窗读取同一 Core resolution；选区和平台能力仍需符合既有本地文件条件。无提供方时入口保留并给出可操作原因及“选择压缩插件”链接；不能显示可压缩后在后台暗用旧算法。多窗口共享持久状态，陈旧确认明确失败后刷新。

精确替代确认用具体文案，例如“将由自定义校验提供‘计算 SHA-256’，原插件的其他功能保持可用”。整包互斥确认另列“将停用 X 的以下功能”。默认动作是取消；确认按钮直接说明操作，不用笼统的“确定”。大字号和窄窗可滚动查看完整影响，键盘可达。

## 实施顺序与验收依据

设计批准后按以下依赖形成详细实施计划，不将任一中间层完成视为整版完成。

| 顺序 | 责任与需要的反例 |
| --- | --- |
| 1. 公开关系与 Core 仲裁 | v1／v2 严格解析；正反序互斥；未声明同名并存；准确贡献而非 handler；自环／环／链；旧包目标；原子变更和过期确认 |
| 2. 持久化和消费撤销 | schema 6→7 备份／回退提示；旧 writer 拒绝；多窗口 CAS；更新／回退／目标变更使 binding 失效；profile 注入拒绝；在途单贡献撤销 |
| 3. Core archive I/O 与执行服务 | 目录／空项／链接／Unicode／输出在源内；输入变化／预算／重放 token／错 offset；stage 清理；提交与撤权 barrier；旧入口明确失败 |
| 4. 双 world Host、SDK、官方编码器 | 原七包二进制继续运行；新权限不被旧 grant 升级；真实 ZIP 与 ZIP64／取消／trap；输出少项／多项／坏数据；manual／ai provenance |
| 5. GPUI 和 AI 完整接线 | 安装和冲突可取消；只替代一个贡献；无 native 绕过；名称窗 `.ZIP`；任务路径／进度／取消／历史／撤销；默认提供方持久化和重启 |
| 6. 新用户独立开发与实际使用 | 仓库外仅 SDK 写 Stored ZIP 替代插件，再写替代 checksum 命令；CLI 构建／验证／打包、真实 host 与窗口安装／授权／选择／执行／停用／更新／回退／卸载，发现问题回修正确 owner |
| 7. macOS 交付 | 相关 tests、workspace 回归、Clippy／fmt、文档、release、ad-hoc／JIT、包内 helper、隔离启动和独立进程恢复；当前构建图精确清理、只保留最新包 |

输出校验不能只用插件自己生成的同一断言；真实组件须由独立 ZIP 解码器核对内容。撤权竞态以 barrier 控制两个执行顺序，不能靠 sleep。完整 UI 要实际查看渲染；外部 AX／系统合成／真实 picker 仍单列实际权限证据。Windows 全部暂缓，不计为通过。

## 意图、影响与设计自审

- TaskIntentDraft：把压缩真正迁入插件，用户能选择与替代行为；完成后用第三方开发／实际应用找问题，而非停在试探。成功依据为上表 1～7；新合同审阅前停在本文，实施后只在验收满足或真实外部依赖有明确记录时交付。
- BaselineReadSetHint：`237e33b`、原插件设计／ADR、公开 API 0.1、Core archive／plan／execute、Registry／Store、Runtime installation、SDK WIT、GPUI file_tasks／network。现有 baseline 目录没有独立快照，权威来自这些实际文件。
- ImpactStatementDraft：protocol 定合同，Core 仲裁与受限 I/O，Store 唯一持久事实，Runtime 监督，Host 执行，SDK 适配，GPUI／AI 消费。历史 manual／ai 不变；首次 archive capability、Registry format 2、schema 7 和旧压缩 API 行为变化需审阅。
- Product Risk Lens：价值是可替换的真实算法；代价是双 world、输出完整性扫描与迁移；不增加通用 hook 平台。用户需确认真正编码／显式替代／无静默 fallback 及旧压缩 API 迁移这一组合方向。
- Plan-Time Complexity Check：新增仲裁应归 `plugins/resolution.rs`，归档 broker 应归 `operations/archive.rs`；现有 execute／installation／host 仅接入，不再堆入协议、仲裁或遍历算法。实施前复核实际文件大小，只为本合同拆 owner。
- Decision Hygiene：删除“按钮即插件”和“相同标题即同功能”的假设；依赖方向仍指向 Core／protocol。移除官方包后 ZIP 应明确不可用，其他文件操作正确；精确替代后同包别的贡献仍可运行；陈旧同意、撤权后提交及 profile 续权必须失败。
- 记录审计：原平台架构／API／官方功能补齐决定为部分重叠，继续成立；本文只提出压缩编码及关系扩展，不改写旧已实施结论。新 proposed ADR 引用本文，实施并验证后才更新 implemented ADR、DESIGN、SDK 文档和状态入口。
- 自审结果：提供方选择与启用分开；缺目标／更换 hash 不自动授权；包级停用不等于单贡献替代；预览不按扩展名误判互斥；旧 API 的行为迁移明确列出。本文没有已通过的实现验收或新版本号交付声明。

</spec-entry>
