# F001–F056 · 外壳、主题、浏览与选择的逐功能迁移规范

本章是 [features.csv](../inventories/features.csv) 中 F001–F056 的执行细则，配合 [共享契约](../03-contracts.md)、[服务接口](../references/api-contracts.md)、[UI设计](../05-ui-and-material.md) 和 [U任务卡](../tasks/03-ui.md) 使用。本轮只交付文档。所有新文件、测试命令和实际窗口验收均属于未来实施，不能把本章的预期结果写成已经通过。

旧源码路径以旧仓库根目录为起点。新路径以独立的 `aether-explorer-gpui` 为起点：`G/` 精确展开为 `crates/aether-gpui/`，`C/` 为 `crates/aether-core/`，`P/` 为 `crates/aether-platform-macos/`。例如 `G/src/state/pane.rs` 就是新仓库的 `crates/aether-gpui/src/state/pane.rs`，不是让实现者自行寻找的目录。旧项目、旧应用、旧配置和旧更新源完整保留；没有回退壳或双向适配。

以下“已证”指源码或已有测试直接支持；“待验”指缺少当前运行证据；“未见独立漏洞依据”不等于安全审计通过。已有测试只作为行为素材，本轮没有运行它们。每项新测试使用 `f001_…` 形式命名，方便按特性执行；测试过滤后必须至少执行本项列出的三个案例，零测试不能算通过。证据统一写 `docs/evidence/Uxx.md` 中对应 F-ID，小节包含实际/预期、命令、失败原因和截图，不另建一套产品状态表。

## F001 · 桌面框架与开发入口

**当前行为与证据：** `package.json` 的 `dev` 启动 `scripts/dev.mjs`，`tauri.conf.json` 使用 `http://localhost:41873` 与 `../dist`；`src-tauri/src/main.rs::main` 调用 `app_lib::run`。现产品是 Tauri v2 的系统 WebView、React 19 与 Rust 服务，不是 Electron。

**实际不足：** 已证 UI 和部分业务处于 TS，不能替换 Cargo 依赖即迁移。UI 线程和 WebView 的成本值得测量，但当前没有公平基准证明 GPUI 必然更快。开发入口变化也会使现有前端调试命令失效。

**方案比较与选择：** 不采用在旧应用内嵌 GPUI 的双壳方案；它会留下两个窗口/焦点/状态源。选择独立三 crate 工程，保留旧实现作行为基线，以真实本地浏览垂直切片验证方向。预期收益是去掉浏览路径 IPC 与 DOM 热路径，收益数值留给性能卡。

**安全边界：** 新入口只打开新产品 Store，不能在启动时迁移或覆盖旧数据库。开发模式不能注册全局任意文件命令服务器；日志中不输出凭据。框架替换本身未见独立漏洞依据。

**目标与数据流：** `G/src/main.rs` 装配 AppServices、唯一 runtime、Kit/Material，再打开 Root；`G/src/services/runtime.rs` 管理受限后台任务，`G/src/workspace/shell.rs` 只绘制。`C/src/lib.rs` 不依赖 GPUI/Tauri，`P/src/lib.rs` 只提供平台实现。

**实施小步：** ①按依赖卡固定版本与 lockfile；②从发布 crate 受控 Switch 示例建窗口；③注入假服务证明事件闭环；④接 `DirectoryController::navigate` 读取新测试目录；⑤删除新工程中的演示假文件入口，而非删除旧工程。

**验收输入→结果：** 1. 新目录含 `a.txt`→真实窗口显示该文件；2. Store 初始化失败→显示启动错误且不创建半初始化窗口；3. 关闭窗口后目录迟到结果→丢弃且进程不 panic；4. 同时启动旧/新 app→各自配置互不改变。

**依赖与完成证据：** U01、基础工程卡及 I01；`G/tests/ui_material_contract.rs` 增加 `f001_` 场景，执行 `cargo test -p aether-gpui --test ui_material_contract f001_`，另保存新窗口截图与依赖树。编译成功不能替代真实目录结果。

## F002 · Rust服务与命令注册

**当前行为与证据：** `src-tauri/src/lib.rs::run` 注册文件、传输、远程和系统命令，并 `.manage` Clipboard/Drag/DirectoryLoad/Transfer/DirectorySize 状态。`src/api/filesystem.ts` 用字符串命令加 DTO 调用这些入口。

**实际不足：** 已证状态容器依赖 Tauri，AI/历史等编排还在 TS；直接复制注册表会让新工程继续依赖旧IPC。现有 `greet` 只是演示接口，不属于用户文件工作流。

**方案比较与选择：** 不建立名为 `invoke("command")` 的新字符串总线；选择 core 具体服务与窄平台 trait，由 app 一次装配。允许服务内部调用具体函数，避免为了“统一接口”再加一层网络或通用 manager。

**安全边界：** UI请求不是执行许可；文件写入仍经过 `prepare_operation` 和 `execute_operation` 的目标/身份检查。平台权限拒绝必须保留类型，不能改成空结果。主要风险是迁移漏掉校验或存在第二个直接写文件入口，而非注册名称本身。

**目标与数据流：** `C/src/operations/`、`transfer/`、`remote/`、`storage/` 拥有业务，`G/src/services/` 协调后台任务，`G/src/actions/router.rs` 消费 typed AppAction；底层事件只带值，不捕获 GPUI Entity。

**实施小步：** ①逐行消费 commands.csv 的去向；②把 Tauri State 参数改为显式服务依赖；③保留算法测试并补取消/错误输出；④将 UI 一个调用者接入后再迁下一组；⑤证明新源码无 tauri import、旧源码无反向依赖。

**验收输入→结果：** 1. UI复制请求→只注册一个 TaskId；2. 平台 PermissionDenied→同code到达UI且无第二条写调用；3. 慢UI读进度→通道有界且终态可补读；4. 向 Collection 根提交 mkdir→Unsupported，不传给 std::fs。

**依赖与完成证据：** C01/相关 core 卡、U01、I01；在 `G/tests/ui_material_contract.rs` 写 `f002_` 假服务计数测试，命令 `cargo test -p aether-gpui --test ui_material_contract f002_`；生产接线由 I01 验证，假服务只证明调用契约。

## F003 · macOS应用包与最低窗口环境

**当前行为与证据：** `tauri.conf.json` 声明 app bundle、透明无边框窗口、1200×800/最小900×600；README 声明 macOS12+。当前配置版本含 `adhoc`，不能因此推断正式签名/FDA发布证据已齐。

**实际不足：** 旧 Tauri 打包器不会为 GPUI 新程序生成正确的框架、权限说明与更新配置；仅跑开发二进制不能覆盖 Finder 启动、TCC 与 native view 的实际环境。旧最低系统声明也要用新依赖实测。

**方案比较与选择：** 采用 P10 的独立原生 `.app` 和双架构构建，保持最低 macOS12目标并在真实候选验证；不拿旧 bundle 修改 executable 后当新产品。窗口尺寸是UI契约，包身份/签名是平台契约，分别验收。

**安全边界：** bundle ID固定 `com.aether.explorer.gpui`，数据/Keychain/update feed独立。错误共用旧身份可能读错凭据、错误继承权限或更新旧app；代码签名和公证材料不能写入源树。无签名材料只阻塞正式发行卡，不阻塞UI开发。

**目标与数据流：** `packaging/macos/Info.plist.in`、`release.toml`、`scripts/macos/bundle.sh`、`P/src/identity.rs`；包启动→读取新身份→装配新Store→新WindowState。native handle仍在主线程。

**实施小步：** ①固定bundle字段和资源路径；②分别构建arm64/x86_64；③装包验证依赖框架；④Finder启动做窗口与预览检查；⑤P10/I05才执行真实签名、安装、FDA证据。

**验收输入→结果：** 1. Finder启动新app→显示新名称且新数据目录；2. 缺框架候选→校验失败而不发布；3. 900×600→主要导航/关闭可操作；4. macOS12候选→可启动并把不支持的玻璃明确关闭。

**依赖与完成证据：** P10、U14、I05；先运行平台卡 `verify-bundle.sh` 的固定命令，再在 `docs/evidence/U14.md#f003` 记录真实环境、窗口截图与包证据链接。普通开发启动不得填写“正式安装验收通过”。

## F004 · 应用图标与名称元数据

**当前行为与证据：** `tauri.conf.json` 的 `productName`、`identifier`、icon数组和 `commands/window.rs::create_app_window` 的标题都使用旧 Aether Explorer 身份；资源包含 icns/png/ico。

**实际不足：** 多处硬编码容易在新窗口、Dock、关于页和安装包留下旧名称。源码图标存在只证明有资源，不能证明新 `.app` 内可用或Retina缩放正确。

**方案比较与选择：** 沿用已授权品牌视觉素材、使用明确的 `Aether Explorer GPUI` 名称区分并行安装；由单一应用元数据配置生成窗口/关于页字段。暂不做新logo设计，避免迁移扩大成视觉品牌项目。

**安全边界：** 不复用旧bundle ID、更新URL或Keychain service。图标不接受运行期远程下载替换；新旧可辨识能减少误授权和误卸载。未见图标本身独立漏洞依据。

**目标与数据流：** `resources/AetherExplorerGPUI.icns`、`packaging/macos/release.toml`、`P/src/identity.rs`、`G/src/settings/about_update.rs`；release元数据→打包字段/运行期identity→可见标题，用户目录名只作为窗口附加标题。

**实施小步：** ①核实原图许可与尺寸；②复制到新资源位置；③窗口/关于页从identity取名称版本；④将状态栏template图与彩色Dock图分开使用；⑤打包后读实际Info.plist并观察Dock。

**验收输入→结果：** 1. 新旧同时运行→Dock/关于页能区分；2. icon缺失→打包校验失败，不静默用空白图；3. Retina与普通缩放→图标无明显模糊/裁切；4. 中文长目录标题→应用身份仍可读，不截掉关闭按钮。

**依赖与完成证据：** P10、U03、U14；`G/tests/ui_workspace.rs` 的 `f004_` 验证标题来自identity，命令 `cargo test -p aether-gpui --test ui_workspace f004_`；再附Dock、关于页和真实plist字段证据。

## F005 · 开发调试和热更新工具

**当前行为与证据：** `package.json` 有Vite开发/HMR、Vitest、TypeScript/ESLint、Rust test/clippy与发布校验。`ThemeSettings.enableDevTools` 和 `open_devtools` 面向WebView；`window.__aether.smoke()` 是旧调试入口。

**实际不足：** HMR和浏览器控制台不能原样迁到GPUI；若只删DevTools会顺带丢失诊断目的。旧部分“组件测试”检查源码字符串，不能证明新控件运行时focus与手势正确。

**方案比较与选择：** 选择Cargo运行+`ui_lab`控件场景+结构化诊断，复用成熟测试框架；不造自有热更新引擎或内嵌浏览器调试页。需要开发自动重启时仅作为可选命令，不列为产品必需运行时。

**安全边界：** 调试日志不能输出API key、私钥口令、完整AI正文；开发资产与测试假服务不进入生产服务装配。开发入口的便捷不能为生产开放任意命令注入接口。

**目标与数据流：** `G/examples/ui_lab.rs`、`G/src/ui_lab.rs`、`G/tests/support/fake_services.rs`、`P/src/diagnostics.rs`；fixture事件→真实UI reducer/控件→计数与截图，真实诊断→settings页。

**实施小步：** ①迁有业务意义的旧用例而非DOM源码断言；②用固定时钟和可控制响应顺序；③对每种Material控件提供真实输入交互；④release编译不注入fake；⑤README说明实际Cargo命令与失败位置。

**验收输入→结果：** 1. 同fixture重放两次→相同状态序列；2. fake故意返回失败→UI显示错误而测试不能伪绿；3. production构造→无法选择fake provider；4. 诊断导出含虚构secret标记→脱敏测试必须拒绝它。

**依赖与完成证据：** U01、P12；`cargo test -p aether-gpui --test ui_material_contract f005_` 与 `cargo run -p aether-gpui --example ui_lab`。保留运行录屏与测试执行数，不宣称拥有尚未实现的热更新能力。

## F006 · 无边框窗口与拖动区域

**当前行为与证据：** `tauri.conf.json` 与 `create_app_window` 设置 `decorations=false`、Overlay titlebar。`Sidebar` 的标题/空白区域调用 `start_window_drag`，TopBar同时承载标签拖拽。

**实际不足：** 已证窗口drag与标签drag共用邻近区域，误命中会使点击变移动窗口；跨窗口WebView坐标处理复杂。原生菜单 `new-window` 在 `lib.rs` 直接建窗，和 `App.tsx::createNewWindow` 读取多窗口开关的路径存在行为差异。

**方案比较与选择：** 使用Kit/平台窗口chrome与明确hit区域，不在全窗口捕获mouse-down。标签本体负责标签拖动，空白标题区负责窗口拖动；原生菜单和键盘统一AppAction以消除上述分叉。

**安全边界：** 外部拖入的文件内容不是窗口拖动事件，不能混入标签transfer协议。窗口句柄只能由平台主线程调用；误拖本身未见独立安全漏洞，但可能导致错误目标文件操作，必须与drop流程隔离。

**目标与数据流：** `G/src/workspace/shell.rs`、`tab_strip.rs`、`G/src/actions/native_menu.rs`、`P/src/window.rs`；pointer hit→WindowDrag或TabDrag或Control，三者互斥；native新建→统一router。

