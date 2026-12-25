# 独立安全复核 — 2026-11-27

> 历史审查。后续的[独立复核](core-security-rereview.md)和[修复后回归](2026-12-25-community-and-draft.md)分别记录不同候选，当前边界见[交付状态](../STATUS.md)。

本版是当前工作目录的**独立静态审查 checkpoint**。文件系统修复及 UI 整合仍在进行，需在最终 handoff 后复核对应源码。当前不能作为发布安全验收通过结论。

**外部模型评审未完成。** 已实际尝试本机 Claude 和 Gemini CLI，均在认证阶段失败，没有模型审查输出。以下判断来自本 reviewer 对实际源码的独立阅读，不能归为 Claude/Gemini 结论。

## 范围、方法与证据边界

- Candidate：独立项目 `aether-explorer-gpui` 的当前未提交源码；各 owner 正在并行修改，没有可据以冻结本版的提交。
- 基线：`docs/migration/03-contracts.md`、`core-implementation.md`、`integration-fixes.md`、`core-security-fixes.md`、`ui-feature-audit.md`。这些文件用于确定契约；结论另行核对了当前实现。
- 实际阅读：`aether-core` 的 operations/plan、operations/execute、archive、history、import、settings、storage、secrets、ai/plan、ai/provider、ai 服务、remote 服务及 SFTP/FTP/WebDAV；macOS AtomicFs、Keychain、terminal/extension、updater；GPUI 服务装配及相关 network/native/operations/extensions/settings 调用；打包脚本与源 Info.plist。
- 仅源码检查；本 reviewer 没有运行目标应用、构建、测试、fixture 或端点探测，没有读取凭据。报告引用 owner 的测试证据时明确标注来源，不声称自己执行过。
- 用户选择任意可读写本地路径、显式配置自定义 API/FTP/HTTP WebDAV、审阅并运行 shell 命令属于正常产品权限。漏洞判断要求另有低信任输入跨越已确认对象、凭据绑定或执行边界；没有把这些正常能力本身列为漏洞。

## 当前判定

| 项目 | 当前状态 | 处理 owner / 条件 |
|---|---|---|
| SEC01 移动、撤销和 Trash 的对象替换竞态 | 静态成立，修复中的旧路径仍可见 | `core_safety`；需最终 fd/staging handoff 后复核 |
| SEC02 保存中的 Keychain account 被 cleanup 回收 | 当前修复静态通过 | root；单一共享 Store 生命周期锁，见下文 |
| SEC03 递归复制/ZIP 的 pathname 重开及 cleanup 竞态 | 静态成立，修复中的旧路径仍可见 | `core_safety`；需最终 handoff 后复核 |
| SEC04 确认计划未绑定目标父目录 inode | 静态成立，修复中的旧路径仍可见 | `core_safety`；需最终 handoff 后复核 |
| INT01 历史 UI 新建 Store 绕过共享撤销锁 | 成立，P1 数据完整性缺口，已发 root | UI owner 改用 `services.store` |
| INT02 AI 执行未纳入任务、执行日志及退出保护 | 成立，P1 数据完整性缺口，已发 root | root/UI 正接入 recorded executor 与共享 tasks |
| INT03 AI 无活动 provider 时静默选其他 endpoint | 成立，P1 隐私/产品契约缺口，已发 root | UI owner 移除 fallback，要求显式选择 |
| UPD01 安装 gate 只覆盖 prepare 入口 | 条件性生命周期缺口；未判为当前可利用漏洞 | 最终执行、AI、undo 均需 gate；当前源包无签名 feed |

P1 表示交付前需要修复的工程优先级，不等同于安全漏洞 severity。INT 项的证据不建立外部攻击者权限提升，保留为对文件数据与用户授权有实际影响的验收缺口。

## 仍开放的文件系统发现

### SEC01 — 已确认对象在最终 move/undo/Trash 前仍可被换成其他对象（medium，静态成立）

前置条件：另一个主体或并发程序能够替换所选文件所在目录中的名称，或其可写祖先；应用自身拥有该主体没有的其他文件权限。普通用户的任意路径权限不构成此发现。

在本版源码，`operations/execute.rs:204` 先按路径验证 identity，`execute.rs:267` 随后重新按路径打开 source parent，再由 `commit` rename 叶名称。`execute.rs:209` 的 Trash 同样把已检查的路径交给平台。`history.rs:386` 验证后又在 `history.rs:392` 打开父目录并于 `history.rs:399` rename。校验与实际操作之间没有把**被移动的对象**绑定到确认的 inode。攻击者若在间隙更换父链或叶名称，最终动作可以作用于另一个对象。

