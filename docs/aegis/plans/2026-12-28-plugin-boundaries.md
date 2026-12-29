# 插件失效时，工作台仍应可用

<spec-entry category="arch" keywords="plugins,workbench,recovery,identity,lifecycle" date="2026-12-28" source="a1c1192；PRODUCT.md:3-10；crates/aether-core/src/storage/plugin_platform.rs:50-62；crates/aether-plugin-runtime/src/installation.rs:282-334">

## 目标与取舍

宿主独占事务、授权、任务终态、历史和恢复。原生工作台保证默认导航和管理入口；领域负责选择实现、定义缺席与失败行为。方案保存意图，不是执行许可。安装来源、包种类、贡献和一次调用的授权不能用同一个字符串替代。沿用现有 Settings、侧栏、代码 Registry 和双版本事务，不增加可写总表、不升级 WIT 或 schema。Finder 的系统注册不属于配置事务。

不走全插件微内核：若加载器本身失效，用户仍需要可用的恢复入口。也不按页面加独立开关：官方和本地供给必须经过相同的作用域判断。先从能推翻这两个假设的场景验收，再开放新能力。

## 18 条原定工作线与 2 项追加验收

| 线 | 范围 | 验收条件 |
| --- | --- | --- |
| 01 产品 | 最小工作流 | 无 helper、无外部包，仍能浏览、复制、移动和撤销。 |
| 02 架构 | 权责与失效 | 配置、授权、用户意图分开；不可逆写入只有原宿主执行。 |
| 03 调研 | 基线对照 | 复现坏配置阻断启动、同名误选、菜单误杀队列、方案缺少贡献诊断。 |
| 04 启动 | Store 打开前 | 已有库只读诊断先于迁移、标记中断与清理；不将未知版本当空库。 |
| 05 恢复 | 独立入口 | 取消不写原库；修复前复核原始状态并备份，失败不覆盖。 |
| 06 持久化 | 双 CAS | 两个前态均校验，实际变化才写，重复动作不增版本。 |
| 07 运行时 | 排队与撤权 | 菜单批次不误伤已排队命令；同包关闭再开仍拒绝旧请求。 |
| 08 批量身份 | 来源和种类 | 同名跨类型可分别选择；旧裸 ID 歧义必须拒绝。 |
| 09 管理页 | 勾选与确认 | 选中、全选、依赖、审阅影响一致；不可替换同名本地包。 |
| 10 工作台 | 方案可用性 | 未安装、停用、命令缺失、就绪有区别；保留原顺序。 |
| 11 预览 | 命令语境 | 不以扩展名给目录或链接授读取权；选中不触发执行。 |
| 12 原生验收 | 布局与选区 | 新布局经「更多」，旧布局常驻，准确选择 CSV，核对用户可见结果。 |
| 13 macOS | 内屏测试 | 仅测试构建显式指定显示器；不可用时报错，不能先显示在另一屏。 |
| 14 组件 | SDK 与宿主 | 真实包校验命令、预览、ZIP、行为、几何、模型和远程筛选。 |
| 15 兼容 | 旧方案和容量 | 老格式不重写，容量拒绝保留原有项，确认后遇到过期快照须重审。 |
| 16 平台 | Windows、Finder | 系统集成不承诺跨 profile 原子性，不用交叉编译替代桌面验收。 |
| 17 运维 | 离线回归 | 锁文件构建，临时 profile，检查报告 passed 字段；记录跳过项。 |
| 18 交付 | 追溯 | 每个改动有反例、修复和验收；仅提交本分支，未放行不合并发布。 |
| 19 文件菜单 | 命令快照 | 菜单只放方案排序的前三条命令。弹出不执行；选区、目录或授权改变，旧操作失效，不能把原位置交给其他命令。 |
| 20 Windows | 平台保护 | 不支持的界面测试在访问数据库前退出，插件玻璃材质不可用时走平台回退。 |

## 操作与回退

