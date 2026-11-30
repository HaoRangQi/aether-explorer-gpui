# 文件操作、预览、集合和传输：F057–F097逐项实施

本页把 [功能清单](../inventories/features.csv) 的F057–F097细化到行为分支。全部新路径相对 `aether-explorer-gpui`；旧来源相对旧仓库，基线为 `f59b1b5b836b52f37a72159c68c31f4481e65c93`。本次仅文档，任何“用例/完成证据”均是后续实施验收要求，不是已运行结果。

类型与服务入口采用 [03契约](../03-contracts.md)、[API清单](../references/api-contracts.md)，数据和事务采用 [04规范](../04-core-and-data.md)。C卡见 [核心任务](../tasks/02-core-data.md)，U卡见 [UI任务](../tasks/03-ui.md)，P卡见 [平台任务](../tasks/04-platform-release.md)。每项证据存新项目 `docs/evidence/features/Fxxx.md`，引用实际运行的C/U/P测试及实际渲染。已知安全问题只采用 复审（旧项目路径：`../../../../security-audit/05-REVIEW.md`） 已支持的结论；尚未动态复现的影响明确标为待验。

以下旧源码简称的完整路径固定如下；每项的行号和符号在这些文件中查找，不指新工程文件：

| 简称 | 完整旧路径 |
|---|---|
| `fs.rs` / `transfer.rs` / `disk.rs` | `src-tauri/src/commands/fs.rs` / `src-tauri/src/commands/transfer.rs` / `src-tauri/src/commands/disk.rs` |
| `lib_tests.rs` | `src-tauri/src/lib_tests.rs` |
| `useExplorerTransferWorkflow.ts` / `useExplorerFileOperations.ts` / `useExplorerCreateEntries.ts` / `useExplorerInspector.ts` | `src/components/explorer/`下同名文件 |
| `PreviewPanel.tsx` / `FileItemRenderer.tsx` / `ExplorerShell.tsx` / `explorer-constants.ts` | `src/components/explorer/`下同名文件 |
| `ExplorerView.tsx` / `TransferModal.tsx` / `Sidebar.tsx` / `StorageView.tsx` | `src/components/`下同名文件 |
| `App.tsx` / `settings.ts` / `media-metadata.ts` / `operation-history-undo.ts` | `src/App.tsx` / `src/lib/settings.ts` / `src/lib/media-metadata.ts` / `src/lib/operation-history-undo.ts` |

新目标中的 `fs/transfer/archive/operations/collections/history`均指 `crates/aether-core/src/`下模块；U任务写 `crates/aether-gpui/src/`，P任务写 `crates/aether-platform-macos/src/`。本页新增行为分支由对应任务owner吸收进其测试，不另开第二套实现。

## F057 · 复制文件和目录

**当前行为与来源**：`useExplorerTransferWorkflow.ts:386 executeCopyFiles`统一多数复制入口，先确认大批量和冲突，再`startCopyFilesTask`；Rust `transfer.rs:978 copy_files_impl`执行，`:575 copy_path_with_progress`区分symlink/目录/文件，链接复制其自身。目标在真实源目录内会拒绝；远程只读条目不能复制。

**已证不足与待验**：`transfer.rs:499`的普通File::create未从创建时保留源0600权限；`:531`先exists再rename不能保证竞争时不覆盖。旧传输历史仅总数而无每项产物（workflow:432），不能据此undo。跨用户实际可读性和ACL影响需按夹具测，不能只凭mode推定全部路径泄露。

**优化比较与决策**：继续整体`fs::copy`最短但取消/进度不足；自写通用文件系统平台过重。采用现有1MiB分块算法加窄AtomicFs与每项effect，传输最多2路，目录读取独立限额，symlink仍不递归跟随。

**安全边界**：输入是用户选中真实路径、目标与已确认冲突策略。具体损害是未确认截断晚到目标、临时副本权限变宽、失败清理误删外部对象；手动跨目录本身不是漏洞。Replace与KeepBoth不能共享“先删目标”代码。

**目标与数据流**：`operations/prepare_operation → transfer/plan → transfer/copy + transaction → AtomicFs → OperationEffect → registry/history`；U10提供选中快照和目标，U11订阅任务，返回actual destination更新目标视图。

**逐步迁移**：①翻译源/目标与递归保护；②staged独占创建并在创建时限制权限；③每块检查cancel；④按Abort/Skip/KeepBoth/Replace原子提交；⑤登记每项身份和清理残留；⑥窗口关闭不取消应用任务，完成后刷新真正目标目录。

**具体用例**：`a.txt=new`复制到空目录→源保留、目标new、Copied；目的目录晚到`a.txt=other`→Abort返回Conflict且other不变；复制中取消第2项→第1项保留，第2项staged清理；链接指向大树→只复制链接；0600源→创建中和结束后的目标都不宽于需要权限。

**依赖与完成证据**：C04/C05/C06/C15、U10/U11、P01/P02/P03。引用`c05_transfer`竞争/权限/取消断言及实际多入口测试；每个Copied可追溯到真实产物，不能只凭进度100%验收。

## F058 · 移动文件和目录

**当前行为与来源**：`useExplorerFileOperations.ts:668 handleMoveFile`选择目的目录；`ExplorerView.tsx:1210`任务入口处理冲突与刷新；Rust `transfer.rs:1103 move_files_impl`区分同目录跳过、冲突和EXDEV。`:647`跨设备只复制并保留源，这是已有语义。

**已证不足与待验**：旧前后端各有短时间去重窗口，无法等价表达“一次手势一次任务”；按汇总清剪贴板可能把跨卷保留源的Cut也清掉。旧rename覆盖竞争及Replace清理需要C05真实失败夹具；没有证据支持“所有移动都会丢数据”的泛化结论。

**优化比较与决策**：自动跨卷复制后删源会改变产品风险和现有结果；保留原语义，按outcome而非请求动词显示。用request_id幂等替代时间猜测，用户主动第二次移动有新ID。

**安全边界**：执行前校验源身份、目标目录和Replace目标身份。源在确认后被替换必须拒绝；不能把旧路径上后来出现的文件移动。EXDEV没有删源步骤，UI不得暗示源已消失。

**目标与数据流**：U10产生Move OperationPlan，`transfer/move_ops.rs`返回Moved/CopiedCrossDevice/SkippedSameDirectory；C15存effects；P02只消费真正Moved项的内部Cut token，U11按结果更新统计。

**逐步迁移**：①绑定selected identities和真实目标；②预览冲突、确认plan revision；③同目录短路，目录内递归拒绝；④同卷no-replace rename/明确Replace事务；⑤EXDEV转C05 copy并source_retained=true；⑥分别刷新源/目标，历史以actual destination记录。

**具体用例**：同卷a→空B→a仅在B且Moved；a→原父目录→SkippedSameDirectory且无写入；注入EXDEV→A/B都保留且CopiedCrossDevice；确认后替换a inode→SourceChanged；重复同request_id→副作用一次，新的第二次ID→独立计划。

**依赖与完成证据**：C04/C05/C06/C15/C16、U10/U11、P01/P02/P03。要求真实同卷和平台双卷证据、终态effect及Cut消费记录；后续undo只恢复Moved或处理本次副本，不按请求统一“移回”。

## F059 · 内联或对话框重命名

**当前行为与来源**：`useExplorerFileOperations.ts:499/510 handleRenameStart/Submit`以旧name填编辑器，空值/未变值退出，Remote拒绝；`:523`调用Rust `fs.rs:1257 rename_file`，成功保存手工历史再刷新。Rust校验单段名后直接`fs::rename`。

**已证不足与待验**：Unix rename可能覆盖同名目的对象；旧历史允许无实际返回值时拼接目标，缺对象身份。IME候选确认与提交键冲突属于需要GPUI实测的交互风险，不能以网页测试结果代替。

**优化比较与决策**：全用对话框较易隔离焦点但影响快捷流程；保留内联及上下文入口，共用同一RenameAction。未改变名字不生成effect；大小写仅变更在卷支持时通过受控两阶段临时名处理，失败保留可识别中间状态，不能当作同名无操作。

**安全边界**：newName只作basename，拒绝`../x`、分隔符、NUL与非法控制字符；普通Unicode/空格不能被任意改写。确认源identity后原子不覆盖提交；目标在预览后出现也不能截断。

**目标与数据流**：`views`编辑器→AppAction::Rename→`operations/plan`→`fs/create.rs`与AtomicFs→Renamed effect→selection key/collections/history更新；原始路径不从截断标题推导。

**逐步迁移**：①分离编辑文本/EntryKey；②IME composing时Enter先给输入法；③校验并预览名称冲突；④提交时再验identity；⑤仅使用actual destination更新行与选择，失败保留可编辑文本；⑥新历史写入前后identity，C16现场复核undo。

**具体用例**：`报告.txt→报告最终.txt`成功且选中同对象新key；`../victim`拒绝、磁盘不变；目标存在→Conflict保留双方；中文候选Enter→不提前改名；大小写敏感/不敏感卷分别测`a→A`；undo前替换目标inode→拒绝，不改外部文件。

**依赖与完成证据**：C04/C15/C16、U05/U10、P01。引用重名竞争和identity测试，以及中文IME、焦点/取消、大小写卷人工记录；不以basename显示正确当作对象正确。

## F060 · 移至废纸篓

**当前行为与来源**：`useExplorerFileOperations.ts:569 handleDeleteFile`对操作集合确认后逐项Trash，保存success/partial/failed且不可undo；Rust `fs.rs:1267 delete_to_trash`调用trash crate，`:1271`把外接卷失败区分TrashUnsupported，明确不永久删除。

