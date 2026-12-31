# 核心文件保护复核

## 2027-01-01 · 开发分支：替换、恢复与撤销

在 Apple M1 Pro、macOS 27.0.1 上复核 `95ba5db`。21 组共 128 项通过：核心集成 16 组 111 项、核心操作单测 1 项、macOS 适配器 4 组 16 项。范围为本机源码和测试夹具，不包括独立外审、外置盘或网络卷。

- [替换与清理](../../crates/aether-core/src/operations/execute.rs)核对预期身份；[私有暂存](../../crates/aether-core/src/operations/staging.rs)恢复失败时，不覆盖原位置新出现的文件。只有能核实保留项目身份时才向用户提示取回路径。
- [历史撤销](../../crates/aether-core/src/history.rs)按逆序处理，步骤执行前后记录进度。中断后，已标记运行中但未确认完成的操作不能直接重放。[历史界面](../../crates/aether-gpui/src/views/operations/history.rs)通过统一任务队列执行撤销，遇到不可撤销的记录不跳过它去处理更早的操作。

复跑命令（本机已缓存依赖）：

```sh
cargo test --release --locked --offline -p aether-core --test ai_boundaries --test ai_archive --test history_concurrency --test operation_races --test operations --test organize --test permanent_delete \
  --test permanent_delete_review --test batch_transfer \
  --test history_import --test folder_tools --test history_query --test transfer_progress --test quick_transfer --test archive --test delete_history_migration
cargo test --release --locked --offline -p aether-platform-macos --test ai_execution --test atomic_fs --test trash_handoff --test trash_restore
cargo test --release --locked --offline -p aether-core --lib operations::
```

## 2026-12-26 · 本机源码：R1、R2 定向复核通过

对照 `66bd922` 的实际调用与 12 月 25 日的[修复记录](2026-12-25-community-and-draft.md)，复验 macOS 本地目录的两条文件保护约束。R2 已随 `35447fc` 发布；R1 在其后的 `1e38fdd` 修复，公开 build 4 不含 R1。此次是本地复核，不替代独立外部模型评审。

- **R1：废纸篓只接收已核实的项目。** [直接移除和替换清理](../../crates/aether-core/src/operations/execute.rs)、[删除式撤销](../../crates/aether-core/src/history.rs)都走[同卷暂存](../../crates/aether-core/src/operations/staging.rs)。[macOS 适配器](../../crates/aether-platform-macos/src/trash_service/namespace.rs)逐层检查目录所有者、权限、ACL 和本地卷条件；原位置不满足时只接受通过同样检查的同卷主目录。交给系统前再次核对项目身份。失败恢复不覆盖原位置的新文件，替换已成功但清理失败会保留旧件并报告可核实的路径。[交接回归](../../crates/aether-platform-macos/tests/trash_handoff.rs)与[系统往返](../../crates/aether-platform-macos/tests/trash_restore.rs)均通过，含中文名、非空目录、链接及占位冲突后的重试。
- **R2：执行目标保持用户批准的目录身份。** [执行计划](../../crates/aether-core/src/plans.rs)将 `dir:N` 的目录身份带入准备后的父目录核验；后续步骤采用前一步实际产物的路径和身份。新增两项[记录式执行回归](../../crates/aether-core/tests/ai_boundaries.rs)：显式选择的目录链接允许新建分组再移入文件，分别核对两条历史和文件内容；确认后目录被替换则首步写入前返回 `SourceChanged`，原文件和两个目录保持不变，历史为空。
- **实际界面入口。** [手动操作](../../crates/aether-gpui/src/views/file_tasks.rs)、[撤销](../../crates/aether-gpui/src/views/operations/history.rs)及[智能文件计划](../../crates/aether-gpui/src/views/network.rs)均使用共享 Store 与[统一任务队列](../../crates/aether-gpui/src/services/task_execution.rs)，注册前检查安装状态，执行时传递取消令牌。智能计划使用记录式执行，模型请求只取[显式启用的活动提供方](../../crates/aether-gpui/src/views/ai_settings/organize.rs)。

