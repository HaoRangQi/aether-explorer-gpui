# Goal

> 历史实施计划（2026-11-28—29），不是当前待执行命令；“不提交/推送”只记录当时范围。最终结果见所属检查点，当前交付与验收见[STATUS](../../STATUS.md)。

落实已确认的列表、网格、分栏独立缩放，支持 Command+滚轮、+/-、设置页和持久化。

## 2026-11-29：已运行终端缩入 Dock 后恢复

用户要求从文件管理器打开终端时，Otty 已最小化的窗口恢复并激活，同时打开所选目录。当前路径是 `open_configured_terminal -> prepare_extension -> Action::Application -> workspace::open_with`；只发送打开目录事件，没有应用 reopen 事件。

实施与验证：先用 Otty IPC 和 WindowServer 的只读窗口可见性元数据区分运行、激活、窗口可见；对比打开目录与应用 reopen。再增加独立原生 fixture：窗口启动后自行最小化，记录 open/reopen、目录、可见和激活状态；通过真实 `prepare_extension/execute_confirmed` 复现失败。确认后在终端平台 owner 修复自选应用分支，保留普通 Open With 的行为与路径校验。复跑 fixture，检查启动/已运行/再次最小化路径，不向用户会话输入命令、不引入 Accessibility/Automation 授权、无 Otty 名称特判或强制新实例。

TDD Route: strict。ArchitectureReviewRequired: yes。PatchShape: 平台终端派发修复；CanonicalOwner: `terminal/extension.rs`；不能以 GPUI 点击回调或全局 `workspace::open_with` 改写补救。Pre-edit complexity: extension.rs 约 600 行，应用分支只承担启动派发；保留原目录传参和错误传播，不新增后台重试/延迟状态机。Retirement: 仅替换终端专属的目录派发路径，普通文件打开 owner 不变。

最后补当前 zoom/reload 与 Clippy，保存旧包及一致数据库快照；构建无 visual-test 的正常包、验证签名、沿原 profile 启动。当前 gridZoom70→60 仅通过应用 Settings API。此轮不提交或推送。

## Architecture

`aether-core::Settings` 是比例与范围的唯一持久化 owner。GPUI `state/view_zoom.rs` 负责模式字段、步进与滚轮累计；现有文件呈现读取有效比例，继续让 `Pane::prepare_scroll` 和 `GridMetrics` 驱动滚动、框选和键盘几何。`views/files/zoom.rs` 负责视口捕获和提交当前模式比例，复用现有 `Explorer::set_setting`；不向 1545 行 app.rs 增加状态机。

## Tech Stack

Rust 2024、GPUI Kit 0.11、现有 Material 按钮、Settings/SQLite Store、feature-gated 原生事件 runner。

## Baseline/Authority Refs

PRODUCT.md、DESIGN.md、2026-11-28-file-view-zoom-brief.md、Settings schema、files.rs/grid.rs、state/layout.rs、Pane::prepare_scroll、views/interaction.rs、Settings appearance controls。

## Compatibility Boundary

新增 `listZoom`、`gridZoom`、`columnZoom`，默认 100、整数 70–200。原有配置、媒体联动、密度、选择、滚动轨道与文本输入契约保持。只在新分支本地修改，不提交/推送，不删除证据或旧应用。

## Verification

`cargo test -p aether-core --test settings_validation file_view_zoom --locked`；`cargo test -p aether-gpui view_zoom --locked`；visual-test runner `AETHER_UI_SCENARIO=zoom`、standard、polish；`cargo fmt --all -- --check`、`cargo test --workspace --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`；正常产品 build 和实际 render。

## Plan Basis and Pressure Test

事实：Settings load 合并默认值，保存串行化/合并 dirty；三模式已有独立基准尺寸；Pane 已按 pitch/列数改变恢复首个可见 Key。风险是内部滚动先消费 Command 滚轮，因此用视口 Hitbox 的 capture handler，且检查遮挡。三种偏好在核心 schema；交互 owner 单一；没有替代 Store 或第二套选区。TDD strict；ArchitectureReviewRequired yes。

Pre-edit complexity：Settings 783 行仅增加字段、默认、常量；files 660 行替换现有尺寸并移出视口处理到子模块；interaction 452 行只接入键盘；app.rs 不扩展。选择 edit-in-place + 明确的 zoom 子模块，避免将控制逻辑放入 render 大块。

## Tasks

