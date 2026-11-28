# 平台与发布执行卡：P01–P12

所有目标路径、命令工作目录均为未来新仓库 `aether-explorer-gpui`，不是当前旧仓库。设计依据为 [06 平台与发布](../06-platform-and-release.md)、共享字段依据为 [03 契约](../03-contracts.md)、源码锚点见 [平台证据](../references/platform-evidence.md)。本轮只写文档；以下脚本、测试、示例程序均为**本卡要创建的产物**，没有宣称现已存在或运行通过。

领取每张卡时：先确认新仓库目录及工作区修改，阅读完整目标模块和前置证据，再实现一个小步。修改已存在文件时保留他人工作。测试输出必须显示本卡命名用例确实运行；零测试、只编译或截图只有成功 toast 都不能关闭任务。每卡证据保存为新仓库 `docs/evidence/Pxx.md`，包含 source revision、实际命令/退出码、OS/arch、候选 build、输入、实际结果、截图/日志位置及未解决项。

文件夹夹具统一放 `tests/fixtures/filesystem/`；只在测试为自己创建的临时目录中执行复制、移动、Trash、rename。需要 Finder、Keychain、TCC、VoiceOver 的行为使用专用测试用户与虚构 secret，不在真实用户工作文件上试验。GUI 入口示例是本卡要建立的测试承载，生产逻辑必须复用同一模块。

依赖顺序：C01 定 core DTO/trait → P01 实现平台原语 → C04/C05/C07 消费。平台示例复用真实服务并先于完整UI页面交付；UI卡再集成，不形成相互等待。P10交初始签名壳和可复用脚本，P11在此基础上验收真实更新，P12独立交诊断/CI服务；完整产品候选最终由I05/I06收口。

| 卡 | 完成前置 |
|---|---|
| P01 | S02、C01 |
| P02 | S03、S05、P01、C05、C06 |
| P03 | P02、C05、C06 |
| P04 | S03、P01、C03 |
| P05 | S03、P01、C06 |
| P06 | S03、P01 |
| P07 | S03、P01、C08、C11 |
| P08 | S05、P01、C02、C06 |
| P09 | P04、P05 |
| P10 | S03、P01 |
| P11 | P05、P07、P10 |
| P12 | S06、P01、C11 |

03契约中已固定的UI/主题字段是各卡输入，不把尚未完成的U卡当隐含前置。S03是可运行GPUI壳，S05是runtime/service桥，S06是checks/CI骨架。共享Cargo依赖由S02 owner串行整合；P卡不要同时改同一manifest。

## P01 · 独立身份、主线程边界与原子文件原语

**前置：** S02、C01完成，固定依赖和domain/AppError/platform.rs DTO/trait已有证据。P01 实现 C01 的 trait；C01 不等待 P01 的运行测试。应用 ID 固定 `com.aether.explorer.gpui`。

**精确目标文件：** `crates/aether-platform-macos/{Cargo.toml,src/lib.rs,src/main_thread.rs,src/identity.rs,src/atomic_fs.rs}`；`crates/aether-platform-macos/tests/p01_atomic_fs.rs`；`crates/aether-gpui/src/platform/{mod.rs,native_host.rs}`；`tests/fixtures/filesystem/platform/README.md`。C01 owner 修改 `crates/aether-core/src/platform.rs`，P01 不另造竞争契约。

**小步：**

1. `identity.rs` 定新 bundle ID、显示名、Application Support/Cache/Logs 路径生成，路径使用系统目录 API/home path，不硬写 `/Users/某人`。core Store 接收注入路径；此模块不打开 SQLite。
2. 为 AppKit 接口要求主线程 token/marker，借 `objc2::MainThreadMarker` 或等价已锁定 API 阻止错误调用；所有 unsafe 边界有对象类型、retain/release、线程注释，不添加 unsafe Send/Sync。
3. 按 C01 固定的 AtomicFs 关联目录句柄实现 `open_root`、`open_child_no_follow`、`create_new_file`、`create_new_dir`、`rename_no_replace`。叶名校验不接受 NUL、`/`、`.`、`..`；系统调用 errno 转 core 错误。
4. `open_root` 解析用户选中根目录一次并持有 fd；子目录用相对目录 fd/no-follow 打开，文件用独占创建。`rename_no_replace` 封装 macOS `renameatx_np`/`renamex_np` 的 `RENAME_EXCL`；错误为 EXDEV/Conflict 等可判定结果，平台不自动复制或删源。
5. `native_host.rs` 只定义接收平台主线程持有 NSView 的安全包装边界，真正附着按 F3 `NativeView::new` 契约；没有预览内容时不创建空成功 handle。
6. 平台 crate 不依赖 GPUI/Tauri，依赖方向检查；对非 macOS target 明确 cfg，不伪造成功系统实现。

**示例命令（实施时）：**

```bash
pwd
cargo test --locked -p aether-platform-macos --test p01_atomic_fs
cargo tree --locked -p aether-platform-macos
```

**验收输入 → 输出：** 创建 `new.txt` 后再次创建返回 Conflict 且原内容保留；并发两次 exclusive rename 同一目标只成功一次；锚定子目录被换成 symlink 指向 sibling 后拒绝越出；含 `0xff` 的文件名创建/rename 后字节相同；正常用户选中的 symlink 根目录可被锚定；模拟 EXDEV 不删除源。

**人工步骤：** 查看实际临时目录的文件内容与数量、文件权限、父目录锚定前后路径；核对 `native_host` 的 unsafe 仅在主线程。身份函数输出新目录和新名称。

