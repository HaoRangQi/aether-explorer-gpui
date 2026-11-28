# S · 独立工程与执行基础

目标：建立可以承接后续任务的新Rust工程。架构、技术栈和来源见02；兼容边界是老项目只读，新项目独立。以下命令只在未来实施阶段执行，本次文档编制未执行。每卡完成记录在新工程 `docs/evidence/<ID>.md`，以实际命令输出为准。

## S01 · 记录来源并创建独立项目边界

**前置：** 阅读README、00、01、02、09。**文件：** 新项目 `docs/source-baseline.md`、`.gitignore`；不改旧项目。

1. 设置路径并核查旧来源：

   ```sh
   export AETHER_LEGACY_ROOT="/absolute/path/to/legacy-project"
   export AETHER_GPUI_ROOT="/absolute/path/to/aether-explorer-gpui"
   git -C "$AETHER_LEGACY_ROOT" status --short
   git -C "$AETHER_LEGACY_ROOT" rev-parse HEAD
   ```

2. 如果新路径不存在，创建；如果存在，只在它是本任务新工程时继续。不得清空已有目录。把本手册复制到新项目 `docs/migration/`，记录旧commit、工作区未提交业务差异、读取日期和新产品身份。
3. `.gitignore`只忽略target、临时profile、证据中的大二进制和本机密钥文件；**不忽略Cargo.lock**。不要从旧项目复制整个.gitignore或.git目录。
4. 从旧MIT LICENSE保留归属。源码片段复制时记原路径/commit；图片、字体和第三方资产各自记许可，不默认所有网上截图可再分发。
5. 初始化新仓库仅在执行权限覆盖新工程版本管理时进行；没有commit也可以保留本地工作。提交不是测试通过的替代品。

**验收：** 新旧真实路径不同；旧源码diff未被本卡改变；新目录没有node_modules/旧target/凭据；baseline可追到旧commit。**失败处理：** 已存在不相关新目录时停止这张卡并报告路径冲突，不覆盖、不换成老目录施工。

## S02 · 创建三个crate和统一工具链

**前置：** S01。**文件：** 根Cargo.toml、rust-toolchain.toml、三个Cargo.toml和最小lib/main。

1. 在新项目根执行：

   ```sh
   cargo new --lib --vcs none crates/aether-core
   cargo new --lib --vcs none crates/aether-platform-macos
   cargo new --bin --vcs none crates/aether-gpui
   ```

2. 按02建立workspace，固定1.98.1工具链候选。core不依赖GPUI或平台实现；platform以path依赖core；app以path依赖二者。
3. 先保留cargo生成的空壳，不复制旧lib.rs或78个Tauri命令注册器。移除cargo样例的无意义add测试，后续C卡增加真实契约测试。
4. app只加入精确Kit/Material依赖，从`gpui_kit`导入类型；不要添加另一来源的`gpui`。
5. 执行并保存输出：

   ```sh
   cargo generate-lockfile
   cargo check --workspace --locked
   cargo tree --locked -p aether-gpui
   cargo tree --locked -p aether-core
   ```

**验收：** 三crate可check；依赖图符合单向关系；core图没有Tauri/GPUI；UI使用Material默认Fast0.1.19。**失败处理：** 按具体MSRV/API/系统库错误修一项依赖，记录改变；不能直接改成上游main或同时启用两种backend。

## S03 · 建立真实Material窗口并证明依赖组合

**前置：** S02。**文件：** `crates/aether-gpui/src/main.rs`、`crates/aether-gpui/src/app.rs`；`crates/aether-gpui/assets`；`docs/dependencies.md`。

1. 阅读固定Kit release的`examples/hello_world`和发布Material crate README初始化例子（来源见references）。复制窗口最小结构到app，不复制gallery的大型路由。
2. 初始化顺序必须为：application/assets → `gpui_kit::init` → `gpui_kit_material::init` → 初始Scheme同步Kit → `gpui_kit::open_window`创建Root。具体签名以该发布包源码为准；错误不能靠混入另一版本示例修。
3. 窗口包含一个Material按钮、一个真实TextField、一个开关和一个可开关dialog；标题`Aether Explorer GPUI`，默认1200×800、最小900×600。按钮改变实际状态，dialog可Escape关闭。
4. 执行 `cargo run -p aether-gpui --locked`。输入中文、复制文本、Tab切换、浅/深色切换，确认不是仅绘制静态文字。
5. 记录Rust、Kit、Material、Fast、Xcode/SDK、目标架构；`cargo tree -d`中同版本不同来源的GPUI类型冲突必须解决。普通传递依赖多版本不自动判错，按实际类型边界审查。

**验收：** 原生窗口能输入、点击、关闭；无panic/字体缺失；有截图与交互记录。**证据限制：** 此卡只证明小窗口，不能代表大目录或平台集成通过。

