# 插件开发指南

为选中文件开发算法与数据预览，使用 Rust/WIT Component SDK；调整侧栏分组和目录入口，使用 JSON 布局包；提供命名配色库，使用[主题 JSON 包](theme-plugins.md)。为文件菜单添加网页、命令或终端入口，使用“扩展动作”。

更新日期：2026-12-06。当前公共 SDK 保留 API 0.1 命令／预览与原生结果表，并提供独立 API 0.2 受限压缩流；清单 v2 支持明确贡献替代和包互斥。`schemaVersion: 1` 侧栏配置包继续可用。SDK 尚未发布到 crates.io；下文使用可复制的同版本公开 SDK 源码，不要求依赖应用内部 crate。[API 0.1 参考](code-plugins.md)与[压缩和替代指南](archive-and-overrides.md)列出实际接口与限制。

## 先选择适合的扩展方式

| 你要做什么 | 使用方式 | 当前状态 |
| --- | --- | --- |
| 在文件菜单打开网页、运行命令或打开终端 | 设置 → 扩展动作，导入或编辑 JSON | 已实现；可从下面的示例开始 |
| 调整侧栏排序、显隐和文件夹入口 | 设置 → 插件，安装 JSON 配置包 | 已实现；从下面的侧栏示例开始 |
| 提供中国色等命名配色库 | 设置 → 插件，安装主题 JSON | 安装、启用、选色、停用／卸载恢复；无需代码宿主 |
| 保存并分享外观、布局和入口组合 | 设置 → 插件 → 工作台方案 | 保存、应用、导入/导出与恢复内置方案 |
| 注册独立命令或 CSV/JSON 等表格预览 | Component 清单、公共 SDK、原生表格 provider | experimental 0.1，按下方快速开始构建 |
| 计算 SHA-256、流式解析数据 | `selected-files.read` 与有界 Reader | 已有可构建示例；本地普通文件、显式授权 |
| 汇总选区、统计文本、比较文件、查看 ZIP 目录与图像信息 | 七款[独立源码示例](../../examples/README.md) | 官方目录可安装；具体算法在独立插件中 |
| 编码 ZIP、选择另一压缩实现 | 第八款 [ZIP 编码示例](../../examples/plugin-zip-archive/README.md)，API 0.2 归档流 | 显式授权和选择提供方；Core 验证与提交文件 |
| 替代现有命令／预览／压缩贡献，声明包互斥 | 清单 v2 的 `replaces`／`conflicts` | 声明后由用户审阅确认，不按名称或安装顺序抢占 |
| 批量重命名或其他写入功能 | 核心操作计划与确认能力 | 尚未开放代码插件 API；不能用 shell 或逐文件写入绕过 |
| 替换完整文件视图、接入新存储协议 | 浏览视图与数据源接口 | 后续独立阶段，见[架构研究](../research/2026-12-05-plugin-architecture.md) |

## 使用官方功能包和中国色

打开“设置 → 插件 → 官方提供”，按需安装文件校验、CSV／JSON 预览、选区报告、文本统计、文件比较、ZIP 目录预览、图像信息和 ZIP 压缩。安装后检查权限并启用；选区报告仅使用名称和已知大小，直接“启用”即可，普通命令／预览包需授予本次所选文件的读取能力。在文件区选中适用文件，从“插件工作台”运行命令或预览。ZIP 压缩使用独立归档输入／暂存输出权限，启用后还需明确选择为 ZIP 提供方；随后使用文件“压缩”动作，确认窗口会显示冻结的实际提供方。

同页的“中国色”是独立主题插件，提供 32 种配色。安装并启用后，点击色名即可应用，也可到“外观 → 更多配色”选择。浅深模式继续独立生效，已有细节颜色覆盖继续优先。主题不改写原强调色，停用或卸载后恢复；手动选择基础色板会解除主题选择。自己的主题使用同一[公开格式与安装流程](theme-plugins.md)。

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

开发工具二进制名为 `aether-plugin`；从仓库构建时使用 `cargo build -p aether-plugin-cli --locked`，将 `target/debug` 加入 `PATH`，或直接使用绝对路径。工具只校验/打包，不会安装或运行插件。

```sh
aether-plugin validate aether-plugin.json
output_root=$(mktemp -d /tmp/aether-data-preview.XXXXXX)
mkdir "$output_root/bundle"
cp aether-plugin.json README.md "$output_root/bundle/"
cp target/wasm32-wasip1/release/aether_plugin_data_preview.wasm "$output_root/bundle/plugin.wasm"
aether-plugin pack "$output_root/bundle" --output "$output_root/data-preview.aether-plugin"
aether-plugin validate "$output_root/data-preview.aether-plugin"
aether-plugin inspect "$output_root/data-preview.aether-plugin"
```

