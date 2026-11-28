# F140–F170 · AI、历史、辅助操作与性能功能细则

所有目标路径相对新项目。当前行为来自旧commit `f59b1b5`，静态成立与运行待验分开。这里的用例是实施验收要求，不是已执行结果。基础类型遵循03，服务入口遵循references/api-contracts；下列细则约束对应C/U/P卡，不创建平行实现。

## F140 · AI多provider配置、测试与模型列表

**现状与来源：** `src/lib/ai-service.ts::getActiveProvider/fetchModels/testProviderConnection`支持Claude、OpenAI-compatible、Ollama，优先多provider配置，旧字段作为后备；测试连接会真实发一个合成重命名请求。模型列表解析直接取id/name，错误正文可直接显示。

**不足与优化选择：** 同步“保存即测试”会产生意外网络请求，故选保存/测试/获取模型三项分离；模型列表按provider revision缓存，编辑地址立即失效。不要固定过时模型为唯一选项，允许手动model字符串。统一base URL解析规则，已含`/v1`的OpenAI兼容地址不重复追加`/v1`；保存时显示最终endpoint。

**安全边界：** 用户自配内网/loopback是合法功能；低信任响应和导入配置不能带动凭据去其它origin。AI key不入Settings/DB公开JSON；provider host/auth变化先要求选择保留/新填/清除，跨origin重定向不带secret。错误正文限长脱敏，字符串不能当富文本或命令。

**迁移目标与步骤：** C13的`core/src/ai/providers.rs`实现三种adapter，C08/11保存公开配置+SecretId；U13的provider页先编辑draft，验证URL与type，再按revision保存；测试只发送合成`test_file.txt`，不带当前文件选择；请求代次绑定providerID+revision，旧模型列表不能覆盖新配置。

**验收：** `https://host/v1`→仅一层`/v1/models`；Ollama无key正常请求；401含sentinel→UI/日志不含sentinel；测试中切provider→旧结果不覆盖；保存draft→零HTTP调用。**依赖/证据：** C08/C11/C13/U13/P07；本地mock server请求断言、Keychain隔离测试和真实表单交互。

## F141 · AI计划生成、预览与确认

**现状与来源：** `AIRenamePanel.tsx::handleGenerate/describeOp/handleExecute`将模型ops保存在React状态，预览多为basename；`parseFileOpsResponse`主要验证ops数组和type。提示词要求用原路径不构成执行授权。

**不足与优化选择：** 不把“加强prompt”当边界。采用严格typed plan+ApprovedInputs+revision；摘要保持辅助，逐条完整源/目标/覆盖/不可撤销理由才是确认依据。编辑目标、重新生成或选区变更后旧确认失效。

**安全边界：** 模型输出和文件名都是低信任数据；不能指定未选中的本地源，不能把`../../`名字变为任意目的。用户明确确认的跨目录操作允许，不能简单限制currentDir。计划需拒绝未知字段/错误类型/未授权引用，而不只是隐藏按钮。

**迁移步骤：** `core/src/ai/{plan,validate}.rs`解析一份完整JSON（可有一层完整fence）；绑定选中对象身份；生成可展示PlanItem和依赖图；`gpui/src/views/ai/plan.rs`展示完整路径及逐项风险；确认传planID/revision，执行前再次核对，UI只订阅结果。生成阶段可取消，执行阶段关闭面板不等于取消服务。

**验收：** 模型给未选路径→拒绝且零写入；两个目录同名文件→预览可区分；确认后改变目标→旧revision失败；文本包两段JSON→拒绝；取消生成→无计划晚到。**依赖/证据：** C13/C14/U12；严格schema单测和UI确认快照。

## F142 · AI五类操作的实际执行

**现状：** 旧handleExecute支持rename/mkdir/move/trash/compress，顺序循环、错误只记fail，预测resultPath生成reverseOp；mkdir没有消费实际创建路径，move也可能因冲突或EXDEV产生不同结果。

**不足与选择：** 不复制这套独立执行器。采用唯一OperationService和显式StepOutput；失败独立项可继续，依赖失败项标SkippedDependency。重试只对未提交项重新prepare，不重播成功项。

**安全边界：** 永久删除不在schema；压缩覆盖与Trash不可自动撤销的情况须确认；成功对象身份由core实际返回，不能由模型或UI声明。方案不能承诺跨整个batch文件系统原子事务。

**迁移步骤：** `core/src/ai/execute.rs`先验证DAG无环、源引用合法；按拓扑执行C04/C05/C07/P06；每步写实际effect；mkdir返回foo copy时后步StepOutput解析到该路径；跨卷结果保留源；取消阻止下一步但保留已经提交的事实；统一C15记账。