**失败处理：** exclusive rename 不可用时不得改为 exists+rename；保留失败测试，先修 syscall/binding，再解锁 C04/C05/C07。依赖图出现 GPUI/Tauri 时移回装配层，不新增第四 crate 绕行。

**完成证据：** P01 命名测试结果、实际字节/内容断言、依赖图、与 C01 同一签名清单。向 core owner交付 AtomicFs 和 errno 映射；任何事务/覆盖行为仍由 core 卡验收。

## P02 · 与 Finder 互通的文件剪贴板

**前置：** S03、S05、P01、C05、C06完成；ClipboardSnapshot/TransferIntent按03契约，使用真实传输服务，不等待UI完整菜单。

**精确目标文件：** `crates/aether-platform-macos/src/clipboard.rs`；`crates/aether-platform-macos/tests/p02_clipboard.rs`；`crates/aether-gpui/src/services/clipboard_controller.rs`；`crates/aether-gpui/examples/platform_clipboard.rs`。UI U10 消费 controller，不保存第二份 Cut 状态。

**小步：**

1. 阅读 F2 发布源码，明确不能通过 GPUI ExternalPaths writer 完成文件复制。用独立 named pasteboard 写自动测试，人工才操作 general pasteboard。
2. 用文件系统字节构造 NSURL；以 NSPasteboardWriting 对象数组一次写多个文件，只有写入成功才建立内部Cut状态。读取现代 file URL，并兼容旧 filenames；只接受 file URL，不把 `https:` 或纯路径文本猜为文件动作。
3. 读取 snapshot 带 changeCount；私有 type 仅存不透明 internal token。本进程保存 token→source identities/intent 的映射，外部进程写相同私有内容也不应得到有效 Cut。
4. clipboard_controller 在粘贴前捕获目标/snapshot、核对 generation/changeCount/source identities，然后交唯一核心任务队列；文本焦点复制粘贴不调用该 controller。
5. 以 item outcome 消费 Cut：Moved 清对应项；失败、取消、CopiedCrossDevice 保留剩余项并显示真实结果。只在changeCount仍属于原snapshot时重写剩余项；外部 changeCount 变更立即清内部 Cut 显示，不清用户新剪贴板。
6. 示例提供“复制两文件”“内部剪切”“粘贴到选择目录”“读取类型/条数”可观察动作，不输出真实文件列表到长期日志。

**示例命令：**

```bash
cargo test --locked -p aether-platform-macos --test p02_clipboard
cargo run --locked -p aether-gpui --example platform_clipboard
```

**验收输入 → 输出：** `a.txt`、`中文 空格.txt`、非 UTF-8 名共三项写读无损；文本 `a.txt\nb.txt` 读为文本；伪造 Cut token 不移动；changeCount 改变后旧 Cut 失效；三个 item 结果 Moved/Failed/CopiedCrossDevice 只消费第一项。

**人工步骤：** Finder 复制两文件→应用粘贴到空临时目录；应用复制→Finder粘贴；应用 Cut→切TextEdit复制一段文字→回应用粘贴，必须不能移动旧源；在搜索框 Cmd+C/V 只改文本；同进程第二窗口能消费有效文件 snapshot。

**失败处理：** Finder 不识别时记录 pasteboard types/URL 编码，修真正文件对象写入；不能用字符串粘贴或只检查内部 get/set 为替代。真实传输集成失败交回C05/C06 owner修，不用mock结果关闭本卡。

**完成证据：** named pasteboard 测试、Finder 双向录屏、Cut 部分失败与外部替换结果、C05 实际结果消费证明。

## P03 · 一次手势一次提交的拖入、拖出与跨窗口

**前置：** P02、C05、C06完成；action使用03契约，本卡以真实服务的独立示例交付平台行为，U10随后完成产品页面集成。

**精确目标文件：** `crates/aether-platform-macos/src/drag.rs`；`crates/aether-gpui/src/services/drag_coordinator.rs`；`crates/aether-gpui/examples/platform_drag.rs`；`crates/aether-gpui/tests/p03_drag_coordinator.rs`；必要的固定 Fast 补丁仅在 `vendor/gpui-fast-macos/`，附 `UPSTREAM.md`、`PATCH.md` 并由依赖 owner 更新 lockfile。

**小步：**

1. 阅读 F1 的 start_external_drag、source mask、dragging_entered/updated 和 external_paths_from_event。把应用内 DragSessionId/source keys/identities/intent 存在一个 app coordinator，窗口只持 session reference。
2. 同窗口/跨标签/跨窗口统一 claim→submit→finished 状态；多个接收器重复 Submit 只能创建一个 task；源窗口不执行第二次复制或删除。
3. 定义偏好 copy/move/ask 与 Option/Shift/Cmd 优先级，与 U10 共用 resolver。ask 显示落点选择，取消零任务；目标能力不允许则拒绝。Move 转核心 Cut intent，EXDEV仍是CopiedCrossDevice。
4. 对外拖出只在真实鼠标拖动阈值后调用 Files payload，检查返回 bool；外部操作只 Copy。drag end 没有核心 effect，不能更新为“已移动”或删除源。
5. 验证 Finder 拖入及 URL-only NSPasteboardWriter；如果 legacy 解码不覆盖，补单一原生 file URL receiver/必要最小 Fast 补丁，路径全程 OsString/PathBuf，不 lossify。替换接收器后移除竞争入口。
6. 跨窗口 hover 600 ms 才请求置前，离开取消；坐标从平台实际 window/display转换，不复刻 CSS screenX/global broadcast。光标与实际 copy/move 一致。

**示例命令：**