预期校验显示插件 ID、包版本、API 版本；`inspect` 显示 1 个 command、1 个 preview，并列出 `aether-plugin.json` 与 `plugin.wasm`。包输出必须位于源目录之外，工具拒绝覆盖已存在文件；重新打包使用新文件名或新临时目录。

1. 打开“设置 → 插件 → 我的插件 → 安装插件…”，选择 `.aether-plugin`。核对名称、版本与请求的读取能力；安装默认未授权。
2. 点击“允许读取所选文件并启用”。授权只允许当前调用显式选择的本地普通文件，不允许任意 filesystem/network/shell。
3. 选择一个 CSV 或 JSON 文件，从文件工具栏打开“插件工作台”，执行“预览 CSV / JSON”或匹配的预览提供方。原生结果表应显示解析后的行；使用“筛选插件结果”、点击列名排序、列宽 `+`/`−`、行选择和复制。
4. 任务期间点击“停止任务”；等待真实状态结束。使用“返回文件”继续浏览；从“本窗口的插件任务与结果”回看先前结果，或通过“管理插件与方案”回到管理页面。切换目录、标签或首页会收起结果，运行中的任务仍由统一任务面板跟踪。
5. 修改示例的真实行为，例如 JSON 值展示或列名，提升包版本、重新构建并用新输出路径打包。重新安装同 ID 更新/重载，重新审阅读取授权后运行；失败时在插件页查看诊断。

完整代码与数据规则见[预览示例](../../examples/plugin-data-preview/README.md)。[多文件校验示例](../../examples/plugin-checksum/README.md)以相同流程构建，展示真实 SHA-256、逐项读取错误和取消；算法属于插件，不转调主程序内置校验功能。

在文件信息面板为扩展名选择“设为默认预览器”后，“打开数据预览”按钮和文件菜单的“数据预览”都会使用该提供方。选择“恢复内置”、停用或卸载提供方后，同一动作显示内置文件信息。偏好会保存并在重启后使用；Quick Look 与系统默认打开方式继续沿用原设置。只选择文件不会自动运行插件。

“插件工作台”命令在“设置 → 快捷键”中可录制键位，默认未分配快捷键；设置 JSON 的命令 ID 为 `pluginWorkbench`。它与其他命令使用同一冲突校验，已有自定义组合保持有效。

## 停用、更新和恢复

“停用并撤回权限”撤销代码入口与后续读取能力；仍在清理的文件 I/O 由宿主任务保持真实状态。卸载移除可选包，不会触发文件操作。官方提供和我的插件经过同一包验证与授权路径，名称或 ID 不能自封官方。

重新安装同 ID 是更新入口，失败不能覆盖仍可工作的版本。“官方提供”在随附版本与已安装版本不同时显示版本号和“安装随附版本”；点击后才替换，不自动升级，也不假定随附版本一定更新。安装、更新或回退后插件停用、授权清空，需要重新检查并明确启用。若有已保留版本，可点击“恢复上一版本”。不要手改数据库或复用其他插件来源的授权。管理页面的“刷新插件与诊断”显示近期故障；当前不承诺持久日志路径。

helper 缺失、组件加载失败、版本不兼容、权限拒绝、坏数据和超限均应给出可定位原因，基础浏览与插件管理仍可用。宏导出、解析器与 typed host 错误有 SDK/guest 测试；原生 UI、输入法、系统 I/O 与目标设备行为仍需实际平台验收，Windows 交叉构建不能替代 Windows 桌面证据。

## 保存与分享工作台方案

在“设置 → 插件 → 工作台方案”填写“方案名称”，点击“保存当前组合”。列表的“应用”切换方案；“导出…”保存 JSON，“导入方案…”只导入方案，不安装代码、不增加授权、也不立即应用。

方案格式为 `schemaVersion: 1`，包含 `id`、`name`、白名单 `settings`、可空的侧栏包 ID `sidebar`、可选的实际布局快照 `sidebarLayout` 和完整命令 ID 列表 `commandOrder`。快照保存当前排序、显隐和文件夹入口，包括正在使用的包默认布局；应用方案时恢复到保存时的布局。旧方案缺少快照时继续按包 ID 应用。可选 `theme` 保存 `pluginId`、`paletteId` 和颜色快照 `seed`；缺包、停用或色板被移除时显示缺失诊断并使用保存颜色，不自动安装或启用。方案不复制包、来源、当前目录、窗口选区或文件授权。缺少指定侧栏包时使用内置默认侧栏；安装包后重新应用方案可恢复保留的布局快照。

