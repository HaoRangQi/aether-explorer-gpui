# macOS 平台证据与实施边界

核对日期：2026-11-26。这里记录静态源码与官方文档依据；本轮未构建 GPUI 应用、安装依赖或运行平台功能。运行验收归 [P01–P12](../tasks/04-platform-release.md)。

## 1. 主依赖使用 Fast，证据必须跟随其版本

主路径为 `gpui-kit = 0.11.0`、`gpui-kit-material = 0.3.0`、`gpui-fast = 0.1.19`。Material 的发布 manifest 默认启用 `gpui-fast`，并把直接 Fast 依赖固定为 `=0.1.19`。Fast 各平台包之间部分使用 `^0.1.19`；新项目必须提交完整 `Cargo.lock`、检查实际解析图，不能仅固定顶层版本后假定全部子包一致。

本轮从 crates.io 下载发布源包，仅展开源码，不运行 Cargo：

- [gpui-fast 0.1.19 发布包](https://crates.io/api/v1/crates/gpui-fast/0.1.19/download)。
- [gpui-fast-macos 0.1.19 发布包](https://crates.io/api/v1/crates/gpui-fast-macos/0.1.19/download)。
- [gpui-fast-platform 0.1.19 发布包](https://crates.io/api/v1/crates/gpui-fast-platform/0.1.19/download)。
- Fast 仓库 `v0.1.19` tag 在核对时指向 `fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a`，由 `git ls-remote --tags` 取得。发布包实现结论以下列 docs.rs 固定版本源为准；仓库配置另用固定 commit 链接。
- 本地取证缓存：`/tmp/gpui-fast-0119-platform/`。临时目录可消失，实施者应按公开固定版本源重新读取，不能把缓存存在作为构建前提。

### F1：外部文件拖动不是完整 Finder 操作协议

[gpui-fast-macos/src/window.rs](https://docs.rs/crate/gpui-fast-macos/0.1.19/source/src/window.rs)：

| 源码锚点 | 已知行为 | 对应用的要求 |
|---|---|---|
| `can_start_external_drag`，约 2415 行 | macOS 返回 true | 仍要检查实际启动结果 |
| `start_external_drag`，约 2419 行 | payload 只有 `ExternalDragPayload::Files`；空路径或未保留鼠标按下事件返回 false | 必须从真实拖动手势进入，不能把按钮点击模拟成已完成拖出 |
| 同函数，约 2460 行 | 通过文件系统字节构造 `NSURL`，拖出不必损坏非 UTF-8 路径 | 应用传 `PathBuf`，不能先 `to_string_lossy` 再操作 |
| `dragging_session_source_operation_mask`，约 4001 行 | 外部应用仅 `Copy`；应用内允许 `Copy \| Move` | Finder 拖出首版明确复制；不得在 drag end 自行删源 |
| `dragging_entered` / `dragging_updated`，约 3920 行 | 根据来源是否同一个 native view 返回 Move/Copy；不是完整修饰键或跨窗口语义 | 跨窗口移动、Option 操作、一次提交由应用协调并实测 |
| `external_paths_from_event`，约 3973 行 | 拖入仍读取 `NSFilenamesPboardType`，路径转字符串会 lossy | URL-only 来源和非 UTF-8 拖入不能自动算覆盖；用 P03 定向验收并补原生入口 |

### F2：读取文件剪贴板存在，写入文件路径仍空实现

[gpui-fast-macos/src/pasteboard.rs](https://docs.rs/crate/gpui-fast-macos/0.1.19/source/src/pasteboard.rs)：`Pasteboard::read`（约 60 行）读取 `NSFilenamesPboardType`，可产生 `ClipboardEntry::ExternalPaths`；`Pasteboard::write` 的 `[ClipboardEntry::ExternalPaths(_)] => {}`（约 174 行）不写任何文件项，多 entry 分支只拼接字符串。

结论：`cx.write_to_clipboard(ClipboardItem { ExternalPaths... })` 不能作为 Finder 复制完成证据。`aether-platform-macos/src/clipboard.rs` 需要以 `NSPasteboard` + `NSURL` 文件对象实现真正的系统文件剪贴板。私有 cut token 只能辅助本进程语义，不能当成 Finder 的标准“剪切文件”格式。

Apple API 依据：[NSPasteboard](https://developer.apple.com/documentation/appkit/nspasteboard)、[NSPasteboardWriting](https://developer.apple.com/documentation/appkit/nspasteboardwriting)、[NSURL](https://developer.apple.com/documentation/foundation/nsurl)。Rust 具体 binding 的 feature 名与方法签名须在 P02 按锁定 `objc2` / `objc2-app-kit` / `objc2-foundation` 版本编译核验。

### F3：NativeView 是 macOS 容器能力，不是媒体播放器

[gpui-fast/src/window/native_view.rs](https://docs.rs/crate/gpui-fast/0.1.19/source/src/window/native_view.rs)，类型注释约 31–68 行和 `NativeView::new` 约 84–121 行：

- 当前只有 macOS 能显示 native views，其他平台 `new` 失败。
- 调用者给活的、尚未进入其他 view hierarchy 的 `NSView` 指针。GPUI retain，最后一个 handle drop 才 detach；不能再自行改 frame、hidden、superview。
- Handle 绑定创建窗口，同一个 view 不能直接挪入另一窗口；跨窗口应重建。
- 原生子视图有独立输入、焦点和 `reserve_action` 规则；只绘制遮罩不等于拦截鼠标。
- 原生 view 被当作不透明对象，不遵循普通元素 opacity/transform。

[gpui-fast-macos/src/window/native_views.rs](https://docs.rs/crate/gpui-fast-macos/0.1.19/source/src/window/native_views.rs) 对应 attachment、compositing 和焦点实现。可据此接入 `PDFKit.PDFView`、`AVKit.AVPlayerView`、`WebKit.WKWebView`；这些具体媒体功能由应用拥有。源码存在不证明 Aether 的焦点、遮罩、视频停止和销毁已通过。

### F4：系统菜单、dialogs、a11y 与最低系统配置

| 能力 | 固定来源 | 可继承结论与限制 |
|---|---|---|
| App 菜单、Dock 菜单、Services | [Fast macOS platform.rs](https://docs.rs/crate/gpui-fast-macos/0.1.19/source/src/platform.rs)，`build_menu`、`set_menus`（约 1181）、`set_dock_menu`（约 1198） | 原生菜单桥存在；应用仍定义 action、enabled 状态和焦点路由 |
| 原生 open/save panel | 同上 `prompt_for_paths`（约 869）、`prompt_for_new_path`（约 925） | 已用 NSOpenPanel/NSSavePanel；取消与失败须区分；不能用 panel 代替核心文件权限模型 |
| 默认打开 / Finder reveal | 同上 `open_with_system`（约 1024）、`reveal_path`（约 1010） | 默认打开用 `open -- path`；现有 reveal 把非 UTF-8 转空字符串，应用的完整 PathBuf 契约应走 NSURL API |
| AccessKit | [Fast macOS window.rs](https://docs.rs/crate/gpui-fast-macos/0.1.19/source/src/window.rs)，`a11y_init`（约 2549）、`a11y_tree_update`（约 2568） | 有 `accesskit_macos::SubclassingAdapter`，不等于自绘文件网格已可被 VoiceOver 使用 |
| Fast 构建 target | [Fast 固定 commit 的 .cargo/config.toml](https://github.com/longbridge/gpui-fast/blob/fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a/.cargo/config.toml) | `MACOSX_DEPLOYMENT_TARGET = "10.15.7"`；这是上游构建配置，不是本应用支持证书 |
| Fast Rust 工具链 | [Fast 固定 commit 的 rust-toolchain.toml](https://github.com/longbridge/gpui-fast/blob/fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a/rust-toolchain.toml) | 上游为 `1.98.1`；实施时采用主手册的锁定工具链并记录实际编译结果 |

历史 pre 证据仅作比较：[Zed f126950f9d3b62666f97437ae5d4ccac2272c4db](https://github.com/zed-industries/zed/tree/f126950f9d3b62666f97437ae5d4ccac2272c4db) 对应此前检查的 `gpui-pre 0.3.14`，其构建配置最低 12.0。不能拿这条配置覆盖 Fast，也不能为一个缺口把两套 GPUI 同时接入应用。

## 2. 旧项目事实与迁移时的更正

路径都相对旧仓库根目录；只作为行为输入，不修改这些文件。

| 事实 | 源码入口 | 新项目处理 |
|---|---|---|
| 当前文件剪贴板是进程内状态 | `src-tauri/src/commands/transfer.rs:791` 的 set/get/clear_file_clipboard | 新实现增加真实系统文件 URL；原有 Cut 语义交给核心 transfer 提交结果 |
| Quick Look 用 qlmanage 子进程 | `src-tauri/src/commands/fs.rs:2265` | 原生 QLPreviewPanel 管生命周期；qlmanage 可用于人工对照，不能冒充应用内承载 |
| Open With 查询通过 JXA / NSWorkspace；打开通过 open | `fs.rs:541`、`:594`、`:2194` | 用 objc2 NSWorkspace / UTType，少一层脚本注入与字符串往返 |
| 文本剪贴板通过 pbpaste | `fs.rs:1334` | GPUI 文本编辑及系统文件剪贴板分别走正确类型 |
| 多窗口、玻璃依赖 Tauri handle/plugin | `commands/window.rs:27`、`:147`、`:237` | 新 WindowRegistry + native glass owner，不能复用 Tauri 对象 |
| 原生菜单/托盘依赖 Tauri | `src-tauri/src/native_menu.rs` | GPUI action/menu + NSStatusItem |
| 远程 Keychain 旧 service | `src-tauri/src/remote.rs:23`，`Aether Explorer Remote Access` | 新 service `com.aether.explorer.gpui`，account 区分 remote/AI；不读写旧 service |
| Terminal/iTerm 用 AppleScript，其他终端存在 PID 临时脚本路径 | `commands/terminal.rs:157`、`:232`、`:276` | 终端普通打开与可选自动执行分开；结构化 argv、独占临时文件，不照搬元字符黑名单 |
| 正式 macOS 发布需要两类签名 | `codex/06-release-runbook.md:87`、`scripts/release.sh`、`.github/workflows/release.yml` | Developer ID 签应用；Sparkle EdDSA 签更新归档，新管线另建 |
| 当前应用身份/更新源属于旧产品 | `src-tauri/tauri.conf.json` | `com.aether.explorer.gpui`、独立名字、目录、feed、密钥和安装包 |

权威权限规则是 `.ccg/spec/guides/index.md` 的 non-sandbox + 用户 FDA，而不是 `codex/12-macos-tcc-permissions.md` 中所有历史解释。该历史文档把 UsageDescription 与授权持久性直接绑定，证据不足；`Info.plist` 提供用途文案，稳定签名身份、系统版本、实际授权与安装路径共同参与运行结果。它建议的沙盒目录 entitlement 也与当前 guide 冲突。新项目不添加这些沙盒 entitlement、不自动 `tccutil reset`，不扫描用户敏感应用数据来猜 FDA。

安全复审（旧项目路径：`../../../../security-audit/05-REVIEW.md`） 保留 non-sandbox、合法跨目录操作、本地媒体、Ollama、受限撤销和发布候选诊断；指出命令模板、临时脚本和文件覆盖的具体风险。迁移不能把误判的“任意本地文件访问即漏洞”变成全局 currentDir 沙盒，也不能把旧数据损坏路径照搬进新核心。

## 3. Sparkle 是新的原生集成，不是 GPUI 内建 updater

首选 Sparkle 2，使用 `SPUStandardUpdaterController` 管标准更新 UI、检查、下载、校验、安装与重启；Rust 只保有对象并路由“检查更新”。本轮可查的固定候选为 `2.9.6`，tag 在核对时指向 `ac2def288cbff5cfc7df3ffef6abdf45b72bcb0a`；P10/P11 先检查其发布包、许可证、SDK/最低系统并固定输入，再编译嵌入。这里没有下载或安装 Sparkle framework。

原始依据：

- [Sparkle 官方接入](https://sparkle-project.org/documentation/)：`SPUStandardUpdaterController`、`SUFeedURL`、`SUPublicEDKey`；`generate_keys` 将 EdDSA 私钥存入登录 Keychain；`generate_appcast` 从真实归档生成签名 feed；`CFBundleVersion` 用于更新比较。
- [Sparkle 官方发布](https://sparkle-project.org/documentation/publishing/)：归档 EdDSA、`sign_update`、`sparkle:minimumSystemVersion`、HTTPS 发布与更新测试。
- [Sparkle 设置](https://sparkle-project.org/documentation/customization/)：`SUEnableAutomaticChecks`、`SUAutomaticallyUpdate`、`SUVerifyUpdateBeforeExtraction`；2.9 起的 `SURequireSignedFeed` 也需要对应工具与签名内容。
- [Sparkle 签名嵌套组件说明](https://sparkle-project.org/documentation/sandboxing/)：framework、Installer、XPC 的签名顺序；本应用仍为 non-sandbox，不能因此照抄 sandbox entitlement。
- [2.9.6 SPUStandardUpdaterController.h](https://github.com/sparkle-project/Sparkle/blob/ac2def288cbff5cfc7df3ffef6abdf45b72bcb0a/Sparkle/SPUStandardUpdaterController.h)、[SPUUpdater.h](https://github.com/sparkle-project/Sparkle/blob/ac2def288cbff5cfc7df3ffef6abdf45b72bcb0a/Sparkle/SPUUpdater.h)、[SPUUpdaterDelegate.h](https://github.com/sparkle-project/Sparkle/blob/ac2def288cbff5cfc7df3ffef6abdf45b72bcb0a/Sparkle/SPUUpdaterDelegate.h)：原生控制器、自动检查属性和 `shouldPostponeRelaunchForUpdate:untilInvokingBlock:`。该延期回调不是每条退出路径都调用，应用仍需通用任务退出保护。绑定层的具体 Rust selector 调用仍须 P11 编译验证。

新 feed 没有已知部署地址。实施前必须配置 `AETHER_GPUI_FEED_URL`（正式 HTTPS appcast 完整地址）、`AETHER_GPUI_RELEASE_BASE_URL`（该产品版本化不可变资产前缀）、`AETHER_GPUI_CANDIDATE_FEED_URL`（独立候选 feed）及 `AETHER_GPUI_SPARKLE_PUBLIC_KEY`。缺失时 release 检查失败；开发构建显示“尚未配置更新源”，不偷用旧产品 endpoint，也不生成看似真实的地址。发布目标所有者和上传凭证由实际仓库配置供给。

## 4. Apple 原生 API 取证入口

这些链接支撑选型；实现阶段必须按实际 SDK availability 与绑定签名核对：

- 文件工作台：[NSWorkspace](https://developer.apple.com/documentation/appkit/nsworkspace)、[QLPreviewPanel](https://developer.apple.com/documentation/quartz/qlpreviewpanel)、[QLThumbnailGenerator](https://developer.apple.com/documentation/quicklookthumbnailing/qlthumbnailgenerator)。
- 媒体：[PDFView](https://developer.apple.com/documentation/pdfkit/pdfview)、[AVPlayerView](https://developer.apple.com/documentation/avkit/avplayerview)、[WKWebView](https://developer.apple.com/documentation/webkit/wkwebview)。
- 玻璃：[NSGlassEffectView](https://developer.apple.com/documentation/appkit/nsglasseffectview)，macOS 26 起；旧系统默认正常 Material 表面，不把透明模糊报告为已应用 Liquid Glass。
- 发布：[签名与公证](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)、[Hardened Runtime](https://developer.apple.com/documentation/security/hardened-runtime)。
- 文件监听：[notify](https://docs.rs/notify/) 的 macOS FSEvents backend；具体版本由 P08 固定，事件是失效提示，不是完整文件事务日志。

“API 存在”“能够编译”“真实安装包能正常运行”分别记录。最低系统、跨窗口拖动、VoiceOver、FDA、Keychain、视频资源释放、签名公证与原生更新都必须有运行证据，不能用 Zed 整个应用的功能列表代替。
