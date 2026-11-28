# 06 · macOS 系统集成与独立发布

目标是在独立的 `aether-explorer-gpui` 工程交付可日常使用的 macOS 文件工作台。旧工程只提供行为与缺陷参考。新应用名为 **Aether Explorer GPUI**，bundle ID 为 **`com.aether.explorer.gpui`**；新数据目录、Keychain service、安装包、自动更新 feed 和签名配置全部独立。

本章是实施规范，本轮没有创建新应用、编译、安装依赖或发布。文中的 `crates/`、`packaging/`、`scripts/`、`.github/` 均指**未来新仓库**。待创建脚本不属于现有旧仓库；不要在旧仓库执行它们。逐卡步骤见 [P01–P12](tasks/04-platform-release.md)，固定版本来源见 [平台证据](references/platform-evidence.md)。

## 1. 选定方案和必须补的缺口

采用 `gpui-kit 0.11.0 + gpui-kit-material 0.3.0 + gpui-fast 0.1.19` 的统一依赖图。Material 默认 Fast 是本手册主路径。不要同时放入 pre/Fast 两套运行时；Fast 的平台子包版本也由已提交 lockfile 固定。

源码核对已经确认 Fast macOS 的四个实际边界：

1. `start_external_drag` 接收真实文件路径，外部应用只发布 Copy。应用内 source mask 允许 Move，但跨窗口和修饰键并没有自动成为文件管理器的完整移动协议。
2. 文件剪贴板读取存在，`ExternalPaths` 写入是空分支。必须补系统 `NSPasteboard` 文件 URL 写入，否则 Finder 无法粘贴应用复制的文件。
3. `NativeView::new` 能承载 macOS `NSView`；GPUI 管布局与生命周期，应用拥有 PDF、视频和 Quick Look 内容。其他平台不能照搬这个实现。
4. AccessKit 和系统菜单/dialog 桥存在；具体网格行、菜单 enabled 状态、焦点、IME 和 VoiceOver 仍由应用实现并验收。

首版选择 macOS 原生媒体、AppKit 文件互操作和 Sparkle 2 原生更新，减少自行维护渲染器、系统权限绕行和更新安装器的工作。系统缺口封装在平台 crate 的窄模块中，不能把整个文件工作台重新塞进 WebView。

## 2. 模块责任和线程规则

遵守 [03 契约](03-contracts.md)。只有三个 crate：`aether-core`、依赖 core 的 `aether-platform-macos`、装配两者的 `aether-gpui`。

| 未来新仓库路径 | 拥有的责任 | 禁止放入的责任 |
|---|---|---|
| `crates/aether-core/src/platform.rs` | ClipboardSnapshot、TransferIntent、WatchEvent、PreviewRequest/Metadata、TrashService、AtomicFs | NSView、GPUI Entity、AppKit retain 指针 |
| `crates/aether-core/src/secrets.rs` | SecretId / SecretStore / SecretError | Keychain UI 或 plaintext Serialize |
| `crates/aether-platform-macos/src/atomic_fs.rs` | 目录 fd 锚定、openat no-follow、独占创建、原子 no-replace rename | 传输事务、覆盖策略、EXDEV 删除源策略 |
| `.../src/clipboard.rs`、`drag.rs` | 文件 URL、changeCount、原生拖动/拖入边界 | 文件复制线程、drag end 自行删除源 |
| `.../src/preview/` | QLPreviewPanel、PDFView、AVPlayerView、可选 WKWebView、原生 handle 生命周期 | 全局文件选择、目录扫描、历史事务 |
| `.../src/workspace.rs`、`dialogs.rs`、`terminal.rs`、`trash.rs` | 打开、reveal、Open With、panel、终端、TrashService | UI 选择模型或权限绕过 |
| `.../src/permissions.rs`、`keychain.rs`、`watcher.rs` | TCC 观察与恢复信息、SecretStore、FSEvents 失效通知 | DB schema、UI 权限文案、每窗口独立 watcher |
| `.../src/glass.rs`、`status_item.rs`、`updater.rs` | 原生材质、菜单栏图标、Sparkle 持有者 | Material token、副本业务、UI主题全局状态 |
| `crates/aether-gpui/src/platform/native_host.rs` | 唯一 unsafe NSView → GPUI NativeView 附着点 | 媒体解码和文件系统访问 |
| `.../src/services/drag_coordinator.rs`、`watch_controller.rs` | 请求去重、generation、订阅与 UI 分发 | 执行传输的第二 owner |
| `.../src/actions/`、`workspace/` | AppAction、焦点路由、WindowRegistry、窗口关闭策略 | 第二套剪贴板/凭据/持久化源 |

