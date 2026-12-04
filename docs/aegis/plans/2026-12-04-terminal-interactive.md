<spec-entry category="debug" keywords="terminal,Otty,interactive,startup,i18n" date="2026-12-04" source="crates/aether-platform-macos/src/terminal/extension.rs;crates/aether-gpui/src/views/file_actions.rs;用户2026-12-04四图反馈">

# 终端启动命令与交互会话修复

Goal：选中的 Otty 可以直接打开目标目录并执行已启用启动行；显示用户命令或所选脚本路径，执行后保留交互提示符；中文界面显示本地化错误。

Architecture：Settings 继续保存唯一配置，GPUI 只负责选择和派发；macOS terminal 模块识别受支持的应用并拥有新会话。Otty 使用已安装 CLI 的 `window new --cwd --command`，其命令由正常 shell 输入执行。其他已支持终端使用加载用户启动文件的交互 zsh 引导，不再运行结束即退出的 `zsh -f -c`。只创建新的会话，不向用户既有 pane 发送输入。

Tech Stack：Rust、GPUI、macOS、zsh、Otty 1.6.5 CLI。

Baseline/Authority Refs：`DESIGN.md`、设置定制 implemented ADR、用户四图和 Otty 追加反馈。基线 `c32925b`，工作树干净。最新要求替代配置终端入口的每次确认；普通扩展动作的 confirm 配置与导入审阅保持。

Compatibility Boundary：既有脚本文本和命令顺序保留。选文件行可携带脚本路径，用执行目录生成相对路径；手动编辑清除路径绑定。按用户追加要求，文件选择不限后缀，不猜解释器、不检查执行权限，直接交给终端。配置不修改用户脚本的权限或内容，不改数据库版本。自选普通应用仍可打开目录，缺少命令接口时提供本地化说明。

Verification：平台目标回归、GPUI 原生 terminal-scripts、PTY 中执行后再输入第二条命令、成功和失败后的 shell 状态、Otty 实际新窗口及命令/提示符画面、中文/英文/导入语言包错误、默认构建/Clippy/fmt/docs，最后 build 16 同 profile 启动并提交推送。

根因：任意绝对 `.app` 路径被归入不支持脚本的 Application；平台用临时 `.command` 的非交互子 shell 执行，命令隐藏且结束退出；配置终端强制 confirm；AppError 过早转成英文字符串。修复边界是 terminal 派发与启动生命周期、配置终端调用和 i18n 呈现，不能只翻译报错或在临时脚本末尾盲目等待。

Plan Pressure Test：terminal 是执行 owner，UI 不再保存另一套命令逻辑。Otty 新窗口原生命令已实测返回提示符；其现有 pane 输入 IPC 被用户禁用，测试不会修改该配置或绕过限制。PTY 验证连续输入，Otty 使用只读 capture 验证新窗口。较长 extension.rs 中的脚本资源生成移到独立 interactive 模块，保留唯一实现。

实施步骤：

1. 在已有测试支持入口捕获生成的终端启动文件，补 PTY 回归，先证实命令隐藏/会话退出；补 Otty 绝对路径和文件 URL 识别 RED。原生 terminal-scripts 改为点击后无确认且输出已产生，旧代码应失败。
2. 实现 Otty CLI 派发及已知终端应用路径归一；交互启动资源恢复原 ZDOTDIR、加载用户配置，显示并执行启动内容，成功或普通非零退出均保留 shell，资源仅清理本次创建的目录。
3. 配置入口取消每次确认；选脚本保存路径绑定并在目标目录内显示 `./文件名`；错误使用稳定 code 在 UI 本地化，避免匹配英文字符串。补禁用、导入审阅、中文/英文和引用路径回归。
4. 运行相关平台/核心/GPUI 测试和原生 terminal-scripts，查看实际 Otty 与系统 Terminal 的新窗口；复核命令/脚本显示、工作目录、连续输入与失败后可用。
5. 更新 README、DESIGN、ADR 与有效证据；构建默认 features 的 build 16，保留 build 15 和当前用户 profile；中文提交并 push 当前设计分支后读回远程 HEAD。

