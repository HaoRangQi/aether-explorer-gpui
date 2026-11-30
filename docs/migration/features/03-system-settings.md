# F098–F139 · 设置、系统集成与只读远程访问逐项迁移

本篇逐项展开 [功能清单](../inventories/features.csv) 的 F098–F139。**现状**来自旧仓库源码；**选定方案、目标文件和测试**是未来新仓库 `aether-explorer-gpui` 的实施要求，本轮没有实现或运行。旧应用、旧数据与旧安装完整保留；新应用使用 `com.aether.explorer.gpui`，不建立旧壳适配或旧产品更新桥。

下文 `core/`、`macos/`、`app/` 分别是新仓库 `crates/aether-core/`、`crates/aether-platform-macos/`、`crates/aether-gpui/` 的精确前缀；旧来源仍以 `src/`、`src-tauri/` 标识。测试命令在新仓库根运行，测试文件须由对应任务创建；新增本篇用例并入已有测试 owner，不逐功能另建一套框架。每项至少三个输入—结果用例分别记录，证据写入对应 `docs/evidence/Cxx.md`、`Uxx.md`、`Pxx.md` 的本功能小节。

安全结论采用 安全复审（旧项目路径：`../../../../security-audit/05-REVIEW.md`）：静态控制流确认称“源码已证”，需要实机/协议夹具的结果标“待验”；没有独立缺陷时明确说明。用户显式跨目录操作、内网服务器、Ollama、终端高级命令是合法能力，不能用一个笼统目录沙盒或全面禁网代替具体边界。接口以 [03契约](../03-contracts.md)、[API契约](../references/api-contracts.md)、[04核心与数据](../04-core-and-data.md)、[06平台与发布](../06-platform-and-release.md) 为准。

## F098 · 外观设置页面

**现状与条件：** `AppearanceSettings` 在 `src/components/settings/AppearanceSettings.tsx` 提供明暗、强调色、精品/中国色、自定义盘、15个颜色覆盖、壁纸、字体、网格/分栏尺寸及语言入口；修改通过 `onThemeChange({...theme,...})` 立即更新。`DEFAULT_THEME` 目前 blur=32、LiquidGlass=false；不能将此页缩成几个主题按钮后称功能等价。

**不足与证据：** 源码已证页面采用 `props:any`，控件直接合成整份theme；`handleSaveCustomPalette` 等行为与展示同文件，迁移机械复制易漏字段。缺少统一字体hook是Material接入缺口，尚不是旧页面漏洞；GPUI默认平面、blur=0是已选有意改进，应单列而非伪称保留默认值。

**优化方案与选择：** A按原页每控件直改共享对象，最省初次代码却容易互相覆盖；B类型化AppearanceDraft→统一验证→主题revision，选B。颜色即时预览、持久化异步提交；Material控件消费同一Scheme，Kit表格补显式角色映射，不每个页面手写一套颜色。

**安全边界：** 输入来自用户HEX、字体与壁纸地址；损害面是错误设置、超大图片资源占用与URL外发。已有URL校验不能原封移植CSS语义；新下载器只接受明确HTTP(S)/本地路径并限尺寸，秘密不进入外观模型。未发现该页可直接写任意用户文件的独立证据。

**目标与状态流：** `app/src/settings/appearance.rs`、`app/src/theme/{scheme,font_policy,workbench_tokens}.rs`、`core/src/settings/{model,normalize}.rs`；Edit→ValidatedPreview→SaveRequested(revision)→Saved/Failed，旧保存回包不得覆盖新草稿。

**实施步骤：** ①逐控件建旧键→typed字段表；②把15覆盖键、24自定义盘上限和联动尺寸接统一validator；③接U02字体hook和P09材质四态；④实测两个窗口同revision，再检查保存失败不清草稿。

**验收用例：** 15键各设不同颜色→每个对应角色生效；输入`#12ZZ99`→保留草稿且不保存；A窗口改字体→B窗口按钮/输入/表格同字体；旧偏好glass=true遇不支持系统→requested保留而applied=false。运行 `cargo test --locked -p aether-gpui --test ui_theme --test ui_settings_i18n`。

**依赖与证据：** C11、U02、U13、P09；附字段映射、真实字体/颜色/壁纸截图、保存失败记录。API存在或开关外形不能替代native glass和字体生效证据。

## F099 · 文件行为设置

**现状与条件：** `FileBehaviorSettings` 控制隐藏文件、目录大小、预览面板、首页、跨窗drop偏好和历史保留天数；空格预览实际在 `FeaturesSettings` 的 `enableSpacePreview`，不能因页面分组遗漏。`DEFAULT_THEME` 默认隐藏false、预览false、目录大小true、空格预览true、历史7天，选项3/7/15/30/90天。

**不足与证据：** 无本项独立安全漏洞；结构已证把执行成本差异很大的设置混入同一theme对象。开目录大小不意味着应一次递归所有可见目录；旧大目录性能问题与此消费者有关，需迁移时测实际调度而非只保留toggle。

**优化方案与选择：** A所有设置改变都重载目录，简单但浪费；B按影响分发设置事件，选B：hidden使目录视图重筛/必要重扫，preview只控制预览订阅，folder-size只调有界服务，retention只调历史清理。保留用户默认值，首版不要用关闭现有功能掩盖性能。

**安全边界：** 用户设置影响目录读取、后台遍历和历史保留；资源损害是无界递归/误删历史。保留期清理只能操作本应用历史表及已确认自有产物，不能按历史路径删除用户文件；目录大小遵守取消与权限，不能变成FDA探针。

**目标与状态流：** `app/src/settings/file_behavior.rs`、`core/src/settings/model.rs`、`app/src/navigation/directory_controller.rs`、`app/src/inspector/preview_controller.rs`；SettingsCommitted(revision,changed_fields)→各owner单次消费。

**实施步骤：** ①列出实际分散的行为开关；②按字段生成影响集合；③把历史天数归一和directory-size预算放core；④切换设置时取消已不需要的请求、保留选中key。

**验收用例：** 打开hidden→`.hidden`可见且普通项选择不丢；关preview→视频停止且不重扫目录；folder-size=true面对1000目录→并发不超过预算；retention=91→按C11归一并显示结果，不能静默无限保留。运行 `cargo test --locked -p aether-gpui --test ui_settings_i18n --test ui_preview`。

**依赖与证据：** C03、C11、C15、U09、U13；记录默认值对照、请求数和取消结果，不能只检查设置JSON有这些键。

## F100 · 默认目录选择、重置与当前目录设为首页

**现状与条件：** `useSettingsAppearance.handlePickDefaultHome` 用目录panel保存字符串；reset写`aether://favorites`；`useExplorerCreateEntries` 将当前路径写入 `defaultHomePath`。`normalizeDefaultHomePath` 只trim并为空时回收藏，`App.resolveWindowTarget` 决定新标签/窗目标。

**不足与证据：** 源码已证磁盘路径、远程虚拟路径与收藏位置同用String；这是领域混淆风险，未证明所有入口已造成磁盘写错。缺失目录、被删除连接或挂载未就绪不能自动转成当前工作目录执行后续动作。

**优化方案与选择：** A继续解析scheme字符串，迁移短但条件散落；B持久化03的Location tagged union，选B。默认收藏是Collection，用户挑目录是Local(PathRecord)，Remote携带connection ID；启动失败保留原首页并提供“打开收藏/重新选择”，不悄悄覆盖偏好。

**安全边界：** 用户选择和旧备份是输入；只有Local进入文件系统，Collection绝不传`std::fs`，Remote只用只读协议。首页存在性检查不等于长期授权，进入受保护路径仍按正常TCC处理；不为了默认首页自动扫描用户敏感目录。

**目标与状态流：** `core/src/settings/model.rs`、`core/src/domain/location.rs`、`app/src/settings/file_behavior.rs`、`app/src/navigation/directory_controller.rs`；Pick/UseCurrent→SaveLocation→OpenRequested→Ready/Unavailable，Cancel无状态提交。

**实施步骤：** ①把默认与旧虚拟字符串映射放C12导入器；②panel返回PathBuf无损保存；③“当前目录设首页”捕获当前Location；④启动解析失败展示保留偏好的错误和两个恢复动作。

**验收用例：** reset→下次启动Favorites，不出现磁盘`aether:`目录；选择`中文 空格`→重启定位相同字节路径；panel取消→旧首页不变；移除remote连接后启动→明确连接不存在，零本地fs调用。运行 `cargo test --locked -p aether-gpui --test ui_navigation --test ui_settings_i18n`。

**依赖与证据：** C01、C11、C12、P06、U04/U13；保存Location往返测试和实际启动记录必须同时通过。

## F101 · Full Disk Access状态与引导

**现状与条件：** `checkFullDiskAccessPermission` 共享一次in-flight结果、2500ms缓存；`PermissionsDiagnosticsSettings` 初次挂载会调用该观察服务。后端 `full_disk_access_status` 探测TCC路径，`register_full_disk_access` 只是同一探针，并不能授予权限；设置页还展示app identity、Finder定位和证据复制。

**不足与证据：** 历史codex12把UsageDescription归因为授权持久性，当前guide已明确稳定签名身份/安装路径；不能迁移这个强因果结论。三态探测依赖具体系统表现，Granted仅是观察，不保证任意权限拒绝都消失。不存在自动授FDA的公开API。

**优化方案与选择：** A每页面各自探针和一秒永久轮询，容易重复读；B共享PermissionService、按引导会话订阅并在关闭时释放，选B。页面初次可获取缓存观察，强制重查由用户恢复动作触发；只读TCC范围，避免挂载设置页就访问Documents等业务目录。

**安全边界：** 系统授权与用户确认是主体；non-sandbox仍受TCC。不得改TCC库、自动`tccutil reset`或改用Finder/AppleScript绕行。新app独立授权；开发壳或Terminal上下文结果不冒充正式Finder安装包证据。

**目标与状态流：** `macos/src/permissions.rs`、`app/src/settings/permissions.rs`；Unknown→Checking→Granted/Denied/Unknown，附probe与时间；OpenSettings只响应明确动作，身份信息来自当前bundle。

**实施步骤：** ①移植探针分类并保留错误；②集中cache与单flight；③提供打开系统设置/定位当前app/重查；④P07做开发定向测试，I05以正式新ID、TeamID、路径验证权限。

**验收用例：** 全探针不存在→Unknown；存在且拒绝→Denied；普通目录可读但TCC探针拒绝→不得显示Granted；两个窗口同时查→一次底层观察；设置打开失败→显示失败且状态不改成功。运行 `cargo test --locked -p aether-platform-macos --test p07_permissions`。

**依赖与证据：** P01/P07、U13，正式安装I05；保存probe细节、当前身份和启动方式，明确源码/开发/发行三类证据。

## F102 · 权限返回后重试受保护路径

**现状与条件：** `useExplorerDirectoryData.retryProtectedPath` 捕获当前path，强制probe后核对当前path相同才继续；`pendingFullDiskAccessRetryPathRef` 与 `autoRetryingProtectedPathRef` 限制自动重试。权限错误且处于受保护路径时订阅 `startFullDiskAccessPolling`，退出清理；已Granted的普通PermissionDenied不再分类为FDA恢复。

**不足与证据：** 现有路径比较与generation防护值得保留，无独立已证越权。Rust迁移容易把一个全局“授权成功”事件广播到所有tab；相同路径在不同pane也不是同一失败请求，仅比较path不能表达完整owner。

**优化方案与选择：** A授予后刷新全部窗口，简单但可能重读不相关隐私目录；B保存`RequestKey+Location+operation_id`，仅重试仍有效的失败动作一次，选B。新导航、tab销毁和用户取消使token失效；后台传输和目录重试各用自己的owner。

**安全边界：** 授权变化不能扩大原请求目标或把旧剪切再次执行。重试仍需核心身份/冲突校验；Denied/Unknown时不为“试试看”重读受保护目录。源文件状态变化导致SourceChanged必须拒绝，不能重放原副作用。