**实施小步：** ①给标题空白、标签、按钮划明确矩形；②拖动阈值前保留点击；③原生drag开始后结束本地pointer捕获；④菜单enabled与用户偏好取WindowState；⑤在最小窗口测试所有命中区。

**验收输入→结果：** 1. 拖标题空白→移动窗口不重排标签；2. 点搜索框后拖选文字→窗口不移动；3. 多窗口关闭时键盘/普通菜单新建→均建标签；4. 拖标签到空白桌面→仅创建一个新窗口并在接收后移除源标签。

**依赖与完成证据：** U03、P05；`cargo test -p aether-gpui --test ui_workspace f006_`，另录制实际标题/标签/输入三种手势，模拟事件不能证明AppKit拖窗可用。

## F007 · 最小化最大化关闭按钮

**当前行为与证据：** `Sidebar` 的红黄绿按钮调用当前Tauri窗口操作；`App.tsx::handleCloseTab` 在最后一标签时关闭窗口。现代码没有证据表明关闭会等待所有传输，不能把“关闭保护”一句概括当成任务生命周期保证。

**实际不足：** 关闭标签、关闭窗口、退出进程是不同事件。混为一个close会丢失草稿或停止后台任务；重复点击关闭可能产生重复dialog。绿按钮还需区分zoom与系统全屏实际行为。

**方案比较与选择：** 由WindowRegistry统一native窗口生命周期，UI分别发CloseTab/CloseWindow/Quit；窗口关闭不取消app任务。Cmd+Q有任务时明确等待完成、取消任务后退出、取消退出三选择，不以直接kill代替协调。

**安全边界：** 传输在途中退出可能留下临时产物，core负责取消与事务收尾，UI不得先写“已取消”。未提交重命名/连接草稿需要放弃确认；无草稿普通关闭无需额外确认。

**目标与数据流：** `G/src/state/window.rs`、`G/src/workspace/overlay_stack.rs`、`window_registry.rs`、`P/src/window.rs`；按钮→AppAction→close policy→core确认/平台关闭，焦点回原控件。

**实施小步：** ①实现三个独立action；②定义pending-close状态并去重；③dialog取消恢复原focus与草稿；④最后窗口关闭保持task registry；⑤Quit选择等待时暂停接受新任务并等终态。

**验收输入→结果：** 1. 无任务最小化→Dock可恢复原Tab；2. 重命名草稿点关闭后取消→文字与选区不变；3. 传输中关最后窗→任务仍存在且状态栏可重新显示；4. Quit选取消任务后退出→worker终态前进程仍存活。

**依赖与完成证据：** U03、P05、传输core契约；`cargo test -p aether-gpui --test ui_workspace f007_`，实际按钮/系统全屏/Cmd+Q录像与任务快照一起验，不只看窗口消失。

## F008 · 窗口尺寸位置记忆

**当前行为与证据：** FEATURES声称记忆几何；实际 `tauri.conf.json`、`window.rs::create_app_window` 只有1200×800和900×600。对src/src-tauri的move/resize持久化、恢复、window-state检索未见实现；读取outer_position/size用于拖放命中，不是保存。状态应视为“尺寸约束实现，记忆未证实”。

**实际不足：** 文档与实现证据不一致；重启恢复、外接显示器拔出后的窗口可达性均待验。不能复制“✅”直接关闭新卡。

**方案比较与选择：** 选择按窗口稳定配置记录逻辑bounds和显示器标识；不保存物理像素坐标后不作适配。恢复时把窗口裁回当前可用屏幕，保留最小尺寸；这比每次居中更符合已有承诺。

**安全边界：** 配置导入可含NaN/极大/离屏值，必须验证为有限数并限制到有效屏幕，防不可见窗口。无需读取旧app配置或申请屏幕录制权限。

**目标与数据流：** `G/src/state/window.rs`、`G/src/workspace/window_registry.rs`、`P/src/window.rs`、`C/src/settings/model.rs`；native geometry event→去抖保存新Store→启动验证→创建WindowOptions。

**实施小步：** ①新增明确几何设置字段而非塞theme字符串；②按resize结束或短去抖提交revision；③保存前过滤全屏瞬态；④恢复检测显示器与DPI；⑤写失败提示诊断但不反复移动窗口。

**验收输入→结果：** 1. 调到1100×700位置(100,80)再开→在同显示器恢复；2. 保存屏幕已拔出→窗口完整可见于主屏；3. bounds为NaN/负宽→采用1200×800合理默认且记录无效配置；4. 最小拖到800×500→仍不小于900×600。

**依赖与完成证据：** U03、P05、SettingsStore；`cargo test -p aether-gpui --test ui_workspace f008_`，双显示器手工检查和重启前后bounds记录。没有真实重启证据时只完成纯模型部分。

## F009 · 毛玻璃透明度与模糊

**当前行为与证据：** `DEFAULT_THEME` 为blur32、transparency100、enableMica=true；`AppearanceSettings` 提供blur0–64，`App.tsx`有CSS backdrop-filter。对transparency/enableMica检索只见类型、默认值、导入与翻译，未见真正绘制消费者；不能称所有材质参数均可用。

**实际不足：** 已证默认模糊较重且CSS多层材质；实际GPU成本待测。透明度/Mica字段目前属于未闭环设置。把GPUI alpha背景标成原生材质会继续产生错误预期。

**方案比较与选择：** 新用户采用flat Material、blur0；保留可选平台材质和壁纸blur。透明度定义为应用表面alpha，平台材质用具名模式而非“Mica”跨平台名称；不把文件列表每行都做实时背景采样。

**安全边界：** 输入范围经core校验；减少透明度开启时必须保证可读性。透明UI会暴露后方窗口视觉内容，截图与共享时用户需能直接关闭；未见单独数据读取漏洞依据。

**目标与数据流：** `G/src/theme/workbench_tokens.rs`、`G/src/settings/appearance.rs`、`P/src/glass.rs`；requested配置→平台supported/applied→最终不透明度/背景token，原设置导入报告保留旧值与新解释。

**实施小步：** ①分别建surface alpha、壁纸blur、平台material字段；②把旧32迁成用户主动导入偏好；③Material背景和native材质只由theme owner组合；④不可用时显示原因而非启用成功；⑤补减少透明度响应。

**验收输入→结果：** 1. 新Store→flat/blur0；2. blur=-1或1000→校验错误不保存；3. Reduce Transparency=true→最终不透明且文字清晰；4. 导入旧blur32→requested值保留，支持时应用，失败明确显示未应用。

**依赖与完成证据：** U02、P09；`cargo test -p aether-gpui --test ui_theme f009_`，light/dark开关截图及实测帧时归性能卡，不以材质可见推断性能提升。

## F010 · 原生Liquid Glass

**当前行为与证据：** `useSettingsAppearance::handleLiquidGlassToggle` 调用 `set_native_liquid_glass_enabled`，检查 `status.applied`，失败关闭开关并显示macOS26条件；App里启用后还覆盖普通颜色与暂停壁纸/渐变。该能力为条件实现，非所有macOS可用。

**实际不足：** requested与applied容易混用；平台失败和UI色彩模式可能不同步。库/API存在不足以证明resize、全屏、native preview叠放和辅助功能设置均正常。

**方案比较与选择：** 保留P09的NSGlassEffectView可选路线；默认flat，以单个chrome/侧栏材质承载，文件工作区继续稳定表面。不用透明div或模糊近似来伪报Liquid Glass成功。

**安全边界：** runtime availability必须先于实例化；不对旧系统调用不存在selector。原生对象只在主线程创建释放，关闭窗口必须去observer和handle，避免悬挂引用。颜色可读性失败应停止应用该效果。

**目标与数据流：** `P/src/glass.rs`、`appearance.rs`、`G/src/theme/mod.rs`、`G/src/settings/appearance.rs`；Toggle→requested→native apply→四字段status→UI与Store提交，theme revision统一广播。

**实施小步：** ①取平台能力快照；②忙碌期禁用重复toggle；③应用成功再保存启用；④主题变化重新同步明暗；⑤关闭/全屏变更清理重挂载；⑥保留壁纸配置但明确暂停状态，关闭玻璃后可恢复。

**验收输入→结果：** 1. macOS26支持且apply成功→开关开启、真实材质可见；2. 旧系统→supported=false/applied=false、未触发不可用API；3. native apply失败→开关回关闭且错误保留；4. 快速开关十次再关窗→无残留view/observer。

**依赖与完成证据：** U02、P09、U14；`cargo test -p aether-gpui --test ui_theme f010_` 的fake状态测试加P09真实OS截图；旧系统与支持系统证据分开。

## F011 · 浅色深色自动主题

**当前行为与证据：** `App.tsx` 将theme.mode与 `prefers-color-scheme` 合成resolved mode，并订阅系统明暗变化；CSS变量和Liquid Glass分支各更新一组值。设置测试验证默认auto和已存模式覆盖。

**实际不足：** 新Material桥接含全局状态，逐窗口各自初始化会互相覆盖；若在Render推进过渡，会重复刷新甚至主题撕裂。系统自动模式不能把用户自定义15色清空。

**方案比较与选择：** 选择应用级单Scheme+主题revision，控件/工作台同一投影；不保留CSS变量与Material两份源。模式只决定明暗语义，用户覆盖另层应用；必要动画最多一个待执行回调。

**安全边界：** 主题文件只解析已知数据字段，不执行表达式。闪烁/低对比可能使危险操作不可辨识，错误/选中/禁用还要有文字和形状。无证据表明明暗模式本身存在独立漏洞。

**目标与数据流：** `G/src/theme/{mod,scheme,transition,workbench_tokens}.rs`；Store偏好+平台system appearance→resolve→Scheme→Material/Kit投影→所有窗口，首次Root前初始化。

**实施小步：** ①定义Light/Dark/Auto枚举；②从锁定发布包使用init/advance入口；③system change只在auto更新有效模式；④额外映射active/hover/stripe；⑤Reduce Motion直接落终值；⑥切模式不重新扫目录。

**验收输入→结果：** 1. Auto且系统Light→Dark→两窗口同时变Dark；2. 固定Light收到系统Dark→保持Light；3. `colorSelectedBg=#123456`跨模式→覆盖不丢；4. 快速切十次→最多一个动画回调且最后模式正确。

**依赖与完成证据：** U02、P09；`cargo test -p aether-gpui --test ui_theme f011_`，首帧截图须无先蓝后主题闪烁，含menu/dialog/table全部surface。

## F012 · 6种强调色和自定义HEX

**当前行为与证据：** `ACCENT_COLORS` 六色为 `#7cb342/#a8c7fa/#d0bcff/#fde293/#ffb4ab/#6dd58c`。`AppearanceSettings` 的文本onChange立即写accent，缺 `#` 时自动补；普通live输入未做完整HEX校验，导入/调色盘规范化才检查六位。

**实际不足：** 已证半输入如 `#12`可进入持久状态，颜色可能暂失效；直接把seed当所有控件前景也不能保证明暗对比。不是已经证明的代码执行漏洞，主要是无效配置与视觉误导。

**方案比较与选择：** 保留六预设和HEX可编辑草稿，只有完整合法值提交；使用动态色seed生成Scheme，而不是只改primary。保留用户输入大小写显示风格，但存储规范化六位值，避免重复比较失败。

**安全边界：** 仅接受 `#RRGGBB`，不接受CSS函数、URL、alpha或表达式。无效值不影响已应用主题，错误贴近输入。颜色不得作为删除/冲突唯一提示。

**目标与数据流：** `G/src/settings/appearance.rs` 草稿→验证→`Store::save_settings(expected_revision)`→`G/src/theme/scheme.rs` seed→语义roles；不能由输入框直接写Kit全局色。

**实施小步：** ①固定六预设表；②输入具备draft/valid/error；③Enter/失焦只提交合法完整值；④颜色picker与文本共用提交路径；⑤新revision同步其它窗口与preset选中态。

**验收输入→结果：** 1. 选蓝预设→accent为#a8c7fa且两窗口一致；2. 输入`#12zz00`→错误、旧主题和Store不变；3. 输入`#000000`→接受seed，正文仍由Scheme获得可读颜色；4. 保存冲突→保留草稿并提示重试，不覆盖更新revision。

**依赖与完成证据：** U02、SettingsStore；`cargo test -p aether-gpui --test ui_theme f012_`，截图包含合法/非法/保存失败三态和实际Material按钮。

## F013 · 8套精品调色盘

**当前行为与证据：** `AppearanceSettings::CURATED_PALETTES` 包含Default、Aurora、Sunset、Lavender、Forest、Ocean、Midnight、Ruby。每项显示四块样色，但点击只写 `accentColor=p.colors[0]`；没有把四颜色分别应用到四语义role。

**实际不足：** 展示四色容易被理解为完整多源主题；迁移时若直接强制四色覆盖，既改变行为又绕过Material对比算法。旧FEATURES的数量名称也有遗漏，必须以表内八项为准。

**方案比较与选择：** 保留八种名称与四块预览，明确它们是强调色种子预设，点击仍只改seed；其余色块作为预设示意。不要自动清除15项显式覆盖；真正完整主题模板另由F016负责。

**安全边界：** 内建常量不接外部执行内容；任意预设仍经同一颜色生成与contrast检查。未见独立安全缺陷；风险是用户误认选中结果与静态样色完全相等。

**目标与数据流：** `G/src/theme/scheme.rs` 放具名preset数据，`G/src/settings/appearance.rs` 使用Material选择控件；preset ID→seed→Scheme→窗口，保存的是值与可选preset ID，不依赖翻译名识别。