Apple M1 Pro、macOS 27.0.1 上，核心 52 项、macOS 适配器 18 项通过。系统废纸篓只对临时夹具执行往返；不同设备号使用夹具，未连接外置盘或 NAS。外部模型评审仍需已授权的评审环境；不把上述结果外推至其他平台、同账户恶意进程或全部文件系统。

复跑命令：

```sh
cargo test --locked -p aether-core --test ai_boundaries --test ai_archive --test history_concurrency --test operation_races --test operations --test organize --test permanent_delete --test permanent_delete_review
cargo test --locked -p aether-core --lib approved_directory_binding_matches_prepared_parent
cargo test --locked -p aether-platform-macos --lib trash_service::namespace
cargo test --locked -p aether-platform-macos --test ai_execution --test atomic_fs --test trash_handoff --test trash_restore
```

## 2026-11-27 · 修复前的独立复核原文

本轮为当前未提交候选的**窄范围、只读源码复核**。结论：SEC01/03/04 的主要修复已进入实际生产调用链，但仍有 **2 个已静态确证的 P1 残留**：Trash 的 pathname 桥，以及 AI 初始目标目录 identity 丢失。两项已即时交 root，root 已接受并接管修复。本报告记录修复实施前的审查 checkpoint；后续新候选需只复核改变的前提。

P1 是交付前工程优先级。下述两项安全发现按已证明的条件和影响评为 medium；没有把正常用户选择任意本地路径、配置自定义网络端点、审阅并运行 shell 命令列为漏洞。

## 范围与证据

- 对照契约：[03-contracts.md](../migration/03-contracts.md)；原发现与 owner 证据：[external-security-review.md](external-security-review.md)、[core-security-fixes.md](core-security-fixes.md)、[integration-fixes.md](integration-fixes.md)。修复文档用于确定预期，结论另核对实际源码。
- 实际检查：core `operations/{plan,execute,staging,copy}.rs`、`fs/anchored.rs`、`archive.rs`、`history.rs`、`domain/{entry,operation}.rs`、`ai/plan.rs`、`transfer.rs` 及相关 Store journal/import 代码；生产 `atomic_fs.rs`、`trash_service.rs`；GPUI `services/{mod,task_execution}.rs`、`views/{operations,network,native}.rs` 与平台 updater gate。
- 为判定 Trash 的实际语义，只读核对 `Cargo.lock` 固定的 `trash 5.4.0` 本机 registry 源码，以及本机 SDK 的 `NSURL.h`、`NSFileManager.h`、`NSWorkspace.h`。
- 本 reviewer **没有运行目标程序、构建、测试、fixture 或外部 CLI，没有读取凭据**。本报告没有新增运行通过结论。Owner 已运行的测试仅以其原证据文档为依据，不能证明下述未覆盖的边界。
- 该独立源码复核**不满足外部模型评审要求**。原外部 Claude/Gemini CLI 的认证失败仍是未完成依赖，本轮没有重试或绕过认证。
- 当前项目及源码尚未冻结提交，UI/remote owner 仍并行修改。下文行号指本轮实际读取的源码，不预先关闭 root 尚待实施的修复。

## 原发现的当前处置