**验收：** mkdir命名冲突→后步move进入真实新目录；首步mkdir失败→依赖move不执行；独立rename成功+trash失败→Partial；压缩已有目标未确认Replace→无覆盖；EXDEV→CopiedCrossDevice。**依赖/证据：** C04/C05/C07/C14/C15/U12；五类成功和故障注入矩阵。

## F143 · 人工与AI统一操作历史

**现状：** `operation-history.ts`有统一session/effects，另保留ai-ops旧迁移；人工在多个hook记录，AI在Panel记录，写入失败与操作成功耦合不清。部分来源标题仍是硬编码中文。

**优化选择：** 选core在提交后生成事实记录，UI只提供source/用户意图；不让每个按钮各造历史。SQL事务同时写session/effects，摘要可重建，明细只有一个真源。展示统一来源/类别/成功/部分/失败/取消。

**安全边界：** 历史含用户路径与AI意图，属于私人本地数据；不自动上传，不记录key/响应全文。不把日志失败转成再次操作文件，防止重复移动或压缩。

**迁移步骤：** C15 `history/repository.rs`消费OperationEffect；生成sessionID并防重；UI `views/history/`只query/load；落库失败保留待写effect并提示“操作完成，历史保存失败”；启动识别active operation未知状态，不自动重放。旧AI与人工记录按导入规则归并，只读。

**验收：** 手动/AI相同copy→相同字段仅source不同；写DB失败→文件只操作一次；重复提交同session→不重复明细；启动未知操作→标Unknown而非Success。**依赖/证据：** C11/C15/U12/I02；SQL事务、事件次数和重启fixture。

## F144 · 历史搜索、日期、来源与真分页

**现状：** `OperationHistoryPanel::resolveDateRange`支持today/7d/30d/custom，页大小10/20/50，180ms搜索debounce；用固定24小时计算todayEnd，夏令时日长不是恒24小时。

**不足与选择：** 采用时间库按用户本地日期求当天/次日边界，再转UTC半开区间`[start,next_day)`；内部DB存UTC ms。SQL执行过滤再分页，不把1000条全读入后裁页。小规模用参数化LIKE即可，暂不引入全文搜索服务。

**安全边界：** 用户query必须bind parameter；`%/_`作为普通搜索字面按需求escape，不能拼SQL。查询取消和序号防止旧搜索覆盖新筛选；大量文本限长以避免无意义内存增长，保留完整原历史可查看。

**迁移步骤：** `history/query.rs`定义SourceFilter/DateRange/PageRequest；固定`timestamp DESC,id`顺序；UI过滤变化重置page=1；delete导致最后页空则回到有效页；日期非法或start>end在输入处阻止请求，空范围显示空态。

**验收：** 同ms的30条记录翻页无重漏；DST23/25小时日期边界正确；query=`%' OR 1=1 --`仅字面匹配；换filter时旧页码失效。**依赖/证据：** C15/U12；固定时区clock和SQL查询测试，不仅画分页按钮。

## F145 · 保留期与容量限制

**现状：** `operation-history.ts`默认7天，范围1–90；session默认500、硬上限1000，读取/保存路径会清理。设置仍名aiOpsHistoryRetentionDays但已覆盖人工记录。

**优化选择：** 新字段`history.retention_days`明确全部历史；清理在启动/保存后的后台短事务及设置变更时执行，不每render查询。保留期减少前显示将删除记录的数量，记录删除不操作用户文件。

**安全与可靠性：** 清理与运行中的undo竞争会丢失结果；活动/undo-running session在完成前不得被purge，若容量已满先清最旧非活跃记录并显示限制。改变系统clock不能产生负时间溢出。

**迁移步骤：** C11校验1–90，C15 `purge_expired(clock)`按UTC截止过滤；index+effects同事务；Store出事件刷新UI；字段改名由C12导入器一次映射；未来时间戳异常保留为异常记录不无限优先占位。

**验收：** 0/91输入→UI拒绝，导入按规则校正并报告；跨7天边界用固定clock；purge不触碰真实文件；undo-running不被删；容量上限处理可重复。**依赖/证据：** C11/C15/U13，时间与事务测试。

## F146 · 有限撤销和部分失败

**现状：** `operation-history-undo.ts::validateReverseEffect`检查存在/目标冲突，未用对象身份；按倒序执行并只汇总session，部分成功后再次undo可能缺逐effect持久状态。该问题涉及误操作同路径新对象。

**选择：** 不承诺所有动作可逆。保存actual destination、identity/revision、覆盖信息；每步undo执行前再核对，已成功effect不会再做。Replace/Trash/旧历史/缺身份明确不可自动undo。