**目标与状态流：** `app/src/navigation/directory_controller.rs`、`app/src/settings/permissions.rs`、`macos/src/permissions.rs`；Blocked(request)→ForceProbe→RetryingOnce(request)→Ready/OrdinaryError，失效request直接结束。

**实施步骤：** ①将原路径refs改typed retry token；②在Navigate/Close递增generation并销毁token；③probe成功与token仍有效同时满足才调用一次scan；④所有退出路径释放polling subscription。

**验收用例：** A被拒后导航B，再授予→B不被A结果覆盖且A不重读；Denied点重试→fs读取计数0；Granted后仍EACCES→只重试一次并普通错误；两个同路径tab只有原请求收到重试。运行 `cargo test --locked -p aether-gpui --test ui_navigation` 并执行P07恢复用例。

**依赖与证据：** C01/C02、P07、U04；假服务验证次数，正式受保护目录实际恢复由I05完成，两者不相互替代。

## F103 · 右键扩展管理、导入导出

**现状与条件：** `useSettingsExtensions` 支持新增/修改/启停/删除terminal、shell、url及系统AI/history/hash动作；`sanitizeContextMenuExtension` 会把导入的terminal/shell免确认改成确认。`handleImportExtensions` 直接替换列表，失败只console；`handleExtensionAction` 在点击时按模板插值再调用终端或URL。

**不足与证据：** 复审02-F-02已证 `interpolateFileActionTemplate` 把单引号转义值塞入用户双引号模板时引用上下文不安全，触发条件是用户调用问题模板；不能把任意自定义命令都定为漏洞。导入确认与完整备份路径不一致、错误不可见是源码可见质量缺口。

**优化方案与选择：** A扩建shell字符黑名单，仍难表达嵌套引用；B结构化Executable+ArgToken计划，原始shell单独高级模式，选B。URL按组件编码，http/https/mailto仍可用；导入先预览差异与可执行项，确认后保存，导入的执行项默认停用等待逐项启用。

**安全边界：** 扩展JSON/文件名可由外部提供，点击调用才授权执行；命令计划绑定选中对象、cwd与revision。资源损害包括额外命令执行和凭据/路径外发。导入不能自动运行；系统动作ID不能被同名自定义项劫持；秘密不写扩展导出。

**目标与状态流：** `core/src/extensions/{model,template,plan}.rs`、`core/src/import/normalize.rs`、`app/src/settings/extensions.rs`、`macos/src/terminal.rs`；ImportInspect→Diff→Confirm→Commit；Invoke→PreparedPlan→Confirm→Execute。

**实施步骤：** ①分类旧模板并拒绝不安全已加引号占位符；②将正常模板转换成argv token；③复用C12导入计划和C11revision提交；④把所有失败显示在表单，P06只接受已确认计划。

**验收用例：** 文件名`a$(touch marker)`进入一个argv且不生成marker；模板`tool "{path}"`不能走自动shell替换；导入shell项→默认停用，取消导入→旧列表不变；mailto模板正确编码、javascript URL拒绝。运行P06 `p06_os_actions`、U13 `ui_settings_i18n` 并加入模板专用core用例。

**依赖与证据：** C11/C12、P06、U10/U13；记录合法文件名夹具、实际argv/执行次数、导入前后快照。此为本地菜单扩展，不扩成插件市场。

## F104 · 终端应用枚举和偏好

**现状与条件：** `list_terminal_apps` 用mdfind与Applications目录按名称关键词枚举，默认塞Terminal/iTerm；`useSettingsSystemResources` 失败仍返回默认二项。`FeaturesSettings` 可选其他.app并取名称，但 `is_allowed_terminal` 只允许固定十个名字，发现与可执行能力不完全一致。

**不足与证据：** 源码已证按名字匹配可能显示未安装iTerm、发现项被后端白名单拒绝；不是已证任意应用执行漏洞。只存显示名无法区分同名不同bundle，搬动/卸载后错误原因不清晰。

**优化方案与选择：** A继续名字白名单加更多字符串，维护成本随应用增长；B枚举真实application URL/bundle ID，附能力与稳定显示名，选B。普通打开只需已选app；自动命令注入仅列经过验收的适配器，其他终端明确“仅打开目录”。

**安全边界：** 用户选择.app授权打开该应用，不等于授权向任意app发AppleScript或执行启动命令。路径、bundle ID均作为结构化数据；名称含引号不能拼成脚本。枚举只读已知应用目录/LaunchServices，不扫描整个用户盘。

**目标与状态流：** `macos/src/terminal.rs`、`macos/src/workspace.rs`、`app/src/settings/features.rs`、`core/src/settings/model.rs`；Discover→Available(capabilities)/Unavailable；Select→PersistID；Launch→Dispatched/Failed。

**实施步骤：** ①给终端记录增加bundle ID、application URL和inject capability；②后台枚举、主线程更新表单；③只存稳定偏好与可重解析定位；④启动前复核存在，缺失保留原偏好并提供重选。

**验收用例：** 未安装iTerm→不显示可用；两个同名app→按bundle区分；卸载选中终端→明确Unavailable不静默换默认；路径有空格/引号→只打开所选app；未知适配器脚本按钮禁用。运行 `cargo test --locked -p aether-platform-macos --test p06_os_actions`。

**依赖与证据：** P06、C11、U13；真实机器枚举清单、选中后重启恢复、启动结果与能力标志一致。

## F105 · 终端启动脚本执行

**现状与条件：** `handleOpenTerminal` 过滤enabled脚本，将scripts传 `open_terminal_at`；Rust按custom_command优先于scripts再优先args，scripts逐条校验后以`&&`串联。Terminal/iTerm用osascript，其他终端有PID命名临时脚本。BUG.md记录“终端打开但脚本未注入”，同时说明校验拒绝元字符属于预期拒绝，不能混为同一bug。

**不足与证据：** “终端出现”仅证明启动，不能证明脚本成功；osascript权限或实际终端消费失败需实机复现。已证PID脚本路径可猜且普通write非独占，存在竞态；跨FDA损害仍待具体证据。脚本组合只靠黑名单既误拒绝合法表达式，也不是完整授权模型。

**优化方案与选择：** A扩大AppleScript转义/黑名单，仍无法可靠反馈；B明确Launch/Dispatch/ObservedExit阶段，普通启动与可选自动执行分开，选B。Terminal/iTerm的自动化需独立启用与授权说明；原始脚本经计划确认，必要的helper脚本采用私有随机目录独占创建。

**安全边界：** 脚本是用户可执行输入，选中路径来自外部文件；用户确认脚本不授权额外路径替换。脚本可能正常修改文件，测试只在TempDir。拒绝自动化权限不能让核心文件操作依赖Apple Events；日志禁止打印含秘密的脚本。

**目标与状态流：** `core/src/extensions/plan.rs`、`macos/src/terminal.rs`、`app/src/settings/features.rs`；Prepared→AwaitingConsent→Dispatched→Completed(exit)/Failed(stage)。无法观测exit时明确“已发送至终端”，不报执行完成。

**实施步骤：** ①为旧BUG做两类最小重现（validator拒绝/terminal注入失败）；②固定脚本启停与优先级；③独占私有脚本0600、执行所需0700与生命周期清理；④失败反馈区分校验、权限、launch、script exit。

**验收用例：** 一条enabled脚本写测试marker→marker真实出现；disabled项→0执行；第二条exit7→后续`&&`项不跑且错误阶段正确；自动化拒绝→明确拒绝但普通打开可用；并发两请求→两份私有脚本无互相覆盖。运行P06测试和真实Terminal/iTerm示例。

**依赖与证据：** C11、P01/P06、U13；BUG原步骤、实际文件结果和exit/不可观测状态分别记录，不用截图终端窗口作为成功证据。

## F106 · 自定义终端命令

**现状与条件：** `FeaturesSettings` 保存 `customTerminalCommand`；`open_terminal_at` 的`raw_tail`选择custom→scripts→args，并统一经过 `validate_shell_fragment`。TS注释说高级确认可绕过严格校验，但当前Rust入口没有该区别，正常高级语法可能被拒绝。

**不足与证据：** 已证UI/后端契约不一致；新名称“高级命令”不能暗示任意shell均支持。现有确认弹窗也只显示标签，不绑定精确展开命令；把未验证请求在后台重复执行可能产生用户未见副作用。

**优化方案与选择：** A继续提供一条字符串并不断补例外；B普通参数模式使用argv、明确高级shell模式显示最终脚本/cwd/目标，选B。保留表达能力，但确认与plan revision绑定，编辑后旧确认失效；不要混合自定义命令与脚本列表而暗中改变先后。

**安全边界：** 高级shell由用户主动提交，可有管道/重定向；这类能力不是漏洞。外部文件名仍只是参数，不能嵌入shell语法；导入命令属于未信任配置，不能沿用旧免确认。执行网络请求/删文件的真实损害取决于具体计划，应用不承诺shell沙盒。

**目标与状态流：** `core/src/extensions/{model,plan}.rs`、`macos/src/terminal.rs`、`app/src/settings/features.rs`；CommandDraft→ValidatedPlan→UserConfirm(revision)→Dispatch。返回执行阶段和实际可观测结果。

**实施步骤：** ①明确command模式及旧字段映射；②把cwd/path token与shell源码分离；③确认页显示被选择的优先来源；④对变化revision、取消、进程失败分别处理，禁用忙时重复提交。

**验收用例：** 普通argv含`;`→作为字面参数；高级`printf ok | cat`确认后可执行；取消确认→0 launch；确认后改cwd→旧plan拒绝；custom非空与scripts并存→明确提示只执行custom。运行P06 `p06_os_actions`、U13表单测试。

**依赖与证据：** C11/C12、P06、U13；记录最终plan、参数边界与用户确认版本，测试报告仅用虚构命令与路径。

## F107 · 设置持久化

**现状与条件：** `App.initStore` 从Tauri store读取theme/收藏/标签/最近；多个useEffect再写localStorage和store。localStorage theme经过 `redactThemeSecrets`，但 `s.set('theme', theme)` 写完整theme且catch空；自动保存为true。设置与远程连接另文件保存。

**不足与证据：** 复审已证AI key可能随完整theme明文落盘；具体文件mode与跨用户可读未证，不复述0644结论。双持久化源和吞错误会使用户以为保存成功，不能从UI当前值证明重启恢复。

**优化方案与选择：** A把Tauri store换成JSON库，容易继续双真源；B单SQLite Store、typed公开设置、revision事务与Keychain引用，选B。UI可即时预览，但只有提交成功标已保存；冲突保留草稿并让用户重新载入/重试，避免晚写覆盖别窗设置。

**安全边界：** 用户表单/导入文件是输入；资源损害是偏好丢失与秘密泄露。SQLite不能包含apiKey/password/passphrase字段；SecretStore失败不写明文降级。新路径仅`Application Support/com.aether.explorer.gpui/aether.sqlite3`，不打开旧store作为写目标。

**目标与状态流：** `core/src/storage/{mod,migrations}.rs`、`core/src/settings/{model,repository}.rs`、`app/src/settings/shell.rs`；LoadSnapshot→Draft→Save(expected_revision)→Committed(new_revision)/Conflict/Failed。

**实施步骤：** ①逐旧键列公开值与SecretId；②完成C11schema和单后台连接owner；③把各UI保存收敛为一个入口；④模拟提交中断与双窗竞争，成功后重启回读。

**验收用例：** 保存hidden=true重启→true；DB只读→保存失败且草稿仍true、持久值不变；A/B同revision保存→后者Conflict不覆盖；虚构API key→SQLite导出与诊断均无明文。运行 `cargo test --locked -p aether-core --test c11_storage --test c08_remote_config`。

**依赖与证据：** C08/C11、P07、U13；证据包含成功与失败后的重读，不拿mock保存调用次数代替持久性。

## F108 · 设置备份导入导出和重置

**现状与条件：** `buildSettingsBackup` 脱敏theme；`sanitizeImportedSettingsBackup` 校验版本、限制收藏5000/最近500并归一字段。`useSettingsBackup.handleImportSettingsBackup` 有数量确认，随后调用非await的onImport即显示成功；reset也调用回调后立刻报告。扩展专用导入是另一条路径。