“恢复内置工作台”回到默认方案。当前使用中的方案不能删除，也不能由同 ID 导入静默替换；先切回内置工作台，再导入或删除。默认方案本身不可删除。方案应用经过宿主原子提交，普通设置与插件组合不会各自只应用一半。

同一 profile 的其他窗口会收到方案更新。正在保存或编辑设置的窗口先保留待应用版本；保存结束或下一次编辑审阅时再接收，过期保存不能覆盖新方案。发生版本冲突时，按界面提示重新检查该项设置。

## 现在可用：开发侧栏布局插件

1. 复制[侧栏自定义包](../../plugins/sidebar-customizer/aether-plugin.json)到自己的任意目录，改 `id` 为 `example.my-sidebar`，改 `name` 为“我的侧栏”。只需要文本编辑器，无需 Rust 工具链或应用源码。
2. 在 `contributes.sidebar.sectionOrder` 中把 `"devices"` 放在最前面；在 `itemOrder.favorites` 中把 `"downloads"` 放在最前面，保存 UTF-8 JSON。
3. 打开“设置 → 插件 → 我的插件 → 安装插件…”，选择文件。安装后显示名称、ID 和版本，默认未启用；打开该包的开关后，返回文件页应看到设备分组和下载入口前移。
4. 回到插件页，选择分组，用上下箭头调整顺序，用开关隐藏或恢复。点击“添加文件夹…”或“添加当前目录”增加入口；自定义项的关闭按钮只删除入口。修改立即应用并自动保存。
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
2. 点击“审阅并编辑”，检查网址和执行目录；保留“执行前确认”。编辑器会默认勾选“启用动作”，保存表示已审阅；不想立即启用时先取消勾选。
3. 返回一个本地目录，右键文件或文件区，在菜单中选择“打开示例网页”。确认预览中的网址后执行，预期由系统打开该网页。
4. 回到扩展动作页关闭该动作，菜单入口应消失；再次启用后恢复。点击“导出 JSON”可分享配置；点击“删除”可移除该动作。

导入会追加动作并重新生成 ID，不按文件里的 ID 覆盖旧项；重复导入会产生另一项待审阅动作。导入文件上限为 4 MiB，现有项与导入项合计最多 128 项。导入统一设为禁用、待审阅和执行前确认。

网页动作请使用不含用户名、密码的 HTTP(S) 地址。当前设置校验还接受 `mailto:`，但两平台执行层都拒绝它，因此本指南不将它列为可用协议。普通网页、命令和终端动作需要本地目录；菜单不出现时先检查审阅、启用状态及当前位置。

现有动作模板提供 `{path}`、`{dir}`、`{name}`、`{currentPath}`。普通动作只取选区第一项；多选不会自动逐项执行。请显式填写 `workingDirectory` 为 `current` 或 `selection`；两平台对缺省值和 URL 中 `{dir}` 的处理存在差异。命令模板还涉及系统 shell 语法，不能把单平台示例直接视为跨平台命令。

<spec-entry category="arch" keywords="plugins,customization,composition,developer-guide,sdk,public-api,acceptance" date="2026-12-06" source="docs/aegis/specs/2026-12-06-plugin-platform-design.md；sdk/aether-plugin-sdk/src/lib.rs；examples/plugin-data-preview/src/parser.rs">

## 开发闭环中的规则与下一步

基座继续持有文件、操作、任务和存储事实。代码插件增加命令、受控读取与 typed 结果；侧栏配置包无需启动代码宿主。插件包提供功能，工作台方案保存用户选择与覆盖，不应复制当前目录、窗口选区或授权。

当前代码 SDK 不提供通用原生 UI 树、WebView、插件私有设置页、网络／凭据、任意文件写入或 VFS。API 0.2 仅对已确认压缩任务开放顺序输入和唯一暂存输出流。更复杂的 UI、远端分页、批量重命名与 provider 能力需要独立设计和真实消费者验证。研究阶段的候选接口及 G1–G16 保留在[架构研究](../research/2026-12-05-plugin-architecture.md)，实际接口以 [API 0.1 参考](code-plugins.md)和[压缩与替代指南](archive-and-overrides.md)为准。

新开发者应在应用仓库外完成构建、打包、安装、修改算法、重新安装、授权拒绝、停止、停用、更新与恢复。必须查应用内部源码或改数据库才能继续时，应修复公开 SDK、工具或指南，再从失败处重跑。官方包也使用同一条路径。

本轮独立开发已定位并修复三类问题：SDK 导出宏原先阻止 native parser tests；host 需要保持 `ResourceLimit` 等 typed 错误；10000 行真实 Component 反映出 debug 与 release 的 fuel 成本差异。示例使用 release 组件、有界 Reader 和分片表格；构建通过不能替代原生窗口、输入法、辅助功能或故障磁盘验收。

</spec-entry>
