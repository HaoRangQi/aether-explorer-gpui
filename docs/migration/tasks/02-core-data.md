# C01–C16：核心与数据实施卡

这些卡片供后续实现者在 **`aether-explorer-gpui`** 执行。本次只写手册，以下目标文件和测试尚待创建；命令是未来验证入口，不是本次已通过的测试记录。所有旧源码路径相对 `../aether-explorer`，所有目标路径相对新项目。先读 [03 契约](../03-contracts.md) 和 [04 规范](../04-core-and-data.md)，不要从卡名猜行为。

## 使用方法与依赖

先完成工程基线卡，使新工作区已有三个 crate、固定 Rust 工具链与 `Cargo.lock`。然后进入新仓库执行本页命令：

```bash
cd "$AETHER_GPUI_ROOT"
```

每卡在自己的测试文件中创建有行为断言的测试，先运行观察预期失败，再实现；编译通过不是行为验收。`cargo test --test cNN_name` 必须找到目标且执行预期用例，零测试/找不到 target 都不能填“完成”。本页不要求修改或运行旧应用；旧测试是读取和翻译的行为来源。

旧 `zip` / `suppaftp` / `reqwest` 等调用语法只作为算法与行为参考。新API按02架构章和依赖基线卡固定版本的文档移植；registry公布了版本不代表本项目API已验过。C07/C10不得为少改几行而沿用已知存在问题的旧依赖。

建议按下表串行执行，同行也按从左到右；这能让共享测试helper、schema与history模型只有一个写入者，不需要执行者自行解依赖。

| 顺序 | 卡片 | 可交付给下一 owner 的东西 |
|---|---|---|
| 1 | C01，然后 C11 | 公共数据与取消类型；唯一 Store/schema/设置入口 |
| 2 | C02、C03、C04 | 可读目录/详情；安全写入 primitive 的消费方 |
| 3 | C05、C06、C07 | 可靠文件传输、任务注册表、ZIP |
| 4 | C08、C09、C10、C13 | 公开连接与SecretStore、只读远程协议、AI网络请求 |
| 5 | C15、C12 | 真实结果历史、可重试导入 |
| 6 | C14、C16 | 经过确认的AI执行；身份校验撤销 |

平台 owner 提供 `AtomicFs/TrashService/SecretStore` 的 macOS 实现；core 先用行为明确的测试实现。mock 通过后，平台对应集成验收仍必须有真实 macOS 证据。app owner 提供一个 runtime 和后台入口；core 卡不会创建第二个 runtime 或直接调用 GPUI。

所有集成测试使用 `tempfile::TempDir` 自有临时目录和本地回环测试服务；夹具 `tests/fixtures/legacy/*.json` / `tests/fixtures/remote/*` 使用合成数据。不要从用户真实配置/Keychain/NAS抽取测试数据。每卡交付证据写到新项目 `docs/evidence/Cxx.md`：测试命令、实际测试名、退出码、关键断言、未完成外部依赖。只有下游已经消费接口，才把“交付”改成“集成完成”。

夹具目录统一在新repo根的 `tests/fixtures/{legacy,remote,ai,filesystem}`。C01的 `crates/aether-core/tests/support/mod.rs` 提供fixture路径函数，从 `env!("CARGO_MANIFEST_DIR")` 连接 `../../tests/fixtures`，再连接固定fixture名；不得依赖调用测试时的当前目录。`tests/support` 本身属于core测试crate，完整路径在各卡列出。

## C01 · 建立 domain、错误与取消契约

**前置**：工程基线完成；03契约固定；与平台 P01 对齐 `AtomicFs` 关联目录句柄，不抢写平台实现。

**输入**：旧 `src-tauri/src/models.rs`、`error.rs`；`src/types.ts:1/87/200`；`src/lib/path-helpers.ts:9/52`；旧 `lib_tests.rs:926` 错误分类测试。

**精确目标文件**：`crates/aether-core/src/lib.rs`、`crates/aether-core/src/domain/{mod,location,entry,identity,error,operation,task}.rs`、`crates/aether-core/src/platform.rs`；`crates/aether-core/tests/c01_contracts.rs`、`crates/aether-core/tests/support/mod.rs`。

**小步动作**：

1. 仅建立模块导出。定义03规定的 Location/EntryKey/FileEntry/ObjectIdentity/Timestamp/AppError/TaskState；默认不为可能含秘密的类型 derive Debug/Serialize。
2. 实现 Local→PathRecord→Local 的无损 bytes_base64 编解码。旧虚拟路径解析放 `import` 预留入口，正常 domain API 只接 enum；拒绝 NUL，display 字段不参与解码。
3. 将大小与时间字段改成原值；未知为 None。创建两个 entry，验证2MiB/10MiB仍是原始u64而非显示文本；实际大小排序由U06验收。
4. 实现 `CancelToken` 的 `clone/cancel/is_cancelled/check`，取消幂等；OperationContext 的 sink 只收类型化事件。加入测试 sink，收集事件供后续卡复用。
5. 定义 `OperationEffect` 必要字段和不可逆原因枚举；确保 source/destination before/after identity、actual destination、source_retained、per-item outcome 均可表示。仅定义平台小 trait，不加入全局 OS manager。