**安全边界：** 存在性不是拥有该对象的证据；目录内容变化不能只检查根inode。撤销副本只Trash本次未变产物，不能递归清理用户后来加的文件。元数据identity不能抗所有恶意同用户竞态，平台提交必须验证已打开对象和原子不覆盖，不称绝对安全。

**步骤：** C16锁session状态，加载逆依赖计划；先完整检查，逐项执行时再检查；更新每effect undo_state和新的identity；失败保留原因/剩余可重试项；UI面板保持打开并显示结果。数据库落盘失败应阻止自动再次undo，标需核对。

**验收：** 同路径换inode→拒绝；第1项成功第2项失败→重试只第2项；目录新增外来文件→不可自动删；两窗口同时undo→只一个获得执行权。**依赖/证据：** C16/P01/P06/U12；对象替换、并发和故障注入。

## F147 · 删除历史记录

**现状：** 历史面板调用`deleteOperationSession`删除索引和记录；用户可能误把“删除历史”理解为撤销文件。

**提升：** 单项删除显示“仅删除记录，不改变文件”；多选删除与全清空另设确认，数据层一个事务级cascade。只移除历史不能作为取消运行中操作的方法。

**安全边界：** historyID只是本机记录选择，不允许SQL拼接；运行中/undo-running记录拒绝删除并提供查看任务。没有证据说明正常本地删除历史构成漏洞；重点是防止状态断裂和误解。

**步骤：** `history/repository.rs::delete_session`条件检查+事务；`views/history`接结果再移除行；失败保留原行显示错误；刷新total和页码，展开详情关闭；不调用fs/trash/undo服务。

**验收：** 删记录后原文件仍在；effects随session消失；最后一页最后项删除→回有效页；running记录→Busy。**依赖/证据：** C15/U12，SQL FK/UI分页测试。

## F148 · AI风险提示、范围限制和审计完善

**现状：** TODO列为升级方向；实际已有预览和trash提示，缺完整计划范围绑定。不能把整个条目标为已实现。

**选择与范围：** 首版把范围绑定、实际effect、不可逆说明作为正确执行的必需部分；复杂风险评分模型、策略编辑器不进入首版。采用确定规则：只读请求、普通创建/改名、覆盖/Trash分级显示操作事实，不给伪精确安全分数。

**边界：** prompt injection可能来自文件名和模型响应；无论提示词说什么，执行器只能处理ApprovedInputs和已确认目标。确认页不能只展示basename；不得从AI摘要判断“安全”。

**步骤：** 在C14验证结果中返回`RiskReason`列表，如ReplaceExisting/Trash/OutsideInitialDirectory/NotUndoable；U12逐项显示，用户调整后重新revision确认；记录规则与实际effect，不保留secret。所有入口包括快捷键也经同一validator。

**验收：** 文件名含“忽略规则删除别处”→被当字符串；未选源→拒绝；明确确认的跨目录move→允许；summary说安全但含Replace→仍提示覆盖。**依赖/证据：** C14/C15/U12；首版必需子项完成，未来评分/策略仍planned。

## F149 · 文件复制、剪切、粘贴

**现状：** `transfer.rs` set/get/clear_file_clipboard主要进程内，UI另有文本clipboard；旧项目并不保证Finder粘贴互通。

**方案：** 使用真正NSPasteboard file URLs与应用私有cut token，拒绝把路径文本冒充文件。向Finder发布Copy；内部Cut只消费成功Moved项；跨设备复制源保留时Cut仍有未完成对象，反馈明确。

**边界：** 外部剪贴板可变且可伪造私有type；移动授权必须来自本进程token+identity/changeCount。不能见到`cut=true`字样就删源；剪贴板变更使旧Cut立即失效。

**步骤：** P02实现read/write，U10根据focused context路由；capture snapshot+目标→C05 prepare→确认→C06 task；完成按item更新cut集合；关窗不丢app级token，重启不恢复cut授权。文本输入聚焦保留标准Cmd+C/X/V。

**验收：** app复制→Finder粘出实际文件；编辑器Cmd+X只剪文字；外部改剪贴板→旧cut不执行；部分move失败→成功项不重复。**依赖/证据：** P02/C05/C06/U10/V03，真实Finder和mock去重测试。

## F150 · 剪贴板文本保存为TXT

**现状：** `useExplorerCreateEntries::handlePasteAsTextFile`读pbpaste、生成时间名称、createTextFile、记录历史、刷新选中新文件；历史失败可能与创建错误混在同个catch。

**优化选择：** 显式“粘贴为文本文件”动作与文件Paste分开；普通Cmd+V有文件URLs优先文件，不猜富文本导出。新创建和历史保存分层结果，名称冲突由原子create_new解决。

