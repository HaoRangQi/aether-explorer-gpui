# 插件开发指南

开发分支可以在文件窗口按 `⌘K`，输入 `s::安装与管理插件` 打开插件设置，或输入 `s::插件批量改名`、`s::不解压浏览 ZIP` 查看应用内步骤。[双语用户手册](../README.md#按任务查找)介绍如何安装和使用；下文介绍如何开发和交付。

制作整套界面外观，使用[皮肤 JSON 包（开发分支）](skin-plugins.md)。第一次动手，按[从空文件做出第一扇窗](skin-plugins.md#从空文件做出第一扇窗)预览一个只有标签、路径和文件区的窗口，再看[视窗 · Win 11](../../examples/skins/win11.json) 如何组合命令栏、目录树和[独立图标](icon-plugins.md)。无需登记 ID 或重编译 Aether。

[完整原版](../../plugins/skins/default.json)与外部皮肤共用画布和文件模板解释器。用[自由画布](../../examples/skins/canvas.json)制作局部状态、抽屉和可调整面板；用[文件视图模板](../../examples/skins/surfaces.json)排版行、树、多列和详情。不同骨架可参考[弧线](../../examples/skins/arc.json)、[镜湾](../../examples/skins/finder.json)、[序窗](../../examples/skins/explorer.json)。

为选中文件开发算法与数据预览，使用 Rust/WIT Component SDK。调整侧栏分组和目录入口，使用 JSON 布局包。提供命名配色库，使用[主题 JSON 包](theme-plugins.md)。自定义工具栏表面或选择窗口材质，使用[材质 JSON 包](material-plugins.md)。提供界面翻译或系统菜单，使用[语言与菜单 JSON 包](language-and-menu-plugins.md)。为文件菜单添加网页、命令或终端入口，使用“扩展动作”。

更新于 2026-12-30。[SDK 版本与 WIT 对照](../../sdk/README.md)区分 crate 和接口版本。公共 SDK 支持 [0.1 命令与预览](code-plugins.md)、[0.2 压缩流](archive-and-overrides.md)、[0.3 几何算法](rendering-algorithms.md)、[0.4 行为重载、代理与环绕](surface-and-behavior.md)、[0.5 AI 编解码](ai-codecs.md)、[0.6 远程目录筛选](remote-visibility.md) 和 [0.7 批量改名建议](rename.md)。清单 v2 支持明确贡献替代和包互斥。`schemaVersion: 1` 侧栏配置包继续可用。SDK 尚未发布到 crates.io。下文使用可复制的同版本公开 SDK 源码，不要求依赖应用内部 crate。

## 两个平台分别随附什么

**随附不等于已启用。** `1.0.1-beta` 在全新数据目录中不自动安装或启用任何插件，包括“玻璃工具栏”。中英文和默认图标是内置功能。主动安装成功后，插件默认启用；升级应用则沿用原有启停选择。旧版已启用玻璃工具栏时，可在“设置 → 插件 → 官方提供”将它禁用。

[官方清单](../../plugins/official.json)列出 11 个代码插件，由宿主加载用户确认安装的包。它不包含声明式 JSON 包、内置动作或本地第三方示例。构建输入和授权是两件事。

**开发分支的变化：**[macOS](../../scripts/build-app.sh) 和 [Windows](../../scripts/build-windows.ps1) 打包脚本新增 `Skins/`。全新配置直接提供四套随包皮肤，默认显示原版；这不改变代码插件的安装和授权流程。下列内容说明公开版。

- [macOS 打包脚本](../../scripts/build-app.sh)还随附主题、材质、图标、菜单、语言和 Finder 集成资源。下文的系统菜单、语言包、Quick Look 等操作按 macOS 说明。
- [Windows 便携包](../windows.md)的插件目录除代码包及目录清单外，另含 `Themes/` 和 `Materials/`。部分功能存在兼容性问题或尚未完善，不能据 macOS 的示例推断 Windows 系统集成已可用。

## 先选择适合的扩展方式

| 你要做什么 | 使用方式 | 当前状态 |
| --- | --- | --- |
| 在文件菜单打开网页、运行命令或打开终端 | 设置 → 扩展动作，导入或编辑 JSON | 已实现；可从下面的示例开始 |
| 调整侧栏排序、显隐和文件夹入口 | 插件页安装 JSON；外观 → 侧栏布局编辑 | 已实现；从下面的侧栏示例开始 |
| 切换整窗结构或保存皮肤、图标和明暗配色组合 | 设置 → 外观 → [界面皮肤与外观方案](skin-plugins.md) | 开发分支；外观方案不改工作台、路径或快捷键 |
| 提供声明式命名配色 | 设置 → 插件，安装受支持的主题 JSON | 当前只有国风雅色可安装与选择；无需代码宿主 |
| 自定义工具栏、选择窗口材质或追加背景色卡 | 设置 → 插件，安装[材质 JSON](material-plugins.md) | 工具栏、原生、壁纸各自独占。壁纸形变需要对应代码服务 |
| 编写形变算法，环绕或替换原生样式与壁纸处理 | [API 0.3 几何与 0.4 行为](surface-and-behavior.md) | 独立 Rust/Wasm 组件，只接收本次绘制需要的参数 |
| 适配模型请求、回答和模型列表 | [API 0.5 AI 编解码](ai-codecs.md) | `ai.requests.adapt` 可读提示词和模型响应；同时只启用一个组件 |
| 定制远程目录中要显示的文件 | [API 0.6 远程目录筛选](remote-visibility.md) | `remote.names.filter` 只传叶名和可见性；显示隐藏项时跳过整条链 |
| 替换文件与文件夹图标 | 设置 → 外观 → 图标；先在插件页启用[轻彩或第三方包](icon-plugins.md) | 默认图标内置常驻；启用后增加选项，禁用恢复默认，保留缩略图与标签 |
| 保存并分享外观、布局和入口组合 | 设置 → 插件 → 工作台方案 | 保存、应用、导入/导出与恢复内置方案 |
| 注册独立命令或 CSV/JSON 等表格预览 | Component 清单、公共 SDK、原生表格 provider | API 0.1，支持生成独立工程和预链接检查 |
| 计算 SHA-256、流式解析数据 | `selected-files.read` 与有界 Reader | 已有可构建示例；本地普通文件、显式授权 |
| 汇总选区、统计文本、比较文件、查看 ZIP 目录与图像信息 | [独立源码示例](../../examples/README.md) | 官方目录可安装；具体算法在独立插件中 |
| 编码 ZIP、选择另一压缩实现 | [ZIP 编码示例](../../examples/plugin-zip-archive/README.md)，API 0.2 归档流 | 显式授权和选择提供方；Core 验证与提交文件 |
| 替代现有命令／预览／压缩贡献，声明包互斥 | 清单 v2 的 `replaces`／`conflicts` | 声明后由用户审阅确认，不按名称或安装顺序抢占 |
| 提出批量改名建议 | [API 0.7 改名命令](rename.md) | `rename.propose` 只传所选文件名与临时标识，原生审阅后由宿主执行，不开放任意写入 |
| 按名称前缀分组 | [命令包中的文件视图](#按名称前缀分组开发分支) | 开发分支；宿主对筛选后的文件和文件夹分组，不调用组件 |
| 让用户从结果表进入文件夹 | [API 0.1 只读目录声明](#从结果表提供只读目录开发分支) | 开发分支；本次结果可在原生文件区浏览并返回原表，无需新增文件权限 |
| 替换完整文件视图、接入新存储协议 | 浏览视图与数据源接口 | 后续独立阶段，见[架构研究](../research/2026-12-05-plugin-architecture.md) |

## 使用官方功能包和国风雅色 2.0

“国风雅色 2.0”提供 10 组三色方案。茶白 · 绿灰 · 青磁用黑字，其余九套用白字。“更多配色”默认显示，未安装雅色时显示“开启相关主题插件可展示内容”。旧“中国色”只为兼容已有设置保留。色样、升级规则与完整格式见[主题包指南](theme-plugins.md)。

默认从工具栏的“更多文件操作 → 插件工作台”运行插件。要让入口常驻，到“设置 → 功能与快捷键 → 工具栏”打开“插件工作台”，拖动左侧手柄即可重排。关闭入口只会把它收回“更多文件操作”，不会停用插件或快捷键。“恢复默认工具栏”恢复初始顺序和显示状态。快速前往、刷新、终端和预览等工具是内置能力，无需安装插件。

侧栏、图标、材质、菜单、语言和功能插件使用相同的横向条目，左侧可勾选，并展示名称、说明和状态，右侧提供安装或启用／禁用。主题管理目前只开放随包的国风雅色；第三方与旧主题安装和 UI 均关闭。官方来源由宿主安装流程确认，已安装的官方插件只能禁用；“我的插件”中的可用第三方包还可卸载。功能插件禁用同时撤回权限，再次启用仍按声明审阅授权。雅色配色卡片与侧栏布局配置集中在外观页。

打开“设置 → 插件 → 官方提供”，按需安装文件校验、CSV／JSON 预览、选区报告、文本统计、文件比较、ZIP 目录预览、图像信息、ZIP 压缩、折射算法、AI 编解码和远程目录筛选。插件安装后默认启用；代码插件在同一个“安装并启用”窗口审阅准确权限及互斥影响，确认前不安装、不授权。选区报告只使用名称和已知大小，不请求文件读取。在文件区选中适用文件，从“插件工作台”运行命令或预览。ZIP 压缩使用独立归档输入／暂存输出权限，启用后还需明确选择为 ZIP 提供方；随后使用文件“压缩”动作，确认窗口会显示冻结的实际提供方。

插件默认不勾选。先勾选需要的包，再点击“启用所选”或“禁用所选”；“全选”只改变勾选，不安装插件。启用所选会一次审阅缺失官方包的安装、所需权限与启用；禁用所选停用勾选的已安装包，同时撤回代码权限、取消相关运行调用。侧栏、主题、材质、菜单、语言、图标和代码插件的变更在同一事务提交，取消、激活失败或版本冲突不产生部分结果。已安装第三方包也可勾选，未选包及其设置保持原状态；冲突需按错误中的插件 ID 处理后重试。已有包不会通过批量开启静默更新；批量启用不替你选择语言、配色、玻璃总开关、ZIP 提供方或贡献替代。macOS 的访达服务在“设置 → 系统 → 访达服务”单独管理。

旧“中国色” `0.4.1` 的包格式与设置记录仍保留作迁移兼容，但当前应用不随包分发、不提供安装／选择入口，也不应用既有选择。更多配色的显示偏好仍可关闭；默认显示，空内容会给出开启相关主题插件的提示。当前可用主题的安装和选择流程见[主题包指南](theme-plugins.md)。

中文、英文内置；法语、俄语、日语、韩语通过官方语言插件按需安装，开发分支另提供德语。启用后在“外观 → 文字与语言”选择。已安装官方语言包显示当前版本；与随附版本不同时，可点击“安装随附版本”替换翻译，应用升级和批量启用不会自动替换。禁用当前语言会回到英文，重新启用不自动切换；文件名和用户输入保持原样。语言包编写见[语言与系统菜单插件](language-and-menu-plugins.md)。系统右键菜单也由独立插件控制，禁用后使用应用菜单。

在官方页安装“玻璃工具栏”即可改变按钮表面。需要窗口玻璃时，安装“原生玻璃”或“壁纸折射”，再到“外观 → 表面材质”选择来源并打开 Liquid Glass。壁纸折射需要应用壁纸，原生玻璃需要系统支持。停用所有窗口来源后材质入口消失，原不透明度和折射范围等参数保留。详见[材质格式与冲突规则](material-plugins.md)。

通过“我的插件”导入[玻璃色卡](../../examples/glass-swatches.json)，选中已启用的窗口来源后即可在设置中搜索“潮汐蓝”。停用来源时，色卡按钮和搜索词同步消失。改写[冰蓝工具栏](../../examples/toolbar-ice.json)可以试验另一套按钮外观。

## 发现和分享组合包（开发分支）

打开“设置 → 插件 → 发现”。“影像交付”组合包含图像信息、文件内容比较和选区报告；“数据检查”包含 CSV / JSON 数据预览、文本统计和 ZIP 目录预览。选择“审阅并启用…”查看实际来源与每项授权，确认后一次启用。已有包不会被替换。想单独启用一项，回到“官方提供”。

要分享自己的组合，先在项目根目录运行以下命令。输出文件必须不存在：

```sh
cargo build --locked -p aether-plugin-cli
target/debug/aether-plugin collection pack --name "影像工作室" -o studio.aether-set \
  --skin examples/skins/finder-classic.json --icon plugins/icons/lan-color.json
target/debug/aether-plugin collection inspect studio.aether-set
```

- 加入功能插件：打包时再传 `--code path/to/summary.aether-plugin`。同类参数可以重复。每包 2–16 项，总计不超过 32 MiB。皮肤上限 64 KiB，图标上限 512 KiB。CLI 检查图标基本信息，宿主还会验证完整图标集及 SVG。`inspect` 列出 ID、版本、大小和声明权限，不运行组件。
- 在“发现”或“我的插件”点“安装插件…”，选择 `.aether-set`。全部成员按**本地来源**审阅；原始授权、选中的外观和本机路径不随包分享。确认后整组安装并启用，皮肤与图标仍需单独选择。
- 仅限新装。不支持同类重复 ID、覆盖现有插件或代替随附皮肤和图标。发现冲突时移除对应项重新打包，单包更新走原有入口。取消、权限审阅失效或组件激活失败不会只装一部分。
- macOS 验收：`python3 scripts/check_plugin_ui.py --collection studio.aether-set` 在独立配置中核对包名和每个成员的类型、来源、ID。取消后注册表应不变，确认后整组启用但不切换外观。也可传入试用包的“弧线与岚彩.aether-set”。**只测试可信样包**，脚本会在测试窗口确认安装。

## 生成第一个插件（开发分支）

准备好下节的 Rust 与 cargo-component。在应用仓库构建工具，把两个二进制放在一起：

```sh
cargo build --locked -p aether-plugin-cli -p aether-plugin-host
export PATH="$PWD/target/debug:$PATH"
cd "$(mktemp -d)"
aether-plugin init summary --id studio.summary --name "选区概要"
cd summary
cargo test --locked
cargo component build --release --locked
cp target/wasm32-wasip1/release/aether_plugin_starter.wasm bundle/plugin.wasm
aether-plugin pack bundle -o summary.aether-plugin
aether-plugin compat summary.aether-plugin
```

`init` 要求目录不存在。生成的工程带公开 SDK、WIT、锁文件、单元测试和可改的命令。最后一行预链接成功后，到“设置 → 插件 → 我的插件”安装并确认。在文件区选两个文件运行“选区概要”，会得到数量、已知总字节和未知大小的数量，不请求文件正文。改算法用 `src/lib.rs`，改名称和权限用 `bundle/aether-plugin.json`。再次打包用新文件名。见 [SDK 兼容约定](../../sdk/README.md#兼容约定开发分支)。

## 快速开始：构建、打包并运行代码插件

工具链固定为 Rust 1.99.1、`wasm32-wasip1` 和 `cargo-component` 0.21.1。安装一次构建工具：

```sh
rustup toolchain install 1.99.1 --profile minimal
rustup target add wasm32-wasip1 --toolchain 1.99.1
cargo install cargo-component --version 0.21.1 --locked
```

从[独立示例目录](../../examples/README.md)复制 SDK 与 `plugin-data-preview` 到应用仓库之外；保持 `sdk/aether-plugin-sdk` 与 `examples/plugin-data-preview` 的相对目录即可。SDK 的依赖都是显式版本，插件不引用主程序、GPUI、Store 或其他内部 crate。在新插件目录运行：

```sh
cargo test --locked
cargo component build --release --locked
```

预期测试通过，组件输出为 `target/wasm32-wasip1/release/aether_plugin_data_preview.wasm`。修改清单 `id` 为自己的名字空间，例如 `my-team.data-preview`，修改包名、描述与 `version`，再次构建。`apiVersion` 保持与 SDK 匹配的 `0.1.0`。

开发工具二进制名为 `aether-plugin`；从仓库构建时使用 `cargo build -p aether-plugin-cli --locked`，将 `target/debug` 加入 `PATH`，或直接使用绝对路径。工具可生成工程、校验和打包；不会安装或运行插件。

```sh
aether-plugin validate .
output_root=$(mktemp -d /tmp/aether-data-preview.XXXXXX)
mkdir -p "$output_root/bundle/assets"
cp aether-plugin.json README.md "$output_root/bundle/"
cp assets/aether-selection.json "$output_root/bundle/assets/"
cp target/wasm32-wasip1/release/aether_plugin_data_preview.wasm "$output_root/bundle/plugin.wasm"
aether-plugin pack "$output_root/bundle" --output "$output_root/data-preview.aether-plugin"
aether-plugin validate "$output_root/data-preview.aether-plugin"
aether-plugin inspect "$output_root/data-preview.aether-plugin"
```

预期校验显示插件 ID、包版本、API 版本；`inspect` 显示 1 个 command、1 个 preview，包内文件包括 `aether-plugin.json`、`plugin.wasm` 和 `assets/aether-selection.json`。包输出必须位于源目录之外，工具拒绝覆盖已存在文件；重新打包使用新文件名或新临时目录。

1. 打开“设置 → 插件 → 我的插件 → 安装插件…”，选择 `.aether-plugin`。核对名称、版本、准确权限和列明的互斥影响。
2. 点击“安装并启用”，一次完成安装和授权。取消保留当前状态。授权只允许当前调用显式选择的本地普通文件，不允许任意 filesystem/network/shell。
3. 选择一个 CSV 或 JSON 文件，从“更多文件操作”打开“插件工作台”，执行“预览 CSV / JSON”或匹配的预览提供方。原生结果表应显示解析后的行；使用“筛选插件结果”、点击列名排序、列宽 `+`/`−`、行选择和复制。
4. 任务期间点击“停止任务”；等待真实状态结束。使用“返回文件”继续浏览；从“本窗口的插件任务与结果”回看先前结果，或通过“管理插件与方案”回到管理页面。切换目录、标签或首页会收起结果，运行中的任务仍由统一任务面板跟踪。
5. 修改示例的真实行为，例如 JSON 值展示或列名，提升包版本、重新构建并用新输出路径打包。重新安装同 ID 更新/重载，重新审阅读取授权后运行；失败时在插件页查看诊断。

完整代码与数据规则见[预览示例](../../examples/plugin-data-preview/README.md)。[多文件校验示例](../../examples/plugin-checksum/README.md)以相同流程构建，展示真实 SHA-256、逐项读取错误和取消；算法属于插件，不转调主程序内置校验功能。

使用内置工作台时，在文件信息面板点“设为默认预览器”可为该扩展名设置全局默认。“打开数据预览”和文件菜单的“数据预览”都使用此选择；恢复内置或提供方不可用时显示内置文件信息。只选中文件不会运行插件。预览偏好在重启后保留，不改变 Quick Look 或系统默认打开方式。

“插件工作台”命令在“设置 → 功能与快捷键 → 快捷键”中可录制键位，默认未分配快捷键；设置 JSON 的命令 ID 为 `pluginWorkbench`。它与其他命令使用同一冲突校验，已有自定义组合保持有效。

### 限制命令适用的文件（开发分支）

在包内添加可选的 `assets/aether-selection.json`，无需改清单或 WIT。上例只让“预览 CSV / JSON”命令匹配单个 CSV 或 JSON 文件：

```json
{
  "schemaVersion": 1,
  "commands": [{"id": "preview-data", "maxFiles": 1, "extensions": ["csv", "json"]}]
}
```

- 文件上限 32 KiB。`commands` 不能为空，`id` 必须是本包清单中已声明的命令 ID，不能重复。`minFiles`、`maxFiles` 默认分别为 1、1024，须满足 `1 ≤ minFiles ≤ maxFiles ≤ 1024`。改名命令的有效上限是 500，即使省略规则也一样。
- 省略 `extensions` 不限类型；填写时列出 1–16 个不重复的扩展名，每个由 1–16 个小写 ASCII 字母或数字组成，不带点。所有选中文件都须匹配，匹配时忽略 ASCII 大小写。
- `aether-plugin validate .` 校验目录中的清单和规则；直接传 `aether-plugin.json` 只查清单。`pack` 和对成品包执行 `validate` 也会检查规则。没有规则的包可跳过复制该文件的步骤。

工作台与右键菜单按选区筛选命令，调用时再次检查。替代命令须同时满足原命令和替代方的条件。规则不授予文件权限；预览入口仍按清单的 `previews` 匹配。未声明规则的旧包和命令保持原行为，不按包名或 `handler` 推断。

本分支的官方包从 CSV / JSON 数据预览 `0.1.2`（单个 CSV 或 JSON）、文件内容比较 `0.1.1`（恰好两个文件）和 ZIP 目录预览 `0.1.1`（单个 ZIP）开始随包提供规则。已装旧包时，需要手动更新对应插件。

### 按名称前缀分组（开发分支）

<spec-entry category="coding" keywords="plugins,file-view,prefix,grouping" date="2026-12-29" source="1b0ade4；crates/aether-plugin-protocol/src/file_view.rs:37；crates/aether-gpui/src/state/projection.rs:220">

在声明了至少一个命令的包内添加 [`assets/aether-file-view.json`](../../examples/plugin-batch-rename/assets/aether-file-view.json)，随包构建和安装，不需要改 WIT。下面是[批量改名示例](rename.md)从 `0.1.1` 开始提供的“整理进度”分组：

```json
{
  "schemaVersion": 1,
  "title": "整理进度",
  "groups": [{"label": "已整理", "prefix": "sorted-"}],
  "remainder": "待整理"
}
```

- `title` 是“排序和分组”中的名称。同名视图会附上插件 ID。每包最多一份规则；没有这份文件的旧包不增加菜单项。
- `groups` 按声明顺序给出 1–16 组，按显示名称匹配，区分大小写。前缀不能重复，也不能是另一条规则的前缀，例如 `img-` 和 `img-raw-` 不能并用。未匹配的条目进入末组 `remainder`，空组不显示。所有组名必须互不相同。
- 文件最多 16 KiB，拒绝未知字段。`title`、`label`、`prefix`、`remainder` 均为 1–64 个 UTF-8 字节，不能有首尾空白、路径分隔符、控制字符或双向嵌入、覆盖、隔离标记。用 `aether-plugin validate .` 校验整个目录；只传清单文件不会检查规则。规则无效时，打包或安装会失败。

启用包后，在文件区[选择分组](../usage.md#按整理进度分组开发分支)。宿主先筛选、排序，再按规则分组。插件分组和内置分组只能选一种；侧栏“类型”的跨目录结果仍按所在目录分组。分组不把目录清单发给组件，也不改变命令的选区条件或权限。选择只在当前一侧生效，不写入工作台方案。

</spec-entry>

### 从结果表提供只读目录（开发分支）

<spec-entry category="coding" keywords="plugins,directory-source,table,snapshot" date="2026-12-29" source="b6d3eb5；8ef4010；f217ceb；a00df8a；00b901d">

如果预览结果中有 `文档/合同/签署版.pdf` 这样的相对路径，用户可以在表格中筛选“签署版”，按 `Enter` 进入“合同”并选中该文件。插件只需照常返回表格，再随包提供一份 [`assets/aether-directory.json`](../../examples/plugin-archive-preview/assets/aether-directory.json)。这是 [ZIP 目录预览](../../examples/plugin-archive-preview/README.md) `0.1.2` 使用的完整声明：

```json
{
  "schemaVersion": 1,
  "handler": "preview",
  "pathColumn": "name",
  "kindColumn": "kind",
  "sizeColumn": "uncompressed-bytes",
  "packedSizeColumn": "compressed-bytes",
  "fileKind": "文件",
  "directoryKind": "目录",
  "linkKind": "符号链接"
}
```

**声明与表格如何对应？**

- 每包最多一份声明，限 16 KiB，拒绝未知字段。`handler` 匹配 API `0.1.0` 清单中命令或预览的处理函数，不是命令 ID。上例的命令和预览共用 `preview`。没有声明或调用其他处理函数时仍显示普通表格。
- `*Column` 填列 ID，不填显示标题。`*Kind` 填类型列的确切单元格值。列 ID 之间、三种类型值之间分别不能重复；每个值限 1–64 个 UTF-8 字节，无首尾空白或控制字符。没有压缩大小时省略 `packedSizeColumn`。字节列用 ASCII 十进制数字表示 `u64`，不带符号、分隔符或单位。
- 按 [API 0.1](code-plugins.md) 连续分批提交，宿主合并为 `offset = 0`、`complete = true` 的完整表后才建目录。最多 10,000 行，整个任务结果经 JSON 转义后最多 16 MiB。表格本身无效或超过结果预算时，任务失败。

**什么情况下保留表格，但不显示“浏览目录”？**

路径用 `/` 分段，目录可带一个末尾斜杠。去掉该斜杠后，路径最多 4,096 个 UTF-8 字节、64 段，每段 1–255 个 UTF-8 字节。不能使用绝对路径、空段、`.`、`..`、反斜杠、冒号、首尾空白、控制字符或双向嵌入、覆盖、隔离标记。缺失的父目录自动补齐，根目录以外最多 20,000 个节点。缺列、类型或数字不合法、路径不合规、显式目录重复、文件与目录同名、节点超限或大小求和溢出时，宿主保留整张有效表，不显示部分目录。

同名文件按原表行号区分，链接只显示、不跟随。文件夹汇总下级条目的字节数，不重复计入显式目录行自身的大小；原表排序使用原始单元格数值。浏览快照不再调用组件，也不把条目当成本地路径。它不提供文件内容、写入、网络或实时分页能力。源文件变化后，请[重新执行命令](../usage.md#不解压浏览-zip开发分支)。

**打包与复验。** 独立开发时按[示例打包步骤](../../examples/README.md#打包到新输出目录)复制两份声明。要在应用仓库中复验官方包，先准备本地构建依赖，然后在仓库根目录执行：

```sh
CARGO_NET_OFFLINE=true python3 -B scripts/build-plugins.py
package="$PWD/plugins/code/archive-preview.aether-plugin"
target/debug/aether-plugin inspect "$package"
AETHER_DIRECTORY_PACKAGE="$package" cargo test --offline --locked -p aether-plugin-host --test directory_external -- --ignored
```

`inspect` 应列出 `assets/aether-selection.json` 和 `assets/aether-directory.json`。macOS 有独立、未镜像的内屏时，继续运行 `python3 -B scripts/check_plugin_ui.py --directory-package "$package"`。脚本使用临时数据目录和隐藏窗口，核对只读限制、歧义回退，并在含 10,000 个文件的 ZIP 中定位末行、返回原表。

</spec-entry>

## 停用、更新和恢复

“停用并撤回权限”撤销代码入口与后续读取能力；仍在清理的文件 I/O 由宿主任务保持真实状态。卸载移除可选包，不会触发文件操作。官方提供和我的插件经过同一包验证与授权路径，名称或 ID 不能自封官方。

重新安装同 ID 是更新入口，失败不能覆盖仍可工作的版本。代码插件的随附版本与已安装版本不同时，在“官方提供”核对随附包版本号，点该行的“安装”；应用不自动升级，随附版本也不一定更新。用户安装或更新时重新审阅新版本准确权限，确认后直接启用，不继承旧授权与替代绑定。回退仍清空权限并停用，需再次启用。若有已保留版本，可点击“恢复上一版本”。不要手改数据库或复用其他插件来源的授权。管理页面的“刷新插件与诊断”显示近期故障；当前不承诺持久日志路径。

helper 缺失、组件加载失败、版本不兼容、权限拒绝、坏数据和超限均应给出可定位原因，基础浏览与插件管理仍可用。宏导出、解析器与 typed host 错误有 SDK/guest 测试；原生 UI、输入法、系统 I/O 与目标设备行为仍需实际平台验收，Windows 交叉构建不能替代 Windows 桌面证据。

## 保存与分享工作台方案

在“设置 → 插件 → 工作台方案”填写“方案名称”，点击“保存方案”，再点“应用”切换。再次保存会新建方案，不覆盖或切换当前方案。“导出…”保存 JSON；“导入方案…”不立即应用。导入和应用都不安装代码或授予权限。

**开发分支**支持为[同一批插件配置两套工作台](../usage.md#同一批插件两套工作台开发分支)。以下选择自动保存到“使用中”的方案，另存时会一并复制：

- 在“命令顺序”用上下箭头排序、眼睛图标切换右键显隐。右键按顺序取适用且未隐藏的前 3 条命令；隐藏不影响在工作台运行。缺包、停用或命令缺失时保留原位置并显示状态。
- 单选本地文件，在信息面板的“方案预览器”按扩展名选择“跟随全局”“内置”，或点某个提供方的“设为方案默认”。指定提供方不可用时临时显示内置文件信息，不改用其他插件，也不清除选择。

**分享格式**：默认导出 `schemaVersion: 1`，单独调整命令顺序不改变版本。存在右键隐藏项或预览覆盖时导出 `schemaVersion: 2`，顶层 `preferences` 与 `profile` 同级。`preferences.hiddenCommands` 列出隐藏的完整命令 ID；`preferences.previews` 按不带点的扩展名记录选择：缺键跟随全局，`null` 固定内置，字符串指定预览 ID（如 `example.data-preview:data-table`）。

两个版本的 `profile` 均包含 `id`、`name`、白名单 `settings`、可空的侧栏包 ID `sidebar` 和完整命令 ID 列表 `commandOrder`。可选 `sidebarLayout` 保存当前排序、显隐和文件夹入口，包括正在使用的包默认布局。旧方案缺少快照时按包 ID 应用。缺少指定侧栏包时使用内置侧栏；安装后重新应用可恢复布局快照。可选 `theme` 保存 `pluginId`、`paletteId` 和颜色快照 `seed`；缺包、停用或色板被移除时显示诊断并使用保存颜色。方案不复制包、来源、当前目录、窗口选区或文件授权。

“恢复内置工作台”只回到默认组合；“设置 → 系统 → 权限与诊断 → 初始设置”中的“还原初始设置…”会重置更广的软件偏好，并在确认框列出范围及保留的数据。当前使用中的方案不能删除，也不能由同 ID 导入静默替换；先切回内置工作台，再导入或删除。默认方案本身不可删除。方案应用经过宿主原子提交，普通设置与插件组合不会各自只应用一半。

同一 profile 的其他窗口会收到方案更新。正在保存或编辑设置的窗口先保留待应用版本；保存结束或下一次编辑审阅时再接收，过期保存不能覆盖新方案。发生版本冲突时，按界面提示重新检查该项设置。

## 现在可用：开发侧栏布局插件

1. 复制[侧栏自定义包](../../plugins/sidebar-customizer/aether-plugin.json)到自己的任意目录，改 `id` 为 `example.my-sidebar`，改 `name` 为“我的侧栏”。只需要文本编辑器，无需 Rust 工具链或应用源码。
2. 在 `contributes.sidebar.sectionOrder` 中把 `"devices"` 放在最前面；在 `itemOrder.favorites` 中把 `"downloads"` 放在最前面，保存 UTF-8 JSON。
3. 打开“设置 → 插件 → 我的插件 → 安装插件…”，选择文件。安装后显示名称、ID 和版本并直接启用；返回文件页应看到设备分组和下载入口前移。
4. 打开“外观 → 侧栏布局”，选择要编辑的包与分组，用上下箭头调整顺序，用开关隐藏或恢复。点击“添加文件夹…”或“添加当前目录”增加入口；自定义项的关闭按钮只删除入口。修改立即应用并自动保存。
5. 点击“导出插件…”分享当前布局。另一份安装使用同样的公开格式。停用恢复默认侧栏；卸载保留按 ID 保存的用户配置，重新安装同 ID 可恢复。

“官方提供”分类中的“侧栏自定义 → 安装”使用同一份示例 JSON 和安装校验。“我的插件”管理本地导入的包；来源由安装入口记录，名称或 ID 不决定分类。第三方包无需在主程序注册 ID。当前一次启用一个侧栏布局，选择另一包的开关会切换提供方；切换分类只改变管理视图。

开发时重新安装同 ID 的文件即可更新；已有用户配置优先于包默认值。要查看新的默认布局，点击“恢复插件默认”。版本号记录包版本，当前允许用户显式安装旧版本；不会联网更新。旧配置在没有插件字段时仍使用默认侧栏。

完整字段、稳定项目 ID、添加目录的示例、限制和错误处理见[侧栏格式参考](sidebar-layout.md)。配置包只提供布局数据，点击目录入口时沿用应用导航和系统文件权限。文件不存在或无权访问时，应用显示原导航错误。

## 现在可用：添加一个网页动作

将下面的内容保存为 `open-url-action.json`，或使用仓库中的[完整示例文件](examples/open-url-action.json)。示例只打开固定网址，不把文件路径拼进请求。

```json
[
  {
    "id": "guide-open-url",
    "label": "打开示例网页",
    "enabled": false,
    "actionType": "url",
    "urlTemplate": "https://example.com",
    "workingDirectory": "current",
    "confirmExecution": true,
    "pendingReview": true
  }
]
```

1. 打开“设置 → 扩展动作 → 导入 JSON”，选择该文件。预期新增一项“打开示例网页”，显示“等待审阅”，启用开关不可用。
2. 点击“审阅并编辑”，自行审查网址、命令或脚本的内容与来源，检查执行目录；保留“执行前确认”。编辑器会默认勾选“启用动作”，保存表示你已审阅；不想立即启用时先取消勾选。执行前的预览只展示内容，程序不会判断动作是否安全。
3. 返回一个本地目录，右键文件或文件区，在菜单中选择“打开示例网页”。确认预览中的网址后执行，预期由系统打开该网页。
4. 回到扩展动作页关闭该动作，菜单入口应消失；再次启用后恢复。点击“导出 JSON”可分享配置；点击“删除”可移除该动作。

导入会追加动作并重新生成 ID，不按文件里的 ID 覆盖旧项；重复导入会产生另一项待审阅动作。导入文件上限为 4 MiB，现有项与导入项合计最多 128 项。导入统一设为禁用、待审阅和执行前确认。

网页动作请使用不含用户名、密码的 HTTP(S) 地址。当前设置校验还接受 `mailto:`，但两平台执行层都拒绝它，因此本指南不将它列为可用协议。普通网页、命令和终端动作需要本地目录；菜单不出现时先检查审阅、启用状态及当前位置。

现有动作模板提供 `{path}`、`{dir}`、`{name}`、`{currentPath}`。普通动作只取选区第一项；多选不会自动逐项执行。请显式填写 `workingDirectory` 为 `current` 或 `selection`；两平台对缺省值和 URL 中 `{dir}` 的处理存在差异。命令模板还涉及系统 shell 语法，不能把单平台示例直接视为跨平台命令。

<spec-entry category="arch" keywords="plugins,customization,composition,developer-guide,sdk,public-api,acceptance" date="2026-12-06" source="docs/aegis/specs/2026-12-06-plugin-platform-design.md；sdk/aether-plugin-sdk/src/lib.rs；examples/plugin-data-preview/src/parser.rs">

## 开发闭环中的规则与下一步

基座继续持有文件、操作、任务和存储事实。代码插件增加命令、受控读取与 typed 结果；侧栏配置包无需启动代码宿主。插件包提供功能，工作台方案保存用户选择与覆盖，不应复制当前目录、窗口选区或授权。

当前代码 SDK 不提供通用原生 UI 树、WebView、插件私有设置页、网络／凭据、任意文件写入或 VFS。API 0.2 仅对已确认压缩任务开放顺序输入和唯一暂存输出流。API 0.3 与 0.4 是不含文件权限的独立计算 world。API 0.5 只处理已授权的模型数据，API 0.6 只接收叶名和可见性；两者均不授予连接或凭据访问权。API 0.7 仅提供新文件名建议，不授予写盘能力。更复杂的 UI、远端分页与 provider 能力需要独立设计和真实消费者验证。研究阶段的候选接口及 G1–G16 保留在[架构研究](../research/2026-12-05-plugin-architecture.md)，实际接口以本页链接的各版本参考为准。

新开发者应在应用仓库外完成构建、打包、安装、修改算法、重新安装、授权拒绝、停止、停用、更新与恢复。必须查应用内部源码或改数据库才能继续时，应修复公开 SDK、工具或指南，再从失败处重跑。官方包也使用同一条路径。

本轮独立开发已定位并修复三类问题：SDK 导出宏原先阻止 native parser tests；host 需要保持 `ResourceLimit` 等 typed 错误；10000 行真实 Component 反映出 debug 与 release 的 fuel 成本差异。示例使用 release 组件、有界 Reader 和分片表格；构建通过不能替代原生窗口、输入法、辅助功能或故障磁盘验收。

</spec-entry>