原生窗口、NSView、剪贴板、菜单、panel、Sparkle、NSStatusItem 在主线程创建/调用/销毁。平台对象可以是非 Send；不要用 `unsafe impl Send/Sync` 让编译器闭嘴。后台 runtime 处理目录/metadata/图像缩略图/阻塞网络/SQLite/文件任务，回主线程只送值与 generation，不送 NSView。图片结果到达时检查选择和窗口仍存活。

AtomicFs 先由 C01 定义签名，再由 P01 实现，C04/C05/C07 才消费。目录句柄采用关联类型、叶名 `&OsStr`；`open_root` 接受用户选择的正常 symlink 目录并锚定解析结果，之后归档子链 `open_child_no_follow` 拒绝 symlink。`rename_no_replace` 使用 macOS exclusive rename 原语；`exists + std::fs::rename` 不能作为原子不覆盖承诺。事务清理与是否保留源依然归核心。

## 3. 身份、数据、权限各有明确来源

| 项目 | 固定值 / 规则 |
|---|---|
| App display / bundle 文件名 | `Aether Explorer GPUI` / `Aether Explorer GPUI.app` |
| Bundle / code-signing identifier | `com.aether.explorer.gpui` |
| 可执行文件 | `aether-gpui` |
| 数据库 | `~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3` |
| 缓存 | `~/Library/Caches/com.aether.explorer.gpui/` |
| 日志 | `~/Library/Logs/Aether Explorer GPUI/` |
| Keychain service | `com.aether.explorer.gpui` |
| Keychain account | `remote:<ConnectionId>:<kind>:<revision>`、`ai:<ProviderId>:api-key:<revision>`；具体编码只由 C08 的 SecretId 产生，支持先写新 secret 再提交 DB 引用 |
| 默认安装位置 | `/Applications/Aether Explorer GPUI.app` |
| 版本 | 新仓库 `[workspace.package].version` 单源；打包生成 CFBundleShortVersionString；CFBundleVersion 使用单调递增 build number |
| 更新 | 独立 HTTPS appcast、独立 EdDSA key；不读取旧 latest.json |

本机文件读写保持 non-sandbox + 用户授权 FDA 模型；不添加 `files.user-selected`、`bookmarks.app-scope` 一类沙盒目录 entitlement。Native open/save panel 只是用户选路径的 UI，不是核心复制、移动或写入的权限代理。

`Info.plist` 放桌面、文稿、下载用途文案；若实施阶段确需网络卷/可移动卷用途键，按实际 SDK 与调用补全并测试。用途文案不是授权 API。不存在通用“自动授予/注册 FDA”公开 API，不承诺使用同一 Team ID 就绝不再询问。

FDA 状态是三态观察结果 Granted/Denied/Unknown，保留探针细节用于诊断。默认只用既有 TCC 路径探针，不读取 Mail、Safari、Messages、Photos 或用户目录内容来猜授权。按需进入权限流程；不要在设置页面挂载时重扫受保护目录。进入系统设置由用户动作触发。授权后用户返回并主动重试时先强制探针；只有 Granted 才重试捕获的原操作一次，失败转普通错误，不循环弹框。