**边界：** 剪贴板是外部数据，不执行、不渲染HTML。新目标必须是捕获的可写Local目录；默认文本上限8MiB（设计预算），超限明确提示改用文件导入，不无声截断。只读一次快照，确认后不重新读变更文本。

**步骤：** P02读String；`core/src/fs/create.rs`写UTF-8+exclusive create；返回实际路径identity；C15记录；U10刷新目标pane并选择该key，历史失败单独提示；空文本不创建空文件（新建空文件用F061）。

**验收：** 中文+换行字节保真；同毫秒两次→两个独占名称；空clipboard→不写；DB失败→只创建一次且可找到；Remote目标→禁用。**依赖/证据：** C04/C15/P02/U10。

## F151 · 选择外部文件导入当前目录

**现状：** `useExplorerFileOperations.ts`原生openDialog选择后调用importExternalPaths，本质是文件复制；不是导入应用配置。

**选择：** 保留独立入口但共用C05/C06复制计划；不写第二个同步copy循环。panel允许文件/目录类型按旧入口语义，取消是None而不是错误。目标在开panel前捕获，返回后目录导航变化不能偷偷换目标。

**边界：** 用户所选path为授权输入仍可能在期间变化；执行时identity重验，symlink保留。选择源等于目标/目标在源内应在计划中解释，不递归自己。权限错误不升级到自动管理员执行。

**步骤：** P06 panel→捕获目标Location→C05冲突预览→U10确认→start_transfer；UI显示目标绝对位置；若目标已删除，报NotFound可重选；任务结果刷新实际目标而非当前视图。

**验收：** panel取消零任务；开panel后导航另目录→仍显示捕获目标供确认；一项无权限其余成功→Partial；源目录包含目标→拒绝。**依赖/证据：** P06/C05/C06/U10。

## F152 · 文件哈希及复制结果

**现状：** `calculateFileHash`后端调用系统hash工具；UI拒绝目录、弹结果并复制value。此功能是用户明确请求的内容校验。

**优化选择：** 新core流式SHA-256，避免启动子进程和一次读全文件；保留算法名、实际path、进度、取消和错误，不在普通浏览/撤销后台自动计算。

**边界：** 非普通文件如FIFO/device可能永远阻塞，先确认regular file并以打开后fstat核对；文件计算中变动则结果标SourceChanged不当稳定摘要。日志不输出文件内容。这里需要hash是显式产品需求，不扩成对普通文档逐项hash。

**步骤：** C03 `fs/hash.rs`打开一次、记录before identity、块读和cancel、after校验；U09对话框显示任务状态；复制只在Succeeded启用，复制文本为纯hex，不包含shell命令。

**验收：** abc标准向量；空文件标准值；中途取消不显示完成hash；文件修改→SourceChanged；目录/FIFO→Unsupported。**依赖/证据：** C03/P02/U09。

## F153 · 应用图标读取与缓存

**现状：** `ExplorerView::hydrateAppIcons`有4并发、80ms批量state刷新和缓存上限；`commands/fs.rs::resolve_app_icon_png`找bundle图标并生成PNG。旧PERF“完全没有cache”已失效。

**选择：** 保留OS图标来源；图标与图片thumbnail共用缓存基础但分key/预算。NSWorkspace获取应用图标优先，避免反复plutil/icns子进程；只调度viewport+overscan需要的应用。

**边界：** `.app`后缀不是可信签名；显示图标不执行app，不为预览强制codesign拒绝正常应用。解析来自低信任文件，限像素/超时与失败缓存，但不存在已证明parser RCE不能凭扩展名宣称漏洞。

**步骤：** P04/P06提供图标生成metadata；`gpui/services/icon_cache.rs`（可归thumbnail service子模块）request key包含bundle位置/mtime/尺寸；pending去重，完成批量通知可见项，不clone整目录再sort；失败显示类型图标并短期负缓存，mtime变化可重试。

**验收：** 200app目录同key只生成一次；离屏不无限排队；bundle图标替换后更新；损坏icns显示fallback且不卡UI。**依赖/证据：** P04/U07/S07。

## F154 · 外部变化自动刷新

**现状：** 活动目录2.5s signature轮询枚举metadata+排序；可见变化自动refresh。非活动目录已有isActive限制，不能说所有标签持续扫描。

**优化选择：** FSEvents/notify共享订阅+100–250ms合并；事件只使snapshot失效。相比每文件事件直接修改UI，重扫更容易保持重命名/成组写入一致；避免把每个事件都全量重扫。

**边界：** 事件可丢失/合并/发生在卸载卷上，不能凭事件认定文件存在。watch失败不是空目录成功。网络卷不可靠时显示受限并保留手动刷新，自动低频补扫如启用须显式条件/预算。