```bash
cargo test --locked -p aether-gpui --test p03_drag_coordinator
cargo run --locked -p aether-gpui --example platform_drag
```

**验收输入 → 输出：** 同一 session 两次Submit→一个task；A窗口拖到B→只B捕获的目录被操作；Option+默认move→Copied；Shift→Moved或真实CopiedCrossDevice；ask取消→0 task；窗口销毁/拖到空白→取消且源完整；非UTF8 URL-only拖入保留字节。

**人工步骤：** 两个重叠示例窗口，各开不同临时目录；依次同窗、跨窗、Finder→应用、应用→Finder，含100项和中文；保持hover观察置前一次，快速掠过不置前；按Escape取消；粘住Option/Shift对照光标、源是否存在与core outcome。

**失败处理：** 不能用drag-end兜底再提交来修丢事件；先记录session和native事件次序。上游光标/URL缺口若未修，明确该路径未完成，不写静态源码支持就通过。

**完成证据：** 各方向录屏、session/task计数、实际源/目标清单、补丁固定源与范围、取消/窗口关闭结果；把平台入口交U10消费。

## P04 · Quick Look、PDF 与视频的真实原生承载

**前置：** S03、P01、C03完成。U09只消费本卡交付的真实平台handle和metadata，不作为本卡前置。

**精确目标文件：** `crates/aether-platform-macos/src/preview/{mod.rs,quick_look.rs,pdf.rs,video.rs,thumbnail.rs}`；`crates/aether-gpui/src/platform/native_host.rs`；`crates/aether-gpui/examples/platform_preview.rs`；`crates/aether-gpui/tests/p04_preview_lifecycle.rs`；`tests/fixtures/filesystem/media/manifest.json`。SDK bindings不覆盖delegate时，在同一平台crate新增 `native/preview_bridge.{h,m}` 与 `build.rs`，不新增UI框架。

**小步：**

1. 固定夹具：1920×1080 PNG、两页有明显页码的PDF、65秒带可视计时的视频、短文本、损坏媒体与缺失文件；来源/许可/尺寸时长记录manifest。测试只使用可再分发或自制素材。
2. 实现QLPreviewPanel dataSource/delegate；同一app共享panel，owner window和选择集合可变；空格/Escape切换，窗口关闭释放所有权和观察者。
3. 实现PDFView持有document及AVPlayerView持有player；主线程创建与销毁，通过F3 NativeView附着。pdf至少显示正确首页并支持控件交互；视频保留play/pause/seek/mute，默认不自动有声播放。
4. 切目标先取消旧generation；后台缩略图/metadata完成只返回DTO。旧generation/closed window结果丢弃；后台任务不得捕获PreviewHandle。
5. 关闭/切换视频暂停、注销time observer、释放asset/player；PDF释放document；GPUI只管frame/hidden，平台不另改superview。跨窗口显示同一文件新建实例。
6. 使用真实GPUI overlay测试原生view上方的菜单/dialog，既遮挡又拦截鼠标；处理resize、Retina、全屏、返回文件区焦点。只有特殊WebKit预览才另建隔离容器，无文件操作bridge。

**示例命令：**

```bash
cargo test --locked -p aether-gpui --test p04_preview_lifecycle
cargo run --locked -p aether-gpui --example platform_preview -- tests/fixtures/filesystem/media
```

**验收输入 → 输出：** 图片尺寸1920×1080；PDF第一屏见页码1，切页见2；视频duration65秒且seek到30秒后帧计时对应；播放后切文件不再发声/增长time callback；A慢B快结果只显示B；缺失/损坏显示结构化失败而非空白成功。

**人工步骤：** 每种媒体打开关闭20次，观察活跃handle/observer回基线；视频播放时打开菜单覆盖，点击菜单不会穿透播放按钮；搜索中文、点媒体、Escape返回文件列表；跨两窗口独立预览再关源窗口，另一窗口仍正常。

**失败处理：** 原生view未显示先检查attachment与主线程，不能以外部open或WKWebView整个应用替代；PDF/视频焦点不正确则保留P04阻塞，并把最小示例交binding owner修。实际未运行不得称NativeView验收通过。

**完成证据：** 图片/PDF/视频实际截图与视频交互录屏、generation测试、handle/observer计数、焦点/遮罩/关闭结果；U09接入同一owner。

## P05 · 原生菜单、状态栏与多窗口系统生命周期

**前置：** S03、P01、C06完成；窗口session/AppAction/availability/keymap读取03契约。本卡用独立壳与真实task registry验证原生行为，U03/U05随后集成产品界面。

**精确目标文件：** `crates/aether-platform-macos/src/{window.rs,status_item.rs}`；`crates/aether-gpui/src/actions/native_menu.rs`；`crates/aether-gpui/src/workspace/window_registry.rs`；`crates/aether-gpui/examples/platform_menu.rs`；`crates/aether-gpui/tests/p05_native_routing.rs`。U03仍拥有window_session/tab_session，不重建另一份窗口状态。

**小步：**