新应用必须独立获得 FDA。验收使用有稳定签名、固定安装路径的候选 `.app`，记录 bundle ID、version、TeamIdentifier、路径、OS、probe、操作结果。Terminal 启动的裸二进制可能继承不同 TCC 上下文，不能拿来证明 Finder 启动的安装包权限。

Keychain 错误必须区分“不存在”“用户拒绝/锁定”“系统失败”；失败不回落明文。保存凭据失败时保留用户当前输入和重试机会，配置页不能显示“已保存”。新进程只操作新 service，不主动读取旧 service。核心 DB 只保存 SecretId。

## 4. 剪贴板、Finder 与拖动

### 4.1 文件复制和 Cut 生命周期

文件 clipboard 由 `NSPasteboard.generalPasteboard` 写文件 URL 对象；不要用换行字符串或 GPUI 的空 ExternalPaths writer 代替。文本编辑器聚焦时走标准文本剪贴板，文件区聚焦才走文件 clipboard。读剪贴板优先现代 file URL，兼容 legacy filenames；非文件 URL 不转成本地路径。

`ClipboardSnapshot` 是一次读取，包含 `Vec<PathBuf>`、Copy/Cut、change_count、可选 internal_token。内部 Cut token 在本进程保存 source identities；私有 pasteboard type 可携带不透明 token，但不能单凭外部可伪造 metadata 授权移动。外部 changeCount 变化立即使 Cut 失效。

粘贴时捕获目标目录和 snapshot，校验 changeCount、source identities，再提交**一份**核心传输请求。提交后变化不改变已授权任务。只有 item outcome 为 `Moved` 才消费对应 Cut；失败/取消项保留可重试状态，`CopiedCrossDevice` 明示“已复制，源保留”，不消费为移动完成。部分完成后只有 changeCount 仍属于该 snapshot 才能重写剩余文件项；若用户已复制别的内容，不能清除或覆盖新剪贴板。Finder 看到的是 Copy 文件 URL；应用不承诺 Finder 理解内部 Cmd+X。

### 4.2 三种拖动不混淆

| 路径 | 提交方式 | 完成事实 |
|---|---|---|
| 同窗口/跨标签 | UI 捕获来源、目标和 TransferIntent，DragCoordinator 发核心任务 | 核心 item outcome |
| 同进程跨窗口 | 共享 DragSessionId/路径字节/source identities；目标确认后只产生一个 task | 核心 item outcome；source window 只观察 |
| 应用拖到 Finder | `start_external_drag(Files)`，外部 Copy | 只记录原生会话结束；不假造应用内传输进度、不删源 |
| Finder/其他应用拖入 | 原生 file URL/paths 解码后发核心 Copy | 核心 item outcome；来源未知时不推断Cut |

同一次手势不能同时从 GPUI drop、native Submit、drag end 三处各建任务。DragCoordinator 用 session ID + claimed/submitted 状态去重；Drop 命中非目录、空集合、Remote 只读项、失效路径时返回拒绝原因。保留跨窗口 `copy/move/ask` 偏好：初始 Copy，Option 强制 Copy，Shift 强制 Move，Cmd 在明确 copy/move 默认上翻转；ask 要求落点选择，取消不提交，不以超时静默选 Move。明确移动通过内部 TransferIntent（Cut）。光标与执行含义必须一致；Fast 上游光标不足时补平台窄桥，不能显示复制却执行移动。

Fast 拖入的 legacy 解码和跨窗口来源判断是 P03 必测缺口。优先补一个平台原生入口，必要时对锁定 Fast 做最小可追踪补丁；不要同时保留竞争接收器。只在 hover 可放置且持续约 600 ms 后把目标窗口置前，离开则取消，避免当前旧逻辑每个 drag move 抢焦点。

## 5. Quick Look、PDF、视频和缩略图

推荐内容承载：