**不足与证据：** 源码已证“界面状态更新”先于底层持久化结果，错误会被后续effect吞掉；不能断言备份已可靠落盘。未来导入旧历史若保留可撤销标记会误授权，新契约已要求只读；旧AI明文key不能随报告或新JSON复制。

**优化方案与选择：** A继续直接覆盖内存对象，快但中途失败无统一结果；Binspect→normalize→plan→confirm→transaction→report，选B。导出同一个公开序列化出口，导入按明确merge/replace项目提交；重置列清单并确认，范围仅新应用配置，秘密删除走C08清理队列。

**安全边界：** 备份由外部输入；限制大小/条数/schema、禁止自动执行扩展、源文件只读。重置不删用户文件、旧app数据或信任库中的无关项；history导入无undo。导出用用户明确文件位置和安全写入，不能截断同名既有文件而无确认。

**目标与状态流：** `core/src/import/{inspect,normalize,plan,commit}.rs`、`core/src/settings/repository.rs`、`app/src/settings/backup.rs`；计划绑定source size/mtime与revision，提交前变化则重新预览。

**实施步骤：** ①复用C12旧schema fixture；②报告新增/覆盖/跳过/秘密忽略/执行项未启用；③SQL一次事务提交，await成功再更新UI；④重置先停相关任务，再清新产品明确数据并回读默认。

**验收用例：** 正常含收藏/标签导入→数量与实际DB一致；不支持schema→零写入；确认后源文件改变→计划失效；含apiKey/canUndo=true→秘密忽略、历史只读；取消reset→设置/Keychain不变。运行 `cargo test --locked -p aether-core --test c12_import` 及U13测试。

**依赖与证据：** C04/C08/C11/C12、P06、U13；源文件未改、提交失败后的旧快照、重启读回与UI报告一致是完成条件。

## F109 · 设置同步（排除）

**现状与条件：** `FEATURES.md` 9.8明确删除线“不做，云同步以后扩展”，`TODO.md`也为暂不做；当前只是本机store/localStorage与人工JSON备份，不能把多窗口共享事件称为云同步。

**不足与证据：** 没有待迁移的同步引擎，也没有本项独立漏洞。自动推导“多设备偏好应同步”会新增账户、服务端、冲突和秘密传播范围，超过本次独立桌面应用任务。

**优化方案与选择：** A迁移时顺带建云账户与同步，成本及授权新增明显；B保留本地SQLite+显式脱敏备份，选B。单进程多窗同revision属于本地一致性，由F107完成，不伪装同步产品。

**安全边界：** 当前没有外部同步主体和endpoint；不得自动上传设置/文件路径/凭据。未来云同步若立项需重新定义哪些字段允许跨设备及冲突解决，本篇不预置未审核远程地址或隐藏后台请求。

**目标与状态流：** 不建`sync` crate/service，也不建云配置字段；只消费 `core/src/settings/repository.rs`、`app/src/settings/backup.rs`，本地Edit→Commit→同进程通知。功能矩阵保留excluded。

**实施步骤：** ①在设置导航中不放可点击的假同步开关；②检查导入/export文案为“备份”，不写“同步成功”；③测试启动、保存和备份不会创建非用户指定网络请求。

**验收用例：** 两窗口修改→只本机revision更新；无网络启动→设置照常加载；导出备份→只写所选文件，无HTTP调用；导入含未知syncEndpoint→忽略并报告，不连接。用U13假网络sink和C12未知字段用例验收。

**依赖与证据：** 无新增C/U/P任务；范围检查归C11/C12、U13及I06。证据是排除项、无UI承诺与无网络请求，而非虚构同步成功测试。

## F110 · 原生菜单栏

**现状与条件：** `build_native_app_menu` 定义App/File/Edit/View/Window/Help、系统Services与快捷键；`emit_native_menu_command` 用app级事件发送。`App` 对open-settings订阅未判断焦点窗口，源码显示可能让多窗同时切设置，实际行为需双窗验收；Edit的系统Undo/Redo不能自动等于文件操作撤销。

**不足与证据：** 菜单项、前端事件与页面快捷键有分散映射，enabled状态容易脱离当前选择。已证“有系统Undo菜单”不证明业务undo接线；不能在迁移中将所有Undo交一个全局历史栈。

**优化方案与选择：** A继续字符串广播，各窗口自己过滤；Btyped AppAction + 活跃window/pane唯一dispatcher，选B。系统menu只做projection，和Material上下文菜单共享availability；Services/Hide/Quit等系统动作由平台正常承载。

**安全边界：** 用户菜单点击授权当前焦点对象，广播不能扩大成多窗操作。删除/移动/执行扩展必须重新检查core capability与捕获目标；菜单灰色不是安全边界。文本焦点下cut/undo属于编辑器，不得误移动或删除文件。

**目标与状态流：** `app/src/actions/{router,availability,native_menu}.rs`、`app/src/workspace/window_registry.rs`、`macos/src/window.rs`；MenuSelected(ActionId)→CaptureActiveContext→Validate→ExecuteOnce。

**实施步骤：** ①逐菜单迁移现有action和标签；②去掉app广播，统一窗口路由；③把enabled和快捷键校验共用；④接P05退出保护，P11检查更新，保留系统菜单角色。

**验收用例：** 两窗焦点B点设置→仅B变化；搜索框CmdX→剪文本不动文件；remote选中点Trash/快捷键→均拒绝且0写；无可逆effect时Undo禁用；一次refresh菜单→一次scan。运行 `cargo test --locked -p aether-gpui --test p05_native_routing --test ui_selection_actions`。

**依赖与证据：** C06/C16、P05、U05/U10；菜单清单、双窗路由计数、文本/文件焦点实录。状态栏已实现的动作另由P05/F169保留，不混同F112的规划Dock菜单。

## F111 · 全部已有快捷键与帮助页

**现状与条件：** `resolveAppShortcut` 处理CmdN/CmdW和Shift?；`resolveExplorerShortcut` 包含CmdShiftR AI命名、CmdShift.隐藏、Cmd1/2/3、A/C/X/V/I/R、方括号前后、Cmd↑/↓、删除、Enter、Space、方向键、Escape与typeahead。`App` 帮助列表另写一份；输入框判断在调用处，解析器本身不知IME组合状态。

**不足与证据：** 源码已证帮助与实际绑定双维护；仅检测input标签不能表达原生PDF/WKWebView焦点和IME。没有实机证据说所有旧快捷键失效，应逐条保留条件并验证；尤其Backspace有选择时Trash、无选择时Back，不能随意改成永久删除。

**优化方案与选择：** A把每个React keydown移成GPUI listener，容易重复触发；B唯一keymap+context优先级，并由keymap生成帮助，选B。文本/IME、dialog、native preview、文件pane、app依次处理；消费后停止向下重复派发。

**安全边界：** 键盘是用户输入，但操作对象必须来自当前focus/selection；搜索框中的Delete不能删除文件。快捷键不绕过确认与capabilities，remote禁写同菜单一致。帮助只展示实际可用绑定，避免用户按错触发有损动作。

**目标与状态流：** `app/src/actions/{keymap,router}.rs`、`app/src/settings/shortcut_help.rs`、`app/src/workspace/selection_binding.rs`；KeyDown(context,composition)→Resolve→Consumed或Bubble，typeahead保留700ms超时与单字符循环。

**实施步骤：** ①把上述完整清单转typed binding表；②为每条绑定保存context和可用条件；③帮助从同表渲染，平台显示⌘；④接IME/native-view focus，再做逐键实测。

**验收用例：** 文件区Cmd2→grid且选择key不变；输入中文候选Space/Enter→仅输入法动作；Backspace有选择→Trash，无选择→Back；连续a循环同首字母项，超700ms重置；帮助列出的每条绑定都有实际action。运行U05 `ui_selection_actions`、U14 `ui_lifecycle`。

**依赖与证据：** U03/U05/U14、P05/P09；保存完整绑定表、IME实机记录和无重复dispatch计数，不能仅测试解析函数字符串。

## F112 · Dock图标快捷菜单（规划，延后）

**现状与条件：** `FEATURES.md` 10.3将Dock右键“新建窗口/最近文件”标为规划。旧 `native_menu.rs.install_tray` 实际是系统菜单栏状态图标，不能把它作为Dock菜单已完成证据；点击Dock重新打开窗口属于P05生命周期，仍保留。

**不足与证据：** 本项尚无产品实现，不存在可直接搬迁的业务。Fast的 `set_dock_menu` 原生能力已查到，但“库有接口”不等于最近项目菜单的隐私、排序和状态同步已经设计。

**优化方案与选择：** A趁迁移接Dock最近文件，增加额外菜单与敏感路径暴露；B本轮只保留Dock激活/reopen和已实现status item，选B。若以后立项，Dock action也消费同一AppAction，不能再建一个窗口/最近记录owner。

**安全边界：** 操作系统提供菜单事件，最近文件名称可能在共享屏幕暴露；本轮不读取或发布新的最近文件菜单。Dock点击不应因为没有窗口而重复启动后台队列或连接服务。

**目标与状态流：** 不新增Dock menu模块；现有目标 `macos/src/window.rs`、`app/src/workspace/window_registry.rs` 只做Reopen→ActivateExisting/CreateOne。features仍planned，不显示成原生菜单已迁移项。

**实施步骤：** ①P05显式区分menu bar、status item、Dock reopen；②删除任何规划菜单假入口；③确认无窗reopen行为与已开窗激活共用注册表；④把未来Dock菜单记录为独立需求。

**验收用例：** 无窗点Dock→只创建一窗；已有两窗点Dock→激活最近窗、不加窗；右键Dock→只有系统默认菜单，不出现不可用“最近文件”；状态栏现有菜单仍可用。运行P05示例，记录Dock与status item两张独立截图。

**依赖与证据：** 无新增功能任务，边界由P05/U03/I06验收；不能用Dock图标存在或Fast能力链接将F112标implemented。

## F113 · Finder或外部应用文件拖入

**现状与条件：** `useExplorerDragDrop.handleExternalDrop` 从DataTransfer文件提取path再导入目标；`handleSurfaceDrop`/`handleDrop`分别处理当前目录和文件夹落点，并已有handled防重复逻辑。Tauri/WebKit路径提取与shared payload并存，目标仍是用户可写Local目录。

**不足与证据：** 新Fast原生拖入 `external_paths_from_event` 仍依赖legacy filenames且转lossy字符串，已核对；因此现代file URL-only和非UTF8不能自动继承覆盖。多入口重复提交是需要回归的风险，不能在没有复现时宣称旧应用每次都复制两遍。

**优化方案与选择：** A保留浏览器payload和坐标广播的行为模型，框架已变却继续维护旧分支；B单原生URL入口→DragCoordinator→核心TransferPlan，选B。补必要窄平台接收器，接收失败返回拒绝，不能拿文本路径冒充文件URL。

**安全边界：** 外部进程可提供任意pasteboard数据，用户落点授权Copy至捕获目标，不授权源删除或递归访问其他位置。目标为Remote/Collection时不得传本地写API；NUL、非file URL、源不存在要拒绝，合法跨目录不能全局禁用。

**目标与状态流：** `macos/src/drag.rs`、`app/src/services/drag_coordinator.rs`、`app/src/operations/drag_drop.rs`；Entered(paths)→Hover(target)→Claim(session)→PrepareCopy→SubmitOnce→item outcomes。

**实施步骤：** ①检查native发布类型并实现无损file URL解码；②将落点解析与capability统一U10；③只由目标claim一次session；④源文件执行前重新查identity，冲突交核心策略。

**验收用例：** Finder两文件落目录→一个task、两个Copied；URL-only非UTF8名→字节保留；拖HTTP URL→拒绝零写；拖Remote只读区域→禁用；同session两Submit→只一次任务；执行前删源→NotFound且无假成功。运行P03 `p03_drag_coordinator`、U10 `ui_file_operations`。