**契约/夹具**：`PathRecord` 合成 bytes `[47,116,109,112,47,255]` 可往返，显示名可含 replacement character但执行字节仍含255；remote `server/1` 与 `/My Files/#draft?.txt` 保留两个独立字段；Favorites不转成本地目录。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c01_contracts
```

**具体输入→预期**：`raw_local_path_roundtrips` 不丢字节；`raw_sizes_are_not_preformatted` 2MiB/10MiB各保留2097152/10485760；`cancel_clone_is_shared_and_idempotent` 两个clone均取消；`collection_is_not_local_path` 不调用fs；`effect_records_actual_destination` 能表示请求foo/实际foo copy及其身份。

**完成证据**：以上测试实际命中；core依赖和导入无tauri/gpui；平台和UI owner引用同一domain路径。未建立这些类型前不得开始机械复制命令。

## C02 · 本地目录扫描、批事件和目录签名

**前置**：C01；app已认可RequestKey/generation，但本卡只实现生产者。

**输入**：旧 `commands/fs.rs:736–843` 的整个列表段；`fs.rs:1997` 目录签名；`lib_tests.rs:751–848` 列表/取消/签名行为。

**精确目标文件**：`crates/aether-core/src/fs/{mod,list,metadata}.rs`；`crates/aether-core/tests/c02_directory.rs`。

**小步动作**：

1. 翻译隐藏项规则，输入为 `Location::Local` 提取出的PathBuf、show_hidden与context；拒绝Collection/Remote进入本地函数。core只保真扫描，不维护目录优先/名称比较器或sort helper，产品排序由U06的UI纯投影模块负责。
2. 用原始OsString/PathBuf读取目录，`symlink_metadata`保留链接类型；只填便宜字段，不调mdls、图标导出、子目录遍历。
3. 每项检查cancel，每256项按扫描顺序发Batch。通过sink背压返回继续/取消，不持entry锁等待；Finished只带total/warnings，不携带另一份排序结果。UI在complete时运行自己的纯投影，大数据走后台任务，选择继续按EntryKey保持，view不每帧重算。
4. 根打开失败发Failed；已发Batch后错误保留已得条目并标incomplete；条目在读取期间消失计warning，不能把NotFound变成空目录成功。
5. 把目录signature改为可取消的轻量内容变更签名，只供显式刷新/watch失效确认；不引入定时轮询，也不为普通文件算内容哈希。

**契约/夹具**：临时根含`a-folder/z-folder/a.txt/b.txt/.hidden`、symlink及一个非UTF-8名字；用测试sink在第1个Batch后取消；用可控entry源在批次后注入PermissionDenied。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c02_directory
```

**具体输入→预期**：`names_and_hidden_filter` 验证扫描集合和隐藏过滤，不断言产品排序；`batch_256_then_cancel_stops_enumeration` 不继续发下一批和Finished；`partial_error_is_not_empty_success` 保留第一批并有错误；`signature_ignores_hidden_when_hidden_off` 创建.hidden不改可见签名；`non_utf8_entry_keeps_real_path` 可通过返回path重新打开同一对象。目录优先、稳定次序等断言只在U06，避免两处维护比较规则。

**完成证据**：事件顺序及warning有断言，取消有扫描计数证据；把该真实事件流交给UI目录controller，UI另测A晚于B返回时丢弃A，不能把core取消测试当作UI晚结果已处理。

## C03 · 详情、文本预览、目录大小与显式哈希

**前置**：C01、C02；平台详情接口可用mock，实际mdls/open-with由平台owner验收。

**输入**：旧 `fs.rs:978–1029` 预览；`:1544–1710` 精确大小；`:1711–1824` 估算；`:2138` 详情；`lib_tests.rs:708/1025/1067/1084/1131`。

**精确目标文件**：`crates/aether-core/src/fs/{metadata,preview,size,hash,identity}.rs`；`crates/aether-core/tests/c03_metadata.rs`。

**小步动作**：

1. 从基础metadata构建ObjectIdentity并保留纳秒，平台额外信息为可选补充；不以缺失“最近打开时间”使整条详情失败。
2. 复制敏感文本预览名单与8192-byte限制，解析symlink目标后再应用自动预览策略；区分截断UTF-8尾部、真正非法UTF-8、无权限。
3. 翻译精确大小统计，symlink不递归，保留logical/allocated bytes、file/skipped count；read错误用warning/approximate表示。
4. 翻译快速估算预算：64目录/128栈/600文件/1800条目/16ms。将clock和预算可注入，测试不依赖机器跑得快慢；达到预算明确approximate。
5. 实现用户显式哈希操作的流式SHA-256，每块检查cancel并报告bytes；不用外部shasum，不在目录浏览或undo中调用它。

**契约/夹具**：含3-byte文件、0-byte文件、symlink环的临时目录；8191个ASCII字符后一个3-byte中文字符；普通链接指向`.env`；哈希输入只用合成`abc`。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c03_metadata
```

**具体输入→预期**：`size_skips_symlink_loop` 计数有限且不重复；`estimate_budget_marks_approximate` 达限即返回；`preview_limit_preserves_valid_utf8_prefix` 不误判整份文本；`preview_symlink_to_sensitive_file_is_blocked` 不返回.env内容；`explicit_hash_abc_is_sha256` 等于标准abc向量；`hash_cancel_returns_cancelled` 不继续读余下块。

**完成证据**：精确/估算状态可区分；权限失败不是0B；只有显式hash测试计算内容摘要。目录读取路径中无详情N+1调用。

## C04 · 原子创建、命名与安全提交

**前置**：C01；平台 `AtomicFs` trait已冻结。真实syscall集成依赖PLATFORM，测试mock不替代原子性证据。

**输入**：旧 `fs.rs:1049–1075/1219–1264/1302–1365`；`lib_tests.rs:372/385/403/1178`；复审1.2“999后缀耗尽”与排班S7。

**精确目标文件**：`crates/aether-core/src/fs/{atomic,create,identity}.rs`、`crates/aether-core/src/operations/{mod,plan,execute}.rs`；`crates/aether-core/tests/c04_atomic_create.rs`；`crates/aether-core/tests/support/atomic_fs.rs`。

**小步动作**：

1. 保留单段名称校验，目标parent用PathBuf；可将用户选择的symlink根交 `open_root` 解析一次并锚定，不能全局禁止symlink。
2. 写候选名称迭代器：原名、copy、copy2…copy999。迭代器只产生候选，不承诺不存在。
3. 文件调用独占create，目录调用独占mkdir；只在AlreadyExists时取下一个候选，其余错误立即返回。所有候选耗尽返回Conflict，永不返回原名继续write。
4. 重命名用AtomicFs原子no-replace；新旧basename完全相同时返回空effect列表，表示未发生修改，不伪造一次Renamed。提交期冲突保留新出现目标。
5. 成功后从实际句柄/实际路径读取身份，返回Created/Renamed effect。测试hook在预览与提交之间创建目标，验证使用最终创建结果。
6. 按 [服务接口清单](../references/api-contracts.md) 提供prepare_operation/execute_operation薄入口，先接create/rename/Trash，再由C05/C07补接copy/move/archive；入口只校验计划并委托领域函数，不加字符串命令bus。C14复用此入口，不能再造AI专用文件执行器。

**契约/夹具**：1000个候选全部占用；在目标中保留`original`字节；两个并发创建请求同名；mock注入创建失败与提交期目标冲突。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c04_atomic_create
```