1. 从旧native_menu.rs列出App/File/Edit/View/Window/Help全部action和快捷键，用GPUI Menu/Action建系统菜单；设置页和Material context menu消费同一ActionId及availability。
2. NSStatusItem保留旧已实现菜单栏图标：左击显示窗口，右击菜单显示/新建/刷新/检查更新/退出。旧“重新加载窗口”改为刷新活跃工作台，无WebView reload。自定义Dock菜单仍是规划能力，不顺带扩充。
3. WindowRegistry记录窗口ID/active/关闭状态；Dock reopen无窗口时创建，存在时激活。新用户多窗口false：CmdN/menu新增tab；明确forceStandalone才强制新窗。enabled时CmdN新窗。
4. 窗口尺寸初始1200×800、最小900×600；系统close/minimize/fullscreen与自定义标题区拖动不抢文件drag事件。tab分离/合并只调用U03既有生命周期。
5. 文本focus时Edit交输入控件、文件focus时交核心操作；IME composing优先，native view按reserve_action规则处理，不能全局吞所有Cmd键。
6. 关闭普通窗口不取消app任务；退出时任务活跃则展示等待完成/取消任务后退出/取消退出。等待/取消确认由C06终态驱动，再终止进程；没有任务直接退出。

**示例命令：**

```bash
cargo test --locked -p aether-gpui --test p05_native_routing
cargo run --locked -p aether-gpui --example platform_menu
```

**验收输入 → 输出：** 一个菜单点击只到活跃window/pane一次；输入框CmdX不移动文件；文件区Undo使用可逆effect；multiWindow=false+CmdN增加tab不加window；forceStandalone加一个window；禁用action的快捷键也拒绝；退出取消保留全部任务和窗口。

**人工步骤：** 新建两窗，在非主窗点击菜单/状态栏；关闭全部窗口点Dock重开；使用简体拼音重命名时空格/Enter只提交候选；启动一份慢传输，关闭其源窗仍可从另窗观察，CmdQ分别验证三分支。

**失败处理：** 事件串窗就修active window/pane路由，不能向所有窗口广播action；关闭任务丢失就回app registry owner修，不在状态栏持第二份task list。

**完成证据：** 菜单/状态栏清单、focus/输入法录屏、单事件计数、窗口数量与退出状态用例；检查更新action此时明确显示未配置，验证路由即可。P11负责真实updater消费此action，不形成P05/P11完成依赖环。

## P06 · 打开方式、dialogs、Trash、终端与系统资源

**前置：** S03、P01完成；错误/Location/TrashService/command plan读取03与核心已定契约，系统动作直接以一次性夹具验收。可选终端执行不在UI内拼接命令。

**精确目标文件：** `crates/aether-platform-macos/src/{workspace.rs,dialogs.rs,trash.rs,terminal.rs,paths.rs,volumes.rs,fonts.rs}`；`crates/aether-platform-macos/tests/p06_os_actions.rs`；`crates/aether-gpui/examples/platform_actions.rs`；可选AppleEvents功能说明 `docs/terminal-automation.md`。

**小步：**

1. workspace用NSURL/NSWorkspace实现默认打开、指定应用打开、Finder reveal、多选、应用图标；Open With按UTType和bundle ID归一，查询、选择、设置默认关联返回各自实际结果。非UTF8路径不通过NSString lossy后再执行。
2. 基础open/save采用Fast已有panel接口；专门选应用通过app bundle过滤。取消返回None；Save选择现有文件时交核心覆盖确认，不在dialog层truncate。
3. TrashService实现真正移入废纸篓；系统不支持/权限失败返回可判定错误，不执行永久删除。无可靠恢复标识时不生成“可撤销到原位置”。
4. paths提供home/Downloads/Documents/Applications等路径值；fonts用真实字体家族枚举，不把文件名推断成字体；volumes提供挂载列表/容量/卷标/卸载结果，根APFS容量沿用Data卷语义；订阅挂载/卸载通知。
5. 普通打开终端优先官方CLI/NSWorkspace，Command分离argv与cwd。为Terminal/iTerm自动执行另写可选AppleEvents流程：启用、精确用途文案、拒绝恢复、与FDA无关；不让普通文件操作依赖此授权。
6. 扩展命令结构化存executable/argv/cwd；原始shell高级模式先显示完整计划并确认。必要临时脚本用私有随机目录/独占创建和有限生命周期；模拟拒绝、app不存在、启动失败，不能旧validator拒绝几种符号就算安全。

**示例命令：**

```bash
cargo test --locked -p aether-platform-macos --test p06_os_actions
cargo run --locked -p aether-gpui --example platform_actions
```

**验收输入 → 输出：** 路径含空格、单双引号、`$()`、换行、中文作为单个path/arg传递，不能产生旁支文件；取消panel零写入；选择TextEdit打开txt能收到正确文件；设置默认关联失败可见；临时文件Trash后只该文件进入Trash；不支持卷返回TrashUnsupported且源保留；字体家族能查到PingFang SC/Menlo或准确缺失。

**人工步骤：** 对夹具txt用系统默认打开、指定TextEdit、Finder reveal、选其他app；取消每种panel；在测试挂载卷读容量并正常eject（busy返回原因）；终端cwd显示夹具目录；仅在测试用户启用automation后拒绝授权，普通终端打开与文件复制仍可使用。

**失败处理：** 默认应用改变属于用户明确全局动作，失败不得偷偷改其他UTType；路径不支持的外部接口应返回Unsupported，不改名字执行；命令注入测试失败先修计划/参数结构，不加另一层黑名单。

**完成证据：** 真正打开/reveal/default-app/Trash/终端结果、恶意命名仅作为数据的测试、volume/font输入输出、可选automation拒绝恢复录屏。跨平台API未实现列Unsupported，不能宣称覆盖Win/Linux。

## P07 · 新应用的 TCC/FDA 与 Keychain

**前置：** S03、P01、C08、C11完成。本卡交Keychain实现、TCC三态/恢复服务及开发环境定向测试；正式签名安装的FDA运行证据归I05，不把Developer ID材料作为本卡开始/完成条件。