TDD Route：strict。ArchitectureReviewRequired：yes。Repair Track：新会话的真实 shell 生命周期和结构化错误呈现。Retirement Track：删除非交互临时脚本实现和配置入口强制确认，不删除扩展的显式确认或导入审阅。变更结果归 canonical work_state。

追加 UI 范围：AI 标题 18px、文本域默认 3 行并可拖动 3–12 行；空白右键保留选区；文件粘贴动态灰态；全部 8 列支持排序；取消使用 tonal 胶囊；新建与压缩提供默认名并直接提交；移到废纸篓直接执行并复用任务历史。MacTrash 既有能力不提供已验证恢复标识，应用内不伪造撤销，恢复仍通过 Finder。Finder Services 动态复用仅研究，未实施。

最后截图追加：预览侧栏与显示隐藏文件按钮开启时使用与 List 相同的 Tonal 选中胶囊，关闭恢复 Standard；状态仍由既有窗口／Settings 持有，不另建状态。原生开关、侧栏关闭、真实隐藏文件显隐及浅深宽窄截图验证，纳入同一 build 16。

追加收尾范围（用户 15:05–15:08 截图）：默认启动进入“首页”；彻底修复复制冲突及同类底层错误漏出英文；Ollama 在提供商类型和配置列表固定首位，新增时默认选中。build 16 已启动，追加修复交付为下一开发包，沿用原分支提交推送。

已确认启动代码读取唯一 `defaultHomePath`，默认值本就是 `aether://home`；当前真实 profile 为 `aether://favorites`，无需增加另一份启动状态或强行覆盖自定义目录。通过 Store 保存用户此次指定的首页，重启验证，其他字段保持最新值。

错误根因与修复边界：后台 `Explorer::job` 的 `Result<T, String>` 提前丢失 `AppError.kind/code/location`，多个同步操作及历史详情也直接呈现诊断。增加 i18n 内的错误载体，在后台保留结构、前台按当前语言转换；既有字符串提示仍作为 UI 文案处理，IO／JSON／运行时诊断转为可操作提示。只保留日志中的技术诊断，文件名、模型输出、路径和连接名称不翻译。删除各消费点的裸错误字符串呈现。命令终端既有专用映射继续归同一 i18n owner。

实施顺序：
1. 新增原生 localization 场景，在真实同名复制处断言中文、英文与无文件副作用；provider-priority 场景先验证新增默认 Ollama，观察原实现失败。
2. 在 `i18n/errors.rs` 增加结构化错误与 kind/code 映射，`app.rs::job` 只在前台完成转换。迁移 `app/`、`views/` 的错误生产／消费点以及历史、任务、加载失败和导入校验提示。为目标同名冲突增加稳定 code；补所有 kind、导入语言包、后台语言与原始路径保持测试。复用相邻的终端错误映射和 Settings 校验模式。
3. `AiService::providers` 稳定优先排列 Ollama；对话框类型固定 Ollama、OpenAI、Claude，新增重置到 Ollama，编辑保持原类型；保持 AI 请求的显式提供商选择合同。原生检查类型顺序、选择／重开／编辑与列表顺序。
4. 使用既定 CARGO 环境执行 `cargo +1.99.1 test -p aether-gpui --lib --locked --offline`、相关 core 测试、visual-test 构建和新增原生场景，复验标准文件操作、AI 设置、终端及已有追加 UI。检查浅深真实画面，运行 Clippy／fmt／docs，默认构建并沿最新 profile 打包。

TDD Route 继续 strict；不启动子代理。复杂度边界：`app.rs` 只调整既有 job 的错误载体与提供商初值，不塞入映射表；错误语言规则归 i18n，provider 的优先级归既有 AI 配置读取 owner。无需 schema 变更；新包保留 build 16 回退。架构对齐与 ADR 更新纳入最终验收。

模型接入追加：新增表单默认 Ollama，协议按钮和读取后的提供商列表均固定 Ollama 优先；第三方服务提供 Magpie 推荐入口，复用 OpenAI 兼容协议。按 Magpie 当前官方 integrating.md 和本机 `/api/hello` 实测，读取 `~/.config/magpie/settings.json` 的端口覆盖（缺省 3425），探测 `name=magpie`；不读取私钥。回环地址使用非秘密应用标签，非回环地址必须由用户输入凭据。模型通过现有请求链刷新，新增草稿不提前落库，编辑沿用凭据前核对服务身份。使用现有 ExposedDropdown + MaterialMenu 的搜索行实现可搜索单选，覆盖加载、错误、空态、重新刷新、编辑和请求过期。模型请求使用本地 HTTP fixture，最终只读取本机网关模型列表，不调用收费推理。