静态可达后果是以应用权限移动或丢弃未经确认的对象；例如，共同可写父链被换成指向用户私有目录的链接后，重新打开的父目录可以包含同叶名称的另一文件。成立依赖上述并发替换能力，未在运行时重现。

Undo 的 `history.rs:513` 虽有随机临时叶名称，仍位于外部可变的公开父目录；`history.rs:516` 对 staged 路径检查以后再于 `history.rs:531` 交给 Trash，留下第二个替换窗口。随机名称本身不等于私有 staging。

最小有效不变量：锚定源父目录；把实际移入私有目录的对象核对为已确认对象，然后才发布或 Trash。核对失败需 no-replace 恢复，恢复冲突保留可定位对象。仅新增一次最终路径检查不能关闭此竞态。

### SEC03 — 递归读取重新解析 pathname；清理仍采用检查后删除（medium，静态成立）

前置条件与 SEC01 相同；递归源可能来自不受信任或共同可写的目录。

`operations/execute.rs:675` 已打开并校验一个源目录 fd，但 `execute.rs:699` 又以 `read_dir(source)` 重开 pathname，后续 `entry.path()` 再次递归解析祖先。持有但不用于遍历的目录 fd 没有约束实际读取。最终路径复查在字节已经读取以后发生，且不能排除攻击者换回原目录。

`archive.rs:274` 取得目录 metadata 后，先输出 ZIP header，再于 `archive.rs:290` 按路径遍历；目录分支没有在结束时验证同一已打开目录。`archive.rs:312` 的 `O_NOFOLLOW` 只约束末端文件，不能防止祖先目录被替换。压缩计划在 `operations/plan.rs:169` 读取源 identity 后丢弃，仅保存 output 的 PlanItem（`plan.rs:174`），不能执行时证明原 source 集合。

失败/取消清理在 `operations/execute.rs:841` 检查路径对象后于 `execute.rs:850` / `execute.rs:859` 再按路径删除；二者之间可被换成非本次创建的对象。

相应静态后果是把已批准目录之外、应用可读的另一棵树纳入复制/ZIP，或在 cleanup 中删除非本次创建的替代对象。ZIP 的目录分支无需攻击者持续保持替换到最终校验，因为该分支缺少最终目录验证。

最小有效不变量：所有源树遍历与读取使用已验证 fd 的 no-follow 相对操作；保留压缩确认时的源身份；产物只在私有 staging 内清理，发布与失败补偿使用已锚定父句柄。归档路径词法校验不能替代对象绑定。

### SEC04 — 计划确认没有固定目标父目录（medium，静态成立）

`operations/plan.rs:47` 的 PlanItem 只有 source/destination 自身 identity。新建、复制、移动与压缩通常以尚不存在的目的叶名称确认，目的 identity 为 None；`plan.rs:240` 的 `require_directory` 只检查当前类型。最终 `operations/execute.rs:236` 按路径调用 `open_root`，而 macOS `atomic_fs.rs:90` 按契约允许跟随这个根的 symlink。

这使另一个能替换目标目录或祖先的主体可以在确认后改变最终被锚定的目录。之后的 openat/no-replace 只保证写入**后来打开的目录**，不能证明用户确认了它。最小修复是在确认时保存父目录身份，执行时以实际打开句柄的 fstat 核对；保留用户显式选择 symlink 目录的现有能力。

静态后果是在未经确认的目录创建文件或移入内容；若复制/压缩的内容原本只应进入用户私有目录，替换为攻击者可读的目标还会改变其可见主体。没有推定当前磁盘已有此类共享目录或已发生泄漏。

以上三项已明确交给 `core_safety`。本版记录的是实际仍可见的修复前机制，不据未完成的代码推测修复结果。

## SEC02 当前修复复核

`storage/mod.rs:15` 新增 Store 级 `credential_operations: Mutex<()>`。`AiService::save_provider`、delete、cleanup（`ai.rs:40`、`:126`、`:160`）和 RemoteService 对应入口（`remote.rs:334`、`:416`、`:433`）均先持有同一锁。prepare 记录、Keychain set/read-back、SQL 激活及移除 prepared cleanup 记录在整个锁期内完成；成功路径调用已持锁的 helper，不会递归取自身锁。

`services/mod.rs:34` 建立一个 Arc<Store>，`:52` 与 `:56` 将同一 Store 注入 remote/AI。这关闭了**当前单 Store 服务契约内** cleanup 抢先删除仍在保存 account 的原竞态。未激活的失败 account 保留 cleanup 记录，供后续回收。