| 原 ID | 本轮判定 | 当前责任与条件 |
|---|---|---|
| SEC01 move / rename / undo / Trash 对象替换 | move、rename、move-style undo 的私有 capture 与实际 inode 核验静态通过；**Trash 桥仍有 P1 残留** | root 接管下文 R1；直接 Trash、删除式 undo、Replace 旧目标清理共用此边界 |
| SEC02 Keychain cleanup 抢先删除 in-flight account | 不属于本轮改变的文件系统前提；保留原报告的共享 Store 生命周期锁静态通过结论 | 本轮没有重新执行凭据测试或读取凭据 |
| SEC03 copy / ZIP 递归 pathname 重开与 cleanup | **原机制静态关闭** | 实际读取已走 fd 相对遍历；cleanup 捕获核验后删除；最终运行证据仍由 root 整体验收 |
| SEC04 已确认目标父目录未固定 | 手动操作及 history 父目录绑定静态通过；**AI 的初始 dir:N 仍有 P1 残留** | root 接管下文 R2 |
| INT01 history UI 新开 Store 绕过撤销锁 | **当前 UI 调用静态关闭** | query/undo/delete 使用共享 `services.store`；undo 已进入共享任务入口 |
| INT02 AI 未纳入 journal / tasks / 退出保护 | core recorded API 已实现；**当前 UI 入口仍未接入，原缺口开放** | UI owner 已接修复；本 checkpoint 不以存在 core API 代替实际调用 |
| INT03 无活动 provider 时静默换 endpoint | **当前 UI 仍开放** | UI owner 已接修复；需删除 fallback 并要求显式选择 |
| UPD01 最终 mutation gate | undo 已消费有 gate 的共享任务入口；**手动最终执行与 AI 入口仍有缺口** | UI owner 已接修复；保持条件性生命周期缺口，不赋安全漏洞 severity |

## R1 · 私有 stage 的 pathname Trash 桥仍能被可写父目录替换

**确认状态：静态成立；P1；medium。**

低信任主体必须具有某个非 sticky 共享父目录（或其祖先）的目录项重命名能力；应用或 Finder 同时有该主体没有的私有目录访问权限。这不是“用户可以删除自己选中的文件”的正常能力。

实际链路：

1. `operations/staging.rs:23–35` 创建 0700 stage；`:46–65` 先 exclusive rename 实际条目，再核对捕获到的对象。这能关闭公开 leaf 在 capture 时被换掉的原竞态。
2. `staging.rs:89` 在保留的 fd 下核对 staged `item`，但 `:92–93` 随后通过 `directory_path` 取得字符串，再调用 pathname-only `TrashService`。
3. 生产 `atomic_fs.rs:46–55` 的 `directory_path` 使用 `F_GETPATH`。它只返回当时的路径，不把后续路径解析绑定到目录 fd。
4. `trash_service.rs:12–13` 按该 pathname 重新 `symlink_metadata`，再调用 `trash::delete`。
5. 固定依赖 `trash 5.4.0/src/lib.rs:327–331` 对 **parent pathname 做 canonicalize**，再拼接末端名称；`src/macos/mod.rs:112–134` 默认把该字符串发送给 Finder 执行 Trash。

因此，低信任主体可以在 `F_GETPATH` 之后、依赖的 parent canonicalize 之前，把 `.aether-<uuid>` 重命名，随后在原名放入指向应用私有目录的 symlink。假设该私有目录中存在一个名为 `item` 的文件，Trash 最后解析到这个**未经确认的私有文件**；已批准文件仍留在被移走的真实 stage 中。攻击者可通过列举共享父目录获知 stage 名，不需要进入 0700 stage。0700 阻止访问孩子，不能阻止具有父目录写权限的主体重命名整个 stage。

受影响调用包括 `execute.rs:209–218` 的直接 Trash、`history.rs:522–524` 的删除式 undo，以及 `execute.rs:627–630` 的 Replace backup 清理。前两条可能把错误对象丢进 Trash；后一条既可能影响错误对象，也可能错误报告旧目标已清理。本轮没有调用真实 Finder，后果由已核对的字符串解析链与系统目录权限语义建立；没有声称运行重现。

**最小修复不变量：**最后仍按 pathname 交 Trash 时，被 capture 的对象必须先位于同卷的受信命名空间，且从稳定根/挂载点到该目录的全部可解析祖先均不能被该低信任主体重命名或替换。仅再加一次 identity/canonicalize 检查，或只检查 stage mode，不满足此不变量。

Root 已选择同卷受信 namespace 方案。实现应通过保留 fd 的 no-replace rename 搬入并核验真实 inode；Trash 失败用 no-replace 恢复，恢复冲突保留对象与可定位恢复路径。不能跨卷 copy 后删除来伪装原子 Trash；找不到符合条件的同卷 namespace 时，保留源并返回 `TrashUnsupported`。路径 owner、mode、ACL、可替换 symlink 和祖先 rename 能力都影响信任判定；`/Volumes/<name>`、`.Trashes/<uid>` 或“用户私有临时目录”的名字本身不是证明。