1. 先写 `settings_validation` 的缺省继承、三比例独立保存、整数范围和拒绝原子性用例，运行并观察缺字段失败；再新增字段与范围，运行同一命令获得 GREEN。
2. 先写 `state/view_zoom.rs` 的模式映射、步进夹取、像素累计、反向/模式切换重置、无效增量用例；编译失败确认 RED；实现规则并运行 `cargo test -p aether-gpui view_zoom --locked`。
3. 增加 runner zoom 场景：真实键盘 `+/-`、Command+滚轮、普通滚动、输入聚焦和对话框、三模式独立值。先在未接交互时确认失败；接入文件焦点按键、视口 capture、共享比例几何；同场景 GREEN 并检查实际 bounds/选区。
4. 外观页新增三行 steppers 与 100% 复位，放在显示模式之后；runner 点击所有设置控件并检查 Store 读回、新窗口读回；检查截图中上下限、名称、文件图标和滚动条的尺寸/裁切。
5. 跑 fmt/workspace/Clippy/标准和polish回归，构建正常产品，在保留旧 bundle 的候选包检查。证据记录实际退出码、截图与剩余环境依赖。保持当前用户 profile 不被 fixture 覆盖。

## Risks and Retirement

比例只是几何因子，不能改写原基准尺寸；小比例保持可读性，最大比例通过横滚承载。退出比例边界后不反复触发保存。复用原视口 canvas 后退役其旧重复 bounds 代码。无新依赖、fallback、公开服务或替代持久化路径。schema/交互决定和验证归档到现有决策目录；其余历史待办不缩入本功能。

## 2026-11-29 User Feedback Follow-up

### Goal

让网格卡片在现有70%下限之下还能缩小，同时保留列表和分栏原有下限。当前默认profile读到 `gridZoom=70`、`gridWidth=180`、`gridHeight=180`；用户截图反馈卡片仍偏大。

### Architecture

`aether-core::Settings` 继续持有唯一持久化范围：`gridZoom` 扩为50–200，列表/分栏保持70–200。GPUI `ViewMode` 把模式下限提供给步进和设置控件；尺寸公式、基础宽高和Store写入路径不变。

### Compatibility Boundary

不改 `gridWidth`、`gridHeight` 或媒体宽高，也不改list/column zoom、默认100%、10%步进、选区或滚动锚点。旧profile的 `gridZoom=70` 仍有效；旧配置缺字段仍为100。当前profile通过应用现有设置控件将gridZoom从70调到60，不直接改写SQLite。

### Plan Pressure Test

- Owner / contract / retirement: Settings仍是范围owner；GPUI按ViewMode消费下限；没有新状态owner或fallback。
- Verification scope: 核心接受/拒绝和legacy round-trip；模式步进夹取；真实设置按钮在50禁用；既有zoom runner与正常产品窗口。
- Task executability: 每个边界可由已有单测/runner直接断言。
- Pressure result: proceed。

### Plan-Time Complexity Check

- Target files: `aether-core/src/settings.rs`、核心验证测试、`state/view_zoom.rs`、`views/settings/zoom.rs`、zoom runner及现有zoom spec/ADR。
- Existing size / shape signals: 改动owners较小；runner仅为测试并已覆盖设置边界。
- Owner fit: 范围属于core Settings，模式步进属于ViewMode，disabled state属于设置控件。
- Add-in-place risk: 新增一个grid专属下限常量和一个ViewMode分支；无需新helper层或持久化路径。
- Recommendation: edit-in-place。

### Tasks

1. 为Settings核心增加grid 50可接受/49拒绝、list/column 69拒绝的测试；运行 `cargo test -p aether-core --test settings_validation file_view_grid_zoom --locked` 并确认旧范围下RED。
2. 为ViewMode下限及步进夹取增加失败测试；运行 `cargo test -p aether-gpui view_zoom --locked` 并确认共享下限不满足grid60/50。
3. 在核心校验、ViewMode步进和设置控件中使用模式专属最小值；扩展zoom runner验证grid从70降至50且再减禁用、list/column仍停在70；运行核心、GPUI规则与 `AETHER_UI_SCENARIO=zoom` 回归。
4. 同步 `DESIGN.md`、zoom spec和现有zoom ADR；重建正常产品，沿用默认profile，通过应用控件将gridZoom从70降到60并读回Settings/截图；保留现运行数据、旧bundle和所有未提交工作。

### Risks and Retirement

50%时卡片标题仍保持13dp最小字号，图标维持现有下限；网格几何仍统一驱动虚拟行与命中区域。仅gridZoom接受的新值50–60可能被旧版产品重新打开时夹到70；本次不回退数据库格式，也不直接修改数据库。没有路径需要退役，原共享常量继续服务list/column。

## 2026-11-29 Native Layout Audit Follow-up

### Goal

落实用户对网格缩小、Miller分栏边界、滚动条触发区域和“打开方式”对话框的反馈，并检查这些共享布局模式在其它直接相邻视图中的表现。

### Baseline and Evidence