**实施小步：** ①逐项复制源码色值；②固定非本地化ID；③选择状态按ID/seed一致判断；④给示意色和应用主题真实预览；⑤跨语言保留同一选中值。

**验收输入→结果：** 1. Aurora→seed #5eead4；2. 现有colorSelectedBg覆盖后选Ruby→seed #fb7185且覆盖保留；3. 配置含未知preset ID但合法seed→显示自定义色而不崩溃；4. 中英切换→选择不跳到Default。

**依赖与完成证据：** U02；`cargo test -p aether-gpui --test ui_theme f013_`，八项数据快照与两套实际Material主题截图，不能仅截调色盘按钮。

## F014 · 8套中国色调色盘

**当前行为与证据：** `CHINESE_COLOR_PALETTES` 的种子为胭脂#C04851、黛蓝#425066、竹青#789262、缃叶#ECD452、霁青#63BBD0、紫棠#56004F、藕荷#A7535A、秋香#D9B611；与精品盘一样点击只使用第一色。旧默认light/dark强调色分别与竹青/黛蓝相关。

**实际不足：** 中文名称和深色种子在英文界面及Dark模式下需实际验证；不能把色名翻译当数据键，也不能仅因颜色深就让按钮前景继续黑色。当前无独立运行截图证明所有自定义组合可读。

**方案比较与选择：** 保留八种传统色名及稳定ID，英文界面显示可理解译名并保留中文辅助名；seed经Material生成，不强制复制旧CSS输出。这样保留用户偏好而让明暗模式由语义roles处理。

**安全边界：** 色值表固定，输入只能经过F012校验；低对比组合给可恢复提示。没有新增网络或文件权限，未见独立漏洞依据；关键是危险动作依然有明确文本。

**目标与数据流：** `G/src/theme/scheme.rs`、`G/resources/{zh,en}.json`、`G/src/settings/appearance.rs`；稳定ID→本地化名称/seed→单Scheme，主题Store只存语义偏好。

**实施小步：** ①复制八项与色值并写fixture；②补英文标签和accessible name；③复用F013选择提交；④测试深seed浅/深两模式；⑤确保手改HEX后正确显示自定义而不错误勾选。

**验收输入→结果：** 1. 选竹青→seed #789262；2. Dark中选紫棠→正文/按钮有可读前景且选中可辨；3. 导入色名“竹青”但无合法seed→不能靠显示名猜颜色；4. 200%字号→八项可滚动不挤掉名称。

**依赖与完成证据：** U02、U13；`cargo test -p aether-gpui --test ui_theme f014_`，八种seed对应值断言及紫棠/缃叶两个极端色的实际对比截图。

## F015 · 15项颜色细化覆盖

**当前行为与证据：** `ThemeColorToken` 与 `COLOR_DETAIL_CONTROLS` 正好15项；App将14项写CSS变量，`colorAppBg`单独写 `--app-bg`。`handleResetDetailedColors`清空全部覆盖；Liquid Glass分支用固定变量覆盖自定义值。不能沿用旧文档“14项”的数量。

**实际不足：** 同一用户值在普通/玻璃模式表现不同，且Material的Kit bridge不自动覆盖list/table active、hover、even等字段。仅迁HEX输入会出现控件颜色改了而文件行仍旧主题的分裂。

**方案比较与选择：** 选择单ThemeSnapshot内的Scheme与工作台token，统一优先级；不让每个组件读取15个裸HEX分支。模式切换保留用户seed和覆盖是有意改进，区别于旧模式按钮重置accent。玻璃只能影响材质与受控可读性处理，不静默吞掉覆盖。

**安全边界：** 每键只接受六位HEX或None；未知键不进入样式表达式。自定义导致低对比时给警告/单项恢复，保留用户输入，不伪造成功又偷偷换色。危险操作仍用文本/图标区分。

**目标与数据流：** `G/src/theme/workbench_tokens.rs`、`scheme.rs`、`G/src/settings/appearance.rs`；Store原值→验证→Scheme可表达role→Kit额外token/工作台token→全部控件。覆盖修改不触发文件扫描。

**实施小步：** ①逐键建立映射表；②每键具备草稿、预览、提交、单项reset；③补最终token快照测试；④全reset只清15项，不删accent/字体；⑤在hover+selected+focus叠加时检查优先级。

| 键 | 精确影响与不变量 |
| --- | --- |
| colorIcon | 普通文件/导航图标前景，不改变文件类型身份 |
| colorSelectedFg / colorSelectedBg | 文件选中前景/背景，连同Kit list/table active同步 |
| colorHoverFg / colorHoverBg | 悬停层，选中后悬停仍保留可辨选中状态 |
| colorPanelBg | 侧栏/预览/工具面板，不自动改正文文字色 |
| colorTextPrimary / colorTextSecondary | 主/次文字，不能反向用透明度区分文件权限 |
| colorBorder / colorDivider | 控件边框/内容分隔各自独立 |
| colorShadow | overlay/elevation阴影，不影响命中区域 |
| colorActiveIconBg | 活跃导航图标底色，与普通icon前景独立 |
| colorTagSelected | 标签筛选选中态，不能只靠颜色表达selected |
| colorSearchBg | 搜索容器，与输入caret/selection分离 |
| colorAppBg | 无壁纸时主背景；壁纸存在时明确显示覆盖暂停 |

**验收输入→结果：** 1. fixture15键各不同值→15个最终token逐一相等；2. 只reset colorHoverBg→其它14值原样；3. colorBorder=`url(...)`→拒绝且Store不变；4. Light/Dark/玻璃切换→覆盖记录不丢，无法应用时明确原因；5. selected+hover+focus→文件仍可辨选中和键盘焦点。

**依赖与完成证据：** U02、P09；`cargo test -p aether-gpui --test ui_theme f015_`；证据必须包含15键表、最终值和普通/菜单/表格渲染截图，不能只证明JSON可序列化。

## F016 · 自定义调色盘保存删除

**当前行为与证据：** `buildCustomColorPalettePreset` 捕获accent及已定义的15色；`handleSaveCustomPalette`要求非空名称，UI maxLength48，同名用新快照替换并截到24套。`applyCustomColorPalettePreset`会清空快照未包含的旧覆盖；settings测试已有这个断言。

**实际不足：** 同名替换、满24套自动丢末项是隐式行为；导入只保证有限有效项，不能保证用户知道哪些被替换。删除当前使用的preset不等于重置当前颜色，应明确区分。

**方案比较与选择：** 保留完整快照应用语义及24套上限；新保存同名时显示“替换该配色”，满额时要求选一套替换，不静默淘汰。删除preset仅删模板，当前ThemeSnapshot保持，避免画面突然变化。

**安全边界：** preset名仅显示数据，不用作文件名/SQL片段；ID由Store稳定生成，不能用时间戳碰撞覆盖错误对象。未知token过滤并在导入报告计数，秘密字段不属于preset。

**目标与数据流：** `C/src/settings/model.rs`/repository、`G/src/settings/appearance.rs`、`G/src/theme/scheme.rs`；当前snapshot→命名快照→事务保存→列表；Apply复制快照到主题偏好而非长期引用可变对象。

**实施小步：** ①复用15键白名单；②名称去首尾空白、1–48字素；③同名/上限转显式确认；④apply将缺省键置None；⑤delete只按preset ID；⑥保存失败保留名称草稿。

**验收输入→结果：** 1. 应用只含colorIcon的preset→旧selectedBg清空为默认；2. 空名/49字素→不能保存；3. 第25套→显示替换选择且取消时24套不变；4. 删除正在使用的preset→当前视觉不变；5. Store冲突→未删除其它模板。

**依赖与完成证据：** U02、U13、SettingsStore；`cargo test -p aether-gpui --test ui_theme f016_`，保存/应用/替换/删除四种结果和持久化重启证据。

## F017 · 壁纸URL与本地图片

**当前行为与证据：** `handleFileUpload`允许png/jpg/jpeg/gif/webp/bmp，通过 `convertFileSrc` 保存asset URL，并将wallpaperBlur与blurIntensity置0。URL入口经 `isValidWallpaperUrl`接受http/https/asset和空清除，拒绝空白/控制符/`);`等CSS闭合字符；壁纸blur滑块0–100。

**实际不足：** asset URL是Tauri派生值，不适合作为新持久路径；直接远程图URL会把请求、解码及大图成本交给渲染层。当前没有像素/体积上限的完整证据，属于需要补齐的资源边界，不因此断言已存在可利用漏洞。

**方案比较与选择：** 本地保存PathRecord，远程保存显式URL并由后台资源服务受限获取/解码；只把受限图像句柄交UI。与每帧加载原URL相比，可复用缓存、取消和清楚显示加载失败；不顺便增加自动壁纸取色。

**安全边界：** 网络仅因用户配置URL触发，http/https允许既有内网用途；拒绝脚本/data/file文本输入，文件访问只走用户选取路径。限制响应和解码像素、重定向次数、超时；gif不在后台无限播放。日志URL去凭据和敏感query。

**目标与数据流：** `G/src/settings/appearance.rs`、`G/src/theme/mod.rs`、`P/src/preview/thumbnail.rs`和app资源调度；选择/输入→验证→后台load/decode→generation匹配→background texture，Store只存来源与参数。

**实施小步：** ①定义Local/Remote/None来源；②用户提交后保留旧壁纸直至新图Ready；③失败提示不写假Ready；④新请求取消旧代次；⑤玻璃启用暂停绘制而不删来源；⑥清除时释放GPU资源。

**验收输入→结果：** 1. 选带空格中文路径png→正确显示且重启可读；2. URL超时/内容不是图像→保留旧壁纸并显示错误；3. 超过像素预算→ResourceLimit，不创建巨纹理；4. 快速A→B且A晚返回→仍显示B；5. 清除→None且纹理计数回基线。

**依赖与完成证据：** U02、P04/P06、U13；`cargo test -p aether-gpui --test ui_theme f017_`，用合成媒体与受控HTTP服务验证，不用私人远程图片当测试素材。

## F018 · 字体枚举选择和实时预览

**当前行为与证据：** `useSettingsSystemResources` 调 `list_fonts`，Rust扫描三个Fonts目录，以文件名去后缀当family；不是README提到的queryLocalFonts，也不是真实字体family枚举。Material0.3.0主题桥接和TextField有固定TypeRole family，外层font设置会被覆盖。

**实际不足：** 已证字体文件名不总等于family，ttc可能含多family；中文缺字、输入/菜单使用不同字体风险真实存在。仅测试设置字符串保存不能证明字体生效。

**方案比较与选择：** P06用系统字体API枚举可用family，U02统一font policy；对Material缺失hook维护最小固定revision补丁，只改变字体解析，不改事件或颜色。拒绝通过手画所有控件来绕开字体问题。

**安全边界：** 只使用系统已安装字体，不从字体选择框自动下载或执行文件；不可用family返回Missing并使用系统可读字体，保留requested值。原生/Kit文字字体的生命周期遵守库契约。

**目标与数据流：** `P/src/fonts.rs`→family list；`G/src/theme/font_policy.rs`→effective family；`vendor/gpui-kit-material/`字体hook→Material文字/真实输入/Kit主题；`G/src/settings/appearance.rs`显示requested/effective差异。

**实施小步：** ①枚举实际family去重排序；②选择只保存family稳定值；③patch所有直接family消费点及bridge；④提供“中文 A🙂123”预览；⑤主题切换和200%缩放再验；⑥patch保留license/upstream revision/diff。

**验收输入→结果：** 1. 选PingFang SC→按钮、菜单、输入、文件行同family；2. 配置已卸载字体→系统字体加原因，不崩溃且请求值保留；3. 选择ttc内真实family→能显示，不出现仅文件名无效项；4. Light→Dark→仍是所选family；5. 中文IME组合字体不跳变。

**依赖与完成证据：** U02、P06、U14；`cargo test -p aether-gpui --test ui_theme f018_`及真实排版截图；hook未覆盖输入/菜单时卡不能完成。

## F019 · 中文英文切换

**当前行为与证据：** `src/i18n/index.ts`内置zh/en、默认zh、fallback en，插值escapeValue=false交React输出；外观页有快速切换。remote dialog、语言管理、部分历史/关于页仍含硬编码中文，因此“资源存在”不等于全界面完整翻译。

**实际不足：** 动作名称、错误、计数和菜单若各写一份会漂移；旧资源不能简单字符串替换为Rust后保留全部插值语义。切语言重建输入view还可能丢草稿或打断IME。

**方案比较与选择：** 保留中英数据资源和稳定key，使用统一i18n owner；ActionId/Location不随语言变化。选择原子切换资源snapshot、保留输入entity，而不是重置整个workspace。

**安全边界：** 翻译是纯文本/受控格式，不执行HTML、脚本或shell；路径变量仅用于显示。缺key显示既定fallback并记录诊断，不能把错误code直接当用户指令或隐藏关键失败。

**目标与数据流：** `G/src/i18n/mod.rs`、`G/resources/zh.json`、`en.json`、`G/src/settings/appearance.rs`；language preference→资源revision→可见label更新，domain action与未提交draft不变。

**实施小步：** ①提取全部现有key/变量清单；②逐界面补硬编码文案；③校验中英key及参数相同；④日期/数值格式与字符串资源分开；⑤切语言先完成IME composition再更新label，不提交业务动作。

**验收输入→结果：** 1. 选择English→菜单/错误/设置均英文且选区不变；2. 缺少`count`变量→资源校验失败，不渲染错误句；3. 中文重命名草稿切英文→内容/光标不丢；4. 空搜索结果与空目录在两语言仍为不同提示。