**具体输入→预期**：`exhausted_names_never_truncate_original` 所有既有字节不变；`concurrent_create_has_distinct_actual_paths` 两个成功者路径不同；`late_rename_conflict_preserves_both_files` 不覆盖；`create_returns_actual_identity` identity与实际产物一致；`chosen_symlink_root_is_allowed` 正常选择链接根仍可创建。

**完成证据**：core策略测试通过且平台原子syscall真实测试已被消费；不允许以“exists后rename”实现测试替身并宣称满足竞争安全。

## C05 · 复制、移动、冲突和事务产物清理

**前置**：C01、C03、C04；平台AtomicFs实际实现和Trash接口契约可用。

**输入**：旧 `transfer.rs:411–768/888–1235`；`lib_tests.rs:1213–1249`；transfer内部测试的skip、symlink、cancel和staged提交用例；复审01-F-06与排班S9。

**精确目标文件**：`crates/aether-core/src/transfer/{mod,plan,copy,move_ops,transaction}.rs`；`crates/aether-core/tests/c05_transfer.rs`；`crates/aether-core/tests/support/fault_fs.rs`。

**小步动作**：

1. 定义TransferPlan和逐项input snapshot；实现四冲突策略、同目录跳过、真实目录目标位于源内拒绝。计划包含所有源和目标身份，不把basename当身份。
2. 分块复制到同目录独占staged目标；普通文件从创建时限制权限，symlink复制链接本身，目录复制不跟随链接。进度与取消通过OperationContext。
3. 用C04无覆盖提交。Replace仅在用户确认目标身份后保留旧目标、提交新目标；错误后只恢复仍匹配的备份，不能删后来出现的别人的目标。
4. move先执行原子rename；EXDEV只调用copy并保留源，结果CopiedCrossDevice。禁止在此补一个remove_source改变旧产品行为。
5. 每顶层项记录阶段、staged/backup身份和actual destination；依照04失败表逐阶段处理。把cleanup error作为结构化结果一起返回，不能吞掉。
6. `duplicate`复用copy并保留“副本”命名；不得实现Finder alias。未提交项清理，已提交项保留，最终返回全部effects。

**契约/夹具**：小文件`source=new`/`target=old`；故障点为写第2块、staged完成、备份已留存、提交成功后备份删除；原路径被外部替换；EXDEV由窄rename hook注入，另由平台做真实双卷证据。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c05_transfer
```

**具体输入→预期**：`keep_both_reports_real_path` effect/UI消费值为实际副本名；`replace_write_failure_preserves_old_target` old恢复且source仍在；`cleanup_refuses_changed_temp_identity` 不删除外部替代物；`exdev_copy_retains_source` 源/目标字节均在，outcome不是Moved；`cancel_mid_copy_removes_only_uncommitted_stage` 已完成第1项保留；`private_mode_is_not_widened_at_creation` 0600源副本从创建时不宽于0600。

**完成证据**：四策略、symlink、取消、EXDEV和所有故障点都有actual effects断言。mode/ACL与双卷用平台真实检查补齐；不能仅以最终字节正确宣称中途权限正确。

## C06 · 应用级任务登记表与可观察终态

**前置**：C05、C11；消费03线程预算。app `services/runtime.rs` owner负责permit和GPUI接线，本卡不另建runtime。

**输入**：旧 `transfer.rs:33–288/1238–1435/1437–1616`；旧 `fs.rs:1857–1973` 大小任务；特别读取queued/cancelling和30秒保留语义。

**精确目标文件**：`crates/aether-core/src/transfer/registry.rs`、`crates/aether-core/src/domain/task.rs`（仅补任务字段）、`crates/aether-core/src/storage/schema.rs`（消费C11已有active_operations表，不重复改version）；`crates/aether-core/tests/c06_tasks.rs`。

**小步动作**：

1. registry唯一拥有任务ID、snapshot、token、request_id与event订阅；start只登记job，执行由app提交后台入口。copy/move/size/archive共用终态规则。
2. 用调用方request_id防同一次粘贴/拖放重复执行；同ID同payload返回原任务，同ID不同payload返回Conflict。用户发起第二次合法操作用新ID，不按2秒猜测意图。
3. 实现Queued→Running→Succeeded/Partial/Failed与Cancelling→Cancelled，取消/完成竞争基于提交facts；只发布一次终态。
4. active_operations记录事务阶段和产物身份；新app启动将未终态项标Failed/Interrupted，核对本次临时产物，不能自动重放。长I/O期间不持DB锁。
5. 清除完成任务只清理终态快照（遵守30秒最小保留，便于窗口消费）；不删history，不清Running/Cancelling。窗口关闭只退订，任务仍归AppServices。
6. 把task-created、progress、terminal接口交app；要求permit在spawn_blocking前拿到，并在worker真实退出后释放。此项由app验收记录与本卡交付关联。

**契约/夹具**：可控worker barrier：Queued时cancel、Running中cancel、提交后立刻cancel；两个窗口同时订阅同任务；临时SQLite重开一条phase=writing记录。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c06_tasks
```