先用 Core 与 Runtime 的反例锁定状态语义，再接入工作台视图和原生场景。Store 的恢复逻辑另归 storage 子模块，避免在 AppServices 增加存储格式分支；插件行和批量计划共享选择类型。测试先观察原实现失败，再验证修复与取消、过期、重启。使用已有 cargo test --locked、scripts/check-docs.py 与原生窗口场景。旧确认失效时重新计划，禁止直接忽略 revision。保留原数据库备份；验证回退只用独立副本，不用旧二进制直接写已升级的 profile。

## 分支验收记录（2026-12-28）

| 原失效路径 | 处理与复验 |
| --- | --- |
| 菜单变更令排队命令失效 | `af74cd7` 保留两个前态检查，仅写变化域。生命周期测试同时验证菜单变更后仍执行、撤权再启用后旧请求仍被拒绝。 |
| 同名包跨域误选 | `17fd0c7` 按种类、来源、包 ID 计算可见范围与影响；更新已有同种包仍走单包审阅。原生管理页通过 7 项，包含取消、七类批量、第三方单选及宽窄布局。 |
| 菜单配置损坏导致首窗前退出 | `25f0a5e`、`df0766a`：在 v9 副本上取消后 revision 保持 1，确认后为 2，备份仍为 1 且包含损坏字段。修复后批量安装及新进程恢复共 5 项通过。多域或非插件错误不提供猜测性重置。 |
| 首次初始化中断也被当成配置损坏 | `58e28ae`：迁移后未写初始行、或只写了 revision 0 默认值，均可继续。两行现在同事务创建。启动、迁移与存储 29 项通过。 |
| 方案有包却无法执行命令 | `a24f6af` 区分缺包、停用、命令缺失与就绪，保留原 ID 和顺序，标明替代方。工作台 19 项通过。 |
| 名为 folder.csv 的目录也能看到插件入口 | `66c6b3b` 在展现和调用时复用文件授权前置条件。普通文件可用，链接、目录、丢失身份或不完整的批次不可用。无首选提供方时回到内置预览。 |
| 新布局找不到入口，旧布局第七次仍选中上一张图片 | `8c3a2dc` 按可见布局操作，关闭遮挡的任务面板，重绘后再点击。两种布局各通过 6 项，含 11 个包、BOM CSV 表头“名称”和数据“甲”“a,b”、错误图片后预览、双文件比较、停用撤权。 |
| 另一窗口停用再启用插件，旧点击仍可生成新请求 | `e44df7b`、`40ba0de` 校验界面、调用和执行时的授权版本。生命周期 23 项通过。另用两个 SQLite 连接和真实 Wasm 验证：旧命令报 `SourceChanged`，刷新后返回 `alpha.txt`、5 字节、1 项，未授予内容读取权。 |
| 弹出的菜单逐帧重建，停用首项后第二项补位 | `40ba0de` 固定每次弹出的命令和选区。GPUI TestWindow 复现首项从 provider-3 变为可执行的 provider-0；修复后旧项失效，只有新菜单才可执行 provider-0。插件视图、菜单和界面测试保护共 30 项通过。 |
| Windows 测试遇到损坏配置可能进入恢复窗口 | `094d170` 将测试拒绝前移。平台边界 4 项及材质策略 4 项通过。6 个包通过 Windows MSVC 交叉检查，含新菜单的 GPUI 测试配置通过跨目标 Clippy。 |
| 内屏休眠曾中断管理页重启验收 | 内屏恢复独立可用后，`ca7ab1d` 上的 `scripts/check_plugin_ui.py` 连续 9 个进程全部通过。新旧工具栏布局均验证菜单打开时不提交任务、点击后只生成一份选区报告。管理页重启、AI 授权、旧库修复与备份通过。第一阶段 20 条工作线收齐。 |

### 离线复跑

先准备锁文件所需的 Cargo 缓存、cargo-component、wasm32-wasip1 和 Python 3.11+（SQLite 3.37+）。在仓库根目录执行：