当前会话看到用户提供的三张原生截图：网格卡片仍显大；Miller列边界需要可拉宽；滚动条应在所属侧栏/文件区域悬停时出现；“打开方式”应用路径和右侧按钮横向溢出。读取 `docs/aegis/plans/2026-11-28-file-surface-polish.md` 后确认滚动条本来由同名 `SCROLL_AREA` group控制，而GPUI的GroupHitboxes对同名组采用栈顶命中；当前滚动视口大量共用一个名称。`Scrollbar::width` 默认12dp，应用自己的布局已经预留16dp。Miller的 `columnWidth` 已是200–600的Settings字段。MaterialDialog body已支持高内容滚动，当前溢出发生在调用方应用路径文本缺少flex收缩/省略。

### Plan Pressure Test

- Owner / contract / retirement: `VisualAssets` owns临时分栏拖动宽度；`Settings.columnWidth`仍是提交后的唯一持久化值；每个视口使用独立group key；Open With继续用原MaterialDialog和文件动作。
- Verification scope: 网格Zoom边界；真实拖动后的preview/提交/边界；侧栏、文件、分栏、预览、设置视口悬停截图；长应用名/长路径对话框900×600和1200×800；邻接新建文件、provider和快捷键对话框视觉检查。
- Task executability: 现有 `AETHER_UI_SCENARIO=polish` runner已有侧栏/列表/网格/Miller滚动设施，可扩展用于拖动及Open With合成fixture。
- Pressure result: proceed。

### Plan-Time Complexity Check

- Target files: Settings边界与既有zoom；`views/appearance.rs`临时预览宽度；`views/files.rs` resize handle；`views/files/zoom.rs`释放提交；`views/scrollbars.rs`及其消费者；`views/file_actions.rs` Open With；`ui_test/runner/polish.rs`。
- Existing size: `app.rs` 1147行、`files.rs` 669行；避免在app根类型新增拖动状态或把回调逻辑塞进render block。`VisualAssets`是已有视图临时状态owner。
- Owner fit: files负责列渲染；VisualAssets保存预览值；file viewport负责拖动结束事件；set_setting提交持久化；shared scrollbar helper负责组名与hit area；FileAction负责Open With文本行。
- Add-in-place risk: 每个scrollbar独立group会消除重名组栈顶歧义；宽度在拖动期间不写DB，释放只写一次；Open With行增添min-width/ellipsis约束。
- Recommendation: edit-in-place with existing owners。

### Tasks

1. 扩展zoom RED/GREEN：只grid可到50，list/column仍70；保留字号下限和虚拟网格几何。
2. 为Miller divider添加GPUI resize handle，约9dp命中带，拖动预览共同列宽，松手后写回200–600dp的现有columnWidth一次；runner检查拖动、Settings读回和边界。
3. 为sidebar、grid/list/table、Miller、preview、settings category/content设置独立scroll group；Scrollbar轨道宽16dp、thumb易命中但保持轻量，内容保留gutter。runner在父视口悬停而非轨道上捕获图像，并保持滚动范围/布局不变。
4. 将Open With每行应用名/路径约束在剩余宽度、路径单行ellipsis、动作按钮不收缩；合成12行长路径在1200×800和900×600检查滚动、按钮与容器裁切；同批审查新建文件、Provider、Help对话框窄屏布局。
5. 更新DESIGN、zoom spec、设置迁移合同和已实施zoom note；隔离UI回归与正常产品构建；保留旧bundle/profile，沿用默认profile，将gridZoom从70调至60并读回，完成窗口视觉检查。

### Risks and Retirement

gridZoom的50–60值可能被旧版夹回70；不迁移数据库。分栏统一基准宽改变所有Miller列宽，符合现有columnWidth字段；拖动中断时临时preview在下次窗口初始化时丢弃，不产生多个半截保存。独立hover group退役跨多个滚动视口复用的旧同名key。长路径显示省略号但模型和点击行为不变。

## 2026-11-29 Native picker crash (priority interruption)

Evidence: crash `aether-gpui-2026-11-29-213022.ips`, PID50796, main-thread abort. Terminal button → dialogs::choose_application → choose_files → NSOpenPanel.runModal → nested dispatcher → RippleState.release → AppCell.borrow_mut panic. All native chooser consumers share this synchronous owner.

PatchShape: replace shared modal execution with AppKit completion handlers; await completion outside GPUI entity/window borrows. CanonicalOwner: platform dialogs owns panel configuration and response; Explorer native-dialog bridge owns updating the living entity/window. Keep filters, initial directories, multiple selection, cancellation and errors. Retire all runModal paths; do not disable ripple or swallow panics. ArchitectureReviewRequired: yes. TDD: strict; native UI regression opens terminal selector through the real button and advances frames, then exercises cancel/select and sibling pickers.

Tasks: (1) reproduce using isolated native-pickers runner; (2) migrate platform picker owner and every GPUI consumer; (3) run cancellation/selection and repeated-open regression, related tests; (4) resume divider/scrollbar/dialog audit; (5) package normal app, preserve old bundle/database, launch and inspect. No schema or stored preference changes from merely opening/cancelling a picker.