**已证不足与待验**：旧Promise.allSettled可一次并发很多系统调用，选择清空也会丢失失败项的上下文。复审未证明正常Trash具有权限绕过；需要验证外置卷、TCC拒绝及部分失败反馈。

**优化比较与决策**：批量直接永久删除速度快但违背产品承诺；采用受限后台逐项TrashService，UI只取消未开始项，保留已成功事实和失败选择。没有可靠恢复token就不提供假自动恢复。

**安全边界**：输入为确认集合与identity，源变更返回SourceChanged。TrashUnsupported不触发remove_file/remove_dir_all；成功提示只统计实际Trashed，用户取消确认时零调用。

**目标与数据流**：U10确认→operations executor→`platform-macos/src/trash.rs`→Trashed/错误effects→C15，失败行保留可重试；P06负责OS行为，C16明确不逆向猜废纸篓路径。

**逐步迁移**：①冻结选中对象；②确认数量与完整对象；③有限并发调用Trash；④合并每项结果；⑤只从视图移除已Trashed项；⑥显示外卷/权限原因并持久历史。

**具体用例**：2项都可Trash→计2；一项Denied→Partial且失败项仍选中；外卷不支持→原对象保留，无永久删除；取消确认→0系统调用；执行前同路径换inode→拒绝。

**依赖与完成证据**：C04/C06/C15、U10、P06/P07；临时自有文件的真实Trash证据、拒绝路径和永久删除调用不存在的检查，不能对真实用户文件试验。

## F061 · 新建文件与新建文件夹

**当前行为与来源**：`useExplorerCreateEntries.ts:88 resolveWritableTarget`选显式pane/右键目录；`:106 handleNewFile`和`:278 handleNewFolder`先在已加载列表选名称，成功按返回路径选中并进入重命名；Rust `fs.rs:1302/1354`再次唯一名处理。

**已证不足与待验**：`unique_destination:1049`尝试999后缀后返回原路径，随后fs::write可截断旧文件；前端列表可能不完整，预选名字不能预留名称。滚动DOM查询不适用GPUI虚拟列表。

**优化比较与决策**：仅在UI多查一次仍有竞争；core独占创建重试且耗尽Conflict，UI默认名只作建议。创建与重命名分两次真实操作，不能用户Esc改名就删除已创建文件。

**安全边界**：Collection没有可写目录；Remote只读；目标pane来自动作快照。叶名称校验，文件create_new、目录mkdir；所有候选占用时保留原内容，未确认覆盖不进入Replace。

**目标与数据流**：U10→prepare/create→C04 actual Created effect→C15；U05按返回EntryKey选择、scroll_to_key并聚焦编辑器，不按旧index或预测名定位。

**逐步迁移**：①确定pane真实Local目标；②选本地化默认名；③core原子候选循环；④获取产物identity；⑤更新目录/选中新key；⑥新建目录undo只有仍为空才允许。粘贴文本新建复用同路径，内容只写新文件。

**具体用例**：空目录新建→0字节新文件且编辑器聚焦；1000候选占用→Conflict所有旧字节不变；并发同名创建→两个不同actual paths；Collection空白右键→新建禁用；创建后Esc→文件保留；目录添加外来child后undo→拒绝。

**依赖与完成证据**：C04/C15/C16、U05/U10、P01。C04耗尽与并发fixture、pane目标和虚拟滚动交互记录共同验收。

## F062 · 复制POSIX路径

**当前行为与来源**：`useExplorerFileOperations.ts:188 handleCopyPaths`把选中文件path以换行连接写文本剪贴板；它与`:202`文件复制不同，不发文件URL，也不改磁盘。

**已证不足与待验**：旧String路径已可能有损，直接复制显示路径会指向不存在对象；换行文件名会与多项分隔混淆。未见此功能独立代码执行漏洞，贴入终端后的解释不应由文件管理器偷偷执行。

**优化比较与决策**：不把默认行为改成shell quoting，用户需要的是POSIX路径文本。Local UTF-8路径原样、项间换行；无法无损表示时给明确“不支持复制为文本”，仍可使用文件URL复制。Remote动作命名为“复制远程位置”，不能冒称POSIX本地路径。

**安全边界**：写剪贴板是显式操作；不把路径当命令、不插入自动换行执行、不把Collection scheme当文件。隐私影响是路径被用户送入系统剪贴板，因此仅用户触发时写，不能自动更新。

**目标与数据流**：U10收集selected EntryKey→typed text representation→P02 `write_text`→成功反馈；无core写入effect、无文件历史。

**逐步迁移**：①冻结选中顺序；②验证全部Local可无损UTF-8表示；③拼换行文本；④主线程写NSPasteboard text；⑤错误时不显示已复制；⑥文本焦点下Cmd+C仍属于文本编辑。

**具体用例**：两普通路径→按选择顺序两行；路径含空格/单引号→原样文本不执行；非UTF-8路径→明确错误不复制替代字符；输入框选字Cmd+C→只复制文字。

**依赖与完成证据**：C01、U05/U10、P02；真实读回pasteboard类型/文本及焦点测试，不创建传输任务。

## F063 · 复制文件名

**当前行为与来源**：`useExplorerFileOperations.ts:195 handleCopyNames`把selectedItems的name以换行写文本剪贴板，0项时不操作；它保留扩展名。

**已证不足与待验**：源名称可能与截断UI标题混用，非UTF-8名称不可无损String表示；换行basename的文本边界需明确。没有独立远程命令执行路径，此项主要是数据准确性与反馈可靠性。

**优化比较与决策**：保留原始全名，拒绝把视觉省略号或“显示时去扩展名”带进复制。逐项验证后一次原子写文本；不混合成功部分与静默漏掉失败项。

**安全边界**：basename中的`$(...)`、引号只是文本；不shell转义后再调用终端，也不因名字像命令而自动执行。Remote显示名字可以复制文本，绝不由该动作触发下载或写操作。

**目标与数据流**：U10 CopyNames→读取原始name→P02 write_text→反馈；仍是文本剪贴板，不发布文件URLs/Cut token。

**逐步迁移**：①按钮与快捷动作捕获EntryKey集合；②从模型取完整名；③校验文本可表示性；④换行拼接并写；⑤反馈实际数量，失败保留旧剪贴板；⑥适配列视图来源pane。

**具体用例**：`very-long-name.txt`视觉截断→复制全名；两同名不同目录→允许两行同名且数量2；空选择→不覆盖现有剪贴板；非UTF-8→错误；`a'b.txt`→准确原样。

**依赖与完成证据**：C01、U05/U10、P02；模型值与真实剪贴板读回一致，验证列视图选中来自正确pane。

## F064 · 制作副本，修正旧“制作替身”名称

**当前行为与来源**：`useExplorerFileOperations.ts:810 handleAlias`调用duplicateAsAlias；Rust `fs.rs:1368 duplicate_as_alias`通过copy_path创建完整副本，`lib_tests.rs:417/442`分别证明文件和真实目录复制；不是Finder alias。

**已证不足与待验**：FEATURES旧“alias”描述与实现不符；用户可能以为副本跟随源更新。复制权限、提交和undo风险继承F057，不能因菜单只有一项而跳过事务。

**优化比较与决策**：把实现改成alias会改变已经使用的功能；本次保留完整复制，公开命名统一“制作副本”，内部新API叫duplicate。真正alias见F065延后。

**安全边界**：目标为源同父目录，仍需独占命名和身份；禁止Replace自身。对于symlink副本保持链接，不递归复制链接目标；undo只处理actual新对象且外部修改后拒绝。

**目标与数据流**：AppAction::Duplicate→operations→`transfer/copy.rs`同目录KeepBoth→Copied effect→C15；UI以actual destination选中新副本。

**逐步迁移**：①统一菜单/翻译/历史名；②复用copy服务而非另写fs复制；③保留旧“副本”候选规则并明确耗尽错误；④返回identity；⑤失败清理staged；⑥关联C16有限undo。

**具体用例**：文本副本可独立编辑、源不变；目录副本是真目录非alias；已占用副本名→下一名字；取消大目录副本→无半成品；副本外部改动再undo→拒绝；源symlink→新symlink。

**依赖与完成证据**：C04/C05/C15/C16、U10、P01。旧两条“真实副本”测试翻译并补冲突/取消，UI文案不得再宣称alias已实现。

## F065 · 真正Finder alias文件

**当前行为与来源**：`FEATURES.md:76`曾描述alias，但`fs.rs:1368`和上述测试确认为副本；当前没有创建、解析或更新Finder alias/bookmark的实现。因此本项是planned，不是复用现有命令可完成。

**已证不足与待验**：缺alias文件格式、目标移动后解析、跨卷语义和损坏处理证据。不能把Unix symlink或复制文件改扩展名当作Finder alias，也不能假设GPUI组件库提供此OS能力。

**优化比较与决策**：新增Foundation bookmark/alias实现会引入另一项产品能力与持久格式验收；本迁移决定defer，保留F064“制作副本”。删除误导入口可立即提高准确性，不需要搭半成品alias服务。

**安全边界**：alias目标可能指向用户未预期对象，自动跟随执行具有独立授权问题；当前没有该执行路径，不能报告已发现alias漏洞。未来必须显示解析目标并限制自动执行，本次不生成任何alias数据。

**目标与数据流**：新app ActionRegistry不注册CreateFinderAlias，不调用platform bookmark API；feature状态展示只在手册/能力说明中为“未提供”，文件管理界面不摆无效按钮。

**逐步迁移**：①在源功能映射标planned；②将旧Alias action归到Duplicate；③清理新菜单里alias同义误称；④保留普通alias文件作为已有文件可打开/复制的既定行为，不专门写解析器。