```sh
cargo test --locked --offline -j 4 -p aether-core --test plugin_startup --test plugin_storage --test plugin_platform_migration --test storage
cargo test --locked --offline -j 4 -p aether-core --test official_plugins --test plugin_identity --test workbench_profiles --test plugin_archive_storage --test menu_plugins --test theme_plugins --test language_plugins --test icon_plugins --test sidebar_plugins
cargo test --locked --offline -j 4 -p aether-plugin-runtime --lib --tests -- --test-threads=2
cargo test --locked --offline -j 4 -p aether-gpui --lib --features visual-test -- plugin contextmenu ui_test::
python3 -B -m unittest scripts/test_check_plugin_ui.py scripts/test_platform_boundaries.py scripts/test_build_plugins.py scripts/test_windows_build.py
python3 -B scripts/check_plugin_ui.py
```

最后一项仅适用于有可用、未镜像内屏的 macOS。它从 Cargo 本次输出复制测试版和 helper，在临时目录构建官方包，使用独立的 v1 损坏库、旧布局和新 profile。11 个进程检查取消、修复、备份、批量与重启、双布局、双窗口方案切换与重启、管理与重启、AI 授权。双布局均须通过文件右键打开、点击前无任务、点击后仅一份选区报告的检查。显示器不可用、隐藏标记或报告缺失均失败，不改用主屏。隐藏窗口只测 GPUI 应用内事件，不验证系统激活和输入法。

无可用内屏时，可单独验证文件菜单快照到真实 Wasm 的执行和撤权，不创建桌面窗口。以下命令使用 macOS 默认 Cargo 输出目录：

```sh
cargo build --locked --offline -j 4 -p aether-plugin-host
packages=$(mktemp -d)
CARGO_NET_OFFLINE=true AETHER_PLUGIN_OUTPUT="$packages" python3 -B scripts/build-plugins.py
AETHER_OFFICIAL_PLUGIN_DIR="$packages" AETHER_PLUGIN_HOST="$PWD/target/debug/aether-plugin-host" cargo test --locked --offline -j 4 -p aether-gpui --lib --features visual-test -- --ignored file_menu_runs_the_exact_official_command_after_a_registry_reload
```

### 还未放行的范围

- macOS：验证的是内屏隐藏窗口里的 Material 菜单。系统原生弹窗的真实点击和系统激活不在这轮范围内。
- Windows：全平台包 Clippy 仍有既有的 `crates/aether-platform-windows/src/volumes.rs:207` 测试模块顺序告警。9 项原生打包脚本用例需 Windows 和 PowerShell，在本机跳过。未实测 Windows 桌面及便携包。
- 真实 Wasm 宿主 6 组 19 项通过，使用本地样本，未访问线上服务。Finder 仅在临时目录验证安装和外来包处理。macOS 默认与测试版构建、相关包 Clippy 和格式检查通过。未安装 `cargo-llvm-cov`，尚无行覆盖率数据。

</spec-entry>

## 第二阶段：同一批插件，两个工作台

<spec-entry category="arch" keywords="workbench,commandOrder,preview,composition" date="2026-12-28" source="8c20440；1d2056a；e45c153；51fb666；064da9c；68ee40d；e2a4176；64f16a8；a732feb；crates/aether-gpui/src/ui_test/runner/plugin_official.rs:227">

**先检验旧版能读什么。** 旧方案可能把预览 ID 写进 `commandOrder`。复现了同一项被诊断为缺失命令，却在 CSV 工作台抢占首位。现在只对命令排序，原 ID 原位保留。旧读端拒绝向 v1 正文内联扩展，因此继续保留数据库版本 9 和原文格式，另用 `workbench_preferences` 按同一版本号、同一事务保存扩展。只改顺序仍导出 v1；有方案偏好时导出 v2，`preferences` 和 `profile` 同级。工作台测试覆盖两连接冲突、事务失败回滚、重启、旧版改写及导入导出。