**依赖与证据：** C04/C05/C06、P01/P03、U10；Finder实际录屏和URL-only测试提供互补证据，不以模拟内部drag替代系统拖入。

## F114 · 拖出到Finder

**现状与条件：** `useExplorerDragDrop.finishDragEnd` 的externalFallbackUnsupported最终提示“暂不支持直接拖到Finder，可在Finder中显示”；该功能在清单是partial，不能写成完整旧能力。Fast0.1.19 `start_external_drag(Files)` 已有macOS实现，要求真实鼠标按下事件且外部operation mask仅Copy。

**不足与证据：** 旧实现不是原生拖出；这次是补齐，而非仅换API名字。Fast启动返回true也只证明启动会话，不证明Finder目标复制成功；外部结果没有应用自己的完整effect，不应伪造迁移进度或历史undo。

**优化方案与选择：** A继续提示reveal作为替代，不能完成用户的直接拖出；B真实NSDraggingSession Files路径，选B，首版外部Copy。要支持Finder Move需另设计完成回执与安全源删除，本次不从drag end猜测。

**安全边界：** 用户拖动本地选中文件是数据主体，Finder作为外部接收者执行Copy。源路径用PathBuf，不能lossy重建；会话取消/目标拒绝绝不删除源。Remote对象没有本地内容时不能创建空文件伪装拖出。

**目标与状态流：** `macos/src/drag.rs`、`app/src/operations/drag_drop.rs`；PointerDown→Threshold→NativeStartAccepted/Rejected→Ended/Cancelled；不转成核心Moved或可撤销复制effect。

**实施步骤：** ①从真实手势捕获所选local paths与目录标志；②达到拖动阈值调用已证Files API；③失败保留选中并显示可操作原因；④移除旧定时器提示逻辑，外部会话与内部task分离。

**验收用例：** 单文件拖Finder目标→目标内容相同且源保留；100项中文/空格→数量一致；Escape取消→Finder无新增、源完整；缺失路径→启动失败或该项明确失败；Remote选中→不启动native Files。运行P03示例并记录Finder目标实际文件清单。

**依赖与证据：** P03、U10、I03系统交互；源码依据见平台证据F1，真实Copy操作才将partial补齐，不能以提示toast或session end作为完成。

## F115 · 多窗口开关与独立标签

**现状与条件：** `App.createNewWindow` 在 `enableMultiWindow=false` 且无forceStandalone时调用createLocalTab，true时建WebviewWindow；工具栏forceStandalone始终独立窗。初始false。窗口创建将initial path/label编码在URL，每窗有各自React状态。

**不足与证据：** 新进程内GPUI窗口共享内存，若机械为每窗建立AppServices，会重复DB/传输/连接owner；这是迁移设计风险，不是已证旧库行为。窗口标题相同不能作为ID，同路径tab也不能共享selection。

**优化方案与选择：** A每窗完整重建app状态，容易隔离却重复任务与持久化；B一个AppServices，WindowSession/TabSession局部UI状态，选B。设置与任务共享，路径、筛选、焦点、scroll/history分离；后台tab释放绘制/订阅，不取消app任务。

**安全边界：** 新窗请求只携带typed Location；任意窗口路径字符串不能升级成外部命令。多窗数据竞争可能造成重复文件任务或晚设置覆盖，核心revision/operation ID必须统一。新app只操作新命名空间，不跨旧进程同步。

**目标与状态流：** `app/src/workspace/{window_registry,window_session,tab_session}.rs`、`app/src/services/runtime.rs`、`macos/src/window.rs`；NewAction(policy)→NewTab或CreateWindow→Register→Active。

**实施步骤：** ①保留开关默认及forceStandalone例外；②单AppServices注入每窗；③窗口/tab使用稳定ID；④关闭后弱引用丢弃晚消息，背景tab只保模型和锚点。

**验收用例：** 默认CmdN→tab数+1、window不变；开启后CmdN→新window；两同路径tab各选不同项互不串；一个窗开始传输后关闭→另窗仍见同TaskId；连开关20窗→runtime和Store仍各1。运行U03 `ui_workspace`、P05 `p05_native_routing`。

**依赖与证据：** S05、C06/C11、P05、U03；实际窗口数量、共享服务计数与关闭后消息行为构成证据，不能只证明新窗能打开。

## F116 · 标签排序、分离、合并与关闭保护

**现状与条件：** `TopBar.createTransferPayload` 带transferId/sourceWindow/tab，拖动写localStorage；dragEnd无有效drop时等500ms拆窗。`App` 接受目标后发 `aether-tab-transfer-accepted`，源按processedTransfers去重并移除；最后标签关闭会close窗口。

**不足与证据：** 已有ack设计不能丢；500ms超时等同“目标未接受”的假设有竞态风险，需迟到ack用例验证。不能把“close最后标签”推导为“所有后台任务可终止”，旧状态无完整未提交草稿/任务退出证据。

**优化方案与选择：** A继续timeout/localStorage握手，增加不确定副本；B同进程registry原子转移session，选B。Offered→Accepted→SourceReleased，目标失败源保留；自动拆窗只在明确外部空白落点，取消不是拆窗。

**安全边界：** 用户转移tab授权的是UI会话，不重复远程认证/文件任务或持久化写owner。关闭确认列真实未提交草稿与退出中的任务；取消必须原样保留。tab payload不能来自外部任意JSON并携带可执行能力。

**目标与状态流：** `app/src/workspace/{tab_session,tab_strip,window_registry}.rs`；MoveWithin→Reorder；TransferOffered(id)→TargetAccepted→SourceReleased；CloseRequested→Guard→Close/Keep。

**实施步骤：** ①typed transfer保存源owner与revision；②先创建目标session成功再释放源；③把重复ack做幂等；④无窗口时app任务继续注册，CmdQ统一P05退出保护。

**验收用例：** 重排A/B/C→顺序正确且active ID不变；重复Accepted→只有一个目标tab；创建新窗失败→源tab与草稿保留；迟到ack不再创建第二窗；关闭取消→所有tab状态相同；转移含活动任务→TaskId不变。运行U03 `ui_workspace`、U14 `ui_lifecycle`。

**依赖与证据：** C06、P05、U03；记录所有权迁移与task数，实际拖分离/合并视频覆盖迟到和失败路径，不能只验最终外观。

## F117 · 跨窗口复制移动默认偏好

**现状与条件：** `ThemeSettings.crossWindowDropDefault` 为copy/move/ask，初始copy；`CrossWindowDropBanner` 提供选择。旧Explorer的dragEndAt优先Option复制、Shift移动，Cmd翻转copy/move默认；ask无显式选择在该兜底分支落为copy。

**不足与证据：** 默认、banner按钮、修饰键和dragEnd分支分散，可能出现显示与执行不一致，必须实测而不先定性已发生数据丢失。Fast应用内mask允许Move不代表跨窗目标与光标已理解这些偏好。

**优化方案与选择：** A每个drop入口各算op，容易漂移；B纯resolver输出EffectiveIntent和reason，所有UI/平台/提交共用，选B。保留Option/Shift/Cmd与默认语义，ask改为明确落点选择，取消零任务；这是对旧兜底默选Copy的有意澄清。

**安全边界：** 外部来源未知时只Copy，私有cut token不能被外部伪造；移动按核心effect为事实。EXDEV结果CopiedCrossDevice保留源，UI不得按偏好写“已移动”。冲突或缺少目标能力不能绕过核心确认。

**目标与状态流：** `app/src/operations/drag_drop.rs`、`app/src/services/drag_coordinator.rs`、`core/src/platform.rs`；Hover→Resolve(default,modifiers)→Ask/Copy/Cut→ConfirmedPlan→TaskOutcome。

**实施步骤：** ①冻结同按修饰键优先级Option>Shift>Cmd；②banner、光标、按钮显示resolver结果；③仅一次claim提交；④结果摘要依据item outcome，部分成功不清失败Cut项。

**验收用例：** default=move+Option→Copy源保留；default=copy+Shift→同卷Moved；ask取消→0 task；Cmd+copy默认→Move请求；跨卷move→CopiedCrossDevice且源保留；Option+Shift同时→Copy。运行P03 `p03_drag_coordinator`、U10 `ui_file_operations`。

**依赖与证据：** C05/C06、P02/P03、U10/U13；保存resolver表、实际源/目标与光标录像，比较设置值与完成结果的区别。

## F118 · 重叠窗口拖放置顶

**现状与条件：** BUG.md记载WebKit在指针离开源webview时停止drag事件，旧前端坐标广播失效；后端 `raise_window_at` 遍历窗口几何并set_focus。旧建议CGEventTap为研究路线，尚非新应用必须采用的前提。

**不足与证据：** 有明确重现：上窗拖文件到底层窗，banner可出现但底层不可靠置前。GPUI改原生事件后旧根因可能消失，仍需验证重叠、Retina与多屏；不能照搬“需要输入监控权限”的结论。

**优化方案与选择：** A全局mouse tap补广播，引入输入监控权限和常驻回调；B使用本app原生drag进入/离开与窗口命中，hover延时激活，选B。仅真实目标持续约600ms可放置才置前；若系统API确有缺口，先用小示例确认再评估补丁。

**安全边界：** 操作只覆盖本app窗口，不监视所有应用输入；来源窗口和目标窗口身份都来自registry。频繁focus会误落点或打断输入，置前不等于已提交传输；用户离开/Escape取消后不能再激活过期目标。

**目标与状态流：** `macos/src/drag.rs`、`macos/src/window.rs`、`app/src/services/drag_coordinator.rs`；TargetEntered→HoverTimer(session,target)→ActivateIfStillValid；Exited/Cancelled/Closed使timer失效。

**实施步骤：** ①用两重叠窗重现旧case；②采用平台坐标转换，不用CSS screenX；③每session一个hover timer；④重查target仍可drop且仍存活才激活，不触发重复Submit。

**验收用例：** 停留650ms底层有效目录→只置前一次；掠过100ms→不置前；等500ms后关闭目标→不panic也不激活别窗；两屏不同scale→正确命中；置前后Escape→零传输。运行P03示例并保存真实多屏/重叠记录。

**依赖与证据：** P03/P05、U10/U14；旧BUG步骤复测通过才关闭，单元timer测试不能替代系统实际drag事件。

## F119 · 默认文件管理器接管（排除）

**现状与条件：** README明确“Finder增强工具而不是系统默认文件管理器替代品”，FEATURES/TODO均排除。现有reveal_in_finder/open_path是与系统协作，Open With设置某文件类型默认应用也不是全局接管Finder。

**不足与证据：** 本项无待迁移实现和独立缺陷。新bundle注册可打开的文档类型时若误加全盘目录handler，会实质扩大产品范围，不能以“原生应用常规设置”为由隐含接管。

**优化方案与选择：** A注册目录默认handler并改变LaunchServices，用户系统行为变化大；B保留显式打开/reveal/指定Open With，选B。单文件类型默认应用仅用户明确选择时执行，与全局文件管理器身份隔离。

**安全边界：** 资源是用户全局默认关联及其他应用工作流；本轮没有授权替换Finder、修改系统defaults或拦截所有folder open。安装新app不得主动改旧app或Finder的关联。

**目标与状态流：** 不创建default-file-manager service；`macos/src/workspace.rs`只处理明确Reveal/Open/SetDefaultOpenWith(type,app)，`packaging/macos/Info.plist.in`不声明抢占通用目录默认角色。

**实施步骤：** ①检查bundle document/URL type注册的每项实际用途；②无功能需求的handler不加入；③菜单文案保留“在Finder中显示”；④用安装前后默认打开行为作对照，不调用写系统偏好的测试。

**验收用例：** 安装新app后Finder正常打开目录；应用reveal→Finder定位文件；用户没设置Open With→txt默认应用不变；设置某UTType关联→只该显式动作生效，不改变目录handler。沿P06/P10人工验收。

**依赖与证据：** 无新任务，P06/P10/I05/I06检查范围；保留安装配置与系统行为记录，不把“不接管”误当迁移缺失。

## F120 · Touch Bar（排除）