**依赖与完成证据：** U13、U14；`cargo test -p aether-gpui --test ui_settings_i18n f019_`，保存key差集结果和七类设置+关键菜单实际截图。

## F020 · 跟随系统语言

**当前行为与证据：** `useSettingsAppearance::toggleFollowSystemLanguage`按navigator.language是否zh选zh/en；App effect只依赖theme.language/followSystemLanguage/i18n，没有 `languagechange`订阅。开关/启动时解析已实现，运行中系统语言变化没有闭环证据。

**实际不足：** 已证不会仅因外部语言偏好变化重新计算；用户显式选English和auto必须分开，不应被下一次系统通知覆盖。当前默认中文不能误改成默认跟随系统。

**方案比较与选择：** 平台提供系统语言快照及通知，UI仅在follow=true消费；无法即时通知的平台在应用恢复活跃时重取一次。禁止每几秒轮询系统语言或按全部非zh强制未来不支持语言。

**安全边界：** 系统locale是选择资源的标识，不拼文件路径加载任意模块。只映射已启用资源，未知语言落内置en并显示系统建议。语言变化不得更改文件名称、路径或操作计划。

**目标与数据流：** `P/src/appearance.rs` 系统偏好→`G/src/i18n/mod.rs` resolve→资源revision；`G/src/settings/appearance.rs`持有explicit language与follow两个字段，Store保存明确选择。

**实施小步：** ①定义resolved与explicit语言；②首次安装follow=false/zh；③开启follow读取当前系统；④订阅偏好事件并在关窗释放；⑤关闭follow保持当前resolved为显式值，之后系统事件不覆盖。

**验收输入→结果：** 1. follow=true系统zh→en→UI切en；2. follow=false显式zh系统变en→保持zh；3. 系统ja但未启用ja资源→en fallback，不假装日语；4. 关闭follow后重复系统通知→Store无无意义写入。

**依赖与完成证据：** U13、P09；`cargo test -p aether-gpui --test ui_settings_i18n f020_`，假系统事件精确测试和应用恢复时实际locale核对。

## F021 · 第三方语言包注册和管理

**当前行为与证据：** `registerLanguagePack(code, translation)`直接调用i18next `addResourceBundle`；语言管理列已有source/completeness/enabled元数据，导入按钮没有onClick并以不可用样式展示，文案说后续导入校验。应为partial，不是已完成文件导入器。

**实际不足：** 注册函数有用，但缺导入schema、参数校验与持久化闭环；`completeness`由数据声明可能不等于真实key覆盖率。把空壳按钮带入新产品容易被误认实现。

**方案比较与选择：** 本次保留数据资源注册及已注册语言展示，内置zh/en可切换；用户文件导入不在已有承诺内，保持“尚未支持”禁用或去掉无用按钮。若未来独立实施导入，采用校验后的JSON资源，拒绝可执行插件。

**安全边界：** code只能为受控语言标签；语言包不得带脚本、路径读取、URL执行或修改ActionId。占位参数必须匹配基准key，过大/过深数据给ResourceLimit。当前未证明语言包可利用漏洞，不能凭any类型直接标高危。

**目标与数据流：** `G/src/i18n/mod.rs` 的注册入口接受已验证资源，`G/src/settings/appearance.rs`展示实际覆盖率；Store保留公开语言偏好，不把资源内容混进全局theme任意对象。

**实施小步：** ①定义resource map与metadata分离；②计算真实缺key和参数差异；③注册不覆盖内建基线；④未注册资源禁用选择；⑤UI明确哪些是内置、已注册、待扩展；⑥未来导入需另卡与文件picker/存储权限。

**验收输入→结果：** 1. 注册具备完整key的测试语言→可选且切换正确；2. 错误参数或非法code→拒绝注册、当前语言不变；3. 只有metadata无资源→不可启用，不显示100%；4. 点击当前禁用导入→不出现伪成功toast。

**依赖与完成证据：** U13；`cargo test -p aether-gpui --test ui_settings_i18n f021_`。完成证据区分注册契约完成与文件导入未纳入，不把后者写成迁移已实现。

## F022 · 日语韩语德语完整翻译

**当前行为与证据：** `AVAILABLE_LANGUAGE_SLOTS`中ja/ko/de都是source=available、completeness=0、enabled=false，只有zh/en资源文件。当前是planned。

**实际不足：** 没有对应翻译内容、术语审校、实际布局或输入验收；给选项换国旗不能补这些缺口。Material当前无RTL与这些三种LTR语言无直接冲突，但仍需要字体与长度验证。

**方案比较与选择：** 本轮不偷偷生成三套机器翻译作为已支持语言；保留禁用扩展槽或只展示已可用语言。未来独立翻译任务需完整key/参数覆盖、文件管理术语校对和原生菜单/错误路径验收，再启用。

**安全边界：** 未启用语言不影响权限/删除确认文案；自动切系统ja时只用已有fallback，不能出现混杂未校对危险动作。显示名不能成为加载任意磁盘资源的路径。

**目标与数据流：** 当前只在 `G/src/settings/appearance.rs`与 `G/src/i18n/mod.rs`保留availability状态；未来资源目标明确为 `G/resources/ja.json`、`ko.json`、`de.json`，当前不创建空文件骗过检查。

**实施小步：** ①按真实资源生成available列表；②无资源时禁用并写“尚未提供”；③系统语言解析只选enabled资源；④在未来任务定义翻译人/审校/术语基线后才加资源与开关。

**验收输入→结果：** 1. 当前语言列表→ja/ko/de不显示已安装100%；2. 系统语言ja且follow=true→使用已说明fallback；3. 导入只声明de的metadata→拒绝启用；4. 内建zh/en仍可切换不依赖扩展槽。

**依赖与完成证据：** 迁移范围的诚实状态由U13验证，功能完整翻译无首版task；`cargo test -p aether-gpui --test ui_settings_i18n f022_`验证禁用与fallback。未来启用必须另立任务，不能用本条“保持未支持”证据宣称翻译完成。

## F023 · 真实本地目录读取

**当前行为与证据：** `list_directory_entries`使用read_dir遍历当前一级，检查取消token，单项metadata出错会返回整体Err，最后目录优先排序并返回整Vec；`list_directory`使用spawn_blocking。README/FEATURES“递归读取目录”的措辞不准确，浏览本身是一层读取。

**实际不足：** 全量返回拖慢首批显示，单项消失会拖垮整次读取，`to_string_lossy`把原始路径信息丢掉；旧签名轮询另外重复扫描。取消已经存在，不能误说完全没有取消机制。

**方案比较与选择：** 选择可取消Batch流、初始256条/容量8，Finished只给total/warnings；大目录按扫描顺序先显示读取中，UI完整后唯一排序。不选每条都发UI消息，也不在UI read_dir。

**安全边界：** 用户可浏览任意有权限路径，不新增固定根sandbox；路径保持OsString/PathBuf原bytes。symlink元数据保留链接身份；部分读失败不能伪装为空目录，防用户基于错误清单误写文件。

**目标与数据流：** `C/src/fs/list.rs::scan_local_directory`→DirectorySink→`G/src/services/directory_controller.rs`→PaneState→`project_entries`→view；RequestKey含tab/pane/generation，旧scope取消。

**实施小步：** ①原始路径与元数据DTO先定；②把单项消失转warning/skip；③有界批次和取消点；④UI分开Loading/Partial/Ready/Failed；⑤只有Finished完成排序；⑥watcher仅触发失效再扫描。

**验收输入→结果：** 1. 600项→256/256/88三批后Finished(total600)；2. 第300项扫描中消失→保留其余项目和warning；3. 导航A后B、A晚返回→只显示B；4. 无权限根→PermissionDenied且0批；5. 非UTF-8名→显示可替换但复制目标仍原bytes。

**依赖与完成证据：** C02、U04、U06、P08；`cargo test -p aether-gpui --test ui_navigation f023_`加core扫描测试，记录首批/终态顺序、取消和真实测试目录结果，不把假服务吞吐当实测。

## F024 · 文件元数据与权限信息

**当前行为与证据：** Rust `FileEntry`含格式化size/modified/created、可空added/last_opened、open_with/type等；列表不做逐项mdls，详情按需读取。DTO没有权限位字段，FEATURES“权限位已读取”的用户可见能力无证据；get_file_info的子项计数失败有返回0的路径。

**实际不足：** 格式化大小/日期不适合排序，未知与0被混淆会误导判断；精确权限展示未实现不能直接宣传。metadata和内容identity不同，不能靠显示时间证明对象未换。

**方案比较与选择：** 基础entry只保留原始byte、纳秒时间、kind、symlink与identity；昂贵open-with/mdls/目录统计在详情懒取。权限位作为明确可用字段再接，不为每行同步调用系统命令。

**安全边界：** 读取元数据失败不推断“无文件/大小0/可写”；写动作能力由服务执行时校验。符号链接展示不可把目标身份当链接自身；敏感路径的完整值只在用户打开属性时显示，常规日志脱敏。

**目标与数据流：** `C/src/domain/entry.rs`、`fs/metadata.rs`→`G/src/inspector/properties.rs`；基础scan给可选字段，selected key触发detail，结果带ObjectIdentity与generation，再格式化为当前locale。

**实施小步：** ①Option区分未知和零；②时间存原值并转换一次；③详情读取失败保留基本entry和错误；④权限字段必须有平台实际来源才展示；⑤列表sort不解析UI字符串。

**验收输入→结果：** 1. 空文件size=Some(0)→0B，目录None→未知；2. detail权限拒绝→显示“无法读取”而非0项；3. 时间含纳秒→排序使用原值且显示格式不影响；4. 权限位未提供→不显示伪造777/只读标志。

**依赖与完成证据：** C01/C03、U09；`cargo test -p aether-gpui --test ui_preview f024_`，真实空文件/受限目录/链接fixture和属性面板截图一并记录。

## F025 · 按扩展名分类文件类型

**当前行为与证据：** Rust `detect_mime`按name/is_dir分类；TS `resolveFileIconVariant`还按office/installer/design等扩展名映射图标。`file-icon.test.ts`明确Report.DOCX、archive.tar.gz→gz、README/.gitignore无扩展名。它不是读取文件内容的MIME鉴定。

**实际不足：** 两层分类可能分叉，名称伪装可误导打开/预览；现在Type和图标并不构成安全判断。若新实现为了分类读取每个文件内容，会引入明显I/O和隐私成本。

**方案比较与选择：** 采用core统一内容类别与UI展示variant映射，仍以扩展名为快速提示；默认图标可用时不做昂贵图标读取。文件可打开/可预览由capability/解码结果决定，不能由漂亮PDF图标保证可信。

**安全边界：** 名为invoice.pdf的非PDF只得到PDF提示图标，解码失败必须明确；文件名不可作为HTML/命令。链接保留链接标记，不追随去探测整目录目标。未见扩展名函数独立漏洞。

**目标与数据流：** `C/src/domain/entry.rs`内容类别、`C/src/fs/metadata.rs`分类，`G/src/explorer/file_row.rs`/`file_tile.rs`取只读variant；系统app icon经P04缩略图服务而非同步生成。

**实施小步：** ①迁移扩展表与优先级；②先判目录再扩展；③大小写规范化只用于比较；④unknown显示generic；⑤符号链接加overlay标记；⑥把旧测试转数据表驱动用例。

**验收输入→结果：** 1. Report.DOCX→document badge；2. `.gitignore`/README→无扩展名通用/文本类别，不越界；3. 假PDF→图标可提示但preview失败不崩溃；4. 文件夹叫photo.jpg→仍目录，双击导航。

**依赖与完成证据：** C01/C03、U06/U07；`cargo test -p aether-gpui --test ui_file_list f025_`，分类fixture与图标实际截图，不用截图颜色推断权限。

## F026 · 双击进入和上级导航

**当前行为与证据：** `useExplorerKeyboard::handleDoubleClick`在重命名同项时忽略；普通list/grid目录双击navigate，Miller目录由单击展开；remote-unknown被当可尝试目录。Cmd+↑与面包屑支持上级，根路径需要保持根。

**实际不足：** 同一双击可能与单选/重命名竞争，快速连续导航会迟到回写；字符串父路径对尾斜杠和Collection的语义易混淆。新版本不能把Miller双击无意义地重设根目录。

**方案比较与选择：** 按AppAction和Location能力路由：单击选择，双击/Enter对本地目录Navigate；Miller单击Folder展开右列。上级由Location解析器返回可选目标，不从显示面包屑文本切字符串。

**安全边界：** 进入目录只读取，不暗中执行文件；Remote路径不能落本地open；权限拒绝后保留目标和重试，不自动换到父路径让用户误以为进入成功。

**目标与数据流：** `G/src/actions/router.rs`→`DirectoryController::navigate`→`G/src/state/tab.rs/pane.rs`；纯Location父级函数属于domain定义，显示label不参与I/O。Miller入口归column_branch。

**实施小步：** ①定义OpenSelection与NavigateParent分支；②检测输入/IME和rename状态；③捕获EntryKey+revision；④导航取消旧scope；⑤新snapshot到达后更新标题、历史和focus；⑥失败显示目标错误。

**验收输入→结果：** 1. list目录双击→目标目录一请求；2. `/`按Cmd+↑→保持根且不重复历史；3. 正在编辑文件名双击→不打开文件；4. 无权限目录→权限状态而非显示旧条目为新目录；5. Miller目录单击→只增右列。