平台替代 API 的只读结论：SDK `NSURL.h:286–292` 明确说明 `fileReferenceURL` 按对象引用，路径改变后仍有效；但 `NSFileManager.h:462–469` 的 `trashItemAtURL` 和 `NSWorkspace.h:83–89` 的 `recycleURLs` 没有给出 fd + expected inode 原子消费保证。单换 native API 并继续使用 `fileURLWithPath` 不关闭此问题。file-reference URL 可作为后续平台候选，但还须证明引用创建绑定到已 capture 的对象，以及 Trash 不降级为可竞态的 pathname。本轮不把缺少该证明的替代 API 宣称为已修复。

## R2 · AI 初始目标目录没有把已批准 identity 带入最终计划

**确认状态：静态成立；P1；medium。**

低信任主体需要能够在用户批准的目标目录或其祖先处替换目录项。选中的源内容本身可以位于该主体无权读取的位置，应用有权读取。AI 模型仍只能给出 `dir:N` 等合法引用；此问题发生在合法 plan 变为实际文件操作的内部授权衔接处。

- `ai/plan.rs:30–34` 的 `Directory` 已保存用户批准的 resolved-directory identity；`:74–78` 实际捕获该值。
- 但 `:142–149` 把初始 `dir:N` 转为 `Binding` 时，将 `identity` 写成 **None**。
- `execute_plan_inner` 在 `:582` 调用 `validate_directories` 后，`:584` 重新 `prepare_operation`，后者读取当时的目标父目录 identity。
- `:593–603` 只有在 binding identity 为 Some 时，才调用 `prepared.validate_parent_identity`。初始 `dir:N` 正好跳过这条核验。

攻击者在 `validate_directories` 之后、`prepare_operation` 捕获父目录之前，把已批准目标路径替换为另一目录或指向攻击者可读目录的 symlink。新手动 plan 会把替代父目录当成自己已确认的 identity，core executor 对这份**新捕获 identity**的验证可以全部通过。合法 AI move/compress 因此可将私有选中文件或归档写入未经用户批准、攻击者可读的目标；create-directory 也会在未经批准目录创建内容。

**最小修复：**初始目录 binding 必须保留 `Directory.identity`，并把用户批准的 resolved-directory inode 与 prepare 捕获的父目录快照比较。目录 source 校验须保留现有 symlink 根目录语义：approved resolved-directory identity 不应被误当成 symlink leaf identity。前一步真实创建的目录结果继续使用 core actual destination + actual identity。Root 已接受并接管这一修复；本轮不根据未来计划关闭该项。

## 已核对有效的核心控制

**捕获后核验实际对象。** `staging.rs:46–65` 在私有目录中核对实际 inode、类型、mtime、size 和 birth time；rename 会改变 ctime，因此 `anchored.rs:267–272` 的 after-rename 比较没有误要求原 ctime 不变。失败恢复使用 `RENAME_EXCL`，冲突保留对象，不覆盖后来出现的文件。`execute.rs:292–334` 的 move/rename、`history.rs:419–443` 的 move-style undo 都实际消费该边界。

**父目录以实际打开 fd 校验。** `operations/plan.rs:253–269` 记录普通源/目标、压缩源和解压输出根的父身份；`execute.rs:526–536` 先 open 再用 fd metadata 核对已保存 identity。生产 `open_root` 保留用户显式选择 symlink 根的能力；之后 `open_child_no_follow` 使用 `openat(O_DIRECTORY|O_NOFOLLOW)`。history 缺失父身份时在 `history.rs:393–402` / `:409–414` 返回 Unsupported，没有静默从当前路径补认新对象。