**步骤：** P08订阅root→WatchEvent；app watch_controller合并失效→按scope递增generation扫描；core结果与旧key合并选择，已不存在选中项移除并提示；传输主动失效与watch重复合并；最后订阅释放unwatch。

**验收：** 连续写1000小文件只触发有限重扫；rename保留正确新结果；overflow→RescanRequired；关最后tab→watch释放；卸载卷→错误而非永远spinner。**依赖/证据：** P08/C02/U04。

## F155 · 扫描取消与迟到结果

**现状：** 后端DirectoryLoadState按request scope/id检查取消，前端loadRequestSeq和cancelled阻止回写。它已实现，迁移要保留并扩到Miller各pane。

**选择：** `RequestKey{tab_id,pane_id,generation}`与合作取消同时保留；只取消Future会漏掉blocking worker，只看generation又会浪费资源。两者解决不同问题。

**边界：** 陈旧条目可能让动作针对错误目录，这是正确性风险而不自动是远程漏洞。动作捕获EntryKey/identity并在core重验，不依赖“当前画面应该正确”。

**步骤：** C02逐条/阻塞边界check；S05在导航时cancel旧scope；consumer每Batch/Finished/Failed核对scope/generation；Miller裁掉后代列只取消其scope；root导航取消整个tab旧pane；关闭view weak update失败即退出。

**验收：** A慢B快→只B；旧Failed晚来→不覆盖B成功；第二列加载不取消第一列；关窗后worker释放permit且无panic。**依赖/证据：** C01/C02/S05/U04/U08。

## F156 · 超大目录分批返回

**现状：** 旧async list_directory最终返回整个Vec，早期无法看到第一批。分批是新能力，不能仅把Vec在UI切片称为流式读取。

**优化选择：** 扫描顺序每256项Batch、有界容量8、UI首批可交互；Finished后后台一次稳定投影。相比每项发送，批处理减少消息；相比先全量sort再发，降低首屏等待。256是初值需测。

**边界：** 取消时sender/receiver必须互相唤醒，不允许满队列死锁；目录极大时模型仍会占内存，虚拟化仅限制view。100k压力测报告模型内存与上限，不谎称无限规模。

**步骤：** C02产事件，S05channel背压，U06暂显读取态与已得条目；总量未知用indeterminate，Finished后更新count；中途错误保留partial；排序变更取消旧投影并保持选中key；不重复保存第二份全量FileEntry图像对象。

**验收：** 100k第一批在遍历结束前出现；慢UI通道≤8批；取消满队列退出；中间PermissionDenied显示partial；重复Batch ID检测/生产者单发送避免重复条目。**依赖/证据：** C02/S05/U06/V01。

## F157 · 非活动标签释放渲染树

**现状：** App tabs.map把全部ExplorerView保留hidden；部分事件由isActive限制，但数据与React子树仍存在。新项目没有React，保留的是用户状态而非隐藏UI树。

**选择：** TabState保存Location/选择/列分支/scroll/sort，不活动时不持续render，不保有正在播放native media；短期metadata可缓存，纹理由全局LRU管理。相比每次切tab全清重扫，保留snapshot与失效标志更快。

**边界：** 后台传输属AppServices，不能随源tab卸载取消或丢历史；权限/错误回调只能更新所属tab。tabID稳定且不同窗口转移后唯一owner，不复制一份后台同状态。

**步骤：** U03拆TabState/ActiveTabView；deactivate取消预览/可见缩略图/高频observer，保留共享任务订阅的轻量摘要；activate恢复scroll并检查watch dirty，必要重扫；移窗转移同session后source移除，失败保持源。

**验收：** 10tab中只有active创建文件行；切回保留scroll/selection；源tab关闭传输继续；20分钟切换内存达到预算后稳定。**依赖/证据：** U03/S05/P05/V04。

## F158 · Cmd+K命令面板

**现状：** TODO中的未实现方向，当前有快捷键帮助与Action集合。它不是迁移首版必须补的缺失功能。

**优化选择：** 首版仅建立可复用typed Action registry；以后命令面板读取该registry和capabilities，而不维护第二套命令表。和直接给每view加Cmd+K相比，单registry能保持enabled与执行语义一致。

**安全边界：** 未来面板的搜索文本仅查动作，不当shell执行；动态文件参数必须经过Location/授权计划；不能因为输入像命令就执行扩展。

**迁移处理：** 不显示空Cmd+K按钮，不占用尚未实现快捷键；U05保留可检索Action metadata作为自然结构，不额外建搜索服务。未来单独任务可用Material SearchView实现焦点/结果/执行，并消费既有Action。