| 工作线 | 用户得到的行为与验收依据 |
| --- | --- |
| ① 编辑与另存 | 使用中的方案可以上下移动命令。另存复制顺序和偏好，不切换。缺包、停用、旧 ID 保留原位，新命令补尾。 |
| ② 菜单与预览 | 右键按方案取适用且未隐藏的前 3 条，工作台仍能运行被隐藏的命令。按扩展名跟随全局、固定内置或指定提供方；缺提供方临时回内置，保留选择。切换不改全局授权或预览偏好。 |
| ③ 选区规则 | 包内可选 `assets/aether-selection.json` 描述数量和扩展名。选区所有文件都必须匹配；替代实现只能缩小范围。菜单和工作台使用同一已验证快照，发起请求与执行前再检查。旧包不猜规则，不改 WIT。 |
| ④ 独立替代 | 仓库外用公开 SDK 构建真实组件，验证共用处理函数的 `preview-data` 命令与 `data-table` 预览可独立替换和撤回，停用再启用或同包重装不复活旧请求和已撤回绑定。 |
| ⑤ 多窗口与重启 | 同一批 3 个包、同一份“月度汇总.csv”。“数据分析”优先 CSV 预览，“文件核验”优先校验且用内置预览。两个独立进程各开两扇内屏隐藏窗口，分别验证两个切换方向。过期保存返回冲突；已重绘的旧菜单在控件层禁用，点击不创建任务、不打开结果；重新右击后只执行一次选区报告。不能用“是否弹提示”代替任务断言。 |
| ⑥ macOS 回归 | 11 个隐藏内屏进程通过。新旧工具栏下，单个 TXT 不显示 CSV 预览、ZIP 目录或双文件比较命令。验证带 BOM 的 Excel CSV、双文件比较、坏图后继续预览、批量启停、备份恢复和管理页重启。Windows 按本轮范围暂缓，不计入结果。 |