Owner 提供 `credential-concurrency-green.log`：15 tests 通过（ai_boundaries 3、credential_binding 4、credential_concurrency 2、remote_boundaries 6）；原 RED 记录 2 个 cleanup 抢先删除 in-flight account 的失败。本 reviewer 阅读了 `tests/credential_concurrency.rs:23` 和 `:42` 的暂停 set/并发 cleanup 测试，确认测试在两个服务实例共享同一 Store 的前提下覆盖该机制，没有重跑测试。

这是该修复的静态通过结论；跨进程多 Store 不在此锁的保证范围内。

## 需要整合的调用边界

### INT01 — 历史页为 undo/delete 新建 Store，撤销锁不共享

`views/operations.rs:614` / `:618` 每次 undo 重新 `Store::open(database)`，`:656` / `:660` 的 delete_history 也新开 Store。核心互斥是 Store 对象上的 `undo_locks`（`history.rs:134`、`:260`），SQLite `save_history` 又不执行 revision CAS（`history.rs:236`）。

两个窗口可以各用空锁进入同一 revision 的 undo；更直接地，undo 正在 Trash I/O 时，另一窗口的 delete_history 可以通过自己的空锁并级联删除检查点。文件系统动作已经发生，随后保存检查点返回 NotFound。核心单 Store 并发测试通过不能证明此 UI 调用正确。

最小修复：history 查询、undo、delete 均 clone `services.store`。Undo 同时应进入共享任务注册以参与取消、退出和更新保护。已向 root 发出路径和机制；root 已指派 UI owner。

### INT02 — AI 在执行结束后才写 history，且任务保护不可见

`views/network.rs:73` 确认计划后通过普通 `job` 调 `ai::execute_plan`，使用新建且未注册的 CancelToken（`:79`–`:84`）。只有所有步骤返回后才逐项 append_history（`:87`–`:90`）。core AI 在 `ai/plan.rs:565` 调的是无 journal 的 `execute_operation`。

实际效果可以先落盘，再因退出、进程终止或 history 失败而缺少可靠执行事实。`native.rs:11` 的 active_tasks 只看 TransferManager；取消/退出路径无法看到这些文件写入，AI执行也没有使用生成时的 `ai_cancel`。这影响恢复、撤销和退出安全，不能只靠“AI dialog_busy”为真来替代全局任务。

最小修复：AI 每一步复用 recorded executor；整体计划注册共享任务，使用同一取消 token 与 operation permit，并按 actual effects 保存历史。root/UI 已开始接入。

### INT03 — 缺少活动 provider 时发送给首个 enabled endpoint

`views/network.rs:141`–`:145` 没找到当前 active ID 时静默选择首个 enabled provider。`ai.rs:143` 在删除 active provider 后会合法置空；Settings 验证允许空 active。下一次生成可以把 instruction 以及 `ApprovedInputs::prompt_inputs` 的完整选中文件路径、文件名（`ai/plan.rs:125`）发送给用户未在当前选择中指定的另一个 endpoint。此路径没有读取或发送文件内容。

最小修复：移除 fallback，要求用户显式选择一个存在且启用的 provider，再生成。root 已指派 UI owner。

### UPD01 — 更新状态需在最终 mutation 入口复查

`views/operations.rs:118` 仅在 prepare 时检查 `installation_pending`。已打开 Transfer 对话框后的 execute（`:148`）、AI确认（`network.rs:73`）、历史 undo（`operations.rs:613`）没有同等最终 gate。更新器的安装判断只看共享任务（`native.rs:81`），因此尚未纳入共享 tasks 的 AI/undo 也不可见。

本版源 `packaging/macos/Info.plist` 没有 SUFeedURL/SUPublicEDKey，`scripts/build-app.sh:23`–`:33` 仅在显式配置独立 feed/key 时注入；没有假定当前发布物已配置或服务器已有可信更新。本项为条件性生命周期缺口，无漏洞 severity。启用自动安装前，最终执行入口与所有活跃写入必须共同参与 gate。

## 已检查并有源码依据的有效控制

