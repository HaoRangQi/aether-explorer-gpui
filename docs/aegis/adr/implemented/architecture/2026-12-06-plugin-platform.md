# Agent Note: 代码插件使用受监督的 Component 宿主与 Core 持久状态

Status: implemented

<spec-entry category="arch" keywords="plugins,delivery,codec,visibility,materials" date="2026-12-25" source="plugins/official.json；scripts/build-app.sh；scripts/build-windows.ps1；sdk/aether-plugin-sdk/Cargo.toml">

**当前分发范围。** [官方目录](../../../../../plugins/official.json)包含 11 个代码包；下文的七包、八包、九包和旧主题是分阶段记录。除文件与表面能力外，0.5 增加[模型编解码](../../../../plugins/ai-codecs.md)，0.6 增加[远程可见性筛选](../../../../plugins/remote-visibility.md)。宿主继续持有连接和凭据。随附主题为国风雅色 2.0，材质包括原生玻璃、壁纸折射和玻璃工具栏。平台资源差异与授权步骤见[开发指南](../../../../plugins/README.md)。

</spec-entry>

<spec-entry category="arch" keywords="plugins,wasmtime,wit,permissions,workbench,store,migration" date="2026-12-06" source="docs/aegis/specs/2026-12-06-plugin-platform-design.md；crates/aether-plugin-runtime/src/installation.rs；crates/aether-plugin-host/src/main.rs；crates/aether-core/src/storage/plugin_platform.rs；examples/DEVELOPMENT.md">

## Problem

用户需要像积木一样安装、关闭和组合官方及第三方功能，外部开发者需要能独立编写算法和交互式预览。原侧栏 JSON 合同能表达布局，却不能承担代码执行、文件授权、任务取消和版本恢复。把算法继续留在主程序、只让插件声明一个按钮，不能验证公开 SDK 是否足够使用。

## Decision

用户安装后另行启用的初版策略由[安装即启用与官方批量启停](../feature/2026-12-07-plugin-activation.md)取代；本记录保留初版取舍，当前用户流程按该增量执行。低层 staging、沙箱、明确权限和回退边界仍保持。

公开 API 0.1 由 `aether-plugin-protocol` 的 manifest／IPC／WIT 定义，独立 `aether-plugin-sdk` 仅依赖公开 bindings。CLI 统一验证并生成包含 root manifest 和 Component 的 `.aether-plugin`。SHA-256 与 CSV／JSON 的算法都在独立 guest，官方与第三方走同一安装、授权和 broker 通路；官方来源标签没有隐式权限。

Core Store schema v5 将侧栏 Registry 一次性迁出通用 settings payload，public Settings 导入导出保持兼容映射。schema v6 增加独立的代码插件 Registry 与工作台 profiles，保留 CAS。方案以双 revision 在单事务中更新 Settings、侧栏和活动方案，不携带权限或代码。文件身份、操作、任务、历史和 Store 继续各有原 owner；插件任务是 TransferManager 的 additive typed result。

迁移事务在移除旧字段后建立数据库 INSERT／UPDATE 写屏障，拒绝已打开的旧连接写回顶层 `settings.plugins`，包括 JSON null 和 REPLACE。已有 v6 profile 初始化时幂等安装同一屏障；公开 Settings 逻辑字段仍由唯一存储映射拆分保存。方案增加向后兼容的 `sidebarLayout` 实际布局快照，在原 Registry configure 和双 CAS 事务恢复，不只保存包 ID。

运行层按需创建独立 helper，Wasmtime 51.0.1 执行 WIT Component。主程序只向 guest 公开当前选择的本地普通文件 token；每次读取上限 64 KiB，并复核路径和 open handle 的身份。guest 无预开目录、网络、shell 和凭据。进程监督、内存／fuel／IPC 配额及截止时间限制异常；取消的终态以实际 worker 和 helper 清理为准。GPUI 负责虚拟结果表、输入与权限／恢复 UI，不接受任意 GPUI 节点注入。

包按内容地址保存，安装先验证真实激活再 CAS 提交；运行前验证存储内容，阻止替换字节继承旧授权。更新和回退均停用、清除授权，保存一个前版本；激活失败保留旧 Registry。卸载撤入口、取消运行、删除不再引用的可执行包。工作台始终保留不可删除的内置默认，缺失贡献可诊断。

GPUI 仅记录本窗口所属任务 ID 以回选结果和关闭清理，任务事实仍来自 TransferManager。目录、标签和首页导航撤下结果投影，迟到事件不重新打开页面。跨窗口方案广播沿用 Settings 的 pending 编辑机制和单调 revision，异步 Registry 重载用 generation 拒绝旧回调。“插件工作台”加入原快捷键目录且默认无键，避免占用旧合法覆盖；“数据预览”实际消费按扩展名保存的提供方偏好，无可用提供方时回到内置文件信息。