**现状与条件：** FEATURES明确“不做”，旧源码未有可继承Touch Bar action模型；现有toolbar、键盘快捷键和原生menu才是已经承诺的操作入口。

**不足与证据：** 无独立实现缺陷。为少数硬件写NSTouchBar适配会增加第二份availability/selection映射及无法在多数开发机实测的路径，不属于此次三视图文件工作台必要迁移。

**优化方案与选择：** A补原生Touch Bar，获得硬件捷径但增加维护与验收；B保持标准键盘/菜单/工具栏可达性，选B。以后若单独立项只从typed AppAction投影，不能再复制文件执行逻辑。

**安全边界：** 不新增全局按键监听、输入监控权限或Touch Bar私有API；无触控条也必须可执行全部当前功能。排除硬件入口不能被用来省掉F125键盘与读屏支持。

**目标与状态流：** 不建Touch Bar模块、不引对应framework特性；用户动作继续走 `app/src/actions/router.rs`，按当前focus/selection执行。功能矩阵保持excluded，不显示占位设置。

**实施步骤：** ①设置/帮助中不宣传Touch Bar；②检查打包无额外输入权限；③确认所需文件操作在键盘和菜单均可达；④文档单列本项排除理由而不计已完成组件。

**验收用例：** 无Touch Bar机器→所有菜单快捷键可用；开启VoiceOver→同一文件动作可达；设置搜索“Touch Bar”→无失效开关；安装权限清单→无因本项增加的输入监控。用U05/U14/P10现有证据验证。

**依赖与证据：** 无新增C/U/P工作；U14和I06记录范围与替代入口的实际可用性，不建立假装成功的unsupported硬件实现。

## F121 · 界面动画与减少动态效果

**现状与条件：** `usePrefersReducedMotion` 监听Web媒体查询，`Loader` 在reduce=true时不加旋转和dash动画；其他页面仍大量使用motion/react过渡。此证据只能说明Loader已消费偏好，不能宣称整个应用所有动画已适配。

**不足与证据：** 新GPUI没有CSS matchMedia，若机械保留计时动画会丢系统偏好；无全应用动态效果运行矩阵，这是待验可访问性缺口。后台标签持续动画会增加唤醒与GPU成本，性能幅度要测，不能预先承诺百分比。

**优化方案与选择：** A每控件自设timer和动画时长，简单却难统一关闭；B单一MotionPolicy接Material tokens和系统事件，选B。Reduce Motion直接落最终布局，loading仍有可读状态；图形动画不能承担唯一进度信息。

**安全边界：** 系统偏好与用户设置是输入；主要损害是视觉不适、耗电和任务状态误读。关闭动画不能取消业务任务或跳过确认；动画完成回调不应成为文件提交/资源释放的唯一触发条件。

**目标与状态流：** `macos/src/appearance.rs`、`app/src/theme/transition.rs`、`app/src/ui/progress.rs`；PreferenceChanged→MotionPolicyRevision→SnapOrAnimate；后台/销毁停止帧订阅。

**实施步骤：** ①枚举spinner、弹窗、选择、主题、tab五类motion；②统一时长/easing与policy；③减少动态效果分支保留loading文字/数值；④销毁与后台标签取消ticker，帧回调不读磁盘。

**验收用例：** reduce=true时spinner无循环帧但“读取中”可见；动画中切reduce→立即终态无跳错selection；后台tab一分钟→render counter不增长；任务完成即使动画被禁→仍进入Succeeded。运行U02 `ui_theme`、U14 `ui_lifecycle`。

**依赖与证据：** U02/U14、P09；记录真实系统开关前后视频与frame/timer计数，不能只断言一个布尔值。

## F122 · 结构化错误显示

**现状与条件：** Rust `AppErrorKind` 有PermissionDenied/NotFound/DiskFull/Busy/InvalidPath/Conflict/Cancelled/TrashUnsupported/Internal；TS `normalizeAppError`优先读kind，否则用中英正则猜。`directoryErrorKindForFullDiskAccess` 已把Granted后的permission错误当普通fs拒绝。

**不足与证据：** 字符串推断跨语言/依赖错误会误分类，尤其远程认证/主机key/超时都落Internal；这是源码可见信息损失，不等于权限控制已被绕过。异常detail可能含路径/端点，是否秘密泄露需具体样本，不能全部当泄密。

**优化方案与选择：** A继续扩充正则列表，长期难维护；Bcore稳定code+typed Location+脱敏detail+恢复动作，选B。UI按code翻译，未知保留Internal和支持信息；协议层将错误映射为Authentication/HostKeyChanged/ResourceLimit等，不依赖中文文案决定执行。

**安全边界：** 外部服务、OS和导入文件都能产生错误字符串；不能把它们当命令、HTML或授权信息。恢复按钮只调用对应已捕获操作，不因错误写“请重试”就重放有副作用任务。诊断脱敏与用户实际路径展示分开。

**目标与状态流：** `core/src/domain/error.rs`、`app/src/feedback/error_presenter.rs`、`app/src/i18n/mod.rs`；ServiceError→NormalizeAtBoundary→Render(code)→AllowedRecovery(action)。

**实施步骤：** ①迁移旧9类并补03新类；②每protocol/syscall边界映射；③UI移除权限正则控制分支；④为部分成功携带effects和failed items，不能单toast覆盖已发生结果。

**验收用例：** OS ENOSPC→DiskFull并保留已提交结果；FTP 530→Authentication而非FDA；未知含`denied`文本但code=Network→仍Network；错误含虚构Authorization→日志/导出无秘密；Cancelled不显示成功或重新自动执行。运行C01 `c01_contracts`、U04 `ui_navigation`。

**依赖与证据：** C01/C05/C09/C10、P12、U04/U11；每code的显示/恢复测试及中文英文截图，未知类处理有明确结果。

## F123 · 目录加载状态

**现状与条件：** `ExplorerShell` 通过showBlockingLoading显示Loader与远程连接名称，错误与空态在其后分支；`useExplorerDirectoryData` 用requestId/generation阻止旧结果回写，远程另有UI5秒超时。旧主列表基本等待整批结果，不等于新core批事件已接线。

**不足与证据：** UI超时不证明worker退出；完整/部分/失败状态若只用loading布尔会隐藏已经读到的条目和错误。大目录真实首批可见时间需测，不把GPUI换渲染器当作扫描自动更快。

**优化方案与选择：** A继续全屏spinner直到Vec返回，状态简单但阻塞浏览；B带request的Loading→Partial→Ready/Incomplete/Failed，选B。首批256条可呈现“正在读取”，最终稳定排序一次；Unknown total用不定进度，不估假百分比。

**安全边界：** 文件系统/远程响应是输入；条目数和媒体请求限额必须贯穿。Partial不能当完整目录用于“全选全部文件”的隐含授权；执行计划以真实捕获集合/明确范围确认。取消只是Cancelling直到底层停止。

**目标与状态流：** `core/src/domain/task.rs`、`app/src/navigation/directory_controller.rs`、`app/src/workspace/shell.rs`；Batch(request)累积，Finished才标完整，Failed可保留部分并显示incomplete。

**实施步骤：** ①用enum替换loading/error/empty冲突组合；②连接C02批流及背压；③切目录递增generation、取消旧task；④操作capability考虑目录完整性并给出范围提示。

**验收用例：** 10000项分批→首256可见且状态读取中；第300项后EACCES→保留partial并明确未完成；A慢B快→A批不混入B；未知总数→无虚假100%；取消后worker未停→仍Cancelling。运行C02 `c02_directory`、U04 `ui_navigation`。

**依赖与证据：** C01/C02/C06、S05、U04/U06；真实批次时间、最终排序/选择正确、取消与partial截图，不以loader动画流畅替代加载完成。

## F124 · 空目录、无结果与收藏为空状态

**现状与条件：** `ExplorerShell` 已区分noResults、emptyFavorites、emptyRecent、emptyTag、emptyFolder；FEATURES仍将快捷操作入口标未完成，因此清单为partial。错误由单独loadError分支显示，不能把错误后的空数组直接当空目录。

**不足与证据：** 已有区分文案值得保留；缺少明确下一步动作，空白页让用户不知道是过滤、无收藏或目录真空。不存在本项独立安全漏洞，但错误/未完成误为空会误导用户重复创建。

**优化方案与选择：** A一个空图标加通用刷新，省布局却不给正确恢复；B按EmptyReason生成一句话和一个主动作，选B。无结果清过滤、空Local目录新建、收藏为空引导收藏、最近为空去浏览，remote空目录不出现写入动作。

**安全边界：** 状态由已完成快照和过滤计数决定，外部服务返回失败不能变Empty。创建按钮仍走core校验/冲突；Collection只有导航与组织，不隐式创建磁盘文件。空态不主动扫描用户其他目录填充内容。

**目标与状态流：** `app/src/navigation/empty_state.rs`、`app/src/workspace/shell.rs`、`app/src/operations/action_presenter.rs`；Ready(snapshot,projection)→EmptyReason→AllowedAction，Loading/Incomplete/Error不进入Empty。

**实施步骤：** ①区分raw count与filtered count；②把Location capability参与动作选择；③清过滤保留排序/路径；④绑定真实动作并检查缩放、读屏标签，不加空泛营销段落。

**验收用例：** raw=10/query无匹配→“无结果”+清筛选，点击恢复10项；Local raw=0完成→可新建；Favorites=0→无新建磁盘按钮；Remote=0→只读空态；扫描失败零条→错误重试而非空目录。运行U04 `ui_navigation`、U10 `ui_file_operations`。

**依赖与证据：** C02/C11、U04/U10/U14；五种真实状态截图和按钮触发的请求断言，不能只修改文案。

## F125 · 完整键盘与屏幕阅读器无障碍

**现状与条件：** 旧键盘resolver和context menu已有部分支持，RemoteConnectionDialog有role=dialog/aria-modal；FEATURES与清单均不是全覆盖证明。Fast有AccessKit适配器，Material自审AT覆盖不充分，不能从库实现推导自绘网格、Miller列可用。

**不足与证据：** 缺真实VoiceOver完整流程、虚拟化节点identity和native preview焦点验证；属于待验可访问性缺口，不虚构某个控件必定无法朗读。大规模虚拟列表不能每次滚动复用ID造成读屏对象错位。

**优化方案与选择：** A视觉元素补name就交付，成本低却无状态/操作；B稳定ID+role/name/state/actions+focus路由+实际读屏，选B。复用Kit语义控件，自绘文件区提供语义桥；无可达性的“更漂亮div”不替代可用控件。

**安全边界：** assistive tech是合法用户输入主体，触发动作仍走同一capability和确认；不能通过a11y action调用灰色Trash。选择误报可能操作错误文件，需名/父路径/selected/focused一致；隐私内容仍遵守敏感预览规则。

**目标与状态流：** `app/src/accessibility/file_nodes.rs`、`app/src/actions/router.rs`、`app/src/workspace/overlay_stack.rs`、`app/src/platform/native_host.rs`；FocusMoved→UpdateTree→ActionRequested→同一router。

**实施步骤：** ①列出侧栏/tab/文件/预览/任务/dialog语义清单；②虚拟行按EntryKey生成稳定ID；③dialog困锁与关闭返回触发者；④实际VoiceOver与简体拼音全路径操作，再修原owner而非加平行界面。

**验收用例：** 同名不同列两个文件→读到上下文且ID不同；滚出再滚回→原对象identity不串；dialog取消→焦点回原按钮；读屏激活disabled Trash→0请求；PDF焦点回文件区→Space作用正确；200%文字缩放仍可操作。运行U14 `ui_accessibility`、`ui_lifecycle`，并真实VoiceOver实测。

**依赖与证据：** P04/P05/P09、U05/U14；树断言、键盘录像和实际朗读记录分别保存；没有真实AT证据时此项保持partial。

## F126 · 本地 panic 日志与启动提示