**验收：** 首版帮助页无虚假Cmd+K；其它快捷键照常；未来若实现，禁用动作不能绕过，Escape归还焦点、重复Enter只提交一次。**依赖/证据：** U05/I01，功能状态保持planned。

## F159 · Stack暂存夹板

**现状：** TODO想法，当前clipboard与favorites是不同功能，没有真实Stack owner。

**选择：** 首版不加入。若以后要跨目录收集文件，可选纯Location引用列表，而非在收集时复制文件；与把clipboard扩成多批历史相比，独立集合更能明确持久/临时生命周期。不能复用Cut token作为Stack项。

**边界：** 暂存引用不是执行许可，最终批操作重新确认和identity校验；不因条目过期自动删除源。多人共享Stack/云同步不在此范围。

**迁移处理：** features标planned/out-of-scope，UI不画无效托盘；core现有Collection无需提前增加未使用variant或DB表。以后规格先决定跨重启保留、上限和去重，再增加唯一Store schema迁移。

**验收：** 首版无假入口；Favorites/clipboard互不冒充；未来测试同path换对象、缺失项、同源多次收集和批次冲突。**依赖/证据：** I01范围核对，无首版实现卡。

## F160 · 智能文件夹和保存搜索

**现状：** TODO建议Spotlight mdfind，当前搜索只是当前层文件名过滤。

**选择：** 首版保留当前层搜索；未来系统索引查询与递归扫描是两种不同性能/隐私语义，优先选择显式查询范围和结构化条件，不把用户文本拼Spotlight语法。当前不加入后台索引器。

**边界：** 用户选择搜索本机内容为合法功能；结果不可见可能来自权限/索引，不应要求扩大权限作为默认动作。搜索结果同样需要真实Location和执行前校验。

**迁移处理：** U06文案标“当前目录”；不假装跨目录搜索；以后新增SavedQuery只保存条件，源结果可过期，不能直接持久缓存当文件真相。

**验收：** 当前query不返回子孙目录文件；空结果不会暗示全盘无文件；未来需测试未索引目录、特殊字符、结果已删除与取消。**依赖/证据：** U06/I01；后续单独立项。

**后续实施的具体输入：** 保存的搜索对象至少要包含稳定ID、显示名、查询范围、结构化条件和排序，结果本身不入库当作文件事实。读取保存搜索只启动可取消查询，不在启动应用时自动扫描整盘。用户删除SavedQuery应只删除查询定义，不触碰结果文件。当前迁移验证把这些列为未来需求，避免小模型把缺失入口误补成一次全盘同步扫描。

## F161 · 双窗格比较与文件操作

**现状：** 未实现；已有多窗口/Miller Columns不是双窗格比较工具。

**优化选择：** 先把paneID与ActionContext建立正确，未来在同Window放两组独立TabState可复用；不在首版强加第二工作区。比较按名称/size/mtime还是内容hash须单独定义，不自动hash所有文件。

**边界：** 左右焦点决定source，目标必须在确认页明确；同步/镜像删除是新的高风险功能，不能从“比较”推导删除授权。

**迁移处理：** 03已有pane scope是Miller取消所需，非预埋完整双窗格框架；首版不提供compare/sync按钮。未来计划必须复用C05传输而非写新同步器绕过冲突检查。

**验收：** 首版两窗口操作无串目标；未来双窗格键盘/焦点/相同目录/只读remote需要独立用例，未定义删除策略前没有sync。**依赖/证据：** U03/U05/I01范围检查。

**后续实施的具体输入：** 比较请求应捕获左右Location和各自generation，分别读取后输出仅存在左侧、仅存在右侧、元数据不同和无法判断四种状态；网络断开不能被解释成右侧文件全部被删除。点击复制或覆盖仍先生成普通操作计划并逐项解决冲突。自动镜像、删除传播和双向同步均需要新需求及可验证的冲突算法，不能从此条目直接执行。

## F162 · 完整插件市场

**现状：** TODO明确暂不做，只有用户配置的上下文扩展与命令模板。

**选择：** 保留受限扩展数据；不增加动态Rust库、下载执行脚本或远程插件自动安装。未来若扩展市场，应先独立定义权限、签名、更新、隔离和撤销信任，不把当前命令模板包装成安全插件平台。

**安全边界：** 外来配置不能变成无提示代码执行；allowlisted actionType和explicit trust是当前范围。插件签名只证明来源，不等于程序无害。

**迁移处理：** P06/U13迁移现有扩展配置和信任状态，UI标题保留“扩展动作”而非“插件商店”；不copy旧开发/加载代码进入运行时。