| 内容 | 实现 | 退出/取消责任 |
|---|---|---|
| 空格系统快速预览 | `QLPreviewPanel` dataSource/delegate，由选中集合驱动 | Escape/关闭归还焦点；选择变化更新当前项；owner window 关闭则结束 |
| 应用内 PDF | `PDFKit.PDFView` 嵌入 NativeView | 关闭清空 document、释放 observer 与 native handle |
| 应用内音视频 | `AVPlayer` + `AVPlayerView` | 切换/关闭暂停并移除 time observer/资源，后台不继续播放 |
| 图片与文件缩略图 | 图片解码器/QLThumbnailGenerator 输出缓存图像，GPUI 显示 | 限并发、按像素尺寸缓存、generation 丢弃陈旧结果 |
| 文本/结构化内容 | 核心限量读取 + GPUI 文本/语法高亮 | 敏感预览策略保持；大文件截断与编码失败可见 |
| 必须使用 WebKit 的特殊预览 | `WKWebView` 专用内容容器；首版优先以上原生组件 | 不携带文件操作IPC；关闭脚本桥、限制导航和新窗口；按所选文档限制本地读取范围 |

不要只因为有 NativeView 就把 PDF/视频留为“打开外部程序”；本章承诺的应用内预览必须完成。也不要因为要预览一段 HTML 就把完整文件管理界面迁入 WKWebView。远程只读资源没有本地文件时先按核心既有能力处理，不将远程 URL 直接当本地 file URL。

`PreviewRequest` 携带 entry/identity、像素尺寸和 generation；每次选择变化取消旧请求。原生 PreviewHandle 只在主线程存活；创建窗口后通过 `native_host.rs` 一处 unsafe 附着。GPUI 和平台同时调整 frame/superview 会冲突，必须让 GPUI owns layout。测试 popover/菜单/遮罩覆盖原生 view 时是否真正截获鼠标，及滚动、Retina、拖动、缩放、全屏和焦点恢复。

## 6. 菜单、快捷键、多窗口、系统动作

系统菜单、工具栏、上下文菜单、快捷键统一调用 typed AppAction。基础菜单保留 App/About/Settings/Services/Hide/Quit、File/New Window/Close、Edit/Undo/Redo/Cut/Copy/Paste/Select All、View/三视图/隐藏文件/简介、Window/Minimize/Zoom/Bring All Front、Help/Check Updates。

保留 Cmd+N/R/,/Q、Cmd+1/2/3、Cmd+Shift+.、Cmd+I、Cmd+C/X/V/A、空格。`enableMultiWindow=false` 的初始模式下 Cmd+N/菜单新增标签，启用后新增独立窗口；工具栏明确“新建独立窗口”的 forceStandalone 动作始终独立建窗，与旧 App.tsx 的实际语义一致。文本输入焦点下 Cmd+Z 是文本 undo，文件区才路由核心可逆 effect；IME composing 下 Enter/Escape 不能误触提交/导航。菜单 enabled 和 action handler 同读 capabilities，不能只把菜单画灰而快捷键仍执行。

WindowRegistry 存窗口 ID、当前 Location、最后活跃窗口和关闭状态；每窗独立 tabs/selection，所有窗口共享 AppServices/Store/transfer。点击 Dock 图标在无窗口时创建新窗；菜单栏图标左击显示窗口，菜单保留“显示窗口/新建窗口/刷新/检查更新/退出”。自定义 Dock 菜单仍属规划能力。关闭最后一窗口不自动丢弃后台传输；Cmd+Q 有任务时显示等待完成/取消任务后退出/取消退出，收到核心确认后再终止。没有活跃任务则正常退出。