**具体输入→预期**：`same_request_id_executes_once` 仅一份副作用；`cancelled_requires_worker_exit` barrier释放前仍Cancelling；`partial_effects_survive_cancel` 已提交路径仍在snapshot；`clear_does_not_remove_running` 清除后仍查得到；`reopen_marks_interrupted_without_replay` 无新的文件写入。

**完成证据**：记录每种状态事件序列和单终态计数；app消费同一registry的多窗口任务演示可定位；没有每窗口各自一套任务map。

## C07 · ZIP 计划、受约束解压与失败清理

**前置**：C04、C05、C06；平台AtomicFs no-follow子链和no-replace集成已通过。

**输入**：旧 `fs.rs:1437–1539/2206`；`lib_tests.rs:1251–1368`；复审1.2两个明确夹具与排班S4。

**精确目标文件**：`crates/aether-core/src/archive/{mod,plan,compress,extract}.rs`；`crates/aether-core/tests/c07_archive.rs`；`crates/aether-core/tests/support/zip_fixture.rs`。

**小步动作**：

1. 将ZIP元数据读取与写入拆开。计划验证全部条目：绝对/.. /NUL/反斜杠歧义/驱动器前缀/symlink条目拒绝；归一后的同名或文件目录类型冲突拒绝。
2. 压缩输出走staged+明确冲突策略，finish/flush之前不覆盖旧ZIP；排除输出本身，重复归档名要求计划修正。
3. 解压锚定用户选定root，内部逐段no-follow打开；每个文件独占创建。现有目录允许使用但不得作为本次创建目录登记；现有文件一律不覆盖。
4. 真实读取时检查累计字节/单文件/条目预算与cancel；默认值见04，可注入小budget；不使用header声明量代替计量。
5. 维护本次创建对象及identity清单；失败逆序清理，目录仅仍为空才删除。清理受外部变化阻挡时返回CleanupPending，不删整个output_dir。
6. 向registry与history返回actual outputs和部分结果；取消发生在staged压缩和已解压几项两个阶段均保真。

**契约/夹具**：测试代码实时构造ZIP，不提交恶意二进制大文件。必备：`newdir/`+`newdir/../victim.txt`；`link/new.txt`且link预存指向外部；`same`+`./same`；大小写冲突；空文件/Unicode名；第2项故障。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c07_archive
```

**具体输入→预期**：`parent_segment_never_overwrites_victim` original不变；`existing_parent_symlink_cannot_escape` outside无新文件；`late_conflict_is_never_truncated` 保留并发目标；`budget_exact_limit_succeeds_plus_one_fails` 以实际bytes判定；`cleanup_keeps_foreign_added_child` 不递归删外部新内容；`failed_compress_preserves_previous_zip` 旧压缩包可读。

**完成证据**：危险条目被拒且明确验证根外/既有对象内容；正常压缩解压往返有效；平台真实竞争测试覆盖输出父链变化，只有词法校验不算完成。

## C08 · 公开远程配置与SecretStore

**前置**：C01、C11；平台Keychain owner读取本卡SecretId/service/account规则。

**输入**：旧 `remote.rs:290–434/491–575/650–856`；`src/lib/remote-connections.ts`；`src/__tests__/remote-connections.test.ts`；排班S10凭据生命周期原则。

**精确目标文件**：`crates/aether-core/src/secrets.rs`、`crates/aether-core/src/remote/{mod,model,config,path}.rs`；`crates/aether-core/tests/c08_remote_config.rs`、`crates/aether-core/tests/support/secrets.rs`。

**小步动作**：

1. 移植四协议、端口默认值、SFTP密码/私钥两种认证和base_path；host用结构化host解析，禁止userinfo/path/query混入，保留合法IPv6。
2. 公开配置只含SecretId引用和存在状态，输入secret用非Serialize类型。定义Keep/Set/Clear，重复保存没填密码必须保持旧凭据。
3. service=`com.aether.explorer.gpui`；版本化account见04。先SQL登记new_id的prepared-set，再Set新account并read-back；切换引用的SQL事务同时移除new_id准备项并登记old_id待清理，随后删除old account。任何阶段中断都可按DB中SecretId清理/重试；初始SQL失败不写Keychain。Clear/删除配置也先事务登记待清理ID，不能误删别的provider/connection account。
4. 读取区分Missing/LockedOrDenied/Available；界面可重新填写或重试，不静默切换空密码。私钥路径允许用户正常选择，`~`展开由显式home输入完成。
5. 保存连接递增revision并通知cache失效；测试未保存草稿保留同draft ID以便test-save-open但不自动写公开连接表。
6. 禁止调用旧Keychain service；公开配置导出、错误和日志走脱敏出口。将trait与fixture交平台真实Keychain集成。

**契约/夹具**：两个remote和两个AI provider共用mockSecretStore；操作故障点包含set失败/read-back失败/SQL提交失败/delete失败；key仅合成值`test-only-secret`。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c08_remote_config
```