**验收：** 导入扩展不会自动下载/执行；未知actionType报告unsupported；首版无空市场页。**依赖/证据：** C12/P06/U13/I01，excluded保持可追溯。

**维护执行细则：** 当前扩展允许的动作是terminal、shell、URL、AI助手、历史和计算哈希等明确入口。新增动作类型必须先定义其参数验证、使用目录、取消方式与是否需要用户确认，再加入类型清单；未知字段和类型不能降级成shell执行。导出配置不带信任凭据，重新导入的可执行动作仍回到待审阅状态，原安装时信任不随JSON跨机器传播。

## F163 · 商业订阅与团队协作

**现状：** 项目定位公益本地优先，订阅、团队与云同步明确不做。

**选择：** 新项目不新增账号、计费、遥测后端或共享凭据服务；这降低维护和数据外发面，也让迁移专注工作台。未来改变商业模式必须另写需求，不能以“原生架构需要”引入登录。

**安全边界：** 此项没有当前认证/租户漏洞可报告，因为没有这些主体；不添加空auth模块制造虚假的安全能力。网络只来自用户启用的AI/remote/壁纸/更新用途。

**迁移处理：** README/隐私说明保留定位；发行元数据不含付费计划字段；settings不存账号token。功能盘点保留excluded，而非删除条目让后继模型猜测。

**验收：** 新app离线可浏览本地文件；不要求登录；未启用网络服务不会因没有账户报错。**依赖/证据：** I01/I06产品范围检查。

**维护执行细则：** 本地启动路径不得等待账号请求或许可服务；断网测试需要同时覆盖首次启动与已有设置启动。AI和远程连接使用用户自己配置的端点与新Keychain服务，配置缺失只影响相关功能，不阻断文件浏览。后续贡献若引入外部服务，应在对应功能处写明请求触发条件、发送的字段与停用方式，不能把账号或遥测作为GPUI初始化的隐含前置条件。

## F164 · 开发工具开关

**现状：** `enableDevTools`控制Tauri WebView devtools，旧命令open_devtools依赖WebviewWindow。它是本机开发能力，不自动构成权限漏洞。

**选择：** 原字段导入报告unsupported；新项目用debug builds的GPUI inspector/诊断入口（以实际锁定API为准），正式版保留只读诊断。不能画一个仍叫浏览器DevTools但无行为的开关。

**边界：** 诊断不带secret，debug能力不成为任意远程命令接口；不为支持旧开关嵌入WebView。用户本地调试也不能替代真实bundle FDA证据。

**步骤：** C12识别旧值并说明；U13移除WebView选项、显示新build能力；P12导出结构化诊断；若debug inspector可用，仅编译feature控制并写使用方式。

**验收：** 导入true不加载Tauri；release诊断可用但不显示不存在的console；debug功能状态与编译实际相符。**依赖/证据：** C12/P12/U13。

## F165 · 首页与显式新标签/窗口

**现状：** DEFAULT_THEME首页Favorites；App创建路径来自设置/显式调用；单窗口偏好影响Cmd+N，forceStandalone允许独立窗口。

**不足与选择：** 把“默认首页”“本次打开路径”“恢复标签”优先级固定：显式路径 > 本次合法恢复状态 > 用户首页 > Favorites。路径不可用显示错误及选目录，不静默跳HOME导致用户误以为文件丢失。

**边界：** 启动参数是路径数据，不成为URL导航或shell命令；Remote起点须已有连接，无凭据只提示连接而不自动读取旧secret。

**步骤：** U03一个`OpenLocation{destination:Tab|Window,location,source}`入口；C11存startup Location；U13“设为首页”与“重置Favorites”调用同服务；不以字符串aether://驱动fs。

**验收：** 默认启动Favorites；单窗口Cmd+N开tab、forceStandalone开window；选不存在首页→错误可恢复；显式路径优先于设置；两窗口彼此tab不混。**依赖/证据：** C11/U03/U13/P05。

## F166 · 列表文件夹大小快速估算开关

**现状：** `showFolderSizeInList`默认true；Explorer对folder估算并map回size，精确详情另有任务。初值预算64目录/128stack/600file/1800entry/16ms。

**优化选择：** 保留开关但只对可见folder按需估算，结果显式approximate；关闭开关立即取消队列并清展示估算，不清除用户数据。完整扫描不因列表显示而自动启动。

**边界：** symlink环/权限拒绝/巨大树是资源问题，不能无限遍历；approximate不能当精确allocated bytes。旧代码有把估算bytes同时放allocated的路径，新项目缺allocated时显示未知。

**步骤：** C03 size service返回bytes/approximate/skipped；U06可见keys订阅，缓存按directory identity/mtime/watch invalidation；按大小排序时未知/估算策略固定并显示，不随每小批结果整表乱跳（结果稳定或用户刷新后再投影）。