## Alternatives considered

仅保留 JSON／静态内置分支最轻量，但无法承载独立算法或暴露开发者 API 缺口。动态库和进程内 Wasmtime 的调用路径较短，却把第三方资源／崩溃边界放进 UI 进程，难以证明停用后资源退出。独立受监督 Component 增加 IPC、打包和签名成本，换取可终止的运行边界与可独立交付的插件。

任意原生 UI DSL 表达力更广，但需要先稳定输入、焦点、样式和资源 owner。首版选择 typed table／preview provider，实际覆盖两款功能；需要新贡献点时扩展版本化合同，不暴露内部 Entity。

## 声明式主题与官方分发扩展（初版）

此阶段的官方代码功能由七个 SDK-only 工程提供：SHA-256、CSV／JSON、选区报告、文本统计、两文件比较、ZIP 目录和图像信息。算法仍属于 guest，目录只描述可安装内容。`plugins/official.json` 明确构建输入，构建工具经公共 CLI 生成七包与 `catalog.json`；协议层复用 public manifest parser，保留可省略 previews 的合同，拒绝路径、重复和超限。GPUI 后台读取并缓存当前可安装投影，重载失败撤下旧缓存，已安装状态仍由 Core Registry 持有。目录只隐藏已安装的相同 ID／版本，异版本保留显式标注随附版本的手动入口，避免补丁版本被旧安装遮蔽；不把版本投影变成自动更新或权限 owner。

主题是新的静态贡献面，使用独立 `ThemePackage` schema 1 和 `contributes.palettes`；不将它塞进严格 sidebar v1，不为颜色数据启动 Wasmtime。Core `ThemeRegistry` 沿现 Settings CAS 保存包、来源、启停和一个 active 引用，无新增表或存储 owner。宿主安装入口决定来源，设置导入撤销官方标记；安装默认停用。原生 HCT 以活动 palette seed 生成明暗角色，用户细节覆盖继续优先。

活动主题不改基础 `accentColor`，停用／卸载后自然恢复；成功的显式 accent 设置（含同值）解除活动主题。WorkbenchProfile 以可选 `theme` 保存包／色板 ID 和 seed 快照；缺包、停用或色板被移除时诊断并使用快照，不隐式安装或启用。旧方案清 active 并保留安装库。中国色 32 色来自公开 JSON，外观页硬编码传统八色组退役，旧十六进制偏好继续有效。

直接增加内置色卡无法独立安装和停用；使用可执行主题则增加无需求的运行和权限成本。独立声明式包复用 Settings 唯一 owner，能以文本编辑器扩展，并经过同一安装／验证通路。设计基线 `DESIGN.md`、插件指南、主题格式及实际开发证据同步本合同。

## 主题双分类与可安装材质增量

主题扩展继续使用原 `ThemePackage` 和 `ThemeRegistry`。中国色 0.2.0 将原 32 色分发收敛为传统色、传统色撞色各 12 款，分类来自包数据；旧包缺少分类时仍按传统色解析。强调色使用 `seed`，撞色表面使用可选 `surfaceSeed`，预览与实际主题共用生成算法。未安装主题包时隐藏“更多配色”，安装后显示两类实际颜色小卡片，停用时保留禁用预览；旧内置经典八色库及安装提示退役。上节 32 色描述保留其建立时的历史范围，当前分发以本增量和 `DESIGN.md` 为准。

保存撞色仍使用原自定义配色列表，除 15 个显式颜色角色外保留可选 `surfaceSeed`，由原 Settings owner 持久化并进入既有 Workbench 设置快照。只保存 15 色不能恢复 Material 的容器、状态等全部生成角色；从自定义列表反查活动背景又会引入隐式状态。显式可选种子使完整 Scheme 可重建，同时旧保存项缺字段保持兼容。活动主题优先使用自己的种子，基础手动改色清除旧表面种子，旧工作台与缺包主色快照恢复也清除前一配置残留。导入源显式携带基础主色而未携带背景种子时，原导入审阅 owner 将旧种子清除；没有主色的局部导入继续保留现状，仍受确认、排除和 CAS 约束。没有隐藏安装主题包或增加第二个持久 owner。

原生玻璃与壁纸折射分别通过声明式 `MaterialPackage` schema 1 交付，包只选择宿主已有的 `native` 或 `wallpaper` 渲染来源。`MaterialRegistry` 沿原 Settings CAS 的 `materialPlugins` 保存安装、启停和宿主来源；没有新增数据库表、执行宿主或权限。安装及同 ID 替换均默认停用，同来源启用冲突明确拒绝，需先停用原提供方。未安装时不展示材质设置；停用、卸载或重载撤销请求，原平台窗口桥接和 GlassState 继续拥有实际效果、任务取消、迟到结果拒绝及纹理回收。已有总开关、来源与数值参数保留，工作台不携带材质安装状态。