**具体输入→预期**：`host_and_ipv6_are_not_url_text` `::1`合法、`user@evil/path`拒绝；`keep_does_not_erase_secret` id保持；`sql_failure_does_not_switch_secret_reference` 活跃配置仍指旧可读secret；`restart_cleans_prepared_unreferenced_secret` Keychain已写/SQL未切换时重启仍能清理该新ID；`cleanup_queue_contains_ids_only` 无明文；`public_json_never_contains_secret` 序列化没有合成secret；`old_service_is_never_queried` mock调用日志只含新service。

**完成证据**：每个失败点后重启/重读仍能解释有效引用；平台真实Keychain锁定/拒绝与删除检查由PLATFORM交付，不能用mock消除该依赖。

## C09 · SFTP先验证主机再认证并复用受控会话

**前置**：C08；C02目录事件契约；本卡用Rust测试依赖 `russh` / `russh-sftp` 建loopback SSH/SFTP fixture，由依赖基线卡核对API后固定版本，不使用用户已有服务器。

**输入**：旧 `remote.rs:24–70/167–287/1032–1247`；`:1645` 算法测试；复审02-F-03/F-12与排班S1。

**精确目标文件**：`crates/aether-core/src/remote/{sftp,host_key,cache,limits}.rs`；`crates/aether-core/tests/c09_sftp.rs`、`crates/aether-core/tests/support/ssh_server.rs`；`tests/fixtures/remote/sftp/README.md`；`crates/aether-core/Cargo.toml`（仅新增固定test依赖，锁文件由基线owner串行更新）。

**小步动作**：

1. 抽出connect/handshake逻辑，保留明确算法协商错误，不直接复制handshake后立即userauth的顺序。
2. 取得host key并查询host_trust；未知返回HostKeyUnknown，变化返回HostKeyChanged；此时测试服务器不得收到认证尝试。接受信任动作在独立SQL事务记录精确key和revision后重试。
3. 已信任才加载本次secret认证；密码/私钥都覆盖，错误脱敏。host/port/算法/key显示信息来自实际握手，不能由模型或显示标签代替。
4. 会话cache键含配置/凭据/trust revision，idle600秒；每连接只允许一个operation，mutex不跨UI等待，清理失效会话先取消在途请求。
5. list只读取目录，remote path单独编码，保留远程未知种类，size/time从协议原值保留；每步deadline/cancel贯穿。
6. 用 `russh` / `russh-sftp` 的server组件在随机loopback端口实现密码/公钥认证计数和只读SFTP目录响应，不另写SSH/SFTP包解析器；测试通知ready后才连接。key与文件仅在TempDir，测试结束关闭listener并await服务任务退出；不得启动/修改系统sshd或依赖用户Remote Login开关。

**契约/夹具**：已知key A、未知A、同host/port换key B；非默认端口；密码与加密私钥；同一连接连续test/list、改变凭据和trust；超时/取消时服务器延迟响应。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c09_sftp
```

**具体输入→预期**：`unknown_host_does_not_authenticate` auth计数0；`changed_key_blocks_cached_session` 不使用旧session继续；`accepted_key_allows_password_and_private_key` 两种认证可列目录；`same_identity_reuses_session` handshake计数不随每次list增加；`trust_revision_invalidates_cache` 新revision重新握手；`cancel_releases_connection_slot` 终态后permit归还。

**完成证据**：记录服务器观测的握手/认证次数与worker退出，不只测信任字符串比较。测试server依赖与最小SFTP响应必须随本卡交付；若无法启动则卡停在needs-verification，不能改成默认trust-all或把未运行测试标为通过。

## C10 · FTP/WebDAV只读浏览、预算和实际终止

**前置**：C08、C09的通用limits接口；依赖基线固定FTP/HTTP/XML版本，不能继续使用已知EOF忙循环而靠UI超时遮蔽。

**输入**：旧 `remote.rs:92–114/1249–1431/1432–1572`；`:1715–1790` WebDAV测试；复审02-F-05/F-13/F-24与排班S6/S8。

**精确目标文件**：`crates/aether-core/src/remote/{ftp,webdav,limits,path}.rs`；`crates/aether-core/tests/c10_remote_protocols.rs`；`crates/aether-core/tests/support/{ftp_server,http_server}.rs`；`tests/fixtures/remote/webdav.xml`。

**小步动作**：

1. 移植FTP listing解析和WebDAV Depth1结果解析，base_path只拼一次，远程路径按段编码；拒绝远程写动作。
2. 用统一deadline覆盖解析、连接、读响应；同步读取设置I/O timeout，在循环检查cancel；禁止复制spawn线程后recv_timeout即返回的旧wrapper。
3. FTP验证CR/LF实参，控制响应/单行/条目预算见04；EOF退出，不完整banner有界失败。PASV地址以已连接peer为准，不能跟随恶意另一个主机。
4. WebDAV禁用跨origin自动redirect，最多5次同源重定向，拒绝HTTPS降级；Basic auth绑定初始origin。支持用户显式的HTTP和内网host。
5. 按响应实际字节和XML response计数限制，超限返回ResourceLimit/incomplete，不能正常Finished。测试budget参数可缩小，保留产品默认值。
6. 每个测试服务记录连接/请求/auth header/关闭事件，等待自身worker退出后再完成测试；拒绝仅断言UI future已超时。

**契约/夹具**：FTP正常/EOF multiline/慢流/超长单行/PASV外部地址；HTTP A/B两个loopback端口模拟origin；WebDAV base `/dav/root` + `/docs`，以及body上限+1。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c10_remote_protocols
```