**具体用例**：右键有“制作副本”无“制作替身”；点击副本产物是完整文件；浏览系统已有alias仍按OS默认打开；传入不存在的CreateAlias action→无动作，不创建空文件。

**依赖与完成证据**：U10/P06核对菜单与OS打开，不新增C/P实现卡。完成本迁移边界的证据是入口、文案和capability一致；alias能力本身保持未实现。

## F066 · ZIP压缩

**当前行为与来源**：`useExplorerFileOperations.ts:699 handleCompress`选择集合，遇同名输出给取消/保留两者/替换；Rust `fs.rs:1437 compress_files`直接File::create输出，递归`add_dir_to_zip:2206`；旧历史`:736`给输出Trash反向动作。

**已证不足与待验**：现有输出会在写ZIP之前截断，后续失败不能保留旧压缩包；前端缓存名字检查有竞争。Replace后删除新ZIP不能恢复被覆盖旧ZIP，旧自动undo标记过强。具体复审01-F-03支持这条限定问题，不支持“所有压缩都是未授权覆盖”。

**优化比较与决策**：先写临时ZIP再提交比边写最终路径可靠；采用同目录独占staged，保留选中集合和显式Replace决策，最终由AtomicFs提交。依赖ZIP新版API按C07固定文档移植，升级版本本身不替代事务。

**安全边界**：输入路径来自确认集合；输出不能等于任何输入/其递归子项，归档条目名冲突需预先暴露。未批准Replace不能覆盖晚到目标；Replace无恢复备份时不可undo。

**目标与数据流**：U10 output plan→`archive/plan.rs`→`compress.rs`→TransferTransaction→实际Archive effect→C15/U11。每块取消、真实输入输出字节进度，UI不因finalize开始就显示完成。

**逐步迁移**：①确定ZIP输出名和冲突策略；②枚举并去重条目，拒绝自身纳入；③staged独占写和取消检查；④finish/flush后原子提交；⑤失败清理本次staged；⑥effect标overwritten和undo限制，保留旧目标清理警告。

**具体用例**：两个Unicode文件→ZIP可解出同内容；输出已存在且取消→旧ZIP字节不变；写到第2文件失败→旧ZIP仍有效；两个不同目录相同basename→计划明确重名，不静默覆盖条目；Replace成功→可读新ZIP但不可谎称完整undo。

**依赖与完成证据**：C04/C05/C06/C07/C15/C16、U10/U11、P01。引用正常往返及各故障阶段证据；压缩包完整性用读取解压验证，无须常规全文件hash。

## F067 · ZIP解压

**当前行为与来源**：`useExplorerFileOperations.ts:771 handleDecompress`选文件同名输出目录并处理已存在目录；Rust `fs.rs:1468 decompress_file`先enclosed_name/exists预检再写，目录错误部分被`.ok()`忽略。

**已证不足与待验**：复审1.2确认源码路径：`newdir/`后`newdir/../victim.txt`可绕预检后截断既有文件；预存`link -> outside`可沿父symlink写出根。旧单纯zip-slip测试未覆盖这两例；本轮结论是静态控制流支持，动态夹具留C07。

**优化比较与决策**：再加一次canonicalize不能封闭竞争；采用条目计划+锚定目录句柄逐层no-follow+独占创建。输出中已有普通目录可以使用，已有文件不覆盖；不要求整个用户输出目录为空。

**安全边界**：ZIP条目为低信任输入，任意`..`、绝对路径、歧义反斜杠、symlink条目拒绝。预算按实际解压字节计，默认100000条目/总20GiB/单8GiB。错误清理只能删除本次身份匹配产物和仍为空的本次目录。

**目标与数据流**：U10批准输出root→`archive/plan/extract`→AtomicFs子链→actual outputs/cleanup状态→registry/history。root可为用户正常选择的symlink目录，open_root一次解析后锚定；归档内部子链不跟随链接。

**逐步迁移**：①规范条目并检测重复/类型冲突；②预览冲突及预算；③锁定root句柄逐段创建；④每块计量和取消；⑤记录身份manifest；⑥失败逆序清理、外部新增子项保留并报CleanupPending。

**具体用例**：正常空文件/Unicode目录→成功；newdir/../victim→拒绝且original不变；link/new→根外无写入；实际budget+1→ResourceLimit并清理本次项；外部在新目录加入child→失败清理保留child；预检后竞争同名文件→不截断。

**依赖与完成证据**：C04/C05/C06/C07/C15、U10/U11、P01；两个已知漏洞夹具、真实no-follow/竞争、正常ZIP用例都通过才可交付。

## F068 · tar.gz等更多归档格式

**当前行为与来源**：`FEATURES.md:77/78`表格以“✅zip”限定实现，Rust只使用ZIP读写；`detect_mime`能把tar/gz归类archive不代表能解压。此项planned。

**已证不足与待验**：没有tar硬链接、symlink、稀疏文件、设备节点、长路径及gzip炸弹处理；不能复用ZIP安全承诺来描述tar。没有当前tar解析器，因此不能虚构它的漏洞已经存在。

**优化比较与决策**：调用shell `tar`开发快却难统一每项identity/预算/取消；引入库需独立设计条目语义。本次defer额外格式，ZIP完整交付，非ZIP归档仍可默认应用打开。

**安全边界**：扩展名不足以证明ZIP；输入`.tar.gz`不能传ZIP解析后用“成功”吞错，未知格式不回退调用shell。保留文件本身，不生成空输出目录误导完成。

**目标与数据流**：U10 capability按明确ArchiveFormat::Zip决定内置解压；其他格式显示“内置解压仅支持ZIP”，提供OS打开动作，未提交archive任务。

**逐步迁移**：①区分内容类别与支持格式；②去掉泛化“解压任意归档”文案；③ZIP魔数/解析失败返回明确错误；④常规打开仍P06处理；⑤功能状态保留planned，不新增隐式tar后门。

**具体用例**：真实tar.gz→内置解压不可用、可系统打开；假.zip非ZIP→格式错误、零输出；正常ZIP→走F067；用户取消外部打开→不记录解压成功。

**依赖与完成证据**：C07/U10/P06核对支持矩阵与真实UI。缺少tar实现不阻断ZIP迁移，但禁止把archive图标/文件扩展识别当多格式已实现。

## F069 · 文件加密

**当前行为与来源**：`FEATURES.md:79`明确“本期不做，以后扩展”，没有加密/解密命令或密钥管理数据。当前状态excluded。

**已证不足与待验**：无可迁移实现；密码推导、认证加密、密钥恢复和断电格式均未定义，不能从ZIP加密码或AI key存储推导文件加密能力。

**优化比较与决策**：临时调用openssl或自造格式能出现一个按钮却无法给用户可恢复承诺；本迁移不新增加密，保留普通文件操作和通过系统关联打开专业工具。

**安全边界**：加密失败后删除源会造成不可恢复数据损失，弱密码/未认证密文也有独立风险；这些是未来设计要解决的条件，不是已发现当前应用漏洞。当前不能以“保护文件”名义自动改写用户数据。

**目标与数据流**：无Encrypt/Decrypt AppAction、无加密worker、无专用密钥表；普通复制加密文件按bytes保留，预览无法解析就显示不可预览，不猜内容。

**逐步迁移**：①确认78命令无加密入口；②新菜单不显示启用态加密项；③不在设置提供无效密码表单；④既有加密容器仍可复制、重命名、系统打开；⑤文档排除范围保持一致。

**具体用例**：右键无“加密完成”假入口；复制未知加密文件→内容原样；用户打开加密容器→由其默认应用处理；预览解析失败→错误状态而非删除源。

**依赖与完成证据**：U10/P06的动作注册与打开路径检查；没有实施卡声称已提供加密。验收本项是确认排除边界真实体现在UI和服务面。

## F070 · 图片预览与尺寸

**当前行为与来源**：`PreviewPanel.tsx:138`用thumbnail URL绘制图片，`:201`显示可用dimensions；`FileItemRenderer.tsx:323`网格也直接img读取thumbnail。`src/api/filesystem.ts:74`从本地路径生成asset URL，并非预先生成的小图。

**已证不足与待验**：原图作为网格缩略图会放大解码和内存开销；dimensions字段存在不证明每个真实图片都已提取尺寸。旧WebView未建立可复用的峰值内存测量，不能预先宣称GPUI已降低某个百分比。

**优化比较与决策**：GPUI直接加载全部原图仍可能同样慢；采用平台ImageIO/Quick Look有界尺寸生成和共享缓存，UI只请求可见范围。详情需要较大图时发新的目标像素尺寸，不让列表缓存存全分辨率bitmap。

**安全边界**：用户选中的本地图片是解析输入；损坏/超大尺寸可造成资源耗用，当前未证明图片库可利用漏洞。请求携带身份/mtime/generation，旧图晚回不能显示到另一个文件，更不能依据错误显示去执行删除。

**目标与数据流**：U09 PreviewRequest→P04缩略图后台→PreviewMetadata与缓存路径→U09当前身份核验→GPUI image；实际尺寸独立metadata，缓存key包含identity/mtime/目标像素与scale。

**逐步迁移**：①创建可见项请求；②后台限制并发4路和最大输出尺寸；③读取真实pixel width/height；④generation不符丢弃；⑤错误显示类型图标与明确原因；⑥切换/关闭释放观察者，不无限留texture。

**具体用例**：4000×3000 JPEG→小图解码与真实尺寸4000×3000并存；损坏PNG→失败图标不崩溃；快速A→B且A晚回→仍显示B；1000图片滚动→活跃请求/缓存预算不随累计看过项无限增长。

