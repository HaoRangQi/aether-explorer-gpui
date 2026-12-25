# Agent Note: 文件操作直接执行、同名选择与历史撤销

Status: implemented

<spec-entry category="arch" keywords="clipboard,conflict,undo,i18n,preflight,history" date="2026-12-04" source="crates/aether-gpui/src/views/operations.rs;crates/aether-core/src/history.rs;crates/aether-gpui/src/i18n/errors.rs;用户2026-12-04粘贴与撤销反馈">

## 问题

普通复制和移动在明确源与目标后仍有重复确认；同名选择、实际文件结果与撤销反馈需要共用任务和历史，避免沿用旧策略或将失败恢复统计为成功。

## 决定

普通复制／移动、粘贴和拖放已经明确了源与目标，预检成功后直接进入原共享任务队列。只有同名冲突显示来源、目标和“同时保留、跳过、替换、取消”；选择即提交，不再追加确认。每次新操作重置策略，副本入口显式使用 KeepBoth。同目录复制禁用替换自身；弹窗期间源或目标身份变化则拒绝处理。Enter 不默认选择任何冲突策略。

名称输入中的新建文件／目录、重命名和压缩仍在名称字段内处理无效名称和同名错误；永久删除保留专用确认。复制到／移动到的目标选择草稿、AI 计划和暂存区继续使用各自已有提交合同，最终执行和记录仍归 core 及 AppServices。

`Cmd+Z` 查询 Store 全量历史中最近的原生文件操作，不依赖面板分页或搜索。复用 `undo_session` 的 revision、对象身份和撤销锁及任务反馈，不新增一份持久撤销栈。进行中的任务完成后才能撤销；输入框保留控件文字撤销。最近成功／部分成功操作不可撤销时说明原因，不跨过它执行更早的撤销。复制、创建、重命名、可恢复移动和带系统精确回执的 Trash 可撤销；替换、永久删除和无恢复回执的旧记录仍不可撤销。跨卷移动继续复制并保留源。

## 系统 Trash 回执与解压

MacTrash 使用 NSFileManager 返回实际项目 URL。staging 保留原名称及回执，core 记录原父目录、实际位置和对象身份。恢复只捕获系统返回的单个精确项目，不打开或列举整个废纸篓；捕获前后核对身份，经私有暂存和 no-replace 移回原位置。占位冲突保留双方，回执位置被替换则拒绝移动；最终位置并发占用时保留可重试恢复位置。缺回执或身份验证失败不能声称已恢复。

ZIP 操作在私有目录完成验证和写入，再将顶层输出交给现有 commit。KeepBoth 记录实际空闲名称及全部输出，Skip 保留既有项目，Replace 核对预检时的目标身份；解压后的撤销只处理本次输出。直接调用 extract_zip 的既有 Abort 合同保留。没有新增文件操作执行器或持久化 schema。

SubmittedFileTask 标识普通执行与撤销，ResultSummary 同时服务通知和历史：撤销读取 undo_state，失败不会沿原 outcome 被统计为成功。通知先成功、后跳过／取消，失败数和首个原因最后以红色展示；完整原因进入错误栏及历史。菜单直接 Trash 完成预检后恢复文件区焦点，使紧接的 Cmd+Z 沿同一入口工作。

## 菜单目标

空白右键的动作目标与 Pane 选区独立。PointerState 按实际命中记录 Directory／Selection；Material 和原生菜单共用该目标。空白菜单保留勾选，取消选择按实际状态启用，新标签／窗口和终端作用于当前目录。文件行／网格卡片仍使用文件菜单，普通快捷键与已有 file_actions 调用保持选区语义。用“选区是否为空”推断菜单类型的旧分支已移除。

## 目录打开手势与菜单优先级

2026-12-04 追加：目录 Cmd 单击在新标签打开，Cmd 双击在新窗口打开；列表、网格和 Miller 共用 `interaction/directory_open.rs`，侧栏目录及首页驱动器／最近目录沿同一入口。首击按系统双击间隔延迟，第二击按下即使其代际失效，长按第二击也不会误开标签；派发前核对源窗口、页面、标签、栏和位置。文件 Cmd 多选、目录勾选和 Shift 范围选择保留，不从待开的目录草稿推导文件操作选区。