**copy 与 ZIP 实际从 fd 读取。** `Source::at` 在 `anchored.rs:149–173` 先 fstatat no-follow，再 openat no-follow，核对打开对象；目录通过 fdopendir/readdir 取孩子（`:49–103`），copy `copy.rs:39–55` 与 ZIP `archive.rs:330–360` 均从此 fd 继续递归。文件以 `O_NONBLOCK` 打开并拒绝 device/socket/FIFO；symlink 用 readlinkat 作为链接数据处理。读取结束 `Source::check` 同时核对打开对象及原父 fd 下的名称，fd metadata 错误会传播。未再发现原来“持有 fd，却从 entry.path() 重开另一棵树”的可达路径。

**产物清理只移除已捕获的对象。** `cleanup_owned` 在 `staging.rs:163–188` 从持有的 root fd 沿 no-follow 子链定位，核对记录 identity，再捕获进 stage 后 unlink。目录只允许 rmdir 空目录，foreign children 不会通过 recursive remove 被删掉。copy/ZIP 产物在私有 stage 写入；commit `execute.rs:558–609` 发布前和发布后均核对实际产物。解压使用既有输出 root fd 及 no-follow 子目录，失败调用同一 cleanup；归档的词法路径检查、重复/交叉路径拒绝、symlink-entry 拒绝及读取时预算仍保留。

**旧历史不扩大撤销能力。** 新父 identity 字段为 `#[serde(default)] Option`，旧 Native JSON 可读取但缺少可靠 parent 时拒绝 undo；LegacyImport 仍显式 `can_undo=false`，`undo_session` 还要求 `origin == Native`。删除式 undo 预检完整输出 identity 和未记录孩子，再逐项 capture、checkpoint 与 Trash。其核心对象控制已接通，最后 pathname Trash 的 R1 仍适用。

## 当前集成状态

**INT01 静态关闭。** `services/mod.rs:35` 建立共享 Store；history undo 使用 `views/operations.rs:631` 的 `services.store.clone()`，delete 使用 `:680` 的同一 Store；undo 在 `:635–657` 进入 `submit_task`，消费共享 permit、cancel 与 tasks。Store 的 undo-registration 锁与 delete/purge 共用，当前 UI 不再新建另一 Store 绕开锁。

**INT02 仍待 UI 消费。** core `ai::execute_recorded_plan`（`ai/plan.rs:538–546`）已复用步骤循环；成功步骤实际调用 `execute_recorded_operation`，prepare 失败也构造保留前面事实的失败记录。manual recorded executor 在文件动作前建立 `active_operations`，逐项更新，并将 history 入库与 active 删除放在同一事务。当前实际 UI `views/network.rs:79–90` 仍调用非 recorded `execute_plan`，使用新建、未注册 cancel，并在全部步骤返回后才 append_history；其写入仍不在共享 tasks/退出保护里。UI owner 已接管改为 recorded shared-task 入口。

**INT03 仍待删除 fallback。** 当前 `network.rs:143–145` 仍在 active provider 不存在或未启用时选择首个 enabled provider，可能把 instruction 与 approved prompt 的路径/名称发送到用户本次未选的 endpoint。已有 endpoint 配置不是这次静默切换的授权。UI owner 已接管要求显式选择。

**UPD01 部分接通。** `services/task_execution.rs:13–22` 在注册任务前查 `installation_pending`；history undo 已使用该入口。原 manual 最终执行 `operations.rs:148–240` 仍自行注册/排队，只有 prepare 入口 `:118` 检查 gate；AI 确认也仍用普通 job。`native.rs:11–16` / `:81–83` 的安装与退出判断只会看到共享 tasks，因此 INT02 仍影响此处。保留原报告“条件性生命周期缺口”的判定，不推定当前发布包已有签名自动安装配置。

## Handoff

Root：实施 R1 同卷受信 Trash namespace、R2 AI approved-directory binding；完成后仅需对改变的生产路径进行复核，并承担真实核心回归、平台 Trash、workspace/native 验收。UI owner：完成 INT02/03 和 manual/AI 最终 gate 后提交实际消费者。外部模型评审仍需可用且正常认证的独立 CLI/模型环境；本报告与原 owner 测试均不能替代它。

本轮授权的只读复核已完成，唯一写入为本文件；没有把尚待实现或尚未运行的验证写成已通过。