**依赖与完成证据**：C01/C03、U08/U09、P04；实际render及解码尺寸/并发/缓存计量，包含Retina缩放与超大图片，不能只测一个小PNG打开。

## F071 · 视频封面与时长

**当前行为与来源**：`FileItemRenderer.tsx:313`给视频tile创建`<video preload=metadata>`；`PreviewPanel.tsx:145`使用带controls的视频，onLoadedMetadata送duration；`ExplorerView.tsx:1582 handleVideoMetadataLoaded`和`media-metadata.ts:1 formatMediaDuration`格式化时长。

**已证不足与待验**：每tile播放器可累积解码器/元数据读取；旧duration按显示字符串存入行对象。实际资源占用需测，不把所有预载都称为安全漏洞；损坏视频和极长duration要有明确状态。

**优化比较与决策**：列表/网格用AVAssetImageGenerator生成静态封面，单个选中预览使用AVPlayerView。保留用户播放能力而不是只换成静态图；时长保留seconds或有理时标，UI复用既有m:ss/h:mm:ss规则。

**安全边界**：不自动播放声音，不为不可读Remote URL发隐式网络请求；媒体解析失败不执行外部shell。NativeView只主线程持有，关闭选择必须停止播放和释放回调，否则旧媒体仍可在后台播放。

**目标与数据流**：U09发PreviewRequest→P04元数据/封面后台→Metadata(duration,thumbnail)；选择播放时主线程create_preview→native_host，generation防止旧播放视图附着到新文件。

**逐步迁移**：①区分封面request与播放器instance；②限制可见区封面并发；③缓存按identity/mtime失效；④主线程创建/更新/关闭播放器；⑤统一duration格式；⑥处理无视频轨/损坏/权限失败。

**具体用例**：65秒→1:05；3661秒→1:01:01；NaN/负时长→未知而非0:00；100个视频tile→无100个播放器；播放A后切B→A停止；损坏mov→错误可关闭且窗口仍响应。

**依赖与完成证据**：C01/C03、U09、P04；真实静态封面、单播放器生命周期、音频停止和duration测试，不能用HTML视频截图代替原生承载验收。

## F072 · PDF首页预览

**当前行为与来源**：`PreviewPanel.tsx:159–179`仅本地PDF用iframe调用`getPdfPreviewSrc`并显示加载/失败；并未在Rust创建PDF页bitmap。Remote不走本地PDF iframe。

**已证不足与待验**：iframe onLoad不能证明首页已成功渲染，错误和空页可能难区分；加载整个PDF组件用于网格缩图有不必要资源成本。没有本轮已证PDF代码执行漏洞，解析器边界依平台能力验收。

**优化比较与决策**：首页预览使用PDFKit/Quick Look限定像素缩略图；需要阅读交互时由P04 PDFView承载，或显式系统打开。首页结果不宣称已实现全文搜索/编辑。

**安全边界**：PDF是低信任文档，拒绝把内嵌链接自动转成外部打开；加密PDF需显示需密码/无法预览状态，不空白伪成功。原生handle不可送到Send worker或DB。

**目标与数据流**：U09 entry identity+page0+target size→平台preview→缓存首页bitmap/structured error→当前generation渲染；交互PDFView仅native_host持有。

**逐步迁移**：①去掉asset iframe协议拼接；②后台打开本地PDF并检查page count；③渲染page0规定尺寸；④错误映射至loading/ready/locked/failed；⑤切换文件释放旧观察者；⑥系统打开仍独立动作。

**具体用例**：多页PDF→显示第一页不预渲染全书；加密PDF→Locked说明无假空页；损坏PDF→错误；选择A后B且A晚回→B不被覆盖；Remote PDF→本地预览不可用且不偷偷下载。

**依赖与完成证据**：C01/C03、U09、P04；page0内容截图与加密/损坏/切换生命周期用例，内存受目标像素而非PDF页数驱动。

## F073 · 系统Quick Look与开关

**当前行为与来源**：`useExplorerFileOperations.ts:284 handleQuickLook`调用Rust `fs.rs:2265 quick_look`，Remote直接拒绝；`settings.ts:181`默认enableSpacePreview=true。空格是文件区预览入口，不等于所有文本输入都应响应。

**已证不足与待验**：旧命令拉起系统工具与新QLPreviewPanel生命周期不同；GPUI焦点、IME、窗口关闭后delegate释放必须实际检验。系统明确打开用户文件是既有功能，复审撤回“能Quick Look即执行绕过”的定性。

**优化比较与决策**：继续spawn qlmanage省改动但控制/关闭/切换弱；采用P04 QLPreviewPanel与明确主线程delegate。保留开关，关闭时空格交正常焦点路由，不触发另一个静默预览实现。

**安全边界**：只有真实Local selection可以作为Quick Look item，Collection root/Remote不能伪装路径；请求失败显示权限/不支持。text input或IME composing中空格属于输入。

**目标与数据流**：U05 KeyRouter检查焦点与enableSpacePreview→U09 action→P04 quick_look.rs→主线程panel；选中变更传新key，关闭清理delegate。

**逐步迁移**：①绑定开关到共享settings；②注册焦点敏感空格action；③构造本地file URL数组；④创建/更新panel；⑤窗口关闭与Esc关闭一致；⑥记录失败反馈，不创建传输history。

**具体用例**：文件区选PDF空格→系统预览；开关false→无panel；重命名输入框空格→插空格；Remote条目→拒绝；预览打开后关窗口→无悬空delegate；再次打开→正常工作。

**依赖与完成证据**：C01/C11、U05/U09、P04；真实OS面板、焦点/IME、开关持久化和多窗口生命周期验收，不以按钮点击日志为完成。

## F074 · 文件属性与目录大小统计

**当前行为与来源**：`useExplorerInspector.ts:90/106/321`选择详情来源、补metadata和轮询目录大小任务；`PreviewPanel.tsx:220`区分估算/统计/错误并可展示allocated bytes与skipped count。Rust `fs.rs:1629/1726`已有精确遍历和预算估算。

**已证不足与待验**：旧FileEntry把大小/时间格式化成String；180ms轮询增加状态同步，选中改变必须取消旧task。未知大小显示`--`已有基础，不能迁成0B。大目录性能和权限跳过影响需量化。

**优化比较与决策**：打开属性就同步递归会卡UI；采用基础详情立即显示、精确大小后台事件、快速估算仅列表用途。保留logical/allocated/skipped信息，UI按原值排序和格式化。

**安全边界**：只读统计不能跟随symlink环或调用hash遍历；不把部分读取成功标精确。TCC拒绝和文件真实0字节不同，错误必须附受影响路径且不泄漏secret内容。

**目标与数据流**：U09 InspectorSelection→C03 metadata/size→C06 task snapshot→generation校验→Material详情行；open-with额外字段P06懒取，不在目录列表逐项查询。

**逐步迁移**：①保留raw size/timestamps；②拆details loading与size loading；③取消前一选择统计；④订阅进度替代poll；⑤worker退出后终态；⑥关闭面板取消其size读取但不影响独立传输。

**具体用例**：空文件→0B；未计算目录→未知；部分PermissionDenied→累计值+skipped+approximate；symlink环→有限结束；切A大目录到B小文件→A晚事件不污染B；取消→显示已取消和已知累计值。

**依赖与完成证据**：C01/C03/C06、U09、P06/P07；精确/估算fixture与真实面板切换、取消证据，最终详情不包含误导0B。

## F075 · 本地颜色标签增删筛选

**当前行为与来源**：`ExplorerView.tsx:1428–1455 toggleTagForItems`按path去重，多项全有标签时删除，否则给缺失项加上；`App.tsx:402`存fileTags；`explorer-constants.ts:1`定义红橙黄绿蓝紫灰，README:154明确不写macOS扩展属性。

**已证不足与待验**：旧path作为关联键，重命名/移动后可能留旧关联；Map更新跨窗口持久化缺revision保护。未见本地标签本身的独立文件权限漏洞，不能说“标签是xattr攻击面”而实际没有xattr写入。

**优化比较与决策**：本地SQLite集合最符合现有语义，系统标签另见F076；不用同步全目录扫描找标签。标签关系事务更新并广播revision，重命名后的关系根据actual effect显式改key。

**安全边界**：标签修改只动新DB，不改文件内容/权限/xattr；Tag集合条目操作仍携带真实Location。未知tag ID不触发任意SQL，使用参数绑定和规范TagId。

**目标与数据流**：U09标签选择→collections::assign_tags→collection_items(kind=tag)→settings/collections revision事件→U06过滤与U04Tag位置；C05 Renamed/Moved effect触发关联更新。

**逐步迁移**：①定义稳定七色ID与翻译label；②保存关系和顺序；③复现“全有则移除，否则添加”批量语义；④去重并限制每位置32标签；⑤改名移动跟actual destination更新；⑥投影在后台重算，不逐帧查询DB。

**具体用例**：A有红/B无红→批量加红后二者都有；再次操作→二者移除；同路径重复选择→一次关系；重命名A→标签随本次实际新path；删除标签→磁盘文件不变；Tag视图复制条目→真实Local source。

**依赖与完成证据**：C01/C11/C12、U04/U06/U09、C15效果联动；SQL行数/多窗revision和文件xattr未被写的行为证据。

## F076 · 写入macOS原生颜色标签

**当前行为与来源**：FEATURES:90/103文字提xattr但状态限定“本地标签”，README:154明确不写macOS扩展属性；应用只有fileTags设置，无Finder标签写入器。该项planned。

**已证不足与待验**：缺Finder user tags编码、多标签保留、既有xattr合并、云盘/权限语义；不能把本地颜色圆点当系统同步。没有现行xattr入口，当前不能定性为已存在扩展属性破坏漏洞。