**现状与条件：** 旧 `src-tauri/src/commands/diagnostics.rs` 安装 panic hook，把时间、源码位置和 panic message 追加到本地 `panic.log`；读取接口只取有界尾部。`src/lib/startup-diagnostics.ts` 用内容长度及滚动摘要标识已看记录，下一次启动遇到未看崩溃才提示。原功能没有远程上报，迁移必须保留“查看后决定是否复制”的用户控制，而不是仅写一个无人可见的文件。

**不足与证据：** 旧追加路径没有在该函数内设置严格文件权限或轮转；panic payload 可能带路径或业务参数，因此不能把全部原文默认为可公开诊断。启动提示的标识只用于避免重复打扰，不能被描述为完整性签名。新进程意外退出与正常关闭需要分开，未成功写出的日志也不能伪装为“没有发生崩溃”。

**优化方案与选择：** A沿用无界追加并每次弹窗，代码少但占用和打扰不断增长；B采用新产品独立日志目录、有界尾读、有限轮转及已看记录，选B。提示展示发生时间和查看入口，详细内容按需加载；既有 panic hook 与常规错误日志共用脱敏规则，业务错误保持正常可恢复路径，不为记录日志而主动 panic。

**安全边界：** 默认文件权限0600、目录0700；不记录密码、令牌、AI请求正文、完整选中文件清单。只读取新产品的日志，用户导入旧设置不会自动读取旧应用崩溃内容。测试必须使用显式独立profile，不能用修改HOME来影响系统目录；用户没有点击复制或导出前，内容始终留在本机。

**目标与状态流：** `macos/src/paths.rs` 确定独立目录，应用启动装配负责hook及启动记录；设置诊断页消费有界摘要。启动→读取最近记录→与已看标识比较→未看提示/正常继续；查看并关闭后才更新已看状态，读取失败有单独错误，不清除旧证据。

**实施步骤：** ①提取旧日志和提示的真实条件；②将写入、轮转和尾读集中在同一服务；③初始化时先建立profile路径，再装hook；④界面提供查看、复制与日志目录入口；⑤在子进程夹具中制造受控panic，重启检查提示不会反复出现。

**验收用例：** 空日志→无崩溃提示；新增一次受控panic→下次启动显示一次；确认已看后再启动→不重复，新增另一记录→再次显示；超大文件→只读约定尾部；虚构令牌进入错误样本→诊断正文没有令牌；日志目录只读→应用仍可启动并说明无法读取。

**依赖与证据：** P12、U13、I01；保存独立profile路径、轮转前后大小、启动提示及已看状态测试。发生过本地Rust异常只能证明hook路径，不能代替真实发行安装包的崩溃恢复；没有远程上传任务，也不增加第三方遥测依赖。

## F127 · 脱敏诊断复制、日志配置目录与最近崩溃

**现状与条件：** `useSettingsDiagnostics.ts` 汇总版本、平台、语言、日志与配置位置，以及少量设置摘要；AI提供商只写类型、启用与是否有key，不直接导出key。页面提供复制诊断、打开日志目录、打开配置目录、读取和复制最近panic的独立按钮。普通查看设置不会自动发送报告到外部服务，这一交互条件必须保留。

**不足与证据：** 旧报告由前端临时拼装，完整本地目录和提供商名称可能包含个人信息；多个调用失败时用通用“不可用”替代，读者难以区分未配置与权限拒绝。最近panic原文复制和普通脱敏报告采用不同路径，迁移不能只检查其中一个入口就声称整份诊断已经脱敏。

**优化方案与选择：** A继续在各按钮中分别拼JSON，容易漂移；B由单一服务输出类型化诊断，UI只展示、复制或保存，选B。默认报告显示新产品版本、架构、系统、匿名化任务状态和错误类别；完整安装位置仅进入用户主动选择的发行候选证据模式，用于核对签名身份与FDA，不混入常规支持报告。

**安全边界：** 日志、远程错误和第三方响应均为不可信文本；不得作为HTML或命令执行。默认删除秘密、AI正文及完整文件清单，路径用可理解的隐私替代显示。打开目录必须用当前 `AppPaths` 的真实PathBuf，不能从展示用脱敏字符串重建；点击配置目录也不能改变设置、读取Keychain或扫描旧产品数据。

**目标与状态流：** `app/src/views/settings/diagnostics.rs` 消费诊断值，`macos/src/workspace.rs` 负责真实系统打开和剪贴板适配。Idle→Collecting→Ready→Copied/Exported；收集、复制、打开失败分别反馈，失败保持报告可查看，防止“已复制”先于系统剪贴板写入结果。

**实施步骤：** ①列出每个报告字段的来源和隐私等级；②将版本身份与匿名化设置摘要集中构造；③复用原生文本剪贴板和打开目录入口；④把最近崩溃读取接入同一有界服务；⑤用虚构路径、令牌和错误正文检查最终可复制文本。

**验收用例：** 含虚构API key的provider→报告只显示有无凭据；配置profile中点击目录→打开profile而非默认用户目录；剪贴板写失败→保留正文并显示错误；没有panic→明确无记录；存在普通网络错误→报告保留错误类别但不泄露Authorization头；复制后读取剪贴板→与可见报告一致。

**依赖与证据：** P02、P06、P12、U13；附可审查的脱敏样本、目录定位结果和复制读回。诊断服务应帮助用户定位问题，不能成为自动抓取个人文件的新通道；真实签名与FDA结论仍按对应发行证据判断。

## F128 · 缓存清理

**现状与条件：** `useSettingsCleanup.ts` 清除旧Web存储中的拖动、cache、temp键，并清空sessionStorage；随后尝试调用 `clear_app_cache`，该后端失败被当作可选结果忽略。新应用没有这些Web存储，用户的真实需求是释放可再生缩略图与临时缓存，并得到实际清理结果，不能保留一个计数只代表前端键的按钮。

**不足与证据：** 旧入口即使后端清理失败也可能展示成功，统计单位和磁盘释放量不一致。以字符串包含cache或temp判断所有权不适合迁移到真实目录；用户也可能给普通文件取类似名字。清缓存不等于重置设置，不等于清历史，更不等于删除正在进行的传输staging文件。

**优化方案与选择：** A递归删除整个应用数据目录，简单但会破坏持久数据；B由各可再生缓存owner声明可删除产物并返回真实数量，选B。当前 `ThumbnailService::clear_cache` 只删除自己完成的thumb/wall PNG；生成中的独占临时文件仍由请求owner管理。正常自动清理按文件数和总字节预算执行，手动清理走相同所有权边界。

**安全边界：** 只允许当前新产品cache路径；profile启用时必须落在profile/cache。不要跟随目录中的符号链接去删除目标，不操作用户源图、数据库、收藏、Keychain、设置或历史记录。清理与写入提交共用cache锁，避免删去半写文件；UI不能把缓存路径当作用户文件移动或废纸篓对象。

**目标与状态流：** `macos/src/thumbnails.rs` 拥有磁盘图像缓存，`app/src/views/settings/diagnostics.rs` 显示结果。Idle→Cleaning→Completed(removed_count)/Failed；清理后视图丢弃失效路径并按当前generation重新请求，不把旧回包覆盖新选中对象。

**实施步骤：** ①盘点新项目实际缓存，不移植无意义Web键规则；②为每种缓存固定前缀及目录；③并发写入、清理和自动淘汰由一个owner串行提交；④按钮展示真实删除数，错误可见；⑤检查当前选中预览仍能重新生成且用户源文件未变。

**验收用例：** 两个完成PNG加一个inflight临时文件和一个无关文件→只删除两个；运行中的生成→清理不会截断其临时文件；cache无写权限→显示失败而非零项成功；profile清理→默认用户目录不变；清理后再次打开图片→重新生成正确缩略图；清理设置页→收藏、历史和主题仍存在。

**依赖与证据：** C11、P04、U09、U13；现有平台单测覆盖只删服务产物，真实Quick Look smoke覆盖可再生成路径。最终UI还需验证失效后的图片回填；磁盘计数与逻辑删除数量分别记录，不能凭一个成功toast断言磁盘空间已立即回收。

## F129 · 更新检查、下载安装与重启入口

**现状与条件：** 旧 `useSettingsUpdate.ts` 用Tauri updater执行检查和downloadAndInstall，随后直接relaunch；页面区分checking、current、available、downloading、installing与restarting，并使用旧产品GitHub链接。清单为partial，因为存在入口不代表新应用已拥有独立签名、feed和完整安装验证。

**不足与证据：** 原前端在下载开始时再次check，可能遇到版本变化；重启路径没有证明活动文件任务已经结束。旧Tauri的签名格式、endpoint和app身份不能转给新GPUI产品。空feed不能被映射成“已经最新”，下载结束也不意味着当前运行进程已换成新版本。

**优化方案与选择：** A自行下载并覆盖运行中的app，需重造签名、安装和恢复逻辑；B采用官方Sparkle标准控制器负责更新UI、校验、安装和重启，选B。Rust保留主线程controller及delegate，菜单和设置共用入口；缺独立feed或公钥时返回NotConfigured，并显示真实配置状态。

**安全边界：** feed必须HTTPS且没有内嵌凭据，归档与feed签名分别由固定Sparkle工具验证。安装前接共享任务退出保护：willInstall阻止新文件变更，延期回调在任务终态后只调用一次；通用quit guard覆盖Sparkle不触发延期的退出场景。用户拒绝或更新失败时当前app仍可使用，不提前写已更新。

**目标与状态流：** `macos/src/updater.rs`、`app/src/views/native.rs` 和设置诊断页；Unconfigured或Ready→Checking→标准Sparkle交互→InstallationPending→TasksDrained→Relaunch。`set_installation_guard` 与 `poll_pending_install` 由应用共享任务owner消费，原生对象不跨线程。

**实施步骤：** ①固定Sparkle2.9.6来源、许可证及framework验证；②生成独立Info.plist配置；③接菜单、设置和任务退出保护；④构建两个新应用候选版本；⑤用候选feed验证成功、取消、网络中断与坏签名；⑥正式feed发布另走授权发布流程。

**验收用例：** 没有feed→NotConfigured；无更新→由真实服务报告current；正在复制→安装等待且禁止新变更；取消任务后终态→延期handler仅一次；错误签名→不安装且旧版本可启动；N升级N+1→当前版本、设置和Keychain实际可读。普通HEAD release页面检查只能说明链接可达。

**依赖与证据：** P10/P11、U13、I01/I05；当前本地native smoke证明未配置状态和controller入口可构建，真实N→N+1仍依赖独立feed及签名。不得用已有官方framework的签名替代新应用Developer ID、公证或更新包签名证据。

## F130 · GitHub DMG 发行流程

**现状与条件：** 旧FEATURES、TODO和发行runbook包含构建、DMG、签名、公证与GitHub发布流程，但清单标partial；这表示有发行机制与待办，并不证明当前新GPUI候选已在目标机器安装运行。新产品必须有独立名称、bundle ID、数据、Keychain service和更新源，旧产品继续保留。

**不足与证据：** 构建机能运行debug二进制只覆盖开发路径；只设置最低系统字符串也不能证明所有Mach-O依赖支持该系统。ARM成功不能推导Intel成功，框架包含两架构也不能替代主二进制检查。未提供真实签名身份或发布目标时不能生成带虚构地址的可发布声明。

**优化方案与选择：** A手动拷贝.app后临时补签，步骤难复现；B采用版本单源、固定输入和分阶段可验证脚本，选B。先分别编译两架构再合并，正确嵌入Sparkle、资源及许可证；签名从最内层helper到app，公证和staple完成后才生成最终DMG与更新归档。

**安全边界：** 构建、签名、公证与上传是不同权限；本地构建授权不自动允许公开发布。私钥只使用Keychain或既定CI secret，不写源码、shell输出或日志。签名后不再修改包内容，发布资产使用版本化不可变路径，候选验证完成后才切正式feed；不能复用旧产品身份或上传覆盖旧安装包。

**目标与状态流：** `packaging/macos/`、`scripts/macos/` 与release配置；Source→BuiltPerArch→Universal→Bundled→Signed→Notarized→Stapled→DMG→CandidateVerified→Published。每步引用同一version/build，并记录失败所在阶段；缺凭据停在本地可审查产物，不改成假成功。