**升级时还要检查组件本身。** 用历史版本与当前版本共用编译目录，曾在新版清单下打进旧 Wasm：普通 CSV 正常，带 BOM 的引号表头被拒绝。官方构建现在检查清单和 Cargo 包版本一致，按版本隔离 Cargo 中间文件，保持 CI 取件路径不变。用真实 `0.1.2 → 0.1.0 → 0.1.2` 构建回切，最后一个组件通过 `excel_utf8_bom_with_quoted_headers_crosses_the_component_boundary`。另用历史包从 `0.1.0` 手动升级到随附的 `0.1.2`，通过重新授权、保留可回退版本和 BOM CSV 结果检查。菜单和工作台的用户操作见[双方案指南](../../usage.md#同一批插件两套工作台开发分支)。

**本机证据。** 默认和 `visual-test` 构建、6 个相关包的 Clippy、格式检查通过。GPUI 插件相关测试 35 项通过，含真实官方包和 Host；工作台存储与导出 23 项、官方组件 7 项、外部替代 2 项通过。只验证隐藏窗口内的 GPUI 事件，不以此推断系统原生菜单、激活或输入法行为。

</spec-entry>

## 第三阶段：插件建议改名，宿主负责执行与撤销

<spec-entry category="arch" keywords="FilePlan,rename.propose,review,undo" date="2026-12-28" source="508180e；63d3d18；c34f279；5baa951；9f4d075；c490aa7">

**把建议与执行分开。** 规则、模型和改名插件共用宿主的文件计划与执行器。插件只获得临时标识和文件名。审阅、确认前的授权复核、文件操作、历史与撤销均不调用插件。撤权可以阻止尚未确认的建议，不能夺走用户对已完成操作的撤销权。

| 工作线 | 验收结果 |
| --- | --- |
| ① 计划抽离 | 原有智能整理 8 项界面回归通过，包含分类、连续编号、模拟模型、废纸篓独立确认与冲突历史。 |
| ② 候选与执行 | 只接受 1–500 个可改名的本地普通文件。拒绝越界来源、路径、重复或已存在的目标。开始前复核文件和父目录，逐项执行时禁止覆盖。中途冲突或取消保留成功步骤，可逐项撤销。 |
| ③ 公开接口 | 在仓库外用公开 SDK 构建[独立改名示例](../../plugins/rename.md)，CLI 校验为 `example.batch-rename 0.1.0 0.7.0`。样包不加入官方目录。 |
| ④ 工作台 | 三个文件产生两条建议，取消不写盘。重新审阅，排除一项，将另一项改为「封面.txt」，确认后核对名称和内容，另两项未改。 |
| ⑤ 授权与历史 | 审阅中撤权，确认时提示失效、禁用确认且不建宿主任务。预检冲突写失败历史，不生成可撤销效果。成功记录标明实际提供方，撤权后仍能恢复原名。 |
| ⑥ macOS | 真实 Host 组件用例、隐藏内屏 `plugin-rename` 场景 4 项和 5 张截图、Runtime 生命周期 25 项、官方组件 7 项通过。默认与测试版构建、6 个包的 Clippy 与格式检查通过。Windows 验收暂缓。 |

复验使用[同一份仓库外样包](../../plugins/rename.md#用同一份包复验)。隐藏窗口验证 GPUI 事件，不涵盖系统窗口激活和输入法。

</spec-entry>

## 第四阶段首项：按插件规则分组，宿主管理文件与选区

<spec-entry category="arch" keywords="plugins,file-view,projection,selection,dual-pane" date="2026-12-29" source="b36c1d4；1b0ade4；424ec93；332db6f">

**排序可以改变位置，不能改变操作对象。** [整理进度示例](../../usage.md#按整理进度分组开发分支)给出了第一种可安装的文件视图规则。包只说明如何分组，宿主负责读取目录、筛选、排序和渲染。列表、网格和分栏都从同一份可见条目序列解析选区，组标题不占文件序号。此处复用已有数据源，尚未开放第三方存储协议或替换整个渲染器。

| 验收问题 | 结果 |
| --- | --- |
| 集合中同一路径出现了新文件，旧勾选会交给它吗？ | 复现后修复。集合刷新时保留旧快照，按文件身份复核。后台统一读取本地、集合和远程快照，本地首次扫描仍分批交付。远程条目保留连接身份与原有能力。 |
| 分组时是否调用插件？ | 不调用。用公开 SDK 在仓库外构建 `example.batch-rename 0.1.1`，API 仍为 `0.7.0`。两个 Host 用例通过：缺少 helper 时仍能读取已校验的[分组规则](../../plugins/README.md#按名称前缀分组开发分支)；撤权后移除规则，全新服务拒绝已损坏的组件。改名、审阅和撤销仍单独验证。 |
| 跨组勾选会多选中间的文件吗？ | 按名称排序时，`beta.csv` 在 `alpha.txt` 和 `sorted-合同.txt` 之间。分组后，`sorted-合同.txt` 和 `alpha.txt` 之间只隔一个组标题。三种布局中按 `Shift` 跨组勾选都只选中这两项，缩回起点后只保留一项。 |
| 停用后会丢排序或干扰另一侧吗？ | 同一目录左侧按进度分组、组内按大小升序，右侧按名称。停用后左侧按 8、9、17 字节排序，仍勾选 9 字节的 `alpha.txt`，右侧不变，任务数为零。重新启用只恢复菜单项。 |
| 重新选择分组后，确认改名会作用于谁？ | 只把勾选的 `alpha.txt` 改成 `sorted-alpha.txt`，刷新后进入“已整理”。三个文件内容都与操作前一致。手动取消分组仍按大小排序。 |
| 大目录会为每个文件复制组名吗？ | 100,000 条模拟数据与未分组结果逐项比较，确认不重不漏、组内顺序和来源键一致，分配次数在未分组基线加 32 次的预算内。这里测的是内存投影，不是磁盘扫描或渲染耗时。 |

**macOS 回归。** 隐藏内屏的 `plugin-file-view` 通过 5 项并生成 7 张截图，普通目录树 `list-tree` 通过 10 项，`dual-pane` 通过 12 项。旧双栏场景把点行当作勾选，改为分别核对焦点和复选框，再验证跨栏复制、移动、标签恢复与分栏导航。默认与 `visual-test` 构建、6 个相关包的 Clippy、格式和 9 项 Python 脚本测试通过。Windows 桌面仍暂缓，未测试系统激活或输入法。

按[示例构建与复验步骤](../../plugins/rename.md#在仓库外构建并安装)准备同一个包并运行 Host 与隐藏窗口场景。以下离线检查无需启动桌面窗口：

```sh
cargo test --locked --offline -j 4 -p aether-gpui --lib --features visual-test -- state:: services::directory:: app::list_tree views::plugins:: ui_test::display
cargo test --locked --offline -j 4 -p aether-gpui --test categories --test ui_state --test projection_performance -- --nocapture
python3 -B -m unittest scripts/test_check_plugin_ui.py
```

</spec-entry>

## 第四阶段第二项：从插件结果浏览只读目录

<spec-entry category="arch" keywords="plugins,directory-source,snapshot,selection,performance" date="2026-12-29" source="933eb68；b6d3eb5；8ef4010；f217ceb；9a782c5；9eb60e1；4cd8ce7；00b901d；cda2551">

**验收目标：** 不解压 ZIP，在结果表中找到文件，进入原生文件区核对上下文，再返回同一行。[ZIP 目录预览 `0.1.2`](../../usage.md#不解压浏览-zip开发分支) 使用现有 API `0.1.0`。独立组件读取中央目录，宿主按[随包声明](../../plugins/README.md#从结果表提供只读目录开发分支)构建一次性快照。没有新的文件权限、持久路径或远端分页协议。

| 验收问题 | 结果 |
| --- | --- |
| 目录由谁提供？ | 只采用本次校验并实际执行的组件及处理函数的声明。后台建索引，交付前复核取消和授权。真实 Host 验证命令、预览、排队后撤权和源文件替换、删除。 |
| 同名、隐藏或异常条目怎么办？ | 快照与节点共同标识条目，按原表行号往返。同名文件分别保留，显式定位隐藏行不改全局偏好。歧义路径、无效字段或目录预算超限时保留有效表格，不生成部分目录。链接不跟随。 |
| 浏览是否改变本地文件？ | 快照不提供本地路径和写操作。列表、网格、分栏和双栏共享只读数据，双栏独立排序。替换原 ZIP 后仍能导航旧快照；回到本地标签时恢复原列。只读任务完成不触发本地目录刷新。 |
| 万条结果能否定位到末尾？ | 真实 ZIP 中一个隐式父目录下有 10,000 个中文文件名。经独立组件读取，按 `End` 显示末行，筛选并按 `Enter` 定位。辅助功能树确认 `记录-10000.txt` 的复选框已勾选，截图确认末行可见。回原表清空筛选后仍选中末行。 |
| 大目录排序开销怎样？ | 任务中心与工作台共享不可变结果表。对 10,000 个合成 `.txt` 条目，按大小排序的投影分配次数由 20,018 降至 19；按压缩后大小升序、降序各 19 次。回归预算为每次少于 100 次分配，测量不包含 ZIP 读取、建索引或界面渲染。 |

**macOS 验收。** 隐藏内屏 `plugin-directory` 通过 9 项，检查 8 张截图，含 900 × 600 窄窗口。任务面板 6 项、目录树 10 项、双栏 12 项、插件分组 5 项和 11 个官方包的 7 项交互回归通过。普通构建、`visual-test` 构建、6 个相关包的 Clippy、格式检查和 19 项 Python 测试通过。仅验证隐藏窗口内的直接事件派发，未验收系统激活、输入法或 Windows 桌面。

用[同一份 ZIP 插件包](../../plugins/README.md#从结果表提供只读目录开发分支)复验 Host 和界面。目录边界和分配预算可离线单独运行：

```sh
cargo test --locked --offline -j 4 -p aether-core --test directory_snapshot --test plugin_tasks
cargo test --locked --offline -j 4 -p aether-gpui --test projection_performance -- ten_thousand_snapshot_items_sort_without_allocating_per_entry --nocapture
python3 -B -m unittest scripts/test_check_plugin_ui.py scripts/test_build_plugins.py
```

</spec-entry>