**优化比较与决策**：迁移时同时加系统同步会引入双向冲突和权限失败；本次defer，F075保持本地定义。标签界面应说明“应用内标签”，不提供未接线的“同步Finder”开关。

**安全边界**：未来写Finder标签必须仅改该xattr并保留其他属性，不能用全量setxattr覆盖；本次没有任何xattr写入。用户对本地标签的选择不是修改外部元数据的授权。

**目标与数据流**：本项无新platform writer；U09只调用core collections，P06 metadata可读系统信息但不把它并入本地关系后自动回写。

**逐步迁移**：①所有标签文案去除系统同步承诺；②action capabilities不含WriteFinderTag；③沿用本地七色ID；④系统Finder标签保持外部既有值；⑤手册列planned独立能力。

**具体用例**：A已有Finder蓝标签，在app加红→Finder蓝仍在；app重启→本地红恢复；未授权xattr写入mock计数0；导入fileTags→只增SQLite关系。

**依赖与完成证据**：C11/C12、U09；本地标签行为与真实Finder标签保持不受影响的检查。原生标签能力继续未实现，不借“兼容macOS”结案。

## F077 · 文本代码预览和敏感文件保护

**当前行为与来源**：`ExplorerView.tsx:1692–1722`按最后选择发read_text_preview，失败清空文本；Rust `fs.rs:978–1029`默认排除.env/密钥名等并只读8192 bytes；`PreviewPanel.tsx:155`以pre渲染字符串。

**已证不足与待验**：前端把空文件、PermissionDenied、非法UTF8都并成空字符串，用户难判断；8KiB尾部切断UTF8可把合法文本判非法；symlink目标敏感策略需补。复审确认名单已转小写，不能重写“大小写绕过”已否定结论。

**优化比较与决策**：无限读取或把Markdown当HTML渲染不必要；保留短文本只读预览，用类型化PreviewState区分空/截断/拒绝/二进制。文本不走WebView解释执行，敏感策略只约束自动预览，不禁止用户显式系统打开。

**安全边界**：文件名与解析目标都检查敏感规则，防正常名symlink暴露.env；`<script>`显示字面文本。旧黑名单不是全局文件权限边界，不能用它宣称对所有秘密自动识别。

**目标与数据流**：U09 identity/generation请求→C03 preview.rs有界读取→TextPreview{content,truncated,state}→GPUI文本；旧请求取消/晚回丢弃，原始内容不进日志或history。

**逐步迁移**：①移植名单并校验实际目标；②读8192字节加UTF8尾部处理；③返回结构化状态；④清理selection变化时旧内容；⑤使用可选中/可滚动文本区域；⑥错误提供显式打开动作。

**具体用例**：0-byte文本→“空文件”；8191ASCII+中文跨边界→合法前缀+截断标记；.ENV或普通链接到.env→默认拒绝；二进制→不可文本预览；`<script>alert(1)</script>`→字面显示；A慢读后选B→只B。

**依赖与完成证据**：C03、U09、P06；内容/错误/UTF8/链接用例及实际可读字号，不能沿用旧10.5px小预览证明阅读质量。

## F078 · 文本语法高亮

**当前行为与来源**：FEATURES:91提“语法高亮”但勾选只写文本预览；`PreviewPanel.tsx:155–158`是单色pre，当前无tokenizer。状态partial，已有的是纯文本展示。

**已证不足与待验**：无语言选择、token范围、主题对比度和大文本时延证据；没有语法解析器，不能把高亮当已完成性能或安全能力。引入新解析器后需控制不可信长行耗时。

**优化比较与决策**：为8192-byte预览引入完整编辑器/语言服务器过重；本迁移保留高质量纯文本，token高亮作为独立后续能力defer，不能UI宣称“智能高亮”。等字号、选择复制、错误状态完成后再引入成熟tokenizer。

**安全边界**：文本不是HTML，不执行内嵌脚本或外部链接；未知扩展名仍按纯文本。未来token输出必须只含合法byte范围，不把模型返回颜色代码拼HTML；本轮不添加该解析路径。

**目标与数据流**：U09的纯文本view消费C03结果，font/selection由GPUI Kit text能力提供；暂无highlight worker和token缓存。代码类别仅影响图标/语言提示，不伪造彩色token。

**逐步迁移**：①移除已有高亮的宣称；②确保纯文本代码缩进/换行显示；③可选中复制；④主题切换保持对比；⑤未知语言无错误而正常纯文本；⑥功能清单保留partial并说明后续提升条件。

**具体用例**：Rust/JSON/未知.txt均完整显示当前片段；极长单行横向或软换行可读、不阻塞；恶意HTML仍文本；深色主题文字可读；复制选中代码得到原字节文本而非视觉省略号。

**依赖与完成证据**：C03/U09/U02；纯文本交互和主题截图可验收迁移基线，不能把这些证据记成语法高亮已提供。

## F079 · 收藏文件和目录

**当前行为与来源**：`useExplorerFileOperations.ts:265–282`按path判定，多选全已收藏才全部移除，否则只补未收藏项；`App.tsx:392`持久化favorites；虚拟入口aether://favorites来自path-helpers。

**已证不足与待验**：旧String路径与虚拟目录混用可能给文件动作错误目标；路径失效、外卷未挂载时不能一加载就删收藏。旧多窗独立设置写入存在覆盖压力，按C11 revision解决。

**优化比较与决策**：每次收藏加载递归扫描无必要；用SQLite Location关系，按需读取目标metadata。对象改名由本app实际effects更新收藏键，外部移动无法可靠追踪则保留不可用条目，不猜新位置。

**安全边界**：收藏只是引用，不复制文件、不授予额外权限；在Favorites空白区不能按虚拟scheme创建文件。选择其中条目后复制/Trash必须使用其真实Local/Remote capabilities。

**目标与数据流**：U04/U10 toggle favorite→C11集合事务→revision事件→query_collection→真实EntryKeys+Unavailable状态；不把Collection当std::fs目录。

**逐步迁移**：①解析导入旧路径；②事务去重保序；③复现混合批量切换；④懒加载metadata且保留Missing；⑤与Renamed/Moved effects更新关联；⑥多窗口同时观察同Store。

**具体用例**：A已收藏/B未→操作后二者收藏；再次→都移除；磁盘拔出→收藏保留且不可用；Favorites中复制A→source=A实际路径；重复导入同A→仅1行；无选择空白新建→禁用。

**依赖与完成证据**：C01/C11/C12、U04/U10；缺失目标、混合切换、真实action目标及多窗revision测试，不能只验星标颜色变化。

## F080 · 最近使用列表与清空

**当前行为与来源**：`App.tsx:41 MAX_RECENT_ITEMS=100`，`:437 handleRecordRecent`去重后置前并截100；`ExplorerShell.tsx:491`清空回调只删记录。settings备份导入另允许500（settings.ts:551），两者上限不同。

**已证不足与待验**：旧UI未存逐项访问时间；导入不能凭数组顺序捏造timestamp。正常打开失败时是否记录最近应以真正open结果检查；原callback与打开流程要合并为成功事件。

**优化比较与决策**：新Store统一最多500条，是明确容量提升，保留最近优先和去重；无需操作系统全局最近记录读取。来自旧JSON的记录保存position、opened_at=NULL，新app成功打开填真实时间。

**安全边界**：Recent泄露使用路径的范围限新app本地数据；不读取其他应用历史、不同步云端。清空只删Recent关系，不能删收藏/标签/文件或执行undo。

**目标与数据流**：P06系统open成功→AppAction完成→collections::record_recent→Recent查询；U04 clear recent→单SQL事务→空状态。metadata失效项仍显示不可用，可由用户移除。

**逐步迁移**：①固定新500上限；②open成功才记录；③Location去重置前；④导入保顺序未知时间；⑤清空确认/反馈只影响Recent；⑥两窗口同时打开用共享Store确定顺序。

**具体用例**：A/B/A打开→A,B；第501个独立位置→只保最新500；打开Denied→不新增；导入无时间→不显示伪“刚刚”；清空→文件/收藏仍在；空列表显示真实空状态无mock卡片。

**依赖与完成证据**：C11/C12、U04、P06；500边界、成功事件、NULL时间和清空不改磁盘断言。旧100与新500须在变更说明标为提升。

## F081 · 快速访问目录统计卡片

**当前行为与来源**：`ExplorerShell.tsx:447–473`在特定空currentPath条件渲染QUICK_ACCESS，来自`src/constants.ts`固定name/items/modified；FEATURES:98仍标待做。显示样例数字不代表真实目录统计。

**已证不足与待验**：卡片没有可靠Location、计数owner、刷新/取消/权限状态；固定数字对文件管理器有误导。未见独立写入漏洞，因为本项没有真实文件操作执行链。

**优化比较与决策**：直接为首屏所有常用目录递归统计会拖慢启动；本迁移defer统计卡片，首页用真实Favorites/Recent。保留系统常用目录入口，但不带凭空计数和日期。

**安全边界**：不为装饰性统计静默遍历Documents/照片库或请求额外权限；未来用户选择目录后的统计再复用C03预算。当前没有授权就不能把mock来源当实际用户路径访问。

**目标与数据流**：U04首页只查询真实集合；QUICK_ACCESS与MOCK_FILES不迁入生产crate，ui_lab可用单独fixture且不得生产导入。统计能力维持planned/partial说明。

**逐步迁移**：①定位固定数组引用；②生产首页移除样例卡片；③保留真实常用目录导航；④空收藏给可操作添加入口；⑤渲染测试确保无固定“文件数量/Oct日期”假数据。