**实施步骤：** ①检查实际Rust、SDK与依赖锁；②编译并检查架构和最低加载版本；③装配独立资源与Info.plist；④按层签名、公证、staple并验证；⑤Finder挂载DMG、拖入Applications、首次启动；⑥验证数据与更新，再按授权上传GitHub资产。

**验收用例：** 两架构二进制→lipo显示ARM与Intel；bundle标识→新产品ID；丢失Sparkle或资源→打包验证失败；Developer ID缺失→正式release脚本拒绝但保留开发候选；从DMG安装→菜单、预览、文件操作可用；旧app已存在→两者安装与数据互不覆盖。

**依赖与证据：** P10/P11/P12、U14、I05/I06；保存真实签名、公证、staple、Gatekeeper、架构和安装运行结果。这里不把历史runbook当成执行记录；可用的本地DMG与公开正式发行需要分别标明状态，让用户知道具体可做的下一步。

## F131 · App Store 分发（排除）

**现状与条件：** FEATURES与TODO将App Store列为排除范围；当前产品定位是GitHub分发的non-sandbox文件工作台，依靠用户主动操作和macOS TCC/FDA读取所选位置。旧产品没有可以直接移植的商店购买、收据校验、商店更新或审核流程，不能把原生重构自动解释为商店上架授权。

**不足与证据：** 本项没有待修复的独立实现错误。贸然加sandbox entitlement会改变跨目录文件操作、终端启动、远程私钥与挂载卷访问的契约；仅为通过某个本地检查添加这些权限，可能使当前已授权能力失效。商店审查要求和发行证书也不是Developer ID公证的同一个流程。

**优化方案与选择：** A同时维护商店与站外两个版本，增加权限与更新矩阵且没有本轮需求；B继续完成GitHub DMG、Developer ID与Sparkle路径，选B。若未来单独立项商店版本，应先确认用户收益、沙盒文件授权模型和受影响功能，不在当前项目放一个无法完成的商店上传开关。

**安全边界：** 不向App Store Connect创建产品、上传包或使用商店凭据；不声明已通过Apple审核。non-sandbox不意味着绕过TCC，仍由用户授权访问受保护文件。安装脚本不能为了维持功能偷偷移除Gatekeeper、安全策略或用户权限，所有当前发行要求继续按P10验证。

**目标与状态流：** 本轮不创建store发行模块、收据服务或商店专属数据目录；packaging仅生成独立站外候选，状态保持excluded。设置中的更新按钮继续解释Sparkle实际状态，不出现“前往商店更新”的无效入口；商店研究只能作为另一个明确任务。

**实施步骤：** ①检查manifest没有误加入App Sandbox；②确认文档与下载页只描述真实GitHub发布方式；③核对更新入口不会跳到不存在的商店商品；④记录排除范围与影响，避免后续执行者把未实现误补为空成功适配器。

**验收用例：** 安装候选→文件访问保持当前合同；检查entitlement→没有因本项新增sandbox；点击更新→走新产品Sparkle或未配置提示；发布包与许可证→没有商店收据占位；搜索设置→无不可用商店购买入口；缺商店凭据→不影响已授权的本地构建和DMG验证。

**依赖与证据：** 无新增C/U/P实现卡，P10与I06核查发行范围。保留实际manifest、entitlement和发行说明即可；不写虚构商店测试，也不把排除项计为功能实现失败。正式发布完成的判断依然以当前GitHub路径的真实产物与证据为准。

## F132 · SFTP 只读目录浏览

**现状与条件：** 旧remote模型、Rust服务和连接对话框支持SFTP连接测试、列目录和远程路径导航；目录条目交给三种视图浏览，远程文件写入不在当前能力内。新实现必须保留密码与私钥两种认证、端口、base path、用户自选服务器以及明确错误，不能只保留一个协议名称。

**不足与证据：** 服务器地址和目录内容是外部输入；必须先验证主机身份再读取或提交凭据。仅展示一个SHA256指纹而没有用户信任决策不能算已验证连接。缓存会话如果忽略连接修订或主机信任变化，可能把新配置发送到旧身份，需以实际缓存签名和重连行为验证。

**优化方案与选择：** A自行实现SSH或永久信任首次返回的key，维护和身份风险高；B使用成熟ssh2/libssh2，显式HostKeyUnknown/Changed与信任记录，选B。会话复用按连接配置、公开revision、主机信任及私钥文件身份失效；错误时丢弃会话，不能为兼容未知主机追加旧弱算法。

**安全边界：** 检查host key发生在Keychain get与认证之前；主机变化不会静默更新信任。远程路径不转成本地PathBuf执行文件操作，服务器返回无法无损表达的名字明确拒绝。目录最多100000项，阻塞调用有总期限和取消检查；连接测试只认证及必要目录读取，不创建远程marker。

**目标与状态流：** `core/src/remote.rs`、`core/src/remote/sftp.rs`、平台Keychain与UI连接表单；Draft→DetectHostKey→AwaitTrust→Authenticate→List→Ready/Failed。每连接串行会话，全局预算由应用调度；列表结果带请求代次，过期回包不更新当前路径。

**实施步骤：** ①冻结连接字段和secret三态；②在认证之前落实信任判断；③复用会话时核对公开身份；④把目录元数据映射为RemoteEntry；⑤在localhost OpenSSH夹具中验证首次信任、已知主机与变更key，清理仅本次夹具进程。

**验收用例：** 未知key→显示指纹且不读secret；用户确认后→能列指定夹具目录；换host key→HostKeyChanged且不认证；错误密码→Authentication；取消慢连接→worker最终退出；保存新host并Keep旧凭据→先返回Conflict；同名远端条目排序后选择按key保持。

**依赖与证据：** C08/C09、P01、U15；已有localhost协议与凭据边界测试是服务证据，UI仍需实测信任确认、取消及列表。记录所用OpenSSH/库版本和虚构测试数据；本项不新增远程上传、shell命令或sudo操作。

## F133 · FTP 只读目录浏览

**现状与条件：** 旧连接管理提供FTP协议和用户名密码，列表服务解析远程目录供本地浏览投影；用户可以选择内网或其他明确服务器，迁移不能为了简化网络支持而删除FTP。FTP没有SFTP的主机密钥验证，是否允许明文连接需要在连接测试和保存交互中明确表达。

**不足与证据：** 控制通道、多行欢迎、被动数据连接与目录行都可能慢、截断或恶意扩张；界面超时不代表底层socket已关闭。旧协议行为必须从真实FTP库和fixture确认，不能手写一套只处理示例响应的伪协议后声称兼容。PASV地址也不能无条件把客户端转向服务器给出的任意主机。

**优化方案与选择：** A自己解析FTP状态机，短期可跑例子但长期协议细节不可控；B采用suppaftp13并在读写边界加入取消、期限和预算，选B。优先成熟MLSD解析，必要时使用库已有LIST解析；PASV数据连接固定到已连接控制peer，EPSV按协议复用控制端主机。

**安全边界：** 用户名和路径拒绝CR/LF控制注入，secret不输出到错误或日志。控制响应总预算256KiB、数据行64KiB、目录总量16MiB及100000项，超过时返回ResourceLimit。明文FTP的风险确认只对本连接草稿有效，不能由外部响应伪造；操作范围保持只读列表与测试。

**目标与状态流：** `core/src/remote/ftp.rs` 和统一RemoteService；Validated→Connected→Authenticated→PassiveData→Listing→Ready。取消时中断关联socket并等待阻塞任务结束，终态之后释放预算；失败不把已经收到的片段冒充完整目录成功。

**实施步骤：** ①锁定成熟库版本并禁止自定义控制协议；②在连接前校验所有控制字段；③包装控制和数据读边界；④将PASV和EPSV行为交给可验证实现；⑤用本地TCP夹具分别复现EOF、多行超长、慢欢迎、MLSD正常列表和取消。

**验收用例：** 多行欢迎未结束即EOF→短时间返回错误；用户名含换行→零网络连接；PASV宣称不同IP→仍连接控制peer；正常MLSD含空格和Unicode→准确返回叶名称；取消阻塞欢迎→socket关闭且worker回收；超长单行或超预算目录→ResourceLimit，不分配无界内存。

**依赖与证据：** C09、U15；已有remote_boundaries覆盖多行EOF、控制注入、慢连接取消和PASV/MLSD行为。真实外部FTP服务器的差异应附协议日志摘要及版本，不输出登录命令；没有执行远端写入，远程上传仍属于F138的延期范围。

## F134 · WebDAV HTTPS 与 HTTP 只读浏览

**现状与条件：** 原连接表单区分HTTPS WebDAV与HTTP WebDAV，保存主机、端口、用户和base path，目录浏览使用协议请求返回的集合和文件信息。HTTPS与HTTP都是现有能力，HTTP用户确认后可用于本机或内网测试；两者都不能映射成挂载后的本地目录而获得写入能力。

**不足与证据：** href可能是绝对URL或编码路径，XML实体、百分号解码和base path处理若重复执行会改变文件名。响应可以包含失败propstat、重复条目、外部路径或DOCTYPE；只解析标签文本而忽略状态会把错误属性当真。自动跨源重定向还可能携带认证信息去另一个服务。

**优化方案与选择：** A拼接字符串URL并全量DOM解析，容易双重编码且资源无界；B使用url crate维护路径层级、成熟XML流解析器读取成功propstat，选B。PROPFIND固定Depth1，忽略本目录自身项，按真实远程key去重；重定向不自动携带凭据，连接错误与格式错误分别反馈。

**安全边界：** TLS正常验证，不能为连接成功关闭证书检查。HTTP继续要求明文确认；用户名密码只在已验证草稿身份范围使用。拒绝DTD/外部实体，响应总字节、节点和条目数有上限；href必须属于请求的同源直接子目录，不能把服务器任意URL送去系统打开或下载。

**目标与状态流：** `core/src/remote/webdav.rs` 与RemoteService；Validated→PROPFIND→BoundedXML→SuccessfulProperties→RemoteEntries→Ready。任何取消、超限或格式错误结束当前请求，UI按generation丢弃旧结果；显示名称来自一次正确解码，执行路径仍保持协议语义。

**实施步骤：** ①明确base path的编码责任；②构建Depth1请求并关闭自动重定向；③逐response解析href与成功属性；④拒绝外源、越界与嵌套非直接子项；⑤用本地HTTP夹具覆盖XML实体、Unicode、空目录、失败propstat和不同源302。

**验收用例：** 文件名含空格、`&`、中文→恰好解码一次；base含百分号→请求不二次错误转换；跨源302→返回Network且另一监听端零请求；401→Authentication；DOCTYPE→拒绝；某propstat404但另一200→仅采纳成功属性；空集合→真正空目录，服务器500→错误而非空态。

**依赖与证据：** C09、U15；remote_boundaries及模块测试覆盖href实体、base编码和不跟随跨源跳转。最终还需UI的HTTP确认与HTTPS正常连接证据；不能把关闭重定向解释为删除合法内网服务，也不能把只读浏览扩大为WebDAV写入。

## F135 · 远程连接增改删与测试

**现状与条件：** `RemoteConnectionDialog.tsx` 和旧App管理远程配置的新增、编辑、删除、测试及启用状态，测试可能发生在未保存草稿上。连接名称服务于显示，host、协议、端口、用户名、认证方式和base path共同决定实际连接，不能只按名称缓存测试成功或凭据。

**不足与证据：** 编辑期间的异步测试如果无草稿代次，旧host成功回包可能覆盖当前新host；删除持久配置后，旧任务也可能继续返回。多个窗口同时写配置需要revision而非最后一次整份覆盖。所谓“删除连接”只能删除本地定义，不允许借此清空远端目录或未经确认删除用户私钥文件。

**优化方案与选择：** A表单直接改共享保存对象，少一份草稿却容易半保存；B受控草稿、明确测试与乐观revision提交，选B。测试捕获整份身份和generation，结果只标注该次草稿；保存成功后统一广播配置变化，失效缓存并取消对应旧请求，删除与禁用保持不同语义。