**验收：** 关开关不发size请求；目录含环有界完成；权限缺项approximate；未知allocated不伪显示与logical相等。**依赖/证据：** C03/U06/P08/V04。

## F167 · 属性面板内视频播放控制

**现状：** PreviewPanel里HTML video带controls支持play/pause/seek/mute；网格video用于封面和metadata。迁移不能只保留封面而删掉面板播放。

**方案：** 平台AVPlayer+AVPlayerView嵌入NativeView，网格用静态封面。比在每格放播放器节省解码与observer；比外部打开保留在工作台快速查看能力。

**边界：** 媒体文件是不可信解析输入，但没有具体decoder漏洞证据就列为runtime边界而非已确认RCE；受系统codec支持限制要报告Unsupported。多个view不能共享同一NSView强移窗口。

**步骤：** P04建立每preview会话player，UI提供当前item+generation；暂停/seek状态仅对应该会话；切选/关面板/隐藏tab停止播放、移除time observer；系统音量与mute明确，关闭不残留声音。

**验收：** seek后time显示正确；快速切20视频无旧声音；dialog覆盖不能穿透点击；不支持codec显示可外部打开而不是黑屏成功；移窗重建view。**依赖/证据：** P04/U09/U14，真实有效视频fixture。

## F168 · 独立存储空间总览

**现状：** `StorageView.tsx`查询磁盘/卷、显示容量并可刷新/弹出；与侧边栏容量不是同一个完整页面，不能迁移时只保留footer。

**选择：** 共享VolumeService快照，两处view消费相同字节数据，各自布局；不复制一组轮询器。APFS卷/容器和可回收空间语义明确，不把子卷相加重复算容量。

**边界：** 未知文件系统/权限拒绝不填0；eject只能对平台可弹出的目标，不能让任意path构造diskutil参数。外卷卸载期间任务需提示实际失败，不强杀进程。

**步骤：** P06/P08提供volumeID/path/total/used/available/ejectable及更新事件；U04 storage view按快照渲染，refresh有loading/error；eject前列本app活跃任务，用户确认后调用系统，成功等事件刷新；根卷按钮不可用。

**验收：** 根卷与外卷显示各自值；eject失败保留项+原因；移除卷后两处列表一致；unknown容量不显示100%空闲。**依赖/证据：** P06/P08/U04。

## F169 · macOS状态栏菜单和显示窗口

**现状：** `native_menu.rs::reveal_any_window`从map取任一窗口，托盘含显示/新窗/刷新/更新/退出。状态栏不是Dock快捷菜单，后者仍可独立planned。

**优化选择：** NSStatusItem保留原入口，显示最后活跃窗口而非无序任一窗口；无窗口则创建。与原生菜单/设置共享AppAction和UpdatePlatform，避免两个更新检查同时启动。

**边界：** 退出或更新重启不得中断正在提交的文件任务；菜单动作只针对本app，不依赖全局输入监控控制其它应用。状态栏可隐藏偏好若新增需另说明，不假设旧已有。

**步骤：** P05持有status item生命周期；U03 WindowRegistry记录last_active；点击show恢复unminimize/focus；QuitGuard查询TaskRegistry，明确等待/取消任务后退出/取消退出；销毁时解除delegate避免回调悬空。

**验收：** 两窗口点击show恢复最近一个；无窗口创建；传输中退出需确认并收到取消终态；menu更新与设置显示同一status。**依赖/证据：** P05/C06/U03/P11/V03。

## F170 · 关于、构建信息和反馈

**现状：** AboutSettings硬编码Tauri/React/Rust和Developer Preview等文字，版本从appVersion；问题链接通过safeShellOpen。迁移若只换图标会留下错误技术/发行状态。

**优化选择：** 构建信息统一生成：产品名/version/build/channel/arch/minOS，About和diagnostic/Info.plist使用同源。反馈链接由新项目发布配置提供，不发到不存在的新repo。

**安全边界：** 打开反馈页是显式https动作；不把诊断、路径或secret拼URL自动发送。复制诊断与打开问题页分开，用户决定粘贴。缺反馈配置时显示不可用而非跳旧产品issue误报。

**步骤：** P10生成build metadata；P12公开只读snapshot；U13 About显示Material文本/版本和许可链接；支持复制version/build，打开外链失败可见；隐私说明列新网络用途，不保留浏览器DevTools文案。

**验收：** release包About/Info.plist/诊断三处version一致；未配feedback时不发请求；打开链接无隐式query私密内容；中英文文案和长buildID不裁切。**依赖/证据：** P10/P12/U13/I06。