| 系统动作 | 新实现路径 | 行为要求 |
|---|---|---|
| Finder reveal | NSWorkspace 选中文件 URL | 保留路径原始字节，多选可一起 reveal |
| 默认打开 / 指定应用 | NSWorkspace file URLs / application URL 与配置 | 区分“发送成功”和目标应用最终处理；错误反馈 |
| Open With 列表/默认应用 | NSWorkspace + UTType；必要的 LaunchServices API 仅在平台模块 | 按 bundle ID 去重；改变默认打开应用需用户显式选择并验证该系统支持 |
| Open/Save/选应用 | GPUI 已有 NSOpenPanel/NSSavePanel；过滤 `.app` 需要平台 panel wrapper | 取消为 None，不弹失败；不改变 FDA |
| 移入废纸篓 | TrashService；可用 `trash` crate 或 NSFileManager API | 无法使用废纸篓时拒绝，不隐式永久删除；无可靠恢复标识不编造Undo |
| 普通打开终端 | 已知终端 executable/CLI + `Command` 分离 argv 或 NSWorkspace | 目标 cwd 是捕获的本地目录；路径不拼入 shell 代码 |
| 终端自动执行 | 独立可选功能：结构化 command plan + 显式确认 | 不沿用旧元字符黑名单；路径/参数来自数据，原始 shell 是高级模式 |

Terminal/iTerm 若必须由 Apple Events 自动执行，单独设计可选 automation 开关、用途文案、hardened runtime 的相应 entitlement 和拒绝后的恢复 UI；普通打开终端、文件操作不依赖它。能使用终端官方 CLI 的程序优先结构化 argv。临时脚本仅在已确认高级命令所必需时使用：独占随机私有目录、0600 内容、执行前按需要设 0700、持有到终端消费完成后清理；不要重用 PID 可猜文件或用户可替换的全局路径。

## 7. 文件监听、玻璃和可访问性

文件监听使用 `notify 8.2.0` 的 macOS FSEvents 路线，由依赖章节固定实际解析版本。每个 canonical directory root 共享一个订阅源，窗口只保有 subscription；最后订阅者释放则 unwatch。100–250 ms 合并突发事件，后台重新扫描并带 generation 回传。Rename/remove/overflow/失效根目录/卷卸载发 RescanRequired 或结构化错误；事件不能直接变成“文件一定存在/已删除”的真相。

挂载卷或网络卷无法可靠监听时显示监听受限并保留手动刷新；自动降频重扫必须有明确策略和可取消生命周期，不能静默恢复为每 2.5 秒对所有目录全量签名轮询。传输完成可立即使目标目录失效，watcher 后来的同批事件合并掉。

Liquid Glass 是 macOS 26 可选材质：`NSGlassEffectView` 运行期 availability 检查，旧系统保持正常 Material surface。`requested/supported/applied/reason` 四字段保留；只有 native apply 成功才保存启用状态，应用窗口创建/主题变化重新同步。Reduced Transparency/Reduce Motion、可读性、resize、全屏和关闭须验收。不能用 CSS blur 或普通透明背景把 `applied` 置 true；不要把整个滚动文件列表都盖成高成本玻璃层。

VoiceOver 的最低验收是：可发现侧栏、标签栏、文件列表/网格/Miller 列、选择状态、排序、路径栏、任务状态、对话框与确认按钮；每个稳定条目有 ID、role、name、selected/focus 状态，虚拟化不复用错误身份。NativeView 与 GPUI 的 accessibility hierarchy 和焦点可来回切换。Material 组件库现有 AT 覆盖不能替代应用验收。

## 8. 构建、最低系统与发布包

产品候选最低系统为 **macOS 12.0**，ARM64 与 Intel x86_64 都是发布目标。Fast 上游 `v0.1.19` 配置是 `10.15.7`，此前 pre 的 `12.0` 不能用来推导 Fast 最低系统；两个值都不能代替本应用依赖和安装包实测。SDK 是编译可用 API 集合，deployment target 是运行最低声明；用 macOS 26 SDK 编译不代表只能运行 26，也不代表所有 26 API 可在 12 无条件调用。

P10 创建 `packaging/macos/Info.plist.in`、`Entitlements.plist`、`release.toml`、`scripts/macos/build-universal.sh`、`bundle.sh`、`sign.sh`、`notarize.sh`、`verify-bundle.sh`。脚本必须：