**依赖与完成证据：** U04/U05/U08；`cargo test -p aether-gpui --test ui_navigation f026_`，实际双击与键盘路径同目标验证。

## F027 · 后退前进导航历史

**当前行为与证据：** `navigateHistory`将current压back并清forward，replace不改栈，同路径/空路径不变；`goBack/goForward`移栈。测试覆盖不可变更新与空栈；当前函数对所有字符串trim，会破坏合法首尾空格路径的精确保真。

**实际不足：** 历史只存字符串，缺视图滚动/焦点状态；无界增长及目录删除后的行为需明确。文本编辑的trim不能应用于从OS得到的PathBuf，后者可能合法包含空格。

**方案比较与选择：** 每Tab存类型化NavigationEntry(Location、scroll anchor、focused key、view mode)，back/forward操作纯状态变换；输入框可验证空白，但文件选中导航不trim原路径。选择轻量session保留，不持有每页完整渲染树。

**安全边界：** 历史不是永久授权，重访仍经服务检查；不存在目录显示NotFound，不自动跳进同名替代目录执行写操作。历史持久化若启用用PathRecord，不把损坏字符串当路径。

**目标与数据流：** `G/src/state/tab.rs`导航栈→`DirectoryController::navigate`→snapshot→恢复anchor；back成功推进逻辑位置，读取失败保留错误页和可前进能力，不陷死循环。

**实施小步：** ①移植纯栈测试到Location；②保存离开页锚点；③同Location不重复push；④新导航清forward；⑤replace用于恢复不再push；⑥给会话历史明确上限并只丢最旧条目，值由U03统一确定。

**验收输入→结果：** 1. A→B→C→Back→B且Forward=C；2. B后新去D→forward清空；3. 当前路径合法末尾空格→往返原bytes不变；4. 历史目录已删除→NotFound并仍可Forward；5. 两Tab同路径→栈互不影响。

**依赖与完成证据：** U03/U04；`cargo test -p aether-gpui --test ui_navigation f027_`，记录旧navigation-history测试的逐项映射及实际滚动恢复。

## F028 · 面包屑点击路径编辑复制

**当前行为与证据：** `ExplorerShell`有路径文本编辑、导航按钮和复制；ExplorerView从pathSegments构建可点击层级，remote有单独buildRemotePath。path-helpers测试涵盖空格、`#?`编码和远程连接ID。

**实际不足：** 使用分割后的显示字符串恢复目标会损坏非UTF-8路径或误处理remote编码；长路径挤占搜索和操作按钮。当前复制是显示路径字符串，必须与文件URL剪贴板语义分开。

**方案比较与选择：** 每个crumb持有真实Location与显示label；宽度不足折叠中段为可展开菜单，保留根和末段。编辑框是显式解析入口，Enter提交、Escape还原；不把点击crumb转成再解析字符串。

**安全边界：** 解析拒绝NUL与未知scheme；本地用户可输入合法任意路径，不能新增只限home限制。URL/路径复制只写剪贴板文本，不打开shell；显示损失的本地bytes不可再拿复制文字执行批量动作。

**目标与数据流：** `G/src/navigation/breadcrumbs.rs`、`location_editor.rs`、`P/src/clipboard.rs`；crumb selection→typed navigate；输入→Location解析/错误；Copy→write_text，EntryKey保持独立。

**实施小步：** ①建crumb列表绑定Location；②加入中段折叠和键盘菜单；③输入状态draft/composing/valid/error；④Enter仅composition结束后提交；⑤失败保留draft；⑥复制成功反馈不触发导航。

**验收输入→结果：** 1. `/tmp/中文 空格/a`点父crumb→精确父路径；2. 输入含NUL→错误、不调用服务；3. Escape→原路径和历史不变；4. 远程`#draft?.txt`只编码一次；5. 900px窗口超长路径→末段可见且搜索/关闭未被挤走。

**依赖与完成证据：** U04/U15、P02；`cargo test -p aether-gpui --test ui_navigation f028_`，剪贴板读回与中英长路径实际截图。

## F029 · 显示隐藏文件

**当前行为与证据：** 默认 `showHiddenFiles=false`；Rust扫描对 `name.starts_with('.')`过滤，设置与Cmd+Shift+.可切换。目录签名和remote列目录也收到showHidden；它表示点名前缀，不等于所有macOS隐藏属性。

**实际不足：** 过滤规则若扫描、缓存、UI各自实现会出现开关无效或旧快照复现隐藏项；当前文案若笼统写“所有隐藏文件”会超出实际规则。隐藏项选中后关开关，不能继续对看不见的选区执行写入。

**方案比较与选择：** 沿用点名前缀语义作为首版，Location查询参数统一传递；不新增macOS所有隐形属性探测。切换生成新数据revision和投影，选区与新可见集合求交；比只在画面上隐藏节点更可靠。

**安全边界：** 隐藏是显示偏好，不是访问控制。敏感文本保护仍由preview规则承担，显示`.ssh`不代表允许自动预览密钥。错误缓存不得泄漏上一个pane的隐藏选择。

**目标与数据流：** `C/src/fs/list.rs`处理基础规则，`G/src/services/directory_controller.rs`带show_hidden，`G/src/explorer/projection.rs`接FilterSpec，`G/src/state/selection.rs`收敛选区。

**实施小步：** ①单一ToggleHidden action；②保存偏好并更新活跃scope；③缓存键含隐藏规则；④迟到旧规则批次丢弃；⑤对消失选中清selection/focus并取消对应preview；⑥帮助文案说明点名规则。

**验收输入→结果：** 1. `a/.hidden/.DS_Store`默认只见a；2. 开启后3项、选.hidden再关闭→选区空且Trash禁用；3. 开关快速两次旧批次后到→最终仍隐藏；4. 显示密钥文件→文本preview仍Denied。

**依赖与完成证据：** C02、U04/U05/U06；`cargo test -p aether-gpui --test ui_navigation f029_`，检查实际查询参数与显示/选区一致。

## F030 · 列表四列与三态排序

**当前行为与证据：** `FileListView`四个表头为名称、修改日期、大小、类型，`handleSort`支持asc/desc/取消；size/modified默认首次desc。文件行渲染与表头宽度使用不同配置，列表有min-width760；旧测试主要覆盖字符串解析而非实际表头交互。

**实际不足：** 只迁表头图标容易让显示箭头和实际排序不同步；窄窗口开启侧栏预览后名称列可能被挤掉。旧row/表头独立布局可产生对齐偏差。

**方案比较与选择：** Kit DataTable管理列宽/表头/滚动，唯一project_entries执行排序；不让TableDelegate和业务各排序一遍。保留首次方向差异及三态，明确取消回目录优先名称默认序。

**安全边界：** 表头排序只改投影不操作文件；行变位置后菜单和选择必须仍按EntryKey绑定，不能将旧index用于删除。列label是资源文本，字段ID固定。

**目标与数据流：** `G/src/explorer/list_view.rs`、`projection.rs`、`file_row.rs`；HeaderClicked(key)→SortSpec revision→后台project_entries→同generation结果→表头状态与行顺序原子更新。

**实施小步：** ①固定列ID/name/modified/size/type；②共享列宽与RowMetrics；③三态转换纯函数；④DataTable sort事件只更新Spec；⑤不足宽时允许横向滚动、名称保留最小宽；⑥未知值显示不参与字符串比较。

**验收输入→结果：** 1. size三击→desc/asc/default与箭头一致；2. 排序中选中A→A的新行仍selected；3. 900×600加预览→名称和操作可达，表头不越界；4. 过期排序结果→不覆盖最新表头选择。

**依赖与完成证据：** U05/U06；`cargo test -p aether-gpui --test ui_file_list f030_`，真实三击表头录像和列对齐截图，纯Spec测试不能代替实际点击。

## F031 · 列表四档密度

**当前行为与证据：** `DENSITY_HEIGHTS`为ultra28/compact36/normal44/relaxed60，另加8px gap；FileItemRenderer会随密度缩小图标和文字，设置页百分比是展示描述。默认normal来自缺省分支，不能把90%当几何计算来源。

**实际不足：** 多处高度/间距不一致会让虚拟offset与实际行分离；极致密度若缩小全部控件会导致文字难读和命中区重叠。现listoffset只随path测量，密度变更位置正确性待验。

**方案比较与选择：** 使用RowMetrics唯一计算内容高、gap、pitch和字体；保留四档数据行高度，主文字至少13px，设置/对话框不跟着缩放。要更密就减少空白，不裁掉Material输入或按钮触控区域。

**安全边界：** 小命中区会误触相邻文件动作；操作按钮不能超出行覆盖下一行。density输入只接受枚举，未知值恢复normal并在导入报告说明；不让任意负高进入layout。

**目标与数据流：** `G/src/explorer/row_metrics.rs`→list/selection/marquee/scroll共用，`G/src/settings/appearance.rs`→Store→density revision→重新计算可见范围与anchor。

**实施小步：** ①保留28/36/44/60内容高并明确新gap；②写测量函数；③font/scale变化同样更新metrics；④切密度保留第一可见entry；⑤行内rename采用可容纳真实输入的编辑浮层；⑥实测focus ring不裁切。

**验收输入→结果：** 1. 中段切normal→ultra→相同anchor仍可见；2. 200%文本→行高满足文本且无重叠；3. 无效density=tiny→normal；4. 点击第N行右侧动作→目标永远N而非N+1。

**依赖与完成证据：** U02/U06；`cargo test -p aether-gpui --test ui_file_list f031_`，四档100%和最小窗口200%截图，标注最终pitch而非仅设置枚举。

## F032 · 列表checkbox和序号列

**当前行为与证据：** `FileListView`用showCheckboxCol/showSortCol决定列；表头全选取 `currentLevelFiles.every(selected)`，someSelected取全局选区长度；序号按当前排序后index+1，分组时各组局部编号。HTML checkbox用indeterminate表达部分选中。

**实际不足：** 全局选区包含不在当前pane的项时，someSelected可能错误；分组序号语义未明确，不能用序号作为EntryKey。极致行高套大MaterialCheckbox会侵占邻行。

**方案比较与选择：** checkbox只绑定当前pane selection；表头状态由当前可选集合交集计算。序号统一为当前过滤后可见文件序列的1-based全局序号，组头不计数；这是消除分组局部重复编号的可见改进。

**安全边界：** checkbox click必须停止触发行open/drag；序号仅显示，不进入操作请求。未加载完整目录时全选入口需显示“选择已加载N项”，防用户误以为全目录已纳入。

**目标与数据流：** `G/src/explorer/list_view.rs`、`file_row.rs`消费ProjectedEntryKeys，`G/src/state/selection.rs`提供tri-state；设置只保存列可见偏好，不持第二份selection。

**实施小步：** ①计算visible_count/selected_visible_count；②None/Some/All明确；③启停列不改选区；④header点击发SelectAllVisible/Clear；⑤compact数据行用合适Kit选择基础，Material设置checkbox保持真实控件；⑥读屏标签含文件名。

**验收输入→结果：** 1. 5项选2→mixed；2. 隐藏checkbox列再显示→仍选2；3. 两组共6文件→序号1–6且组头无号；4. 别的pane选10项→当前空pane header不mixed；5. checkbox点击→open请求0。

**依赖与完成证据：** U05/U06；`cargo test -p aether-gpui --test ui_file_list f032_`，tri-state树断言和真实点击/无障碍截图。

## F033 · 普通列表虚拟滚动

**当前行为与证据：** `visibleRange`仅displayMode=list、groupBy=none、count≥80启用，overscan10，fallback viewport高600，offset来自DOM测量；FileListView切slice并加上下spacer。数据Map解决部分O(n)选择查询，但不等于整条渲染路径有界。

**实际不足：** 79/80阈值切换、密度变化和窗口resize可能造成跳动；visibleRange若start≥end返回null，分支会全量渲染。该代码路径已证，实际触发频率待验；不能只承诺GPU能处理。

**方案比较与选择：** 使用发布Kit DataTable/虚拟list的容器机制统一所有规模，不保留自制DOM spacer分支。保持按EntryKey锚点恢复；空/过期范围显示空可见窗并重算，不退回创建全部行。

**安全边界：** 巨目录导致内存/主线程耗尽是资源风险，counter必须证明有界；复用行的事件闭包不得残留旧entry，避免点击当前行执行旧目标。显示裁剪不改变完整查询数据owner。

**目标与数据流：** `G/src/explorer/list_view.rs`、`row_metrics.rs`、`projection.rs`；viewport/scroll→range→只构造range行→stable key绑定动作；metrics revision变化重新算range。

**实施小步：** ①读锁定DataTable API；②导入10k/100k假entry；③counter区分数据总数与实例化数；④按Key实现scroll-to；⑤窗口/密度变化保anchor；⑥测试空range不走full-render。

**验收输入→结果：** 1. 10000项高600/pitch40/overscan两侧10→可见行最多35（按实际容器策略记录）；2. 第9000项scroll-to→正确Key出现；3. resize使旧range越界→重算，不建10000行；4. 79→80→81不跳回顶部。

**依赖与完成证据：** U06、性能卡；`cargo test -p aether-gpui --test ui_file_list f033_`，render计数与滚动截图；帧时/峰值内存另由统一性能基线证明。

## F034 · 分组列表虚拟化

**当前行为与证据：** `FileListView`在groupBy不为none时逐组 `files.map`，`useExplorerState`明确返回visibleRange=null。当前planned；它是新迁移首版必做性能补齐，不是已有实现。