**精确目标文件：** `crates/aether-platform-macos/src/{permissions.rs,keychain.rs}`；`crates/aether-platform-macos/tests/p07_permissions.rs`、`p07_keychain.rs`；`crates/aether-gpui/examples/platform_permissions.rs`；`packaging/macos/Info.plist.in` 的用途文案由P10 owner整合。U13拥有用户文案与界面。

**小步：**

1. 复核当前guide而非照抄codex12历史归因。non-sandbox、不加沙盒目录授权、不自动tccutil、不用AppleScript/Finder执行核心fs。
2. FDA探针仅用TCC路径，逐项记录exists/readable/error；不存在不能判Granted。返回三态，UI明确“检测结果”。未知/拒绝不额外读用户受保护内容。
3. 恢复controller捕获一次原操作request；用户手动返回重试先强制probe，Granted后最多自动retry一次；失败转普通错误，不能重新打开引导循环。启动/设置挂载不反复读取Desktop/Documents/Downloads。
4. SecretStore用`keyring`的apple-native或Security.framework正常机制，service固定新ID，account严格来自C08 SecretId（含revision）；不存在/拒绝/锁定/系统失败分开返回。
5. C08先set新revision secret→回读成功→C11提交DB引用→清旧新产品revision；任何失败不把明文写SQLite/日志。删除不存在幂等；删除其他产品service从无调用入口。
6. 诊断输出只有secret presence/error类别，禁止value；临时测试account按随机id清理，仅删本测试创建项。

**示例命令：**

```bash
cargo test --locked -p aether-platform-macos --test p07_permissions
cargo test --locked -p aether-platform-macos --test p07_keychain -- --ignored --test-threads=1
cargo run --locked -p aether-gpui --example platform_permissions
```

`p07_keychain` 中真实Keychain用例默认ignored，需实施者在专用测试用户明确执行上列命令；普通CI跑mock。实现测试须记录确实执行的case数与随机account清理结果。

**验收输入 → 输出：** probes全部不存在→Unknown；存在但拒绝→Denied；符合已定探针策略的可读项→观察Granted；Denied点击retry不read_dir；Granted后业务仍拒绝→只一次retry。Keychain虚构值set/get相等、delete后NoEntry；拒绝写入→DB保持旧SecretId且UI草稿可重试。

**人工步骤：** 在开发壳运行探针与引导，记录实际Granted/Denied/Unknown及启动环境，确认打开设置页不触发额外目录读取。用虚构Keychain account做保存/重启读取/删除；拒绝提示后应用不得显示已保存。开发环境结果明确标记dev，不能推导Finder安装包FDA。I05再用正式签名候选执行“固定路径安装→拒绝受保护操作→系统设置授新appFDA→按提示重启→单次重试→重启后重查”的完整流程。

**失败处理：** 不读TCC数据库内容、不改系统数据库、不自动重置权限；先核对候选signature/TeamID/bundleID/path。Keychain失败保留旧配置有效引用，修恢复再交付，不用明文降级。

**完成证据：** 三态/一次恢复状态机测试、真实虚构Keychain生命周期、开发环境探针/用途引导记录、服务接口交付。正式安装FDA列为I05的验收责任，不声称本卡开发测试已经证明授权持久性。

## P08 · 共享 FSEvents 监听替代目录轮询

**前置：** S05、P01、C02、C06完成；订阅生命周期按03契约，由独立服务测试与实际壳验证，U03随后消费。

**精确目标文件：** `crates/aether-platform-macos/src/watcher.rs`；`crates/aether-gpui/src/services/watch_controller.rs`；`crates/aether-platform-macos/tests/p08_watcher.rs`；`crates/aether-gpui/tests/p08_watch_subscriptions.rs`。固定notify版本与feature由依赖owner同步Cargo.lock。

**小步：**

1. 建registry：一个root一个backend watch，多subscriber引用计数；返回RAII subscription，最后drop才unwatch。只监听当前需要的根，不从home开始递归全盘。
2. 选notify RecommendedWatcher/macOS FSEvents，明确recursive配置；Miller多个层级分别按实际需求订阅，不重复同root。
3. burst合并100–250ms，回调只发WatchEvent，后台调C02重新scan；按generation更新快照，不能用事件名称直接增删UI条目。
4. 明确事件overflow/need_rescan、root删除/改名、卷卸载、permission error，触发RescanRequired或可见受限状态。watch创建失败保留手动刷新。
5. 传输结束使涉及root立即失效，跟随watch事件合并；无活跃subscriber/窗口关闭时停止后台工作。应用前台恢复做一次必要快照，不另设全局2.5秒循环。
6. 网络/不支持卷如果需要自动低频重扫，集中定义间隔/预算/取消并显示状态；没有该需求先只提供手动刷新，不偷偷扩展轮询。

**示例命令：**

```bash
cargo test --locked -p aether-platform-macos --test p08_watcher
cargo test --locked -p aether-gpui --test p08_watch_subscriptions
```

**验收输入 → 输出：** 两窗口相同root→backend watch数1；关一个仍1、关最后一个0；一次创建/rename/delete burst→最终scan与磁盘一致，无重复项；mock overflow→RescanRequired；旧generation晚回不覆盖新root；100次事件不产生100个并发scan。

**人工步骤：** 打开两个窗口同一临时目录，Finder创建/重命名/删除文件，两窗在合并窗口后刷新；关闭所有相关tab观察watch数归零；测试可卸载卷被卸载后显示状态，重新挂载/显式刷新可恢复。

**失败处理：** FSEvents事件不全先做最终重扫，不把它当事务日志；网络卷不可监听保留限制，不能为了全绿无限重试或回退全应用高频轮询。