**安全边界：** secret采取Keep/Set/Clear三态；身份变化且Keep现有secret时在读Keychain之前拒绝，要求用户输入新secret或明确清除。导入连接清掉secret引用和revision，不能冒用其他账户引用。删除只操作新数据库连接记录与其孤立凭据清理队列，远端数据完全保留。

**目标与状态流：** `core/src/remote.rs`、`core/src/storage/` 与UI远程表单；New/Edit→Validate→OptionalTest(generation)→Save(expected_revision)→Saved/Conflict。删除捕获ID和revision，取消表单不提交，认证错误不会自动保存空密码或改启用状态。

**实施步骤：** ①整理每种协议可用字段和端口默认值；②表单独立维护secret意图；③测试请求绑定草稿代次及取消；④保存采用事务revision并更新会话失效；⑤删除后更新侧栏、标签和首页引用，不让过期连接恢复显示成可用。

**验收用例：** A测试未返回即改B→A结果不标B成功；两窗同时编辑→后一旧revision保存Conflict；取消新增→数据库无记录；删连接→远端文件无任何删除请求；host变化Keep→零secret读取；导入含伪secret ID→引用被清除；禁用连接→保留配置但导航说明不可用。

**依赖与证据：** C08/C09/C11、U15；credential_binding证明host变化无法重用旧密码，UI仍需真实表单代次、取消和错误可读性验证。记录保存前后配置与任务终态，不能以表单关闭或按钮颜色变化作为保存成功的唯一证据。

## F136 · SFTP 密码、私钥口令与 Keychain

**现状与条件：** 旧远程连接支持密码认证或私钥文件加可选口令，凭据由远程服务交给Keychain存取；对话框允许保留已有secret而不回显正文。新应用拥有独立service `com.aether.explorer.gpui`，旧Keychain不会因为同名连接自动迁入，用户需要明确重录必要凭据。

**不足与证据：** 空输入可能表示不改，也可能表示清除，若只用Option字符串会丢失意图。数据库引用提交失败但新secret已写入会留下孤立账户；先删除旧secret再写数据库则可能破坏原可用连接。私钥路径与文件内容属于不同敏感度，展示路径不授权把正文送到预览或AI服务。

**优化方案与选择：** A一把固定account反复覆盖，代码少但事务失败难恢复；B每次新secret独立ID，先写入并读回验证，再事务切换引用，最后清理旧账户，选B。清理失败保留可重试队列，已提交的新引用仍可使用；类型化SecretString不实现常规序列化，尽量缩短明文驻留。

**安全边界：** 获取凭据必须先校验连接identity和SFTP主机key；host、用户名、协议、认证方式或私钥身份改变时不能沿用旧绑定。Keychain拒绝、锁定、缺失和用户取消分别映射可恢复错误，不自动降为匿名认证。导出和诊断只含公开配置及有无凭据，不含secret ID可跨产品复用的承诺。

**目标与状态流：** `core/src/secrets.rs`、`core/src/remote.rs`、`macos/src/keychain.rs`；Keep保持当前引用；Set→PreparedCleanup→KeychainWrite→ReadBack→DBCommit→OldCleanup；Clear→DBClear→OldCleanup。私钥文件在连接时读取，缓存以其对象身份失效，不缓存正文用于UI。

**实施步骤：** ①固定SecretId命名和三态表单；②新增前登记清理候选；③写后读回，失败不切引用；④数据库事务保存新revision并移除有效secret的清理记录；⑤后台重试孤立清理；⑥用虚构secret及可控故障存储模拟每个失败阶段。

**验收用例：** Keep→不覆盖旧密码；Set新值且DB冲突→旧连接仍可用，新账户可回收；Clear→保存无secret且清理旧账户；更改host并测试→拒绝读取旧secret；锁定Keychain→Authentication提示；私钥带口令→仅认证时使用；导出JSON和日志→无虚构密码或私钥正文。

**依赖与证据：** C08/C09、P01、U15；已有凭据替换、清除、身份变更和导入revision0测试。真实登录Keychain访问在独立应用身份下验收，不能用内存mock或Terminal进程的授权替代新签名bundle的用户交互证据。

## F137 · 远程 Miller 列、本地筛选与排序

**现状与条件：** 旧目录与视图状态hook把远程条目投影到列表、网格和Miller列，并在已取回的目录项上进行搜索、排序及选择。Miller展开多个目录时，祖先列仍是有效浏览上下文；用户可返回上级和切换同级目录，不能将远程支持缩为一个不可导航的连接测试结果框。

**不足与证据：** 远程延迟放大了单全局generation的缺陷：展开后代不应取消仍展示的祖先列，切换祖先却必须使全部旧后代失效。按格式化大小或日期字符串排序会出现数值顺序错误，虚拟行复用index会让选中对象随排序改变。尚未完全加载的目录不能被标成无结果。

**优化方案与选择：** A每列复制整个远程服务与连接对象，容易多认证和状态分叉；B共享RemoteService和连接会话，每列独立RequestScope与UI投影，选B。筛选排序只处理已确认条目，稳定选择依赖connection ID加远程path；服务不拥有显示顺序，三视图消费同一投影规则。

**安全边界：** RemoteEntry无本地文件能力，隐藏按钮与禁用快捷键都必须落实到同一动作router。显示名只是展示，路径不能先拼成本地字符串再用于打开、重命名或Quick Look。服务器错误、取消与部分列表保持明确状态；全选以实际快照条目为范围，不暗示服务器全目录授权。

**目标与状态流：** `app/src/state/`、目录控制器、文件视图及 `core/src/remote.rs`；ColumnLoading(request)→Ready(snapshot)→FilteredSortedProjection；祖先导航→取消后代scope→创建新分支。窗口关闭释放观察者，网络任务收到取消并在终态后回收预算，不用UI失去引用假装取消完成。

**实施步骤：** ①将远程key和Local key统一在Location领域中；②为每列建generation；③以原始数值排序并统一扩展名分类；④选中、焦点与anchor按key保存；⑤把Remote capability加入菜单、快捷键和空态；⑥用受控慢响应交错祖先与后代结果。

**验收用例：** A列慢响应后用户转B→A结果不覆盖B；祖先展开新目录→旧后代取消且祖先选择保持；10MB与2MB→数值正确；搜索无匹配→无结果且可清筛选；相同叶名不同目录→key不同；远程文件选中按Delete/Space/复制→不会调用本地写或预览；换视图→同一对象仍选中。

**依赖与证据：** C01/C02/C09、U04/U06/U07/U08/U15；服务fixture与UI代次测试分别提供协议和投影证据。性能记录应包含网络等待、首批/完整列表和视图渲染，不能把本地虚拟滚动流畅等同于远程目录已经全部读取。

## F138 · 远程文件写入、下载与内容预览（延期）

**现状与条件：** 清单将此项标planned，当前远程第一版明确只有连接测试和只读目录浏览。旧文件操作hook与ExplorerView会对远程位置限制动作；远程文件名、大小、时间等目录属性不等于已经下载内容。新实现应保留可理解的能力限制，而不是创建一个点后没有结果的上传或预览按钮。

**不足与证据：** 没有当前可继承的远程写入事务、下载恢复、冲突处理或内容缓存完整实现，因此不能把缺口当成已实现功能迁移遗漏。直接把远程URL交给本地文件操作或原生Quick Look会混淆权限与资源边界，也可能造成凭据外发；给Remote补一个临时本地path并不能解决这些契约。

**优化方案与选择：** A顺手加入同步下载和上传以让按钮可点击，扩大范围且没有恢复设计；B维持只读能力并将未来传输作为单独垂直任务，选B。未来若立项，应先定义远程对象身份、临时下载所有权、总字节预算、取消、覆盖及部分成功；内容预览只消费已验证的本地缓存。

**安全边界：** 当前不发PUT、DELETE、MKCOL、远程rename或上传命令，不把远端路径传给本地trash/copy/archive/AI执行。测试连接不创建远端marker。用户明确保存连接不等于授权下载全部文件；未来内容下载也要区分可预览类型、敏感文件和系统查看器的额外访问。

**目标与状态流：** 本轮Remote capability将写、下载、内容预览设为不可用；UI显示“远程连接目前支持浏览”，保持导航、筛选与属性查看。没有伪造的Downloading或Succeeded状态，没有静默将远端请求转成本地临时动作；未来状态机另附任务与验收证据。

**实施步骤：** ①枚举工具栏、菜单、快捷键、拖放和AI的全部入口；②由统一capability阻止不支持操作；③给不可用动作提供明确原因；④确认本地挂载网络卷仍按Local合同工作；⑤在功能清单保持defer，而不是把按钮禁用算作远程传输已实现。

**验收用例：** Remote选文件点预览→说明不支持，不启动Quick Look；按复制/移动/删除→零远程写请求和零本地写调用；远程目录拖入本地→不伪造成功任务；本地`/Volumes`文件→原有本地操作仍可用；连接测试→只有认证和目录读取；AI规划Remote项→拒绝未经批准的本地执行路径。

**依赖与证据：** 无本轮新实现卡，C01/C09与U15维护能力边界，I06核查清单状态。把协议请求计数和动作禁用测试作为保留边界的证据；未来若用户新增明确传输目标，再建立独立实现、恢复和安全验收，不在此处预先承诺完成时间或可用性。

## F139 · SMB、AFP、NFS 直连与第三方网盘（延期）

**现状与条件：** 旧RemoteConnectionDialog保留若干未来协议或服务的展示概念，功能清单标planned；当前自有远程客户端只有SFTP、FTP及HTTP/HTTPS WebDAV。macOS已经挂载到`/Volumes`的SMB/NFS卷属于现有Local文件系统访问，与应用自己建立SMB/NFS会话是两项不同能力。

**不足与证据：** 协议徽标、类型名称或连接表单占位不构成认证、列目录和恢复实现。第三方网盘往往还需OAuth、分页、配额、服务条款及令牌更新，无法从一个WebDAV适配器直接推导支持。AFP的历史平台可用性也不能成为新应用新增私有协议栈的依据。

**优化方案与选择：** A把未来协议统一转成猜测URL或shell挂载命令，容易误导并引入额外权限；B仅显示实际可用协议，系统已挂载卷继续走Local，直连和网盘单独立项，选B。以后按具体服务选择成熟SDK与官方认证流程，先交付一个可验证的只读切片，再评估写入与同步。

**安全边界：** 当前不收集无消费者的网盘密码、不启动系统mount、不写fstab、不调用sudo，也不把用户凭据拼入URL或命令行。卷访问继续受系统权限与TCC约束，网络挂载断开时保留真实错误和已提交effects；不因为路径在Volumes下就误判为本应用Remote连接并禁掉合法Local功能。

**目标与状态流：** 连接表单的协议选择只包含实现枚举，未来项若出现必须明确不可选和原因；卷枚举由 `macos/src/volumes.rs` 提供已挂载状态，浏览仍走Local目录服务。MountedLocal→Ready/Disconnected与未来DirectRemote认证状态分离，不创建无实现的Connected标记。

**实施步骤：** ①核对表单选项与RemoteProtocol真实实现一致；②清理会误导为可用的占位测试按钮；③验证Volumes枚举、空间和只读属性；④对挂载断开提供刷新与重新选择；⑤记录未来服务的独立范围，避免下一位执行者误把计划字段当现有客户端契约。

**验收用例：** 新建连接→只有四类已实现协议可保存；SMB已挂载卷→可浏览并按本地权限操作；卷断开→显示NotFound/Network类结果而不创建空目录；未挂载SMB地址→不当本地路径执行；网盘名称占位→不能保存假成功连接；导入未知协议→解释拒绝并保留原导入源文件。

**依赖与证据：** P08、C01/C02、U04/U15和I06检查范围；当前native smoke可证明卷枚举返回根卷和挂载项，具体网络盘断线仍需真实挂载夹具。直连协议、OAuth与第三方网盘没有本轮实现任务，不借此修改用户系统网络配置或扩大公开产品承诺。