Material 和系统菜单仍共用分组，复制／剪切／复制到／移动到／副本／暂存区紧接打开组，选择三项移到下方；Material 移除选择标题。双栏移动按钮按实际目标选择左／右图标。实际导航、标签和窗口生命周期沿原 owner，不新增持久状态。

## 错误呈现

`UiError` 在后台携带结构化 `AppError` 或可信 UI 文案，回到 UI 线程按当时语言／导入包翻译，保留用户路径。导入 API 的原字符串警告格式保留，当前界面另消费结构化警告。原始诊断不直接进入提示，文件名、模型名和用户内容不翻译。终端错误继续由同一 i18n owner 的专用 code 映射处理。

## 备选方案

取消所有预检会丢失源、目标变化保护，因此保留检查并移除冗余点击。沿用上次 Replace 容易意外覆盖，改为每次明确选择。独立内存撤销栈会与历史、跨窗和重启状态分叉，因此复用 Store。没有新增数据库 schema；Settings 的快捷键目录新增一项。

## 后果与边界

枚举系统废纸篓会要求与单项恢复无关的访问权限；精确系统回执能将访问范围收敛到本次对象，仍由系统权限决定是否允许。恢复不静默降级为 Finder 操作，失败直接报告。最近不可撤销记录作为屏障，避免用户刚 Trash 却意外撤销较早创建的文件；旧数据保留但不补造恢复信息。

## 验证

`paste-undo` 通过真实剪贴板、键盘和文件结果检查正常执行、文本焦点、复制／移动撤销、四种冲突处理、同目录保护、策略不继承和选择期间外部替换。`file-windows` 与标准流程回归跨窗口操作和 watcher，`localization` 验证同一冲突界面随中英文变化。历史、原子文件、导入和设置测试检查相同执行合同。当前证据见[累计反馈验收](../../../../evidence/ui-feedback.md)。

build 19 的 archive／history_import／trash_restore 目标测试检查 KeepBoth、Skip、Replace、真实系统文件／目录恢复、原位置冲突重试及回执被换对象。review-fixes 原生场景从菜单执行 Trash 后用 Cmd+Z 恢复真实字节，并检查失败数、原因和再次重试；permanent-delete 检查取消和普通 Enter 均保留文件，明确点击后才执行。

## 基线同步

README 中英、DESIGN、STATUS、快捷键决定和续作记录已同步。移除日常复制／移动的通用审阅分支；任务、历史、平台文件操作和永久删除的所有者保持不变。

</spec-entry>

<spec-entry category="arch" keywords="trash,identity,recovery,ai,preflight" date="2026-12-25" source="1e38fdd；6c25a9d；crates/aether-platform-macos/src/trash_service/namespace.rs；crates/aether-core/src/operations/staging.rs；crates/aether-core/src/ai/plan.rs">

## 路径交接和失败退回

私有暂存目录不能防止其他账户改名其上级目录。macOS 在直接移入、删除式撤销和替换清理前，不跟随符号链接，逐级核对目录权限与扩展 ACL。原父目录不适合时仅可改用同卷且通过核对的用户主目录；否则停止。系统接收路径前还需复核目录链与待移项目身份，不能退化为永久删除。

移入失败只允许同一对象无覆盖退回。原位置冲突时，`operation.recovery_retained` 指向经核实的暂存项；无法核实则使用 `operation.recovery_unverified`，不建议用户取回不明对象。替换成功后清理失败不能撤掉已提交的新文件。AI 显式批准的目录（含经解析的目录链接）也必须与计划预检取得的实际目标父目录身份一致。

[复验记录](../../../../evidence/2026-12-25-community-and-draft.md)区分公开包中的 R2 和未发布的 R1。此边界不覆盖同一账号下的恶意进程，也不能代替独立复核。

</spec-entry>