**完成证据：** 订阅计数/scan计数与最终目录断言、真实Finder操作视频、overflow/卸载/恢复记录、无活跃目录时无后台扫描的观察。

## P09 · 原生玻璃、系统偏好与可访问性连接

**前置：** P04、P05完成；主题状态按03契约，平台示例交真实系统偏好/NativeView行为。U02随后消费；U14负责最终全部UI读屏验收。

**精确目标文件：** `crates/aether-platform-macos/src/{glass.rs,appearance.rs}`；`crates/aether-gpui/examples/platform_appearance.rs`；`crates/aether-gpui/tests/p09_native_accessibility.rs`；必要SDK原生桥 `crates/aether-platform-macos/native/glass_bridge.{h,m}`。

**小步：**

1. 用实际SDK声明和运行期availability检查NSGlassEffectView（macOS26）；构建SDK支持不等于运行系统可用，旧系统不能发送不存在selector。
2. 实现requested/supported/applied/reason；先应用后报告true；disable释放/解除effect；失败清applied并返回原因。应用theme先保持flat，不靠alpha假装native玻璃。
3. 系统light/dark、Reduce Motion、Reduce Transparency订阅统一appearance事件；多窗口同一个设置源。减少透明度优先平面表面，不强行维持玻璃视觉。
4. native glass只用于必要窗口/toolbar层，实际文本、选中、菜单对比度由U02主题owner处理；不覆盖整棵文件列表多层材质。
5. 按F4 AccessKit接口给示例交互元素稳定ID/role/name/state；原生PDF/视频焦点能进入退出，并在读屏切回时正确报告当前GPUI焦点。
6. 关闭窗口释放appearance/glass观察者；快速主题切换只保留当前revision，避免native对象迟到作用于已销毁窗口。

**示例命令：**

```bash
cargo test --locked -p aether-gpui --test p09_native_accessibility
cargo run --locked -p aether-gpui --example platform_appearance
```

**验收输入 → 输出：** macOS12–25请求on→supported=false/applied=false且正常窗口；26支持环境native成功→applied=true；Reduce Transparency开启→平面且可读；mock安装失败→false/reason，不持久化假true；窗口关闭后无native callback。

**人工步骤：** 在26机器开启/关闭玻璃并拖过有内容桌面确认原生效果；resize/fullscreen/light-dark下看文字与菜单；系统设置切减少透明度/动态效果；开启VoiceOver用键盘走示例列表→PDF→dialog→原列表，确认名称和focus。

**失败处理：** 没有macOS26机器则玻璃正向验收未完成；不能用截图模拟。AccessKit tree有节点但VoiceOver不读视为失败，回原component/native focus owner修复。

**完成证据：** 系统版本/SDK、四态真实结果、玻璃开关与减少透明度录像、VoiceOver实际朗读/焦点记录；U14最终应用全覆盖另提供证据，不重复制造另一套无障碍状态。

## P10 · 双架构 bundle、Developer ID 与公证

**前置：** S03、P01完成。本卡交可重复打包脚本和首个已签名公证的可运行壳，不等待P07 FDA或P11更新集成。P11消费这些脚本生成包含Sparkle的候选，最终产品包验证归P11/I05。

**精确目标文件：** `packaging/macos/{Info.plist.in,Entitlements.plist,release.toml,README.md}`；`scripts/macos/{build-universal.sh,bundle.sh,sign.sh,notarize.sh,verify-bundle.sh,make-distribution.sh}`；`.github/workflows/macos-build.yml`；`resources/AetherExplorerGPUI.icns`。

**小步：**

1. release.toml声明新app身份、version单源/build number、最低系统候选12.0、资源/许可证及后续framework嵌入入口。Info.plist由模板生成；开发运行和正式release区别明确；首个壳未集成updater时真实标记未配置。
2. build-universal脚本在开始输出工具链/SDK/targets（不含secret），分别`cargo build --locked --release --target aarch64-apple-darwin`与x86_64，设置`MACOSX_DEPLOYMENT_TARGET=12.0`。失败退出不继续合并。
3. bundle用lipo合并app可执行，按合法.app结构装资源；所有dylib/framework/helper检查ARM+x86_64切片及install name/rpath；禁止依赖构建机Homebrew绝对路径。
4. sign读预配置Developer ID identity，按内到外签；主app为新identifier，runtime开启。任何额外entitlement逐项解释，正式包不得有get-task-allow/临时disable-library-validation。不自动生成/导出签名私钥。
5. notarize用已配置Keychain profile提交ZIP并等待Accepted；失败保留request ID和脱敏log，staple/validate app；之后生成DMG和最终更新归档，不能签完又改plist。
6. verify-bundle检查plist/version/ID/TeamID/最低系统/Mach-O加载版本/所有架构、codesign/spctl/stapler、动态依赖；开发adhoc只可标开发，不用其证明FDA/正式更新。
7. macos-build CI只构建与产物验证，保护release job才用签名材料。真实最低系统和Intel验收另记，不把ARM交叉编译成功当Intel运行。

**未来脚本接口与示例命令：**

```bash
bash scripts/macos/build-universal.sh
bash scripts/macos/bundle.sh --output 'dist/Aether Explorer GPUI.app'
bash scripts/macos/sign.sh --app 'dist/Aether Explorer GPUI.app'
bash scripts/macos/notarize.sh --app 'dist/Aether Explorer GPUI.app' --profile AETHER_GPUI_NOTARY
bash scripts/macos/verify-bundle.sh --app 'dist/Aether Explorer GPUI.app' --release
bash scripts/macos/make-distribution.sh --app 'dist/Aether Explorer GPUI.app' --output dist/release
```