**具体用例**：全新profile→空收藏而非预置项目计数；Home/Documents入口→真实路径列表；PermissionDenied→错误不显示“0文件”；ui_lab样例不出现在生产窗口。

**依赖与完成证据**：C02/C11、U04；生产依赖检查与新profile截图，延期统计不以假卡片补位。

## F082 · iCloud路径入口

**当前行为与来源**：`Sidebar.tsx:92 getMenuPath`指向`~/Library/Mobile Documents/com~apple~CloudDocs`，正常按本地目录浏览；并没有iCloud认证、同步队列或云端API。

**已证不足与待验**：未配置iCloud时路径可能不存在，下载占位文件行为由系统提供；不能把entry显示出来等同内容已在本地或同步完成。网络离线/TCC提示需要实际macOS检验。

**优化比较与决策**：引入云同步SDK超出迁移；保留Local路径入口和系统默认打开，真实本地metadata可读就展示，无法读取时明确Missing/Permission/Unavailable，不创建这个目录来掩盖错误。

**安全边界**：CloudDocs仍是用户选择的Local路径，符合本地文件操作权限；不能把支持入口当批量上传授权。自动预览可能触发系统下载，要受用户选择和可见区预算控制，不后台遍历全部云文件。

**目标与数据流**：P06 paths解析home→U04 Location::Local CloudDocs→C02扫描→普通entries；P04显式预览请求沿本地规则，未知下载状态显示未知，不造同步图标。

**逐步迁移**：①平台提供准确home-derived路径；②入口不硬编码用户名；③NotFound/TCC错误分开；④选择文件再按需metadata/preview；⑤系统可触发下载时任务保持可取消并不谎称即时结果。

**具体用例**：已有CloudDocs→可浏览；未登录路径缺失→“位置不可用”非空目录；权限拒绝→重试入口；离线占位文件预览失败→保留条目不删；非UTF8名字→仍使用原始PathBuf。

**依赖与完成证据**：C01/C02/C03、U04/U09、P06/P07；真实有/无iCloud两环境证据，系统同步能力不列本项目完成项。

## F083 · AirDrop入口

**当前行为与来源**：FEATURES:100标planned；`ExplorerView.tsx:614`把airdrop映射`/`是占位，不是发现设备或发送文件。README:67亦称仍待增强。

**已证不足与待验**：无接收人发现、sharing service选择、发送状态/取消/失败反馈；根目录可浏览不能算AirDrop能力。没有当前AirDrop网络实现，不宣称已发现AirDrop认证漏洞。

**优化比较与决策**：自动打开Finder特殊URL可能作为未来轻方案，但不能代表本app完成传输；本次defer，去掉假“AirDrop→根目录”导航。已有Finder reveal/default open保持独立。

**安全边界**：分享文件涉及向他人传输，必须由明确选择和系统分享确认触发；迁移未授权自动发送。把用户点AirDrop误当root路径动作可能使随后操作目标误解，因此不保留占位映射。

**目标与数据流**：U04生产侧栏不注册AirDrop可用导航；若能力说明列出，标“尚未提供”且无执行按钮。无DiscoveryService或SharingService后台实例。

**逐步迁移**：①确认旧path占位；②删除新侧栏中的伪导航；③不把根目录标签叫AirDrop；④保留文件的系统打开/显示；⑤清单planned有一致原因。

**具体用例**：侧栏无可点击的假AirDrop；打开`/`标题是根目录；旧导入如果包含airdrop虚拟偏好→报告不支持并选择明确默认Favorites；任何菜单动作不会自动发网络文件。

**依赖与完成证据**：U04/U10/P06边界检查；无新平台实现卡，AirDrop本身保持未完成，实际UI不制造支持假象。

## F084 · 废纸篓目录访问

**当前行为与来源**：`Sidebar.tsx:95`将Trash入口指向`${homeDir}/.Trash`，FEATURES:101的完成状态明确只有访问；一般目录读取通过Rust fs服务。它不是所有卷废纸篓的统一虚拟管理器。

**已证不足与待验**：`.Trash`可能受TCC或权限保护，当前访问不等于能显示系统所有回收项；外置卷有不同废纸篓位置。没有证据支持“访问.Trash即绕过系统删除恢复权限”的定性。

**优化比较与决策**：保留用户主页.Trash的Local浏览入口，失败明示；不遍历猜测所有卷.Trashes目录。统一系统回收视图/恢复另见F085，不能把普通文件列表包成已实现的恢复管理器。

**安全边界**：这里只读列目录，仍尊重系统权限；不能因读取失败永久删除或清空目录。文件真实路径与entry capabilities明确，界面不得把再次Trash解释成“恢复”。

**目标与数据流**：P06 home路径→U04 Trash Local Location→C02 scan→普通列表与PermissionDenied/Unavailable；P07仅提供用户显式FDA引导与重试，不自动扩大权限。

**逐步迁移**：①提供准确本机.Trash路径；②标注“废纸篓目录”而非“系统所有回收项”；③复用普通读取/预览capability；④去掉未实现恢复/清空按钮；⑤TCC返回后只重试当前pane的generation。

**具体用例**：可读.Trash→真实条目；权限拒绝→错误和引导，不能0项；空.Trash→真实空状态；外卷已删除项目不在此目录→不假报已全显示；关闭页面后权限重试→不复活旧pane。

**依赖与完成证据**：C01/C02、U04、P06/P07；真实可读/拒绝/空目录验收，路径展示与支持范围相符。

## F085 · 废纸篓清空与原地恢复

**当前行为与来源**：FEATURES:101描述“清空/恢复”但标记仅“✅访问”；`fs.rs:1267`只有移入Trash，`operation-history-undo.ts`也没有可靠restore token。当前planned。

**已证不足与待验**：原位置、删除前身份、跨卷Trash路径、冲突恢复策略没有可靠来源；永久清空与“只移至废纸篓”现有原则不同，不能从普通目录操作推导实现。

**优化比较与决策**：扫描.Trash后猜original path不安全，直接递归删除则新增不可逆能力；本次defer清空/原地恢复。用户可显式打开Finder的废纸篓按系统管理，但本app不得在返回后写“已恢复”。

**安全边界**：错误恢复会覆盖当前同名文件，错误清空造成永久丢失；没有原位置凭证不得自动移回。C16对Trashed effect明确不可自动undo，这一边界必须被UI遵守。

**目标与数据流**：无EmptyTrash/RestoreOriginalPosition执行器；U09/U10历史展示“需在系统废纸篓恢复”，只读记录没有可点击undo。普通undo的Trash输出与系统restore是两种行为。

**逐步迁移**：①operation capabilities禁用这两项；②history reason映射明确文案；③不把Trashed转换成mkdir/create_file反向动作；④可提供系统Finder打开动作但不监控/猜测结果；⑤文档保留planned。

**具体用例**：删除文件history→无自动恢复按钮；原目录已有同名文件→本app不覆盖；打开系统废纸篓→仅打开，不自动清空；导入旧reverseOp声称恢复→仍LegacyImport只读。

**依赖与完成证据**：C15/C16、U10/U12、P06；不存在永久删除fallback、无猜测恢复执行调用，不能以进入.Trash完成本项。

## F086 · 网络挂载卷浏览

**当前行为与来源**：`Sidebar.tsx:94`network路径为`/Volumes`，FEATURES:102限定“/Volumes入口”；已由系统挂载的SMB/NFS/AFP卷在应用里作为本地路径访问，没有新增挂载客户端。

**已证不足与待验**：挂载根读取可能阻塞，掉线/重新挂载使identity改变；当前协议Remote与/Volumes Local容易误分类。内网挂载浏览是正常产品用途，复审不支持一律屏蔽私网作为安全修复。

**优化比较与决策**：建立SMB客户端与OS挂载重复且扩大范围；保留Local `/Volumes/...` 和C02后台读取。网络I/O无法保证立即中断，UI可取消等待但worker未退出时保持Cancelling，不无限启动替代扫描。

**安全边界**：OS已有挂载权限照常适用，应用不能存取系统网络密码或自动挂载任意URL。卷重新挂载后同路径不能证明同对象，写计划必须复核device/inode/revision。

**目标与数据流**：U04 Network Local Location→C02→有界blocking；P06挂载事件使目录源失效；C05操作继续按Local真实能力执行，断线返回Network/IO错误，Remote只读限制不误加到它。

**逐步迁移**：①将network入口明确为已挂载卷；②扫描后台与取消；③挂载/卸载事件刷新；④掉线保留错误状态和旧条目不可用标记；⑤写入前身份复核；⑥不新增SMB账号设置页。

**具体用例**：系统已挂载SMB→可浏览/允许系统权限内复制；未挂载→没有伪服务器；掉线扫描→UI不冻结、错误可重试；同路径重挂新卷→旧写计划SourceChanged；Remote SFTP位置→仍只读，与挂载卷区分。

**依赖与完成证据**：C01/C02/C05/C06、U04、P06/P08；受控系统挂载/断开用例与worker计数，不能只在本地/Volumes空目录测试后声称网络场景已完成。

## F087 · 根卷总量、已用、可用显示

**当前行为与来源**：`disk.rs:234 get_disk_info`优先APFS组合信息，再df；`Sidebar.tsx:100/555`紧凑显示；`StorageView.tsx:86/167`显示根卷容量和百分比。`lib_tests.rs:212/268`已有System/Data卷语义测试。

**已证不足与待验**：旧字段多为格式化String，根卷可用/已用不能简单按Data与System容量相加；StorageView categoryRows是提示语，不是实测分类占用。复审确认diskutil只在固定根路径分支，不能重复“任意path注入diskutil”定性。