**具体输入→预期**：`ftp_multiline_eof_exits_worker` deadline内退出且CPU不忙循环；`pasv_other_host_is_not_contacted` 另一listener接受数0；`webdav_cross_origin_never_receives_auth` A→B→B和A→B→A均不发凭据给B；`same_origin_redirect_works` 合法路径成功；`base_path_is_not_repeated` 请求为/dav/root/docs；`response_exact_limit_and_overflow` 达限可用、超一字节明确失败。

**完成证据**：协议fixture捕获实际网络行为及所有worker归零；未知行为不能继承原审计的严重性标签。真实NAS兼容性作为平台/集成验收另记录，不把内网全面禁用当作通过。

## C11 · 唯一SQLite Store、设置与集合

**前置**：C01；平台AppPaths契约；新项目Cargo.lock已包含固定rusqlite版本。

**输入**：旧 `App.tsx:105/331–418`；`settings.ts:158–309/328–598`；`src/types.ts:106–198`；`src/__tests__/settings.test.ts`；04第8节完整schema表与 [可执行schema-v1.sql](../references/schema-v1.sql)。

**精确目标文件**：`crates/aether-core/src/storage/{mod,schema,migrations}.rs`、`crates/aether-core/src/storage/migrations/001-init.sql`、`crates/aether-core/src/settings/{mod,model,normalize,repository}.rs`、`crates/aether-core/src/collections/{mod,repository}.rs`；`crates/aether-core/tests/c11_storage.rs`。

**小步动作**：

1. Store::open接AppPaths的显式db路径，不自行推导旧目录。建立单Connection+Mutex，开启04规定的SQLite pragma，统一user_version=1迁移。
2. 把参考schema-v1.sql作为新core的v1迁移输入，一次创建04第8.2节所有表和索引；后续卡只加repository，不各自初始化同名表。检查bundled SQLite支持STRICT/JSON约束。SQL使用参数绑定；锁只包短SQL，无网络/fs复制/await。
3. 翻译所有设置组及旧值导入规则；新安装默认值以05/UI主题决策为准（flat、blur0），不能把旧DEFAULT_THEME的blur32当新默认。原始AI key字段不进新运行模型；提供load/update(expected_revision)/export_public。未知未来schema明确报错，数据库损坏保持文件不变。
4. Favorites/Recent/Tags采用无损Location record，去重与顺序显式；recent最多500、每位置标签最多32。缺失文件保留条目，不在load期间做真实文件清理。
5. 设置写入先验证，事务成功才返回新revision；测试两窗口用同revision更新，只允许第一笔成功。失败返回待保存状态，不让UI误报已保存。
6. 提供给C08/C12/C15的短事务辅助接口，独立repository不能持connection跨业务工作。数据库export是公开schema，不导出秘密或原生handle。

**契约/夹具**：空DB、user_version高于支持值、故意损坏的临时DB、两份相同revision更新、虚拟Favorites主页、包含所有公开旧settings字段的合成值。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c11_storage
```

**具体输入→预期**：`open_creates_schema_once` 二次打开不重复迁移；`future_schema_is_not_rebuilt` 原字节不变；`failed_transaction_keeps_previous_settings` 旧设置可读；`stale_revision_is_conflict` 第二窗口必须重读；`collections_keep_missing_targets` 缺失项仍在；`all_public_settings_roundtrip_without_secrets` 字段和默认值稳定。

**完成证据**：新路径始终为com.aether.explorer.gpui命名空间；DB事务失败无半组设置，持久化schema只有此owner。app用一个Store实例共享多窗口，后台入口实测由UI组交付。

## C12 · 旧数据只读导入与可重试提交

**前置**：C11、C08公开连接模型、C15历史模型和repository；旧文件只作为选中的read-only输入。

**输入**：旧 `settings.ts:527/565`、`operation-history.ts:15–32/499–555`、`ai-ops-log.ts:7/187`、`remote.rs:405`；04第9节导入表；[四份旧schema合成JSON及预期](../fixtures/legacy/README.md)。

**精确目标文件**：`crates/aether-core/src/import/{mod,legacy,plan,commit}.rs`；`crates/aether-core/tests/c12_import.rs`；`tests/fixtures/legacy/{settings-backup-v1,operation-history,ai-ops,remote-connections}.json`（复制本手册四份参考）；`tests/fixtures/legacy/{settings-v3,ai-ops-array,remote-connections-nested}.json`（按README派生）。

**小步动作**：

1. 复制参考目录四份JSON到新repo tests/fixtures/legacy，按README派生旧settings store、AI sessions数组、远程嵌套形态，再在测试内生成非法项与未来schema。参考文件不含secret；验证忽略旧AI key的用例只在测试内存构造合成字符串，不向用户数据取值。
2. inspect只读用户选中文件，识别顶层key/version；normalize解析旧路径scheme并转domain；未知未来version拒绝。禁止扫描WebKit/localStorage目录或读取旧Keychain。
3. 生成ImportPlan：数量、来源revision、冲突组、新旧设置差异、坏项、忽略secret、旧历史不可撤销数、执行类配置待审。没有confirm不写新DB。
4. 旧执行类配置默认disabled/pending-review，含terminalArgs/terminalScripts/customTerminalCommand/contextMenuExtensions全部入口；不能仅强制confirmExecution而仍默认激活。
5. commit再次核对source revision，按04合并规则在一个事务内提交所有公开数据及import_runs。重复导入行key幂等；失败不得出现“部分设置已写但report说失败”的状态。
6. 旧历史统一origin LegacyImport，强制no undo，即使JSON有true也不继承；同id优先operation-history版本。旧明文key仅忽略并提示重设，不把它写日志/临时文件。

**契约/夹具示例**：`{"theme":{"defaultHomePath":"aether://favorites","aiApiKey":"test-only-secret","terminalScripts":[{"script":"echo fixture","enabled":true}]},"favorites":["/tmp/a","/tmp/a"]}` → 首页Favorites、收藏1项、无secret落库、script存在但disabled。历史fixture含同名`foo`的旧reverseOp，只展示。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c12_import
```