1. 读取唯一版本/build number/最低系统与新身份，校验 `Cargo.lock` 和工具链；显式选 Xcode/SDK，记录 `xcodebuild -version`、`xcrun --sdk macosx --show-sdk-version`、`rustc -Vv`。
2. 分别构建 `aarch64-apple-darwin`、`x86_64-apple-darwin`，检查本地 C/SSH/OpenSSL 依赖的架构。继续采用受控 vendored-openssl，避免链接构建机 Homebrew 单架构库。
3. `lipo` 合并两个已完成架构，装入 `.app/Contents/MacOS/aether-gpui`；拷贝资源、icns、Sparkle framework、许可证，设置 `@executable_path/../Frameworks` rpath。逐一检查所有嵌套二进制架构与依赖。
4. 验证有效 Info.plist、`LSMinimumSystemVersion=12.0`、Mach-O `LC_BUILD_VERSION`/最低加载版本；任何依赖要求更高 OS 时先修依赖或正式调整整条支持线，不能仅降低 plist 字符串。
5. 按最内层 helper/XPC→framework→app 顺序用 Developer ID Application + hardened runtime 签名。仅把经实际需要证明的 entitlement 加到需要的 target，不使用 `codesign --deep` 作为构建签名策略。
6. 生成公证提交 ZIP，使用预配置 notarytool profile 提交并检查 Accepted；staple `.app` 后再生成用户 DMG/最终更新归档。签名、公证、staple 之后不得再修改 app 内容；DMG 若另提交公证，亦验证自身 ticket。
7. `codesign --verify --deep --strict`、`spctl --assess --type execute`、`stapler validate` 是验证命令；保存脱敏结果。此处的 `--deep` 用于验证，不是弥补错误签名顺序。

ARM 构建通过不证明 Intel 工作；Rosetta 可做额外 smoke，Intel 实机和最低支持系统仍需实际候选验证。CI 构建 runner 的系统版本也不是产品最低系统测试。

## 9. Sparkle 更新、独立 feed 与安装验收