**实际不足：** 10k文件开启分组便失去普通列表虚拟化，组数多又增加标题节点；只给每个组单独scroll会改变滚动和Shift选择语义。组头不能误算文件数量。

**方案比较与选择：** 扁平 `GroupHeader|EntryRow`加变高virtual list，只有一个垂直scroll owner；不选每组完整渲染，也不把全部组分别装DataTable。统一索引保存entry index与render slot的映射。

**安全边界：** 可见slot并非可操作对象；组头必须无FileEntry key和写capability。全选/范围选若包含标题会误计或误定目标。大投影在后台取消检查，不能分组时冻住退出与取消按钮。

**目标与数据流：** `G/src/explorer/grouped_list.rs`消费 `projection.rs::project_entries`的组头索引，`row_metrics.rs`给header/entry高度，selection只读EntryKey序列。

**实施小步：** ①先写扁平化与prefix-height索引；②用发布可变高虚拟容器；③定义scroll-to-key跳过header；④组切换保首可见entry；⑤header文本/数量更新不重建所有条目；⑥旧projection结果丢弃。

**验收输入→结果：** 1. 6文件2组→8渲染slot但全选6；2. 10000文件100组→实例化数随视口不随总数线性增长；3. shift跨组→只选择两端间文件；4. 空组→不渲染标题；5. 过滤消灭当前组→锚点移到最近有效entry。

**依赖与完成证据：** U05/U06；`cargo test -p aether-gpui --test ui_file_list f034_`，普通与分组对照counter和手工跨组范围选择。未实现此项不能把“列表已虚拟化”作为整个列表模式完成证据。

## F035 · 自适应网格浏览

**当前行为与证据：** `GridView`用auto-fill/minmax，cell宽高取普通与独立媒体尺寸的最大值；每组map全部文件，FileItemRenderer在cell中按普通/媒体尺寸画tile。当前并没有FEATURES所述自动2×2跨度。

**实际不足：** 数据量与元素数成正比；resize后列数、键盘顺序、框选和缩略图请求缺共享几何owner。按视觉误认2×2重建会改变已存在独立尺寸语义。

**方案比较与选择：** 选择规则cell网格+行虚拟化，保留媒体内容尺寸在cell内；不采用无约束masonry，因为会加重键盘和范围选择复杂度。列表/网格共用ProjectedEntryKeys，切视图只换布局。

**安全边界：** tile显示标题可能截断，事件必须携原EntryKey；缩略图失败只能退图标，不伪造另一文件内容。全部文件不应因进入网格而触发内容加载。

**目标与数据流：** `G/src/explorer/grid_layout.rs`→row indices/rects→`grid_view.rs`→`file_tile.rs`；viewport结合pitch得到range，geometry同样供marquee/drag/keyboard。

**实施小步：** ①实现纯列数/矩形函数；②规则cell存entry Key；③resize用首可见key恢复；④选区状态与列表共享；⑤缩略图按range请求；⑥空状态在容器外显示。

**验收输入→结果：** 1. 内容宽600、cell180、gap16→3列；2. 宽350→1列且无横向溢出；3. 列表选A/C再网格→同两Key选中；4. 长中文名→标题可截断但复制路径仍完整；5. 图片失败→同tile图标/错误不变成空洞。

**依赖与完成证据：** U06/U07；`cargo test -p aether-gpui --test ui_file_grid f035_`，两种宽度真实render及view切换选区检查。

## F036 · 网格普通与媒体独立尺寸

**当前行为与证据：** `mediaGridLinked`默认true，独立时FileItemRenderer分别取mediaGridWidth/Height。`AppearanceSettings`普通宽高100–400，媒体独立滑块实际100–800；当前草案若统一成400会删用户现有上限。

**实际不足：** 修改普通尺寸与联动解除/恢复的取值规则不清会丢媒体偏好；最大800在小窗口可超出内容宽。网格cell取max虽便于规则布局，也可能造成普通卡片周围大空白，应让用户清楚结果。

**方案比较与选择：** 保留独立媒体requested尺寸100–800，联动时effective=普通值但不删独立值；重新解除恢复原独立值。渲染effective width受当前内容宽约束，requested值仍保存；不用改变最大设置值来掩盖小屏问题。

**安全边界：** 参数必须有限正数且在范围；实际纹理尺寸还受缩略图像素预算，800逻辑像素不代表解码原图。缩放/DPI改变重发正确key，旧尺寸结果不能覆盖新请求。

**目标与数据流：** `G/src/settings/appearance.rs`→Store requested；`G/src/explorer/grid_layout.rs`解析effective；`thumbnail_binding.rs`将effective×DPI转有上限PreviewRequest。

**实施小步：** ①分别保存normal/media/linked；②写effective解析纯函数；③toggle不丢hidden independent值；④resize/DPI只改layout generation；⑤cell命中用内容与交互范围同一约定。

**验收输入→结果：** 1. 独立媒体800/400→大tile可用且设置仍800；2. linked开启后normal180→effective媒体180、原800偏好保留；3. 解除→恢复800并适应当前宽；4. 输入801/NaN→拒绝；5. 高DPI请求→受像素预算限制不加载原图。

**依赖与完成证据：** U02/U07/P04；`cargo test -p aether-gpui --test ui_file_grid f036_`，普通/媒体差异、恢复及900px窗口截图。

## F037 · 网格宽高间距参数

**当前行为与证据：** 外观页普通gridWidth/gridHeight为100–400，gridGap为4–64、滑块step4，默认180/180/16；GridView使用最大cell行高和CSS gap。旧gridSize仍作为部分字段缺失时的兼容读取。

**实际不足：** 只限制UI滑块不能防导入异常值；迁移后若保留gridSize与新宽高并行生效会形成双owner。拖动滑块每像素写Store会造成无意义写入和频繁布局。

**方案比较与选择：** 新schema只保存独立width/height/gap，旧gridSize仅导入时一次归一；拖动本地预览，松开或键盘提交后保存一次revision。间距保留4的步长，宽高按像素整数。

**安全边界：** 0、负数、NaN、超大值不得进入除法/列数计算，至少1列；布局只影响显示不改变选区对象。未见独立漏洞，主要损害是渲染异常和大量资源分配。

**目标与数据流：** `C/src/settings/normalize.rs`做导入归一，`G/src/settings/appearance.rs`draft→`G/src/explorer/grid_layout.rs`预览→Store提交；所有views共享同一effective设置snapshot。

**实施小步：** ①校验范围与整数；②旧单size填缺失宽高；③slider/key数值输入共用草稿；④拖动过程只更新预览revision；⑤完成后保存、失败可重试；⑥宽度不足不产生0列。

**验收输入→结果：** 1. 100/400/gap4→实际矩形无重叠；2. gap64→列数按公式减少；3. 导入gridSize220且无width/height→两者220，导入一次后无旧字段；4. 拖动30事件→一次Store提交；5. 宽50内容→仍1列并裁/缩有效宽。

**依赖与完成证据：** U02/U07/C11/C12；`cargo test -p aether-gpui --test ui_file_grid f037_`，参数边界矩形断言与保存请求计数。

## F038 · 网格虚拟化

**当前行为与证据：** `GridView`每组对所有files.map；没有visibleRange，`FeedLayout`上游也明确无虚拟化。当前planned，但属于迁移首版必须补齐的性能能力。

**实际不足：** 图片/视频tile的资源需求随目录增长；仅缓存asset URL不限制真实图片解码、video元素和GPU纹理。普通网格可滚动不能证明10k媒体目录可用。

**方案比较与选择：** 以固定pitch虚拟“行”，行内构建有限tile；分组头成为同一滚动序列的变高slot。相比自建二维可见树更简单，相比FeedLayout全量children有可检验的资源上限。

**安全边界：** 来自用户目录的媒体可能极大/损坏；可见范围只是请求优先级，解码还需平台限制。取消离屏pending请求但不错误释放仍被另一窗口引用的共享缓存。

**目标与数据流：** `G/src/explorer/grid_view.rs`、`grid_layout.rs`、`thumbnail_binding.rs`；scroll→visible row range→tile keys→去重PreviewRequest，平台Ready→按identity/key/generation检查后绑定。

**实施小步：** ①固定overscan行数并写预算；②render counter；③每Key请求去重/共享cache；④离屏取消未开始项；⑤内存预算采用LRU由资源服务维护；⑥空range不会调用全量children。

**验收输入→结果：** 1. 10000条3列、视口3行、两侧各2行overscan→最多21tile；2. 同key两次render→只一个pending请求；3. 快速滚过1000项→未开始离屏项取消，队列不线性留存；4. 坏图→有限失败状态且其余图继续；5. 改列数→选区Key不变。

**依赖与完成证据：** U07、P04、性能卡；`cargo test -p aether-gpui --test ui_file_grid f038_`，tile/request/texture计数与实际10k图库测量分别记录。

## F039 · Miller多级分栏浏览

**当前行为与证据：** `ColumnView`逐allColumns绘制，每列独立overflow-y但files全量map；`resolveColumnPathsAfterFolderSelection`保祖先、替换后代，文件选择裁后代，测试覆盖这些规则。selection hook对remote folder却直接navigateToPath，和本地分支行为不同。

**实际不足：** 列下标作为来源参数容易在异步重排后失效；右侧旧列加载/选区可能残留。remote“有列缓存”不代表交互与本地完整同构，需U15实测，不能沿旧宣称跳过。

**方案比较与选择：** 每列PaneState独立scope、selection和scroll；ColumnBranch保存有序pane ID；本地/remote都调用DirectoryController对应producer。比按basename推断父列可靠，也不会为一个子列展开取消所有兄弟请求。

**安全边界：** 空白新建/拖放目标必须是所点pane Location，不是最右列或Tab根。失效列不能保留写capability；集合根本身无本地写目标，集合中的本地目录可展开。

**目标与数据流：** `G/src/explorer/{column_branch,column_view,column_pane}.rs`、`G/src/state/pane.rs`；SelectFolder(pane,key)→裁后代/cancel_scope→新Pane→Batch→独立虚拟列表。

**实施小步：** ①迁旧纯分支测试；②把column index替为稳定ID；③每列独立generation；④删除后代同步取消preview与focus；⑤每列虚拟化；⑥U15才接真实remote全流程。

**验收输入→结果：** 1. root/A/B后在root选C→只剩root/C；2. A列选普通文件→裁其右侧列且preview指该文件；3. 旧B结果晚到→不能重新插列；4. 子列空白新建→目标子列目录；5. Collection收藏中展开本地folder→真实Local分支。

**依赖与完成证据：** U08，remote部分U15；`cargo test -p aether-gpui --test ui_miller_columns f039_`和三级真实导航录屏，按本地/远程分别记录结果。

## F040 · 分栏宽高参数

**当前行为与证据：** `columnWidth`默认280范围200–600，`columnHeight`默认60范围40–120；ColumnView设每列width，FileItemRenderer的column布局使用高度配置，整列横向滚动。参数与列表密度不是同一设置。

**实际不足：** 列头、行高、选中背景和虚拟range若只改其中一处会错位；600px三列需要横滚，不能强行压缩到每列200以下。缩放200%与长名会超出固定height。

**方案比较与选择：** 独立ColumnMetrics作为RowMetrics的分栏配置来源，保留横向滚动与单列纵向虚拟化；不让列表ultra模式影响Miller行。超出窗口仍保留用户请求宽度并允许横滚。

**安全边界：** 不可信导入必须范围校验；命中与拖放使用effective rect。把视觉压缩但仍用旧rect会把文件移入错误列，需作为操作安全回归而非纯外观问题。

**目标与数据流：** `G/src/explorer/row_metrics.rs`、`column_pane.rs`、`column_view.rs`；settings revision→各列metrics→range/hit-test→保持每列独立scroll anchor。

**实施小步：** ①定义column width/height有效值；②虚拟容器与tile读同值；③font scale增加最小内容高；④调宽后横向使活跃列可见；⑤拖动参数末尾一次保存；⑥不重读目录。

**验收输入→结果：** 1. width600三列→横滚可达第三列；2. height40→行不重叠、focus ring可见；3. 改height120→选中Key及首可见anchor保持；4. 导入width199→验证错误；5. 参数改变后folder drop→命中正确列。

**依赖与完成证据：** U08/U02；`cargo test -p aether-gpui --test ui_miller_columns f040_`，200/600宽与40/120高组合截图和hit-test断言。

## F041 · Miller子列文件预览

**当前行为与证据：** BUG.md记录第二级以后无法正确预览。当前 `useExplorerState`已把columnFilesCache合并进lookup，说明部分修复逻辑存在；仍未见完整原生UI回归证据，本章把“已报告缺陷、当前是否仍必现待验”分开，不仅靠旧BUG断言现状。

**实际不足：** selected IDs、last selected、inspectorSourceFile与来源列若分离，预览会错绑根文件或旧列同名文件。单元测试列分支函数不能证明媒体实际指向正确路径。

**方案比较与选择：** preview只从active pane selection.focused_key解析，不在所有列里按文件名搜索；结果key包含scope、entry identity和preview generation。比给根lookup再加零散例外更直接消除来源歧义。

**安全边界：** 错绑可能显示另一目录敏感内容或令用户操作错误文件；preview自身仍执行敏感文本规则。切选后旧媒体必须停止，旧错误也不能覆盖新面板。

**目标与数据流：** `G/src/state/pane.rs`→`G/src/inspector/preview_controller.rs`→P preview服务→`G/src/platform/native_host.rs`/preview_view；pane销毁立即cancel并关闭原native handle。