**具体输入→预期**：`inspect_is_read_only` 选中文件字节/mtime不变；`confirm_is_required_before_commit` DB无新行；`legacy_history_cannot_undo` 全部false且原因明确；`executable_settings_import_disabled` 两导入入口均禁用；`repeat_import_is_idempotent` 第二次无重复行；`source_change_requires_new_plan` 预览后改源则无提交；`transaction_failure_commits_nothing` 所有表行数保持。

**完成证据**：来源只读、事务原子、重复执行和每种旧形态都验证；交UI的是ImportPlan/report数据，不是临时“读取本机WebKit自动迁移”的隐藏入口。

## C13 · AI Provider与受限响应解析

**前置**：C08，C10已交付可复用HTTP测试fixture；app长期reqwest client和runtime入口可注入；本卡不执行文件操作。

**输入**：旧 `ai-service.ts:44–259/264–360` 完整请求/解析段；04第10节provider表和预算。

**精确目标文件**：`crates/aether-core/src/ai/{mod,provider,request,parse}.rs`；`crates/aether-core/tests/c13_ai_provider.rs`；`crates/aether-core/tests/support/http_server.rs`（复用C10）。

**小步动作**：

1. 定义Claude/OpenAI-compatible/Ollama公开配置，URL解析与所需path拼接；模型列表返回统一id列表。provider ID与secret引用稳定，不把key并回settings。
2. 使用注入的异步Client发请求，分别构造messages/system/headers；无需旧browser专用header。允许显式HTTP(S)内网/Ollama，不允许file/javascript scheme。
3. 30秒timeout、cancel、2MiB实际响应预算；错误体截断并脱敏；本地测试用短注入deadline不等待30秒。
4. parse只接受完整JSON或一层完整fence；逐字段校验严格op schema，未知类型/错误类型/过量ops拒绝。rename数组数量与输入相同，元素必须字符串且通过child-name验证。
5. 请求构造只接受选中项name/path/type和instruction，不读内容。模型列表最多10000，AI计划最多2000ops；上限+1明确错误。

**契约/夹具**：三种provider响应；openAI兼容base URL；缺content、HTTP401、超时、chunked超限；错误体含合成secret；数组`[{},"ok"]`；完整fence和前后混入额外文本。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c13_ai_provider
```

**具体输入→预期**：`provider_routes_and_auth_are_correct` 本地server收到对应path/header；`cancel_is_distinct_from_timeout` code可区分；`response_over_budget_stops_reading` 不累积无限body；`rename_requires_exact_string_count` 数量/类型不符拒绝；`error_redacts_secret` 没有合成key；`request_does_not_read_file_contents` fixture内容从未进入body。

**完成证据**：本地server观测到三个provider和模型列表契约；无真实付费调用或真实key。传给下一卡的是未授权的候选计划，不能直接把parse结果当可执行命令。

## C14 · AI计划绑定、确认与实际执行

**前置**：C13、C04、C05、C07、C15；03的预览/确认契约已定，core以fake consumer验证完整链。真实UI由U12随后消费C14，不把UI实现完成列为core前置。

**输入**：旧 `ai-service.ts:264/283/322/349`；`src/components/AIRenamePanel.tsx:118` mkdir结果被忽略的复审路径；复审03-F-09与排班S5；03OperationEffect。

**精确目标文件**：`crates/aether-core/src/ai/{plan,execute}.rs`；`crates/aether-core/tests/c14_ai_plan.rs`。

**小步动作**：

1. 把模型候选转TypedPlan，校验每个源绑定ApprovedInputs中真实Location/identity；未选同名路径拒绝。目的地必须在计划预览中完整显示并被确认，不按当前目录一刀限制合法跨目录选择。
2. mkdir等产物分配StepId，后续引用StepOutput；建立依赖图并拒绝循环/前置不存在/未知action。批量重命名生成同一计划模型，不保留另一套执行器。
3. confirm绑定plan revision与approved inputs，执行前重新核对identity和目标冲突，变化返回SourceChanged/Conflict要求重新预览。
4. 每step调用现有fs/transfer/archive/TrashService；成功用actual effect填StepOutput。依赖失败标SkippedDependency，独立step继续，取消停止新step并清理未提交产物。
5. 将全部实际effects写入C15 history，即便部分失败/取消；写历史失败只重试存储，不重复文件操作。对Remote/Collection执行修改明确Unsupported。

**契约/夹具**：选中`/tmp/selected/a.txt`，模型插入`/tmp/unselected/a.txt`；已有foo目录，计划mkdir foo→move选中a到StepOutput；创建后同名collision；计划确认后替换源inode。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c14_ai_plan
```

**具体输入→预期**：`unselected_same_basename_is_rejected` 未选对象不受影响；`mkdir_actual_output_feeds_move` 真正创建foo copy并移入它，原foo不变；`changed_identity_after_confirmation_blocks` 不执行；`failed_dependency_skips_children_only` 独立step仍可成功；`cancel_records_committed_effects` history含已完成事实；`history_retry_never_reexecutes_filesystem` 文件调用计数不增加。

**完成证据**：UI显示与磁盘实际变化逐项一致，完整source/target未被basename替代；C15消费actual effects，不从请求推导undo。

## C15 · 统一历史、分页、保留期与真实effect存储

**前置**：C01、C11、C05。本卡先定义统一历史模型与LegacyImport来源，随后C12消费；C14依赖本卡，不能互相等待“对方写完再接线”。