## S04 · 建立公共契约与测试目录

**前置：** S02。**文件：** 03规定的domain、platform.rs、secrets.rs声明由C01/C08实现；本卡建立fixture/test harness目录及依赖约定。

1. 在新项目建立`tests/fixtures/{filesystem,legacy,remote,ai}`，只放合成数据，不复制用户真实目录或secret。
2. 将inventories/tests.csv复制到新项目，给每个旧测试标迁移owner；嵌入Rust模块的测试由对应C/P卡记录，不能因没有独立文件就漏掉。
3. 建立统一测试目录构造器：每用例一个tempfile::TempDir，所有变更局限其中；路径从TempDir派生，不能硬编码用户Downloads或Applications。
4. 建立fault注入接口约定：文件复制在指定字节后失败、rename返回EXDEV、网络响应截断/超时、clock固定。测试mock的是系统结果，不mock掉被测冲突/取消算法。
5. 在fixture说明中指定跨crate编译测试由C01创建，用于证明app/platform消费同一core类型。本卡先完成harness，不等待C01；不得提前在fixture里创建第二套生产DTO。

**验收：** 测试数据结构可复现；旧测试清单都有owner；无真实凭据和用户文件。该卡不提前声称C01接口已实现。

## S05 · 实现共享任务桥与生命周期

**前置：** S03、C01、C06、C11。**文件：** `crates/aether-gpui/src/services/runtime.rs`、`crates/aether-gpui/src/app.rs`、`crates/aether-gpui/src/services/mod.rs`；`crates/aether-gpui/tests/runtime_contract.rs`。

1. AppServices持有一个Tokio runtime、TaskRegistry和Store句柄位置。runtime用multi-thread，blocking jobs在提交前取得领域Semaphore。
2. 为读取目录和模拟传输各接一条任务：GPUI await结果时不阻塞UI，进度合并而终态不丢失。窗口使用weak handle，关闭窗口后更新失败可正常退出。
3. 实现03的scope/generation：A请求慢、B请求快，A取消后不能覆盖B；Miller各pane独立。
4. 应用退出调用统一shutdown，取消尚未提交任务、等待有界收口；超时后显示真实未完成状态，不把任务写成Succeeded。
5. 新测试至少验证：只建一个runtime；并发不超过预算；取消信号到达worker；关窗后无panic；terminal结果只记录一次。

**命令：** `cargo test -p aether-gpui --test runtime_contract --locked`，随后手动在模拟慢任务时拖动窗口/输入文本。**验收：** UI持续响应，取消与终态不冲突。测试文件由本卡创建；命令失败或0个匹配测试都不算通过。

## S06 · 本地检查与CI骨架

**前置：** S02、S04。**文件：** scripts/check.sh、.github/workflows/check.yml、docs/evidence/README.md。

1. check脚本使用`set -euo pipefail`，执行`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`。
2. CI固定工具链，macOS runner执行相同入口，缓存key包含Cargo.lock。系统交互测试另设明确标签，不把缺权限的测试跳过后写成“全部验收”。
3. core纯函数/SQL可在Linux补跑，但不要要求macOS crate在Linux假编译成功。
4. 定义证据格式：命令、exit code、构建commit、环境、输入、结果、附件、未覆盖范围；不会记录密钥和真实敏感文件名。
5. 故意让一个临时测试失败，确认检查脚本/CI能返回非0，然后移除该临时测试；这项用于验证门禁执行，不保留镜像实现的测试。

**验收：** 一条本地命令和CI使用同一checks；Cargo.lock被跟踪；失败不会因pipe/ignore被吞。

## S07 · 固定可复现性能数据和测量口径

**前置：** S04。**文件：** scripts/make-perf-fixtures.py、docs/performance-protocol.md、tests/fixtures/perf/manifest.json。

1. 创建生成器：以显式输出目录为参数，若目录非空则拒绝；生成1k/10k/100k轻量文件，混合目录、中文、emoji、长文件名；固定seed并写manifest。
2. 媒体集独立：生成或使用有许可的200张小图、200张高分辨率图，PDF/视频使用小型公开许可fixture；记录真实字节数/尺寸。不要伪装空扩展名文件为有效图片。
3. 文件集和媒体集分开计时；网络测试使用本地可控fixture server或明确授权的测试端点，不能扫描真实NAS验证。
4. 记录机器、OS、屏幕刷新率、缩放、release模式、缓存状态、采样方法；首次启动/首次列表/交互/内存各自定义。
5. 指定旧应用仅作只读性能参照；如果无法运行相同场景，报告绝对结果与缺少对照，不能填估计值当基线。

**验收：** 新机器按manifest可生成相同规模和类别；benchmark不混入首次下载编译时间；测量模板符合07。