**实施小步：** ①造root/child/deep三层各same.txt且内容不同；②在SelectionChanged带pane ID；③controller解析精确EntryKey；④返回按identity/generation验证；⑤取消关闭media；⑥将原BUG四步作为固定手工用例。

**验收输入→结果：** 1. 第三列same.txt→显示第三层内容和路径；2. 立刻选根same.txt、子预览后到→仍根内容；3. 删后代列→旧预览清空并停播；4. 子文件敏感Denied→显示拒绝而非根目录文件；5. Cmd+I/空格与点击均同目标。

**依赖与完成证据：** U08/U09、P04；`cargo test -p aether-gpui --test ui_preview f041_`，截图同时包含列路径、文件名、内容唯一标记及Quick Look目标。

## F042 · 单选Cmd多选Shift范围

**当前行为与证据：** `handleSelectFile`普通单选、Cmd/Control切换；Shift取selectedFileIds末项作为起点并把范围与旧选区合并。`file-selection.test.ts`覆盖去重、stale ID和末项focus，但没有证明持久anchor；Miller currentLevelFiles可能不是来源列列表。

**实际不足：** 连续Shift时anchor随结果变化、无法自然缩小范围，子列范围可能无效。多选数组末项兼当focused/anchor让三个概念互相污染；隐藏项选区可能继续参与动作。

**方案比较与选择：** SelectionState明确selected_keys、anchor、focused_key、pane；普通Shift替换anchor到目标的连续范围，Cmd+Shift才与原集合求并。保留Cmd切换且记录这是对旧“总是union”的明确交互修正，不静默改变未说明规则。

**安全边界：** 批量写操作只消费当前pane已确认可见选择快照；过滤隐藏后与可见集合求交。Key失效不能转用同index下一项；输入/IME不应触发文件选择。

**目标与数据流：** `G/src/state/selection.rs`纯reducer→`G/src/workspace/selection_binding.rs`→view/toolbar/preview，唯一可见有序Key输入来自project_entries，列分支独立。

**实施小步：** ①移植纯lookup与stale测试；②定义四种modifier事件；③单击设anchor/focus；④Cmd移除anchor时选择明确的新锚或None；⑤shift按当前顺序；⑥sort保Key、filter求交；⑦聚合按钮读取同一结果。

**验收输入→结果：** 1. `[a,b,c,d]`click b再Shift d→b/c/d，再Shift c→b/c；2. Cmd click d→切换d且其它不变；3. 两列同名不同Key→范围不跨列；4. sort逆序→selected同Key；5. 删除focused文件→无错误替代对象，focus按明确邻项规则恢复。

**依赖与完成证据：** U05/U08；`cargo test -p aether-gpui --test ui_selection_actions f042_`，必须测试连续收缩/扩张、过滤和列隔离，不只测单次click。

## F043 · 框选与Cmd追加

**当前行为与证据：** `src/components/explorer/useExplorerSelection.ts:112–175`在空白处按下后记录矩形；超过5px进入拖选，逐个DOM文件节点取rect判相交；Cmd/Control把相交ID并入旧选区。松开由全局监听清理。

**实际不足：** DOM只包含已渲染行，虚拟列表中视口外对象无rect；滚动后的坐标、跨Miller列和窗口失焦可能留下旧选框。每次移动扫描所有挂载节点增加主线程工作。

**方案比较与选择：** 选择以同一布局投影计算命中，文件行只上报有效pane/key/bounds；保存按下时的base selection，Cmd拖选始终与该base求并，不能与上一次框选结果求并导致缩框失效。超过阈值才进入marquee，普通空白单击清空选择。

**安全边界：** 只在当前pane、当前过滤结果内选取对象；框选过程不能触发拖放执行。退出窗口、Escape、切换标签清理状态。动作快照来自最终selected keys，不能来自绘制矩形内残留对象。

**目标与数据流：** `G/src/views/interaction.rs`的PointerState/Marquee与`files.rs`布局共用坐标；最终结果写`state/selection.rs`。虚拟滚动用行高/列数计算逻辑索引，再与可见投影相交。

**实施小步：** ①保留base与起点pane；②设置移动阈值；③将scroll offset计入逻辑rect；④处理Cmd合并和普通替换；⑤mouseup/outside/Escape清状态；⑥为列表、网格和分栏分别验收。

**验收输入→结果：** 1. 框a/b后缩到a→只剩a；2. 已选c再Cmd框a→a/c；3. 按住滚动跨虚拟边界→选到逻辑范围内条目；4. 在第二列框选→第一列不进入操作快照。

**依赖与完成证据：** U07/U08；纯selection测试加实际指针事件runner，记录pane、起终坐标、最终Key集合；截图只能证明选框绘制，不能代替事件断言。

## F044 · 文件与空白右键菜单

**当前行为与证据：** `src/components/explorer/ContextMenu.tsx`按文件或空白上下文提供打开、复制、剪切、粘贴、重命名、压缩、废纸篓、新建和扩展动作；`useExplorerFileOperations.ts`负责执行。右键未选项与多选已有项应保留不同选择语义。

**实际不足：** 每个菜单项直接绑定不同hook，容易与工具栏、快捷键的可用性和目标不一致。空白菜单在Miller子列容易取Tab根目录；右键多选项目可能意外丢失其余选择。

**方案比较与选择：** MaterialMenu提供视觉和键盘行为；动作统一进入现有Explorer方法和core操作计划。打开菜单时冻结目标pane与选择快照，点已选项保留多选，点未选项先单选。空白菜单冻结该pane Location。

**安全边界：** Remote/Collection没有本地写目标时禁用新建、粘贴和废纸篓；不能把禁用仅当颜色。执行前重新验证source identity，菜单打开后对象消失必须报告而不是选择同名替代项。

**目标与数据流：** `G/src/views/operations.rs`菜单→`prepare`→`C/src/operations`计划确认→统一TransferManager；显示与禁用来自EntryCapabilities及当前任务状态。

**实施小步：** ①列出文件、目录、空白、多选四种上下文；②同一动作复用handler；③固定右键选择语义；④建立唯一overlay；⑤补Escape/点击外部关闭；⑥原生菜单模式复用动作目录。

**验收输入→结果：** 1. a/b已选，右键a复制→两项；2. 右键c→仅c；3. 子列空白新建→子列目录；4. 远程文件菜单不提供可执行的本地删除；5. 取消菜单不触发任何文件写入。

**依赖与完成证据：** U10/C05；实际菜单事件需断言操作预览中的真实source与destination，保存浅深色菜单截图。

## F045 · 系统右键菜单模式

**当前行为与证据：** `src/components/explorer/system-context-menu.ts`使用Tauri Menu/Submenu/PredefinedMenuItem构建原生菜单，设置`useSystemContextMenu`切换。它是应用自己的NSMenu，不是Finder私有菜单注入。

**实际不足：** 两套菜单结构易漏掉动作，切换主题与多选时还可能读取不同的状态快照。系统菜单回调晚于窗口或pane销毁，需要避免悬空UI引用。

**方案比较与选择：** 使用平台NSMenu适配器，把与Material菜单相同的可用动作传入；回调仅携带动作ID与冻结上下文，返回GPUI主线程后再校验窗口。保留原生键盘/系统外观，让设置真正改变右键菜单实现。

**安全边界：** 系统菜单不能绕过操作预览、冲突选择、AI确认、导入扩展信任或remote只读边界。显示路径是摘要，执行仍使用Lossless PathBuf/Location。

**目标与数据流：** `P/src/menu.rs`拥有NSMenu生命周期；`G/src/views/interaction.rs`选择Material或native呈现；两条路径回到`views/operations.rs`同一执行入口。

**实施小步：** ①提取可用动作集合；②平台建立菜单及nested submenu；③主线程popup并回传选择；④保留上下文直到菜单关闭；⑤处理中途窗口关闭；⑥保存设置后下一次右键立即生效。

**验收输入→结果：** 1. 模式开关后真实NSMenu出现；2. 两模式同一多选的菜单可用项一致；3. native重命名仍打开Material确认；4. 菜单期间关闭窗口不崩溃；5. 英文系统/应用设置下菜单文案符合应用locale。

**依赖与完成证据：** P05/U10；平台native smoke和两种菜单真实操作记录，不能用全局应用菜单截图替代上下文菜单验收。

## F046 · 打开方式子菜单背景

**当前行为与证据：** `BUG.md`记录旧WebKit嵌套菜单背景问题；`ContextMenu.tsx`的打开方式子菜单在父overlay上再加模糊/透明表面。缺陷状态需以新应用实际渲染判断，不能仅关闭旧BUG条目。

**实际不足：** 子菜单继承透明度和裁剪边界可导致文本背景透穿、阴影被裁、光标从父项移到子菜单时关闭；打开多个overlay还会使Escape只关闭其中一个。

**方案比较与选择：** 采用MaterialMenu既有子菜单机制和统一surface/elevation，不移植WebView的backdrop-filter。选择可读的tonal背景并只在真正需要时使用原生窗体材质；透明度设置不降低菜单文字对比度。

**安全边界：** 应用名称来自NSWorkspace，作为文本显示，不能渲染为markup。菜单项绑定应用bundle URL而不是显示名称；同名应用不会混淆实际打开者。

**目标与数据流：** `G/src/views/operations.rs`拿到`P/src/workspace.rs`应用候选后生成submenu；overlay由Kit/Material管理，主题从`theme/mod.rs`读同一ColorRole。

**实施小步：** ①创建至少5个候选应用的菜单；②检查父层与子层的surface、z-order和圆角；③测窗口右下角的翻转；④处理pointer跨间隙；⑤浅深色和glass模式分别截图；⑥点击候选实际调用open_with。

**验收输入→结果：** 1. 深色壁纸上子菜单文字有稳定底色；2. 靠右边缘展开仍在窗口内；3. Escape同时清掉menu owner；4. 同名不同bundle候选执行选择的bundle；5. 点击外部不会打开文件。

**依赖与完成证据：** U02/U10/P03；截图与真实open_with fixture日志一起记录，视觉合格与执行正确分别判定。

## F047 · 同窗口拖到文件夹

**当前行为与证据：** `src/components/explorer/useExplorerDragDrop.ts`包含内部鼠标拖动、DOM命中、外部路径适配和去重标志，默认内部目录目标执行移动。多条drag fallback令同一次释放可能穿过不同处理器。

**实际不足：** DOM附近搜索可能误判目标，拖拽结束后残留全局state；切换标签或Miller列时source与target作用域易串线。跨窗与Finder拖出不能共享一个未经类型区分的payload。

**方案比较与选择：** 内部payload明确包含来源窗口/pane、真实路径集合和意图；GPUI target回调只解析一次目标；状态机生成copy/move/ask再进入标准文件计划。Option明确Copy，Command明确Move；不根据动画位置猜目标。

**安全边界：** 不允许目录拖入自身或后代；文件目标不是目录时拒绝；remote只读禁止拖入写入。预览后目标变成symlink由AtomicFs拒绝，取消只清自己的stage。

**目标与数据流：** `G/src/views/interaction.rs`FileDrag→`state/interaction.rs::drop_intent`→`views/operations.rs::prepare`→C；路径不是字符串拼接，跨窗口默认值来自`crossWindowDropDefault`。

**实施小步：** ①给drag payload稳定source；②目录/空白设置独立target；③定义修饰键优先级；④ask打开选择dialog；⑤清理Escape/失焦/drop状态；⑥复用传输进度和历史。

**验收输入→结果：** 1. a拖到B→确认目标B；2. Option拖→源保留；3. A拖入A/sub→拒绝；4. drop触发一次task；5. 冲突Cancel→源和既有目标保留。

**依赖与完成证据：** U10/C05/P05；`state::interaction`修饰键测试、core移动回归及真实pointer drag验证缺一不可。

## F048 · CmdA全选当前层级

**当前行为与证据：** `src/lib/keyboard-shortcuts.ts`和`useExplorerKeyboard.ts`将Cmd+A交给当前目录选择；在搜索/重命名输入框中应执行文本全选。Miller各层不是一个全局文件集合。

**实际不足：** 以全目录缓存而不是当前投影全选会包含被过滤、隐藏或来自其他列的对象。流式扫描期间列表尚不完整，状态栏若写“全部”会误导后续批量操作。

**方案比较与选择：** 文件焦点上下文的SelectAll读取active pane projection.keys；输入框继续使用Kit原生文本动作。扫描尚未结束时显示“已加载”计数，后续到达项不自动加入已确认快照。

**安全边界：** 当前不可见项不会参与复制/删除/AI计划。开始批量操作时冻结selected keys及identities；扫描后到或排序不改变已确认对象范围。

**目标与数据流：** `G/src/views/mod.rs`keymap→`state/selection.rs`→`views/operations.rs`；选择来源唯一是pane.projection，不扫描其它Tab或collection缓存。

**实施小步：** ①设置Explorer焦点上下文；②把Cmd+A与InputState动作区分；③对projection.keys全选；④保证过滤求交；⑤loading时明确范围；⑥预览计数与实际effect数核对。

**验收输入→结果：** 1. 搜索a只显示两项，Cmd+A→两项；2. 输入框Cmd+A→文字选中且文件选区不变；3. 第三列Cmd+A→仅第三列；4. 首批256项时全选→只选已加载256项，不悄悄扩到1万项。

**依赖与完成证据：** U05/U06；`cargo test -p aether-gpui --test ui_state`验证投影/选择，实际焦点runner验证输入框优先级。

## F049 · 名称大小类型时间排序