**优化比较与决策**：启动全盘扫描做分类没有必要；P06提供raw容量统一snapshot，UI格式化并保留紧凑布局。根APFS保持已有Data/System处理，分类分析继续不宣称已实现。

**安全边界**：只读系统容量查询，不请求清理、卸载或删除；外部程序如果保留必须argv调用，不shell拼接。错误/未知容量不写0%并标“健康”。

**目标与数据流**：platform volumes.rs→VolumeSnapshot(total/used/available bytes,filesystem,mount,observed_at)→AppServices共享→U04 sidebar/storage view；一个数据源供两处，避免各自独立poll。

**逐步迁移**：①翻译APFS/df解析fixture；②保留raw u64；③未知值Option；④统一十进制系统存储格式与容量百分比；⑤刷新失败显示陈旧时间/错误；⑥删除误导真实分类图表。

**具体用例**：测试APFS System/Data样本→不双计总量；1000GB/750GB→75%且紧凑；返回空数据→未知不标0%；路径含空格→正确解析；侧栏与Storage页同revision→数值一致。

**依赖与完成证据**：C01、U04、P06；旧APFS样本翻译、实际Mac读数与系统工具对照及布局截图，零模糊“健康评分”来源。

## F088 · 外接卷发现、容量与弹出

**当前行为与来源**：`Sidebar.tsx:124–140`可见时每6秒list_volumes，`:232`eject后刷新；`disk.rs:276`基于df，`:288 eject_volume`只允许/Volumes并按argv调用diskutil，失败映射Busy。状态partial是已有基础但自动刷新待增强。

**已证不足与待验**：df轮询延迟、拔出时正在预览/传输的生命周期、旧错误时setVolumes([])会把失败伪装为无磁盘。仅字符串/Volumes前缀不能确定当前mount身份，需要执行前snapshot确认。

**优化比较与决策**：持续更快poll浪费工作且不解决竞态；采用系统挂载/卸载通知驱动刷新，保留手动刷新。安全弹出调用OS，不增加强制卸载/终止占用进程按钮。

**安全边界**：用户确认的卷ID与mount必须仍匹配；Busy时保留卷和在途任务，不杀其他进程、不强制卸载。根卷/非ejectable不能发eject。成功需系统通知/重新查询确认卷消失，不以按钮立即移除假成功。

**目标与数据流**：P06 volumes subscribe→shared snapshot→U04；EjectAction捕获volume identity→P06 OS request→success/Busy→事件确认。P08 watcher随卸载失效，C06任务按真实IO错误结束。

**逐步迁移**：①稳定卷ID/raw容量；②订阅系统通知；③去每窗口6秒poll；④提交eject前校验；⑤有本app在途任务时列出并允许取消后重试；⑥外部占用Busy明确提示。

**具体用例**：插入USB→事件刷新出现；有打开句柄Busy→仍显示卷且不强退；根卷→弹出禁用；请求后立刻重插同mount新卷→旧请求不得作用新身份；查询失败→显示加载错误而非空。

**依赖与完成证据**：C01/C06、U04/U11、P06/P08；受控卷真实插拔/Busy验证、同mount变化用例与侧栏交互，不用模拟数据替代所有证据。

## F089 · 网盘和云同步客户端

**当前行为与来源**：FEATURES:106将“添加网盘”划为本期不做，TODO:171写暂不做云同步。iCloud本地入口和远程只读协议不能等同网盘OAuth、双向同步或后台同步引擎。

**已证不足与待验**：无provider授权、冲突解决、离线队列、token刷新、版本与恢复模型；没有可复制的云同步代码。当前不能因支持HTTP请求就宣称存在云同步的凭据问题。

**优化比较与决策**：做通用云同步是独立大项目，与GPUI替换无必要依赖；本次excluded。已有系统挂载网盘按Local浏览，既有SFTP/FTP/WebDAV按只读Remote处理，边界明确。

**安全边界**：网盘授权/上传是外部副作用，不能根据选择本地目录推断同意同步。旧app数据也不向云备份；secret只存新Keychain并服务已有明确请求。

**目标与数据流**：无CloudSyncService、OAuth回调、同步任务；U04可显示本地挂载卷，U13远程配置仍只有既定四协议；不把WebDAV连接按钮改名“云同步”。

**逐步迁移**：①功能清单保留excluded；②生产设置不加无效账号登录表单；③移除同步成功假状态；④本地挂载和只读远程继续正常；⑤导入未知cloud字段列不支持但保留来源文件。

**具体用例**：挂载网盘路径→可浏览；WebDAV→list正常但无upload；未知云字段导入→报告忽略不建token；断网不会凭空启动同步重试；设置无“同步中”虚假进度。

**依赖与完成证据**：C08/C10/C12、U04/U13/P06边界核对；本项没有新增云实现完成条件，验收是范围和真实UI一致。

## F090 · 传输任务管理面板

**当前行为与来源**：`TransferModal.tsx:69`从listTransferTasks取状态，`:101`每600ms轮询；`:16/169`完成后1.5秒自动关闭，`:122`主要显示活跃或最近单个结束任务。关闭遮罩仅onClose，不直接取消任务。

**已证不足与待验**：短暂显示失败后自动消失会丢诊断；每窗口poll重复，任务持有与UI生命周期容易混。新GPUI若把task放view entity内，关面板就丢任务，是必须避免的迁移缺陷。

**优化比较与决策**：保留应用级registry，事件订阅替代poll，打开时先snapshot后订阅revision；不自动隐藏失败/部分失败。成功项可保留30秒并手动清除，面板关闭不等于取消。减少惊扰比固定自动消失更可控。

**安全边界**：任务面板只观察/取消，不拥有第二套执行器；清除已完成只删snapshot，不删文件或history。任务列表不可由外部payload伪造Succeeded来触发Cut消费。

**目标与数据流**：C06 registry snapshot+bounded events→U11 transfer view，所有窗口消费同一TaskId；history详情由C15读取。terminal事件只发布一次，慢消费者可补读snapshot。

**逐步迁移**：①写app级registry；②打开面板原子读初始revision；③订阅增量并处理窗口销毁；④按task状态渲染操作；⑤失败/残留可展开；⑥close退订，clear仅终态。

**具体用例**：关面板大复制继续；另一窗口打开看到同TaskId/进度；失败后5秒仍能查看；清除完成不影响Running；无任务→真实空状态；事件丢合并后snapshot仍可还原终态。

**依赖与完成证据**：C06/C15、U11、P05；多窗真实任务生命周期、后台完成时窗口已关和失败可读性证据。

## F091 · 总体和独立传输进度

**当前行为与来源**：`TransferModal.tsx:24 taskPercent`优先bytes其次items；`:129 overallProgress`聚合活跃任务；Rust `transfer.rs:260 complete`累计并夹到total。总量来自事先递归估算，可能很贵或不完整。

**已证不足与待验**：总量未知用0会显示假0%；completed夹上限可能掩盖估算增长；全部非活跃被直接显示100%不能区分失败/取消。性能问题是估算和事件量，未见独立权限漏洞。

**优化比较与决策**：用Option总量+扫描/复制/提交phase；未知时Material不定进度，已知时显示实际bytes比率。总体只能聚合相同已知量，混有未知任务显示“n项进行中+已处理bytes”，不拼假精确百分比。

**安全边界**：进度是观察不是成功证据，100%数据已写仍可能finalize/提交失败；完成依据terminal effects。路径/名字只用于当前用户任务描述，不进未经脱敏的导出日志。

**目标与数据流**：worker ProgressEvent→C06合并最多50ms→U11 per-task与overall projection；final actual effects从独立终态snapshot获取，不由前端进度推算。

**逐步迁移**：①把total改可未知；②保留completed单调累计；③估算完成后切确定进度；④区分写入和提交phase；⑤单位统一；⑥取消/失败样式保留最后计量而非强制100%。

**具体用例**：未知目录扫描→spinner不定；10MiB已写5MiB→50%；bytes完成但rename失败→Failed不是成功100%；两个已知任务→加权按bytes；一个未知→总体不宣称精确%；取消后仍显示已复制的真实数。

**依赖与完成证据**：C05/C06、U11；状态/进度边界单元测试与真实大文件任务渲染、事件频率计数，不能只看平滑动画。

## F092 · 单个和全部取消传输

**当前行为与来源**：`TransferModal.tsx:212/221`单个/全部cancel；Rust `transfer.rs:1573`设AtomicBool并把queued/running改cancelling，复制循环检查token。已有取消能力但阻塞IO停止时刻不能由UI调用返回推断。

**已证不足与待验**：UI可能取消多个task时一项抛错中断整体反馈；任务完成和取消竞争需以实际副作用为准；调用Future超时/abort并不会结束spawn_blocking。清理失败的表现必须有记录。

**优化比较与决策**：强杀线程不能安全清理事务；采用协作取消，Queue取消可即时跳过未开始job，Running显示Cancelling直到worker退出。CancelAll捕获当时活跃TaskIds，逐项结果汇总，不能取消随后用户新建任务。

**安全边界**：取消不等于自动撤销已提交对象；已成功第1项保留、未提交staged才清理。不得为了“全取消”删除目标目录或已完成文件；身份变化临时项保留CleanupPending。

**目标与数据流**：U11 cancel_task/CancelAll snapshot→C06 token→C05/C07检查点→清理→terminal；permit仅worker退出后释放，UI按钮按Cancelling禁重复但幂等可重试。

**逐步迁移**：①cancel幂等；②queued获取permit前检查；③每块/每entry检查；④清理本事务对象；⑤记录已完成effects；⑥单项失败不遮掉其他取消结果；⑦结束后取消请求返回已终态。