**输入**：旧 `src/types.ts:200–290`；`operation-history.ts:15–84/152–234/290–403/430–747`；`src/__tests__/operation-history.test.ts`；04第11节。

**精确目标文件**：`crates/aether-core/src/history/{mod,model,repository}.rs`；`crates/aether-core/tests/c15_history.rs`。

**小步动作**：

1. 用shared OperationEffect构建session模型，来源manual/ai、类别、标题、摘要、统计由实际outcomes生成；新history timestamp统一UTC ms，effects identity仍保留ns。
2. 保存session+effects一个事务；search_text只作派生索引，payload不重复整份effects。按(timestamp desc,id)稳定排序。
3. 实现page/query/source/dateFrom/dateTo，默认20/最大100；load_all真正遍历分页或无分页查询，不能沿用旧loadOperationSessions被最大100截断的行为。
4. 保留期默认7/1–90天，session默认500/硬上限1000；清理index与effects同事务，不改任何文件系统对象。缺坏记录返回错误/warning，不悄悄变成功空结果。
5. history保存失败返回“业务成功、记录失败”分层结果，并支持以operation_id幂等重试；重复写相同session不增加记录。
6. 导入记录origin LegacyImport不可undo；新session超过2000条可审计明细自动undo禁用但保留真实结果，不截掉明细后伪称可完整撤销。

**契约/夹具**：固定clock，manual/ai共501个session，边界日期恰好7天；同timestamp不同id；一session2001effects；SQL中断；legacy canUndo=true。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c15_history
```

**具体输入→预期**：`filter_and_page_have_stable_total` query/source/date条件与total一致；`load_all_is_not_truncated_at_100` 可取完整500；`retention_boundary_and_max_sessions` 边界规则固定；`session_effects_commit_together` 无孤儿/缺明细；`idempotent_history_retry` 仅一条；`legacy_and_oversized_sessions_disable_undo` 不能执行；`prune_never_mutates_files` 文件内容未动。

**完成证据**：分页、搜索、来源和保留期有确定结果；历史来自实际operation results；业务失败与history保存失败不会互相伪装。

## C16 · 基于对象身份的有限撤销

**前置**：C15、C04、C05、C07；平台TrashService；C14产物引用已统一。01/03字段发生变化须同步本卡与UI消费者。

**输入**：旧 `operation-history-undo.ts` 全文件；`operation-history.ts:750–785`；`src/__tests__/operation-history-undo.test.ts`；复审1.2错误目录undo和排班S5。

**精确目标文件**：`crates/aether-core/src/history/undo.rs`、`crates/aether-core/src/fs/identity.rs`（仅补需要的现场校验）；`crates/aether-core/tests/c16_undo.rs`；`crates/aether-core/tests/support/trash.rs`。

**小步动作**：

1. derive_undo_plan只读取新effect的actual destination与identity；旧import、覆盖但无可恢复备份、Trash、未知结果一律返回明确不可撤销原因，不能相信持久化canUndo布尔值。
2. 同session并发undo用状态条件更新确保单执行者；逆依赖顺序逐项校验identity/revision、目标空闲和必要目录状态，执行点再次验证并使用原子no-replace。
3. rename/move恢复原位置；CopiedCrossDevice只Trash副本不动保留源；新文件/未覆盖压缩包仅Trash本次产物；新目录必须仍为空。
4. 目录复制/解压只有完整manifest≤2000项、全部身份一致且无外部新增条目时允许：先预检完整树，再逆序处理每项，每次仍现场校验；否则整项不可自动undo。不能对根直接remove_dir_all。
5. 每项undo结果马上事务落库；自身前一步逆操作导致的路径/ctime变化更新后续依赖预期；外部改动SourceChanged仍拒绝。部分成功记录UndoPartial，重试只处理未成功项，不再触碰成功项。
6. 任一Trash不可用时停止该项并保留对象，不永久删除。取消后保留已撤销facts和待处理项，UI可解释每项原因。

**契约/夹具**：rename→move两步同对象；实际foo copy而原foo已有；目标inode被替换；同inode文件内容长度/mtime变化；新目录加入外部子项；副本与源同时存在；两次并发undo；第2项Trash失败。

**精确测试命令**：

```bash
cargo test --locked -p aether-core --test c16_undo
```

**具体输入→预期**：`undo_uses_actual_foo_copy_only` 原foo从未被Trash；`replaced_inode_is_refused` 外部对象不动；`modified_file_is_refused` 变化对象不删；`own_reverse_changes_do_not_break_dependency_chain` move后rename可顺利还原；`new_child_blocks_directory_undo` 目录及新增内容保留；`exdev_undo_keeps_source` 只处理副本；`concurrent_undo_executes_once` 副作用1次；`partial_undo_persists_each_item` 再试不重复成功项；`legacy_history_is_never_executable` 没有filesystem调用。

**完成证据**：真实临时文件身份与实际对象变化的断言，不能全部用exists布尔mock；平台Trash失败路径有效；手动操作、AI操作和历史页消费同一undo service。通过这些证据后才在UI启用相应undo按钮。

## 核心交付给整体验收的清单

完成所有C卡后，仅对新项目执行一次覆盖本组的验证：

```bash
cargo fmt --all -- --check
cargo test --locked -p aether-core
cargo clippy --locked -p aether-core --all-targets -- -D warnings
```

把以下结果交给总验收owner：78行命令inventory已映射；C01–C16具体测试日志；平台AtomicFs/Trash/Keychain实际证据位置；app单runtime/并发permit/晚结果丢弃证据位置；导入源不变及新数据库目录记录；未完成环境依赖。上述检查在实现前都属于**待执行**，不能把本手册的命令文本当成验证通过。