追加文件操作合同：普通复制／移动（含粘贴、拖放与复制副本）预检成功后直接提交任务；同名冲突才显示处理选择，替换、同时保留、跳过点击即执行，取消不提交；Enter 不替用户选择冲突策略。每次新粘贴重新检查，不沿用旧替换策略；同目录复制禁用替换自身。“复制到／移动到”仍保留其目标选择提交入口。Cmd+Z 归 Explorer 上下文，并由文件快捷键焦点检查保护，查询 Store 最近可撤销的原生记录，复用现有身份／revision 校验与 undo_session；文本输入保留文字撤销，MacTrash 和已覆盖文件不伪装为可恢复。验收实际复制、冲突四选项、同目录、移动撤销与文字焦点，更新既有跨窗／双栏场景。

追加等待动画合同：AI 使用一个从左端增长的波浪，8 秒从可见起始波形增长到满宽后循环；未知进度仍使用 indeterminate 辅助功能语义，Reduce Motion 静态显示。原生采样起点、中段、末端和下一轮；共享 LinearProgress 的原有调用不变。

最终截图纠正（16:32）：保留勾选与菜单类型必须独立。空白处始终显示新建、粘贴、选择、当前目录打开、刷新及隐藏文件等空白菜单；已勾选文件不变，取消选择按真实选区启用。文件行／网格卡片右键才展示文件操作菜单。根因为 `menu_groups` 使用选区有无代替点击目标；在既有 PointerState 捕获右键落点，Material 与原生菜单共享明确目标；目录动作使用当前目录，不借用勾选目录。原菜单与快捷键的选区行为保留。TDD strict：先在既有 ui-followups 用真实勾选与菜单查询复现，再验证两类菜单与动作结果；对 theme-menus 的旧清空选区断言原位更新。首页名称与路径增加到 32dp 间距，驱动器胶囊改为轻淡主题底色，用现有 Home 浅深宽窄几何及截图验收；这两处视觉变化使用 light 路线。交付包升级 build 18，保留当前 build 17 回退。

架构边界：菜单目标由输入事件产生，选区仍归 Pane；操作的显式目标传入既有 file_actions，不建立另一份动作目录或改动普通调用的既有合同。`file_actions.rs` 现为 773 行，若新增包装跨过 800 行，优先将已成块的配置终端动作迁入同 owner 子模块，避免扩张共享入口。

追加记录与设备修复：AI 记录列表使用不可压缩条目、16dp 分组间距和内边距，标题／状态、时间版本、字段前后值、操作区分别成组；仅当前内容入口为 Tonal，并同步 aria_selected。撤回／导出继续使用原 Store 合同。外置入口使用 Page::ExternalVolumes 并复用 Storage 渲染及异步刷新；平台 VolumeInfo 持有系统属性分类，排除 root、内置、网络、不可浏览及快照挂载，不把可弹出等同外置。磁盘映像通过 DiskArbitration 的设备协议排除；未知元数据不推测为外置。使用 NSURL 资源及 DiskArbitration 原生元数据，不按 Recovery 等名称过滤。原存储空间页保留总览。受影响调用同步，真实弹盘不用于验证。

TDD strict：原生 RED 捕获记录入口选中缺失及外置入口仍为普通文件页；平台分类单测涵盖外置 SSD/U 盘、内置、网络、映像、快照和未知属性。原生覆盖空态、刷新、模拟外置卷打开、三入口选中、多记录浅深宽窄分组及撤回导出。菜单续作失败源于同一路径导航恢复选择，夹具明确清空后再点击复选框；生产保留选择合同不改。ArchitectureReviewRequired: yes；平台拥有分类，UI 只过滤呈现；不增加存储 schema，退出旧 /Volumes 直开入口。

</spec-entry>