建议固定候选 Sparkle **2.9.6**，按 [原始证据](references/platform-evidence.md#3-sparkle-是新的原生集成不是-gpui-内建-updater) 完成 P11。优先标准 `SPUStandardUpdaterController` 更新 UI；应用设置和系统菜单共用同一控制器，对外只实现 [UpdatePlatform固定契约](references/api-contracts.md) 的status/check/install_available和已定UpdateStatus，不另建竞争状态枚举。不要另造下载 `.app`、覆盖运行中 bundle、自己搬文件再 kill/relaunch 的安装器。

`updater.rs` 主线程持有控制器；`packaging/macos/release.toml` 记录精确 Sparkle release/source、发布目标、最低系统、version/build number。安装重启接入同一个退出协调器：活跃传输/未提交草稿先等待或由用户选择取消，收到终态再继续；不能让更新直接终止文件任务。固定版本 `SPUUpdaterDelegate` 提供 `shouldPostponeRelaunchForUpdate:untilInvokingBlock:`，其调用条件不能覆盖所有退出场景，因此通用 quit guard 仍必须生效；不要替换 GPUI 的整个 NSApplication delegate。分清三项：

- **Developer ID**：应用和嵌套 framework/helper 的代码签名，决定发布身份，配合 Apple 公证与 Gatekeeper。
- **Sparkle EdDSA**：用独立私钥签最终更新归档；`SUPublicEDKey` 嵌入新 app。不能复用 Tauri minisign 文件或其 latest.json。
- **HTTPS feed/asset**：新产品版本发现与下载地址；公开端点只放公钥、feed 和最终签名归档，私钥只经 Keychain/CI secrets 正常机制使用。

必填配置：`AETHER_GPUI_FEED_URL`、`AETHER_GPUI_RELEASE_BASE_URL`、`AETHER_GPUI_CANDIDATE_FEED_URL`、`AETHER_GPUI_SPARKLE_PUBLIC_KEY`；正式上传还需真实发布目标和对应凭证。地址尚未确定时实施者先完成本地独立候选 feed 与可审查产物，正式 release 校验拒绝空地址、示例域名或旧 endpoint。

`SUEnableAutomaticChecks=false` 作为首次安装默认值，设置页允许用户开启；`SUAutomaticallyUpdate=false`，用户确认安装。此默认只写 Info.plist 初始值，不在每次启动用 runtime API 覆盖用户选择。启用 `SUVerifyUpdateBeforeExtraction`；选定 2.9.6 后使用同版本工具签 feed/说明并启用 `SURequireSignedFeed`，不能把未经签名的动态 appcast 接到已要求签名的客户端。

新 `generate-appcast.sh` 包装官方 `generate_appcast`，从**最终已签名公证**归档生成条目，检查 enclosure URL、length、edSignature、CFBundleVersion、最低系统 `12.0.0`、架构、版本号；不得手填旧签名。官方工具每个 flag 先读同版本 `--help` 后写固定脚本。先上传不可变 versioned assets 和候选 feed，下载回来由真实安装客户端验证后，才由发布流程原子切换正式 feed。公开发布是实施阶段单独明确的发布动作，本轮没有执行。

最终I05安装验收至少两份 **GPUI 新应用** 候选 N→N+1：从浏览器下载 N、Finder 挂载 DMG、拖到 `/Applications`、首次启动、用户授 FDA/保存虚构 Keychain secret、创建新应用 settings/收藏，再从候选 feed 安装 N+1。确认新 version/build、签名、数据可读、Keychain 可读、FDA 行为、菜单和 Quick Look；旧产品继续按原安装独立运行。还须错签名/篡改包/网络中断/取消下载/同版本不更新、传输期间延迟安装测试，失败时当前 GPUI app 可继续运行，不修改其配置为“已更新”。P11先用独立测试壳证明更新链，再由I01/I05完成完整产品接线与安装证明。

## 10. 诊断和 CI 的完成证据

诊断导出仅包含新产品版本、build、OS/arch、签名身份摘要、app path、依赖版本、feature flags、匿名化任务状态、watcher/preview/updater 错误类别、权限探针和用户主动附加的场景。普通诊断默认路径做隐私处理；独立的发布候选证据模式明确保存准确 app 安装路径用于身份匹配，不能拿脱敏路径参与比较。凭据、AI正文、完整文件列表不入日志。日志有上限/轮转，文件0600、目录0700（按当前 umask/实际创建验证）；导出位置由用户选择。生产候选诊断入口保留，不能为关闭 WebView DevTools 顺手删掉 FDA 发布取证能力。

新 CI 分三层：PR 的纯核心/契约/格式静态检查；macOS 的真实平台构建与 bundle 验证；人工候选的拖放、TCC、Keychain、VoiceOver、媒体、两架构和 N→N+1 安装测试。人工 FDA 不变成自动化 secret，也不以 CI 全绿替代。

CI 默认 `contents: read`；发布上传 job 才授最小写权限，签名 secret 仅在受保护 release 环境。固定 action commit 和工具链/lockfile；构建与上传分开，资产齐备后再发布 feed。保留 release evidence manifest，字段关联同一 app version/build 与安装候选，避免截图来自另一构建。

Linux/Windows 目前只记录边界：核心 DTO、路径模型和纯测试尽量可移植；`aether-platform-macos` 用 cfg 明确平台，仅 macOS UI/安装/更新列为本轮目标。NativeView、AppKit、TCC、Keychain、Sparkle、NSGlassEffectView 没有自动的跨平台替代承诺；不要生成假装成功的空实现来通过其他系统编译。

平台卡按单一依赖图完成：P10交初始签名壳及可复用脚本，P11交真正更新集成，P12交诊断服务和CI检查接口。最后由I05/I06消费所有C/U/P证据验收完整安装候选：文件剪贴板可互通，拖动一次只建一个任务，应用内媒体与焦点正确，权限和密钥按真实安装包工作，两架构可运行，签名公证与新应用自己的更新链完整。源文件存在、API 能查到、UI 显示成功或 bundle 能打开都不能独立满足这些条件。