以上flags是要实现的自有脚本契约，不是声称macOS自带这些命令。notarize脚本内部使用`xcrun notarytool submit ... --keychain-profile ... --wait`，不在文档/命令输出放Apple凭据。

**验收输入 → 输出：** 两切片.app的`lipo -archs`含arm64/x86_64；签名identifier=newID且TeamIdentifier存在；Info.plist与Mach-O最低系统一致；`codesign --verify --deep --strict`成功、Gatekeeper accepted、stapler valid；删一份资源或改plist后verify失败；未提供identity/profile时清晰失败不发正式包。

**人工步骤：** ARM与Intel机器各从首个壳候选DMG拖入新安装名、Finder启动；macOS12验收窗口/菜单/基本UI与没有高版本API无条件调用。记录真实硬件与系统，Rosetta只算附加测试。应用名、图标、菜单、About版本与包一致；完整媒体/玻璃等产品功能由P04/P09及I05候选验收。

**失败处理：** 高版本依赖加载失败则修依赖/weak-link/availability或正式调整完整支持线（包括appcast）；不能仅把plist改成12。签名公证失败不上传feed，不用quarantine移除作为正式安装验收。

**完成证据：** 初始壳的toolchain/SDK、双架构与依赖检查、notarization Accepted/request ID、签名验证、两个硬件与最低系统启动记录、生成资产清单；交付脚本后本卡关闭，P11/I05用同一脚本生成并验收其各自完整候选。

## P11 · 独立 Sparkle 更新链与候选 N→N+1

**前置：** P05、P07、P10完成；真实独立发布目标/HTTPS feed配置在候选发布前提供。P11嵌入framework与controller后直接消费P10脚本生成自己的N/N+1，不重新打开P10完成状态。

**精确目标文件：** `crates/aether-platform-macos/src/updater.rs`；`native/updater_bridge.{h,m}` 与 `build.rs`（在同一平台crate）；`packaging/macos/release.toml`、`Info.plist.in`；`scripts/macos/{fetch-sparkle.sh,generate-appcast.sh,verify-appcast.sh,publish-candidate.sh}`；`crates/aether-gpui/tests/p11_update_routing.rs`；U13 owns `settings/about_update.rs`。

**小步：**

1. 从官方Sparkle2.9.6 release获取framework/tool distribution；固定release/source URL与许可，在受控缓存使用，不能下载“latest”后无记录。fetch脚本验证供方分发的签名/完整性材料（若有）和预期包结构，禁止执行远程脚本拼接。
2. 阅读固定header，桥接`SPUStandardUpdaterController initWithStartingUpdater:updaterDelegate:userDriverDelegate:`与`checkForUpdates:`；main-thread持有controller和weak引用所需delegate强引用，生命周期等于app。若无feed先不start，显示未配置。
3. 实现`references/api-contracts.md`固定的UpdatePlatform及UpdateStatus，不另加枚举；同一controller处理菜单/设置更新入口，canCheckForUpdates禁用重复检查。优先使用Sparkle标准更新UI；应用页展示实际已取得状态，不另造假download进度。安装重启复用P05退出协调器，利用固定header的`shouldPostponeRelaunchForUpdate:untilInvokingBlock:`和通用quit guard等待活跃任务终态；不覆盖GPUI整个NSApplication delegate。
4. 为新产品单独`generate_keys`一次，公钥SUPublicEDKey进入模板；私钥通过Keychain或CI受控secret由官方工具读取，不打印、不硬编码、不复用Tauri signing key。
5. 校验四个配置变量：`AETHER_GPUI_FEED_URL`、`AETHER_GPUI_RELEASE_BASE_URL`、`AETHER_GPUI_CANDIDATE_FEED_URL`、`AETHER_GPUI_SPARKLE_PUBLIC_KEY`。正式地址必须HTTPS且属于新产品；空/示例域/旧latest.json一律拒绝release。
6. 默认自动检查false、自动安装false；用户开关映射updater属性并由Sparkle UserDefaults保留，不能每次启动重置。启用归档先验签与2.9.6 signed feed策略，使用同版本generate_appcast签feed/release notes。
7. 从P10最终归档生成appcast：version/build、minimumSystemVersion=12.0.0、URL、length、edSignature均来自真实输入。先官方工具`--help`确认flag，封装后固定脚本；不能复制其他版本签名。先生成本地可审查产物，再发布独立candidate feed。
8. 用GPUI候选N和N+1做真实安装升级；验证成功后才允许正式feed推广。安装异常由Sparkle处理，应用不写自制覆盖安装器。

**未来命令：**

```bash
bash scripts/macos/fetch-sparkle.sh --version 2.9.6
cargo test --locked -p aether-gpui --test p11_update_routing
bash scripts/macos/generate-appcast.sh --channel candidate --archives dist/release --output dist/candidate-feed
bash scripts/macos/verify-appcast.sh --feed dist/candidate-feed/appcast.xml --archives dist/release
```

首次生成EdDSA密钥由实施者在专用签名环境运行**下载发行包内**的`bin/generate_keys`；官方`bin/generate_appcast <归档目录>`与`bin/sign_update <归档>`为已证文档接口。自有publish-candidate脚本必须读取实际配置的发布目标；无真实目标时只产本地候选，不虚构远程成功。

**验收输入 → 输出：** 未配置→“尚未配置更新源”；检查中重复点击→一个update cycle；相同/更低CFBundleVersion→不安装；N→N+1显示正确版本并安装重启；活跃文件任务→安装重启延迟至任务完成或用户明确取消任务并收到终态；篡改归档/错EdDSA/错签feed→拒绝；网络中断/用户取消→当前app可继续启动，DB/secret引用未改。