将两个既有渲染实现复制进可执行插件能容纳任意 shader，却会额外开放系统和 GPU 生命周期边界；只把原按钮藏进内置分支又无法独立安装、启停或验证第三方包。独立静态包保留原执行 owner，满足公开 JSON 扩展与明确冲突的需求；其代价是只能选择宿主已提供的来源。将来新增渲染协议应另有版本化设计，静态包不承担代码注入。

2026-12-15 的[独立组件增量](2026-12-15-behavior-components.md)取代本节“schema 1 只选择宿主已有算法”的实现范围：schema 2 材质精确绑定 API 0.3 几何服务，位移和高光由独立代码包计算；API 0.4 提供行为重载、动态代理与环绕。原窗口、图像、Store 与权限 owner 保持。官方代码目录在第八款 ZIP 编码包基础上增加独立折射包，该阶段 `plugins/official.json` 为九包。上文保留初版取舍，当前接口见[渲染算法设计](../../../../plugins/rendering-algorithms.md)。

此阶段的 macOS 分发同时携带两份公开材质 JSON，官方入口使用相同构建输入。Settings 导入清除官方来源标签，官方标记不能授予材质、文件或系统权限。当前合同同步于 `DESIGN.md`、[主题格式](../../../../plugins/theme-plugins.md)和[材质指南](../../../../plugins/material-plugins.md)；具体候选的构建与 GUI 证据由验收入口维护，静态审查不替代系统合成验收。

## Consequences

2026-12-11 三色配色增量：独立“国风雅色”1.0.0 提供 10 组参考三色，复用原 ThemeRegistry、角色合成和恢复入口。ThemeColors 色样从固定五项放宽为有界 3—5 项，旧五色 JSON 保持完全 round-trip；复制三色凑五项会产生虚假色样，因此直接承载真实数量。后台可安装主题从单个 Option 改为 Vec，官方列表与批量安装消费同一投影，失败撤下缓存；不为新包复制安装 owner。向原中国色追加可以省去目录迁移，但不满足独立安装／停用要求，因此保持两包。源码、macOS 与 Windows 打包携带两份公开 JSON，实际原生执行边界由交付证据说明。浅深角色与参考值见[主题格式](../../../../plugins/theme-plugins.md)。

深底浅色方案的实际画面暴露了正文覆盖与种子派生容器不一致。统一映射位于原 `theme/plugin.rs`，只将对比度小于 4.5 的派生容器替换为已声明的面板色；可读容器保留种子层次。无条件覆盖全部容器会破坏旧海盐方案的冷色基底，以及传统撞色保存后完整 Scheme 的恢复，因此不采用。测试同时覆盖新旧主题全部容器和保存后每个 Scheme 角色；不在表头、隔行、工具栏分别添加补丁。

2026-12-12 后续收敛：用户决定主题插件与配色只保留国风雅色。1.1.0 改用明确的 `exact` 角色映射，第一色覆盖所有常驻背景，另两色只用于点缀，其它色值只能是黑或白；“更多配色”默认显示并提供空态提示。当前应用目录、安装导入、插件设置、配色选择、运行主题与两平台应用包统一 allowlist 到 `official.chinese-elegance`。旧中国色包文件与 Settings 数据为迁移保留，但不再打包、出现在 UI、允许新安装或影响实际主题。2026-12-11“两包独立可安装”的交付决定由本增量 supersede；Core 通用 parser / Registry 仍维持旧 JSON 与数据兼容，不把产品限制变成数据迁移或删除。

2026-12-07 增量：系统菜单使用 `MenuPackage` schema 1 声明宿主已有 `system` 提供方，安装状态沿 `Settings.menuPlugins` 保存；旧 `useSystemContextMenu` 读写兼容映射保留，原生菜单和命令分发仍只有原宿主实现。一次启用一个菜单提供方，冲突原子拒绝。把既有开关留在普通设置无法提供独立安装生命周期；把菜单原生桥复制进代码插件会扩大系统权限和 UI 生命周期，因此采用与材质一致的声明式贡献合同。

法文、俄文使用 `LanguagePackage` schema 1；中文、英文继续内置。包内容、来源、启停复用既有 `languageOptions`，旧 imported 项保持兼容，不新增语言 Registry 或数据库表。安装和选择分开，当前语言不可用时回英文；所有消费者经统一翻译链。另建语言存储会导致语言页、包管理和跟随系统读取不同状态，因此使用唯一设置来源。占位符和尺寸验证发生在原 Settings 提交前。公开包与限额见[语言和菜单指南](../../../../plugins/language-and-menu-plugins.md)。