**当前行为与证据：** `useExplorerState.ts:149–185`过滤后复制数组并排序，大小/时间先解析展示字符串，其余转小写比较；相同值以名称兜底。新core已提供字节数和Timestamp。

**实际不足：** 展示文本本地化后可能不可逆，未知大小不能与0相等，时间格式有时区歧义；在UI线程反复复制排序大数组增加输入延迟。

**方案比较与选择：** `state/projection.rs`以原始元数据生成索引而非克隆FileEntry，后台执行；目录优先，名称/类型/大小/modified/created/added/lastOpened均有明确比较。升降序只翻转字段顺序，目录优先不翻转；相同值按真实name稳定兜底。

**安全边界：** 排序只改变展示顺序，selected、anchor、focused保留EntryKey。异步旧投影不能覆盖新query或新pane；禁止把排序后的index持久保存为操作目标。

**目标与数据流：** `G/src/state/projection.rs::project_entries_with_metadata`→`app.rs::reproject`→虚拟rows；请求带当前projection generation。metadata不足时显示unknown而不是构造假时间。

**实施小步：** ①移除大小/日期文本解析；②建立稳定secondary key；③后台处理并丢弃旧结果；④保留选中对象；⑤表头/菜单显示方向；⑥以10k目录测量排序耗时和输入响应。

**验收输入→结果：** 1. 900B在1MiB前；2. unknown与0B可区分；3. 逆序后仍选原对象；4. 两个同展示名但不同原始字节路径稳定；5. 修改排序同时导航不会把旧列表插入新目录。

**依赖与完成证据：** U06/U07；`ui_state`已定义raw-byte排序回归，另记录真实表头交互及排序时间，扫描基准不能代替排序基准。

## F050 · 源码已有九类分组

**当前行为与证据：** `src/types.ts`和`useExplorerState.ts:228–313`提供name/kind/application/lastOpened/added/modified/created/size/tags以及none。旧实现以对象字典拼分组，分组后通常走全量渲染。

**实际不足：** 将localized label兼作稳定key、按人类可读size分桶、每次查询所有应用关联都会引起抖动；分组标题不能被当成可选文件。元数据异步更新还可能改变分组但留下旧选区索引。

**方案比较与选择：** 统一Projection rows包含Header和Entry，虚拟列表消费同一行模型；过滤、排序、分组有固定顺序。tags从SQLite读取，application由NSWorkspace按文件类型缓存，unknown明确展示；原始EntryKey始终保持。

**安全边界：** 分组不扩大操作范围；标题点选不生成路径。远程缺少added/lastOpened时进入unknown组，不能伪造当前时间或尝试读取本地同名文件。

**目标与数据流：** `G/src/state/projection.rs::{Group,ProjectionMetadata,Row}`；`app.rs`后台准备metadata并回传generation，`views/files.rs`对Header和Entry分别渲染。

**实施小步：** ①迁九种枚举；②原始大小分桶；③纯元数据投影测试；④后台关联查询和缓存；⑤虚拟Header支持；⑥按名称/时间/标签变化验证选择仍指原对象。

**验收输入→结果：** 1. 10MiB边界入下一桶；2. remote无创建时间→unknown；3. Header无法复制；4. tag修改后进入新组，选择仍保留Key；5. 10k分组目录实际挂载行数接近视口而非总量。

**依赖与完成证据：** U06/C11/P03；纯分组测试+各分组实际渲染，应用名称查询不能阻塞滚动。

## F051 · 独立按扩展名分组

**当前行为与证据：** 旧`FEATURES.md`提及按扩展名分组，但`src/types.ts::GroupBy`与`useExplorerState`没有独立extension枚举。已有kind分组将多种图片格式归为图片，不等价于逐扩展名。

**实际不足：** 文档与源码不一致会使迁移模型误以为缺少了一项已实现功能，并添加没有验收规则的新选项。多重后缀、无后缀、大小写与隐藏文件的分组语义也未定义。

**方案比较与选择：** 保留planned状态；首版提供实际九类分组，不增加无效菜单项。若以后实施，先决定tar.gz按gz还是组合后缀、`.gitignore`是否无后缀及大小写折叠，再添加独立Group variant。

**安全边界：** 扩展名只是展示分类，不可用于推断可执行权限或替代文件类型检测；不能因属于某组就跳过AI/预览敏感文件规则。

**目标与数据流：** 当前只在`inventories/features.csv`保留planned记录。未来实现点为`G/src/state/projection.rs`与分组菜单，读取Entry原始name而不是截断的展示标题，不新增数据库列。

**实施小步：** ①单独确认边界语义；②用foo、.env、a.TXT、archive.tar.gz写测试；③新增纯分组逻辑；④接菜单与中英文案；⑤继续复用虚拟row和选择模型。

**验收输入→结果：** 当前菜单无假入口；kind仍按现有规则工作；后续至少验证大写扩展名、无后缀、组合后缀、尾随点及非法UTF8文件名。planned不能标记成丢失的已实现功能，也不能标为已交付新功能。

**依赖与完成证据：** I01范围核对；无首版实现卡，未来规格落定后再加入任务DAG。

## F052 · 当前目录文件名搜索

**当前行为与证据：** `useExplorerState.ts:146–155`有150ms debounce，按文件名小写包含过滤当前层级；没有递归内容搜索和Spotlight索引查询。collection也是当前集合的名称过滤。

**实际不足：** 每个输入事件全量同步filter/sort会卡顿；旧请求晚到可能恢复已删除的query。搜索清空后若保留旧隐藏选择，批量动作范围会难以判断。

**方案比较与选择：** 保留当前目录语义和150ms合并窗口，输入即时显示，后台生成投影；清空即时恢复。query属于Tab，scope属于pane，独立窗口/标签之间不共用全局查询。

**安全边界：** 不将搜索文本拼shell、SQL或正则。结果只来自已经授权读取的当前producer；用户搜索包含引号/通配符只按文字处理。执行前选区与当前投影求交。

**目标与数据流：** `G/src/app.rs`InputEvent::Change→Tab.query→projection generation→`state/projection.rs`→rows；`views/chrome.rs`占位提示明确当前目录。

**实施小步：** ①保留Tab query；②合并连续输入；③后台计算而非UI循环；④旧generation丢弃；⑤清空立即投影；⑥为空显示query与恢复入口，不暗示全盘不存在。

**验收输入→结果：** 1. root的子目录内a.txt不应命中root搜索；2. 150ms内输入abc只应用最终查询；3. 切到另一Tab保留各自query；4. 中文IME组合期不执行快捷键；5. 输入`*`只匹配字面星号。

**依赖与完成证据：** U05/U06；`ui_state`过滤/选择回归及输入事件runner，10k目录记录最后一次键入到结果呈现延迟。

## F053 · 键盘上下左右与首字定位

**当前行为与证据：** `useExplorerKeyboard.ts`配合`src/lib/keyboard-shortcuts.ts`提供方向移动、打开和首字定位；原规格要求700ms typeahead缓冲和重复字母循环。列导航与网格移动必须按实际布局决定步长。

**实际不足：** 全局keydown可能抢走搜索、重命名和中文输入；箭头按数组±1处理网格上下会错列；focused项滚出虚拟视口后用户看不到当前定位。

**方案比较与选择：** GPUI焦点上下文分离Explorer和InputState；方向动作走同一selection reducer。网格上下按当前列数，Miller左右切父子pane，typeahead仅在无文本输入焦点且非IME组合时生效。

**安全边界：** 键盘选择没有执行文件操作的副作用。Enter、Space、Cmd+Delete分别走已存在的打开/QuickLook/Trash确认；不能在输入组合提交时误删或打开文件。

**目标与数据流：** `G/src/views/mod.rs`注册动作；`app.rs`导航与typeahead；`state/selection.rs`维护anchor/focus；虚拟列表scroll_to_item让新focus可见。

**实施小步：** ①提取焦点上下文；②方向按视图步长；③Shift范围保持anchor；④700ms缓冲和重复首字循环；⑤scroll-to-focus；⑥在中英文输入框和中文输入法逐项实测。

**验收输入→结果：** 1. 输入框Left只移动光标；2. 网格三列Down移动三项；3. 连按a循环匹配项，间隔超过700ms重新起词；4. 输入“文件”拼音组合不会切文件；5. 第1000项focus被自动滚入视口。

**依赖与完成证据：** U05/U07/P02；纯selection测试证明计算，真实键盘/IME过程证明事件路由，二者分开记录。

## F054 · 打开文件默认应用

**当前行为与证据：** `useExplorerFileOperations.ts`调用原生打开命令；目录走应用内navigate，普通文件交系统默认应用。新窗口/标签导航、默认打开和快速预览是三个不同动作。

**实际不足：** 根据扩展名或展示标题拼shell打开会破坏空格、引号和非UTF8路径；远程条目没有本地文件URL不能直接open。系统接受请求并不证明目标应用已完成加载。

**方案比较与选择：** `NSWorkspace`或固定argv的系统open接收真实file URL/PathBuf，保持平台默认关联；目录在Explorer展开，符号链接按用户可见对象语义处理，结果返回明确dispatch状态。

**安全边界：** 用户显式打开可执行文件是正常本地功能，不额外假设漏洞；AI不能把open/任意shell混入五种受限文件计划。远程open无下载实现时禁用并说明只读浏览，不映射到本地同名路径。

**目标与数据流：** `G/src/app.rs::open_entry`/`views/operations.rs`→`P/src/workspace.rs::open`；Location分支在进入平台前确定，平台接收Path而不是display_name。

**实施小步：** ①区分目录导航与文件dispatch；②构造正确NSURL；③后台执行可阻塞部分；④可用性禁用remote不支持动作；⑤系统失败显示具体错误；⑥最近使用只记录实际选择的Location。

**验收输入→结果：** 1. 带空格/引号文件正确打开；2. missing文件报错无替代路径；3. 目录双击导航；4. remote文件双击不打开本机同名文件；5. 默认关联改变后下一次打开使用新关联。

**依赖与完成证据：** U10/P03；使用合成txt/PDF进行native smoke，记录系统dispatch而不伪称外部应用内部结果已验证。

## F055 · 打开方式、其他应用和默认关联

**当前行为与证据：** `useExplorerInspector.ts`和`src/api/filesystem.ts`已有应用枚举、选择其他应用、用指定应用打开以及设置默认关联。它们既出现在检查器，也可能出现在右键菜单。

**实际不足：** 候选缓存可能随安装/卸载失效；用户选择其他.app后只保留basename会混淆同名bundle；更改默认应用影响该文件类型，而不是只影响本文件，需要在操作处说明范围。

**方案比较与选择：** 平台返回bundle URL、标识和显示名，UI列表只展示名称但执行绑定URL；文件对话框选.app。默认关联操作调用系统LaunchServices/Workspace，并显示按文件类型生效的确认与失败状态。

**安全边界：** 候选是本机应用清单，不构成shell源。默认关联是用户主动系统设置，不能自动在首次打开时修改；远程只读条目不支持本地类型关联修改。

**目标与数据流：** `P/src/workspace.rs`提供handlers/open_with/set_default_application，`P/src/dialogs.rs`选择app；`G/src/views/preview.rs`和`operations.rs`消费同一真实路径与选中对象。

**实施小步：** ①读取候选并缓存；②显示当前默认；③选择其它bundle；④open_with显式URL；⑤设置默认前说明类型影响；⑥设置成功后刷新候选和当前默认，不只改变本地标签。

**验收输入→结果：** 1. 同名app不同路径可区分；2. 取消选择不改关联；3. 对合成类型选择默认后系统再次查询一致；4. bundle被删后报告失败；5. 多选类型不一时禁止含混的一次默认关联修改。

**依赖与完成证据：** U09/U10/P03；测试使用可恢复的合成文件类型或测试bundle，真实用户常用类型不作为自动化破坏性fixture。

## F056 · 在Finder中显示

**当前行为与证据：** `useExplorerFileOperations.ts::handleReveal`调用`reveal_in_finder`，对remote显示只读能力提示。语义是Finder展示并选中条目，不等于打开文件自身。

**实际不足：** 把父路径当reveal目标只会打开目录，不能定位文件；多选跨目录不能简化成第一个父目录。截断UI标题、非UTF8显示字符串与真实文件路径必须保持分离。

**方案比较与选择：** 使用NSWorkspace的selectFileURLs接口，传入当前冻结选择的真实NSURL集合；不启动AppleScript拼用户文件名。没有选择时可展示当前真实Local目录，Collection和Remote根不假造路径。

**安全边界：** reveal是明确用户动作，允许Finder访问用户选择的任意本地目录；无需把正常绝对路径访问当漏洞。操作发生前对象已删则显示错误或Finder系统结果，不自动选择同名文件。

**目标与数据流：** `G/src/views/operations.rs`上下文动作→`P/src/workspace.rs::reveal`；输入为Vec<PathBuf>，路径转换由统一file_url保持字节语义，主线程AppKit调用遵守平台约束。

**实施小步：** ①复用selected snapshot；②过滤无本地capability项并明确结果；③转换file URLs；④调用系统选择；⑤反馈失败；⑥对单文件、目录、多选和跨目录分别验证。

**验收输入→结果：** 1. 合成a.txt在Finder中被选中；2. 文件夹目标选中该文件夹而不是其首个子文件；3. 多选a/b保留两项URLs；4. remote不会误显示本机路径；5. 空格/中文/引号名字不会被拆分。

**依赖与完成证据：** U10/P03；平台参数fixture加真实Finder动作记录。测试不能把进程spawn成功解释为Finder已经准确选中了目标。