- **导入不激活凭据。** `settings.rs:296`–`:309` 删除 provider secretId 并重置 revision；`import.rs:482` / `:488`–`:494` 清除远程引用并映射为新 legacy ID。`storage/mod.rs:359` 的 export 清除引用。导入历史构造 display-only 效果，不继承可撤销权限。
- **网络凭据绑定。** `ai.rs:178` 比较持久化 provider ID、SecretId、kind 与 URL origin；`remote.rs:473`–`:513` 比较持久化配置的 SecretId、protocol、host、port、username、auth 和 private-key path。Keep 在 identity 改变时拒绝；未发现导入可注入现有 account 引用的可达路径。
- **SSH 先验 key 再认证。** `remote/sftp.rs:70`–`:88` 将实际 key bytes/algorithm 与 host+port 的信任记录比较，Unknown/Changed 在 credential 读取与认证之前返回。accept_host_key 拒绝悄悄替换已有不同 key（`remote.rs:307`）。没有把 TOFU 本身称为漏洞。
- **HTTP 重定向与响应限制。** AI `ai/provider.rs:182`–`:218` 禁用自动重定向并拒绝跨 origin/带凭据 URL；WebDAV `remote/webdav.rs:48`–`:83` 同样处理。AI 4 MiB、WebDAV 16 MiB 与条目数限制在读取过程中实施。自定义 HTTP 服务是显式配置能力，不作为 SSRF 漏洞。
- **FTP 回复不能指定另一数据主机。** `remote/ftp.rs:93` 固定 PASV data socket 到已连接 control peer 的 IP；用户名、密码和远程 path 拒绝命令控制字符。支持明文 FTP 是显式协议选择，没有推定无关中间人或部署条件。
- **AI schema 与能力边界。** `ai/plan.rs:239` 严格解析 JSON，操作枚举 deny_unknown_fields；引用必须为 approved input/directory 或前一步实际 result；名称只允许 leaf，Trash 不能产生 result。确认后的私有 plan 不由模型文本再修改。仍需 SEC01/03/04 封闭底层对象竞态。
- **导入命令需审阅。** `settings.rs:245`–`:281` 禁用 imported shell/terminal/scripts，并设置 pendingReview；`state/extensions.rs:36`–`:39` 对独立扩展导入强制新 ID、disabled、pendingReview、confirmation。`terminal/extension.rs:128` 在执行准备前再次拒绝未审阅动作。
- **文件名不拼入 shell source。** `terminal/extension.rs:237`–`:301` 将 placeholder 编译为带双引号的环境变量展开，拒绝在已有引号内替换；实际值由 Command.env 或私有 command file 的字节转义提供。没有从普通 `{path}`/`{name}` 名称建立 shell 源注入机制。用户自己写 eval/sh -c 等二次解释命令另属于被审阅的脚本语义。
- **归档输出已有路径防护。** `archive.rs:96` 拒绝绝对、父路径、NUL、反斜线/drive 前缀；重复及 file/directory 交叉路径拒绝；symlink entry 拒绝；子目录 openat no-follow、文件 exclusive create。上述控制不能替代 SEC03/04 的确认及 cleanup 修复。
- **Keychain 值不序列化。** SecretString 无 Serialize/Debug，MacSecretStore 使用新 APP_ID 命名服务，错误只给脱敏分类；本审查没有读取实际系统 Keychain。

## 外部 CLI 实际调用记录

本次仅向 CLI stdin 提供 8 个相关源文件：AI plan/provider、SFTP、WebDAV、terminal extension、updater、GPUI network/native，附路径和行号及上述产品威胁模型。没有附用户数据、数据库、环境变量值或凭据。提示明确要求只做静态判断、禁止执行/端点探测，并要求区分成立机制与缺失上下文。

1. **Claude**：实际调用 `claude -p --model opus --safe-mode --restricted --tools "" --strict-mcp-config --mcp-config '{"mcpServers":{}}' --disable-slash-commands --no-session-persistence --output-format json`，覆盖自定义 system prompt 为只读 reviewer。CLI exit **1**；结果为 **`Not logged in · Please run /login`**；input/output tokens **0/0**、modelUsage 为空。请求模型别名为 opus，未取得实际模型身份或评审。
2. **Gemini**：实际调用 `gemini --approval-mode plan --output-format json --prompt ...`；试图通过只在进程中提供的系统设置关闭全部 core tools、MCP、extensions、hooks。CLI 拒绝 `/dev/fd/3` 设置为“Not a file”，并因目录未受信任将 approval mode 改为 default；随即在认证阶段 exit **41**，报 **`Failed to load API key from storage`** 和必须设置 **`GEMINI_API_KEY`**。没有模型结果或实际模型身份，也没有目标工具执行。未以降级默认模式重新调用。

没有寻找、读取、复制或补配任何凭据，没有尝试其他通道绕过认证。若“已完成外部模型安全评审”是发布的硬条件，当前环境尚未满足；需要已有正常认证的外部 CLI 后，以本报告及最终修复源码做一次工具关闭的真实推理调用。

## 后续 handoff 的最小复核范围

收到 root 的最终变更后，仅复核以下已改变前提：SEC01/03/04 的 fd-relative source/staging/confirmed-parent 实现及生产 AtomicFs；AI recorded task 接口与 GPUI调用；history 是否统一消费共享 Store；provider fallback 是否移除；最终 mutation/update gate。root 保留实际构建、回归、原生运行和发布验收责任。本 reviewer 接收该 handoff 后更新本文件，不根据本 checkpoint 提前关闭发现。