**具体用例**：排队时取消→0文件写入；复制第2块取消→staged清理；第1项已完成→保留；CancelAll后新建task→新task继续；worker被IO阻塞→仍Cancelling不假终态；临时对象被替换→不删外部对象且报告残留。

**依赖与完成证据**：C05/C06/C07、U11；barrier可控并发测试、worker计数与实际目录清理断言，UI点击成功不是验收。

## F093 · 冲突跳过、替换、保留两者

**当前行为与来源**：`useExplorerTransferWorkflow.ts:471 handleMoveConflictChoice`复用复制/移动入口；Rust `transfer.rs:903 MoveConflictStrategy`有Abort/Replace/KeepBoth/Skip，`:932/953`预览冲突；KeepBoth旧unique_destination存在耗尽问题。

**已证不足与待验**：预览到执行间目标可变化；Replace备份清理失败可能实际已成功但返回单一错误。旧前端“skipLargeBatchConfirm”只能复用同一确认计划，不能让后来修改集合继续免确认。

**优化比较与决策**：统一immutable plan revision，不在每个菜单各写选择分支。Abort预检有冲突则未开始；Skip逐项跳过；KeepBoth独占命名；Replace绑定所确认目标identity并事务处理。最终原子性由提交点保证。

**安全边界**：Replace是显式破坏性选择，必须显示目标和覆盖风险；在用户看过后换了目标对象要重新确认。KeepBoth不得耗尽返回原名截断，Skip不能误算成功复制数。

**目标与数据流**：U10 ConflictDialog→修改plan strategy/revision→prepare+confirm→C05 transaction→effects；C15不可逆说明来自overwritten/backup事实，非用户所选字符串。

**逐步迁移**：①冲突列表保留完整src/dst与kind；②策略选择一次作用当前plan；③执行前复核所有确认对象；④晚冲突按策略处理；⑤Replace故障阶段恢复/残留记录；⑥actual name回到UI和后续AI StepOutput。

**具体用例**：2项含1冲突Abort→零开始；Skip→1Copied+1SkippedConflict；KeepBoth→actual `a copy.txt`且旧a不变；999候选耗尽→Conflict；Replace目标在确认后换inode→SourceChanged；提交成功清备份失败→产物成功+cleanup warning，不重跑复制。

**依赖与完成证据**：C04/C05/C07/C14/C15、U10/U11、P01；各策略正常/竞争/故障分支均有实际文件断言，冲突对话框关闭后target不能漂移。

## F094 · 同目录和同名跳过摘要

**当前行为与来源**：Rust `transfer.rs:1158`同目录move累计skipped_same_dir，Skip冲突累计skipped_conflicts；`TransferModal.tsx:50 resultSummary`分别展示并计算未知skipped差额。

**已证不足与待验**：旧registry只有总量，后续无法定位哪项被跳过；若把skipped算成功百分比，用户会以为文件已经复制。未知skipped差额只能兼容旧数据，不能成为新结果无原因的常态。

**优化比较与决策**：每项typed outcome是事实源，汇总由它派生；保留两种明确原因，不新增另一个摘要计数写入owner。任务关闭后可通过history查看跳过路径，避免短提示后信息丢失。

**安全边界**：跳过应没有文件副作用，也不能消费未移动项的Cut token；同目录判断针对真实父目录，不按路径文本相等误判symlink根。跳过不是失败删除或“已处理即已移动”。

**目标与数据流**：C05 effects SkippedSameDirectory/SkippedConflict→C06 snapshot reducer→U11 summary/details→C15。UI不从failed=0推算全部成功。

**逐步迁移**：①每跳过项记source/destination/reason；②derive counters并校验总数；③UI独立标签“同目录跳过”“同名跳过”；④允许展开路径；⑤仅真正Moved消费剪切；⑥历史保存相同理由。

**具体用例**：3项同目录move→0Moved+3同目录跳过；2同名Skip→0Copied+2冲突跳过；混合Copied1/skip1/failed1→三者计数对齐；重复event→计数不翻倍；Cut跳过→该源仍可粘贴。

**依赖与完成证据**：C05/C06/C15、U11、P02；逐项与汇总一致性、clipboard token和持久详情验证。

## F095 · 跨卷移动：已复制，源保留

**当前行为与来源**：`transfer.rs:647 rename_or_copy_cross_device_with_progress`遇errno18只copy，`:1194`结果分moved/copied_cross_device；`ExplorerView.tsx:1084`已有“跨设备复制，源文件保留”提示，`TransferModal.tsx:56`单独摘要。

**已证不足与待验**：调用者仍可能按“move请求成功”清剪切或写Moved历史；真实跨卷文件权限/ACL和部分失败要测。不能因函数名move推定它会删源，也不能宣称保留源是BUG要在迁移顺便修掉。

**优化比较与决策**：保持已有保守行为，新增一致的typed result传播。若未来要真正跨卷移动，另立显式复制校验+删源产品任务；本次不引入该改变。

**安全边界**：成功提交副本不授权自动删除原对象；源和副本可能此后分别被用户修改。undo仅可处理本次未改副本，不能把source_retained当作可无条件删副本或恢复覆盖目标的证据。

**目标与数据流**：C05 EXDEV→CopiedCrossDevice{source_retained:true,actual_destination,identity}→C06/C15→U11文案；P02保留该源Cut token；U10刷新两个目录。

**逐步迁移**：①用窄hook单测EXDEV；②保留source；③在每个消费者移除“move=成功删除源”假设；④摘要显示“已复制，源保留”；⑤history标实际CopiedCrossDevice；⑥C16只Trash未改副本。

**具体用例**：两卷同名无冲突→两端存在；目标写失败→源完整、无最终副本；混合同卷1/跨卷1→Moved1+CopiedCrossDevice1；Cut跨卷成功→不清源剪切；副本改动后undo→拒绝且两端保留。

**依赖与完成证据**：C05/C06/C15/C16、U10/U11、P01/P02；模拟EXDEV加真实双卷结果，所有成功提示/历史/剪贴板读取同一outcome。

## F096 · 超过5000路径的二次确认

**当前行为与来源**：`explorer-constants.ts:28 LARGE_BATCH_OPERATION_THRESHOLD=5000`；`useExplorerTransferWorkflow.ts:255/397`及`ExplorerView.tsx:1231`调用confirmLargeBatchOperation，多入口已有规模确认。

**已证不足与待验**：旧检查分散在前端，跨窗、快捷键或后续新增入口可能漏；计数是传入顶层路径，不是递归文件数。一次选1个含百万文件的目录仍需进度/取消，不能称被5000确认保护。

**优化比较与决策**：统一prepare_operation计算去重后的top_level_count，超过5000产生确认要求，plan revision携带已确认数量；UI只呈现。不要把硬禁止5001项当性能修复，用户确认后仍有受限执行和取消。

**安全边界**：这是防误操作规模确认，不是安全sandbox；确认必须绑定当前source集合/目标/strategy，变更后作废，不能复用skipLargeBatchConfirm=true绕过另一个计划。文件内容/secret无需为计数读取。

**目标与数据流**：所有写入口AppAction→prepare→LargeBatchRequirement{top_level_count,plan_revision}→U10确认→execute；UI数据不是一个任意bool授权，core验证plan确认token。

**逐步迁移**：①统一阈值与“超过”比较；②路径去重后计顶层项；③5001+显示操作/目的地/数量；④取消零任务；⑤确认对象变化必须重新prepare；⑥已确认同plan后选择冲突只在新revision复核所需内容。

**具体用例**：5000路径→不触发数量二次确认但保留普通冲突确认；5001→要求确认；取消→零文件副作用；同路径重复6000次→去重1项；确认后换目标→旧确认无效；1大目录→无5000提示但进度/取消正常。

**依赖与完成证据**：C04/C05/C06/C14、U10、P03；桌面拖放/菜单/快捷键/跨窗同一count契约测试，边界5000/5001和plan变更必测。

## F097 · 传输完成系统通知

**当前行为与来源**：FEATURES:117明确待做；README:64说通知仍需打磨。现有`TransferModal`和showFeedback是应用内状态，78注册命令没有完整系统通知投递与授权生命周期。

**已证不足与待验**：GPUI上游可用通知API或bundle条件不证明本项目已完成系统通知；需要系统权限、重复投递、点击定位任务及关闭窗口后投递证据。当前无这条外部通知路径，不伪造已发现通知泄密漏洞。

**优化比较与决策**：本轮先完整保留U11应用内终态，系统通知defer；未经P卡明确提供UNUserNotificationCenter实现与签名bundle验收，不加假开关或显示“通知已发送”。这样不以平台通用方法存在替代交付。

**安全边界**：未来通知默认只含操作类别/计数与结果，不把完整敏感路径送锁屏；应在用户启用后申请权限。当前不自动请求通知授权、不把一次task进度事件误作完成通知。

**目标与数据流**：C06 terminal event仍交U11任务中心与C15历史；没有NotificationService消费者。功能能力说明可列“系统通知未提供”，生产设置不放可操作但无效的开关。

**逐步迁移**：①清单保留planned；②U11确保后台结果可补读；③关闭窗口后任务仍完成并存历史；④下次打开显示真实终态；⑤通知API与entitlements不因本项预先加权限。

**具体用例**：关闭面板任务完成→新开面板可见结果；失败→保留错误但无系统弹窗；无通知授权→不反复弹请求；任务终态重复消费→history仍一份；设置页无“已启用系统通知”假状态。

**依赖与完成证据**：C06/C15、U11、P05生命周期检查；本次验收的是应用内结果完整与planned边界。系统通知本身继续未实现，未来必须明确P owner、用户偏好与真实bundle证据后才能改状态。