**人工步骤：** 专用用户从浏览器下载独立更新测试壳N的DMG→安装新应用→保存虚构key/测试设置；切到独立candidate feed检查N+1、阅读说明、下载、确认安装，重启看build变化、签名、测试设置和Keychain。再跑取消/断网/篡改测试，截取成功和失败状态。I01接线到完整产品，I05用完整产品候选重做实际更新与FDA/媒体/窗口验证；旧产品feed与安装不参与。

**失败处理：** 错签/错误长度/URL/最低系统先修产物生成，不关验签、不手写manifest。签名secret或发布目标未提供时阻塞正式签名/上传步骤，继续本地controller与appcast生成检查；证据说明owner与恢复条件。

**完成证据：** Sparkle固定来源/header、最终归档与feed匹配检查、两份签名公证测试壳标识、独立N→N+1实际结果、反例拒绝、测试settings/secret行为、实际feed配置来源。此证据证明平台更新链；完整产品接线与正式候选FDA/更新验收归I01/I05，不能用测试壳结果替代。

## P12 · 诊断导出与 CI 门禁接口

**前置：** S06、P01、C11完成。此卡提供真实诊断服务、日志与证据schema给U13和最终集成卡；不等待所有平台或UI完成，不自行宣告完整产品候选通过。

**精确目标文件：** `crates/aether-platform-macos/src/diagnostics.rs`；`crates/aether-gpui/src/services/diagnostics_controller.rs`；`crates/aether-platform-macos/tests/p12_diagnostics.rs`；`crates/aether-gpui/examples/platform_diagnostics.rs`；`scripts/macos/{collect-release-evidence.sh,verify-release-evidence.sh}`；`packaging/macos/release-evidence.schema.json`；`.github/workflows/ci.yml`。I05/I06 owns最后的 `docs/evidence/platform-manual-cases.csv`、`release-candidate.json` 与正式release工作流整合。

**小步：**

1. 日志结构化：build/OS/arch、component/error code、task/session匿名ID和必要时间；secret、API key、Authorization、AI正文、完整目录列表不写。新日志目录与文件按0700/0600创建，轮转上限与保留数固定。
2. 导出诊断包含bundle path/ID/version/TeamID、SDK构建信息、已安装依赖版本、watch/preview/permission状态。未初始化子系统返回明确Unknown/NotConfigured和原因，不能返回空成功或“全部正常”。普通路径默认脱敏；明确的release evidence模式保存准确app path用于身份匹配。
3. 服务接用户选择的导出目标，使用C11快照得到脱敏设置与路径；没有UI时示例可选择目标并调用相同controller。文件包含权限观察但不读取TCC数据库内容；诊断不主动触发FDA探测或secret读取。
4. 完善S06的ci：实际已有fmt/clippy/core/本卡测试，固定actions commit和Rust，默认contents read；真实Keychain/TCC/VoiceOver另由对应卡验收，不用mock宣称它们通过。后续测试由卡owner加入同一CI入口。
5. 定义release evidence schema：app path/ID/version/build/TeamID、OS/arch、bundle验证、FDA、更新测试、人工case引用及pending/pass/fail状态；未取得证据必须是pending/unknown，不能用占位成功。collector只采实际可得字段，validator区分结构合法与最终可发版两个模式。
6. 用合成证据夹具测试schema、身份匹配与状态门禁：结构检查允许有明确pending，`--require-complete`拒绝缺签名/缺公证/缺架构/缺运行证据/不同build数据。这种检查只验证规则，不当作真实发布证据。
7. 给I05/I06交付schema/collector/validator及manual CSV字段规范：case_id/environment/steps/expected/actual/status/evidence/owner。最终卡消费P02–P11/U14真实证据完成安装候选、完整归档与release流程；P12不再重复拥有这一状态机。

**未来命令：**

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p aether-platform-macos --test p12_diagnostics
cargo run --locked -p aether-gpui --example platform_diagnostics
```

合成JSON显式标记synthetic，只用于测试；release collector产生的数据标记observed，正式验收模式拒绝synthetic。`collect-release-evidence.sh --app <实际安装路径> --output <证据文件>`的实际最终候选调用归I05/I06。只有环境适合才运行native集成，不能任意运行不存在的未来测试名。

**验收输入 → 输出：** 模拟错误含虚构secret/用户路径→导出不含secret明文且普通路径脱敏；过大日志→轮转且当前文件可续写；未启动watcher→Unknown而非Healthy；evidence改build/path/ID→匹配检查失败；缺公证→结构可表示pending但require-complete失败；synthetic文件不能成为正式发布通过证据。

**人工步骤：** 用诊断示例导出JSON并打开，确认实际OS/架构与本机一致、未配置子系统状态清楚、无虚构secret、日志目录权限正确；将同一controller交U13，用户设置页接入和最终安装包导出由U13/I05实测。

**失败处理：** 日志泄露先修redaction并清理本次测试产物，不关闭全部诊断。CI失败定位到实际规则或代码，不通过跳过所有平台测试解决。schema无法表达当前真实未知状态时补状态，而不是填假成功。

**完成证据：** 诊断服务真实导出、日志权限/轮转/redaction测试、schema正反例、CI调用结果以及向U13/I05/I06的明确接口交付。完整平台手势、双架构最终安装、FDA、自动更新与最终人工CSV归对应P卡和I05/I06，本卡done不宣称那些任务已完成。