本轮中国色 0.3.0 调整种子与浅深表面；显式选择主题或基础主色清旧细节覆盖，随后自定义仍优先，模式切换和工作台恢复保持细节。保留覆盖会使“选择主题”无法改变底色，因此清理只放在明确选色入口。批量启停从全目录改为默认空选的明确子集；未选包和未变 Registry 保持，兼容 API 继续由原事务执行，见[批量启停决定](../feature/2026-12-07-plugin-activation.md)。

2026-12-07 补记：本记录的“安装默认停用”描述保留首次实现历史，当前用户安装／更新的默认启用、首次使用批量装启、取消零写入与回退边界统一由[启用策略决定](../feature/2026-12-07-plugin-activation.md)解释。

工具栏布局使用 `Settings.toolbarLayout` 的独立 `order`／`hidden`，不复用插件贡献的 `commandOrder`，因为入口隐藏与功能授权、工作台命令排列是不同合同。既有稳定 ID、缺省全显示及未列项目原序追加允许旧设置和以后新增动作兼容；旧工作台缺字段时恢复默认。原保存完成入口广播已提交 Settings，接收方复用工作台的单调 revision 与 pending 编辑规则，不建立第二套同步状态。该增量由 Core Store 测试和真实双窗口／重启验证，DESIGN 与插件指南已同步。

2026-12-08 工具栏收纳增量：关闭开关把入口从工具栏移入“更多文件操作”，More 始终显示，旧 hidden 中的 more 在有效投影中忽略，原 JSON 保持可读写。Core ToolbarLayout 拥有 visible／overflow 两个互补投影；收纳按钮复用原动作、任务 Popover 和排序 MenuPopup，功能权限与快捷键保持。只锁定 More 开关无法修复导入／工作台中的旧隐藏状态，也无法补齐被隐藏的功能；因此在原布局 owner 固定入口，并让原动作 renderer 服务两处。代价是更多菜单有可独立聚焦的带名称控件，避免建立第二套命令状态或通用子菜单框架。现行行为及退役范围见[本轮计划](../../../plans/2026-12-08-toolbar-overflow.md)和 `DESIGN.md`。

2026-12-08 灵感配色增量：中国色 0.4.0 追加 6 款 inspiration 方案，用户实看后颜色位置修正为 0.4.1；旧两类 24 款由 0.3.0 fixture 冻结验证。ThemePalette 的可选 colors 限于五个 swatches 与浅深两份原 15 角色颜色映射；旧两类禁止携带它。只加两个 seed 无法保留参考图中的五色关系，而另建整套 Scheme 持久快照会扩大恢复合同，因此沿现有角色解析将包内颜色作为默认值，再叠加用户细调。surfaceSeed 与参考图主底色同色系，让生成容器与显式背景协调；0.4.1 只改新增配色数据，不增加算法或恢复机制。保存配色继续使用原 15 色快照与 surfaceSeed，全部 Scheme 角色和 WorkbenchTokens 可在缺包时恢复，Settings 仍是唯一持久 owner。旧包兼容，已安装包仍要求用户显式更新，不切换当前主题；源色、模式分配和公开字段见[主题格式](../../../../plugins/theme-plugins.md)。

2026-12-06 的[压缩与显式替代增量](2026-12-06-plugin-archive-overrides.md)在保留本决定 owner 的基础上，增加第八款 ZIP 编码包、清单 v2／独立 API 0.2 world、schema 7、准确贡献替代与双向包互斥。普通命令／预览仍沿 API 0.1；归档采用独立受限输入和暂存输出权限，最终文件提交仍属于 Core。下文七包、schema 6 与初版 API 的描述按其建立时的范围解释，当前合同以该增量、`DESIGN.md` 和公开指南为准。

公开 SDK 和独立工程构建已由外部副本验证；开发中暴露的 native export 链接错误、typed I/O 错误丢失、fuel 不足、帧大小与结果序列化配额不一致均在对应 owner 修复。安装和运行仍有真实编译成本，代码包默认可选；静态布局与基础浏览不启动 Wasmtime。

macOS 将 helper 单独签名并授予 JIT entitlement，应用包按生成目录外置分发七款代码包，并带入独立中国色 JSON。Windows 原有 helper.exe 与两包的构建合同保留，本轮按用户决定暂缓全部 Windows 构建、打包和验收，不将 macOS 分发变化冒充 Windows 已验证。签名、包内执行、跨目标构建和原生窗口是不同证据，具体已覆盖与未覆盖范围由[插件验收入口](../../../../evidence/plugin-platform.md)维护。

旧 settings.plugins 作为可写存储已经退役，v1 parser 和 public JSON 映射继续服务已有用户包，删除需另有兼容窗口与迁移证据。原导航 catalog 和普通文件预览保留为内置默认。旧侧栏决定仍解释数据包为何无需宿主，存储升级以本决定为准；`DESIGN.md`、开发指南与 API 参考同步当前状态。

</spec-entry>
