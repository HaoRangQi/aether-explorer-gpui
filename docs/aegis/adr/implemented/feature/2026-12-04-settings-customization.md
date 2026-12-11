# Agent Note: 统一配置内的终端历史与可定制快捷键

Status: implemented

<spec-entry category="arch" keywords="Settings,shortcutOverrides,terminalOptions,keymap,import-export,navigation,window-state,terminal-scripts" date="2026-12-10" source="crates/aether-core/src/settings/shortcuts.rs;crates/aether-core/src/settings/terminals.rs;crates/aether-gpui/src/views/shortcuts/bindings.rs;crates/aether-gpui/src/views/settings/shortcuts.rs;crates/aether-gpui/src/views/settings/search.rs:10;crates/aether-platform-macos/src/terminal/startup.rs:37;docs/aegis/plans/2026-12-09-feedback-usability.md">

## Problem

用户需要保留和删除自选终端，并在设置卡片中修改快捷键、恢复默认。若分别保存终端列表和 UI keymap，会使导入导出遗漏，也会让默认说明、冲突校验和实际键位逐渐不一致。离开设置后仍需回到同一位置，但分类、滚动和展开属于窗口浏览状态；若只放在当前页面挂载状态会丢失，写入偏好又会混入导出并干扰其他窗口。选择的文本脚本也可能只有 0600 权限，统一直接执行会失败；修复需要保留用户文件的内容和权限。

## Decision

`Settings` 是唯一偏好文档，持久化在 SQLite `settings.payload_json`，不新增第二份配置文件。公开导出继续是一个 `aether-gpui` JSON bundle，其中 `settings` 包含全部偏好；终端历史和自定义键位也经既有导入预览／确认进入同一文档。Keychain 密钥不导出，文件暂存区等业务数据仍按原合同保存，不混成偏好。

`terminalOptions` 默认 `null`，沿用本机已安装选项；首次选择或移除后固化完整数组，使显式移除的项不被下次发现重新加回。系统 Terminal 始终第一项、不可删除，系统 `.app` 路径别名也受保护；最多 32 项，支持已知终端和绝对 `.app` 路径。切换不丢历史，删除当前项回到 Terminal。名称与删除按钮为同一个圆角胶囊内的两个独立控件，避免嵌套按钮和误触联动。“选择其他应用…”始终是全宽 tonal 按钮。Terminal、iTerm、Otty 与自选应用使用平台解析的 App 路径和既有应用图标缓存，在选择项内显示 28dp 真实图标；不可用时保留名称与终端符号，不增加图标设置副本。

`settings/shortcuts.rs` 的 38 项命令目录唯一持有稳定 ID、action、作用域、默认键和中英文名称。`shortcutOverrides` 只保存覆盖，空对象表示全默认。核心验证统一解析修饰键顺序，检查未知命令、非法组合、重复和冲突；导航、取消、缩放及 macOS 保留组合不接受覆盖。原有 FilePane／Explorer 上下文继续生效，文本框保留自己的复制、剪切、选择和导航。新增 `Cmd+Z` 在 Explorer 上下文注册，处理时仍核对文件工作区焦点；路径编辑退出后的工作区可撤销文件，文本输入由控件自己的撤销优先处理。

应用 `views/shortcuts/bindings.rs` 在注册应用绑定前保存 toolkit 原始绑定。启动、重载和成功保存时，先从核心目录构建完整候选，构建成功后一次替换为 toolkit＋应用绑定，缓存已应用覆盖。删除原 `app.rs` 硬编码列表，避免旧默认键继续生效。

设置页以连续紧凑行展示键位，窗口宽度达到 1100dp 时两列，否则单列；默认行高 40dp、按键胶囊宽 112dp、高 32dp，正文保持 14dp。点击进入录制，Escape 取消，冲突显示行上方错误；单项或全部恢复只清除对应覆盖，不改其他偏好。帮助入口跳转设置卡片，旧 Help 弹窗及渲染分支已删除。

终端脚本在 `settings/scripts.rs` 中逐行编辑：添加空白行、独立启停、选文件和删除。`terminalScripts` 仍是唯一持久值，空行跳过，按勾选顺序合并为一次启动；简单行以分号和换行衔接，多行 shell 片段保留结构。旧 `customTerminalCommand` 先于 `terminalArgs`，再接已勾选且不待审阅的脚本，全部受 `terminalCommandsEnabled` 控制；两个旧字段继续按命令执行，新配置建议使用逐行脚本。全局禁用及导入 `pendingReview` 继续生效。异步文件选择核对原列表，列表变化时要求重选；删除或导入后输入实体跟随 Settings。选择文件可保存可选 `scriptPath`，手工改写清除此绑定；不限制后缀，当前目录的展示命令仍为经过转义的 `./脚本名`。

2026-12-10 修订 macOS 文件执行合同：`terminal/startup.rs` 唯一生成显示命令与实际执行命令。已有执行位的文件直接运行；无执行位的文本最多读取 8 KiB 首部，按 shebang 中的解释器和字面参数执行，支持 `/usr/bin/env` 与 `-S`；无 shebang 的文本使用 `/bin/zsh`，不按扩展名选择语言。路径和参数分别引用，首行不作为 shell 源码求值。二进制、缺失文件或无法读取首部的情况保留直接执行错误。用户文件不改写、不 `chmod`；保存并启用后打开终端即执行，内容与来源安全性由用户自行审查。

2026-12-04 追加反馈修订：日常配置终端入口直接执行，普通扩展仍遵循自己的 `confirmExecution`。平台 `terminal/startup.rs` 唯一组合命令，Otty 按所选 bundle 的 `io.appmakes.otty` 身份识别，通过同一安装的 `otty-cli window new --cwd --command --timeout 15000` 创建一个正常 shell。默认 IPC 3 秒在真实启动 3.75 秒时误报超时，因此延长等待；只对尚未运行的 code 3 启动应用后重试，不重试已派发但应答超时的请求。

其他已有终端通过临时 ZDOTDIR 启动交互 zsh，按正常顺序加载系统和用户启动文件，再在一次性 `precmd` 显示、记入历史并执行原命令。系统 rc 也在真实 ZDOTDIR 下读取，避免 Terminal 的会话／历史被写入临时目录。普通非零退出后保留变量、目录和输入能力；临时资源只归本次启动。终端错误保留结构化 code 到 UI，再按语言／导入语言包呈现，不把诊断英文直接展示为提示。

录制通过 GPUI `intercept_keystrokes` 在 action 分发之前拦截，订阅随 Explorer 生命周期释放，并按窗口 ID 隔离。原生回归证实普通 `capture_key_down` 位于快捷键 action 之后，录入 `⌘W` 会先关闭窗口；该拦截路径已替换，不能再退回 raw key listener。修饰键单独按下不保存，成功键位沿用 GPUI `unparse` 输出，核心在校验和绑定时规范化顺序。

## 操作指南

设置在原 0–6 分类之后追加只读分类 7，保留原编号及快捷键帮助入口。当前 15 个功能主题可独立或全部展开；快捷键清单读取 `SHORTCUTS` 和当前覆盖，避免自定义后显示过期默认值。内容与渲染归 `settings/guide`，展开实体保留在当前窗口的 `SettingsSearch.guide_expanded`，离开页面后仍存在，不保存至 Settings；复用当前主题、字号、本地化入口与设置滚动容器。

## 窗口内设置导航与原偏好保存链

2026-12-10 修订临时状态归属：分类由 `Explorer.settings_section` 保存；`SettingsSearch` 持有各分类 `content_scroll`、导航、搜索结果及保存配色的 ScrollHandle，以及分类子项、高级颜色、当前颜色、配色库、字体列表和指南的展开 Entity。只挂载当前分类，但离开设置或改选分类不释放这些状态；另一窗口从独立默认状态开始。它们不写入 Settings，不进入公开导出、工作台或重启恢复。原页面挂载期间的 keyed state 不再作为这些导航状态的唯一持有者。

分类子项默认收起，导航沿 `search_catalog::section_items` 从可见字段目录按组名去重，以首个可见入口的 target／reveal 跳转；具体字段仍通过精确搜索定位。材质、主题与独立媒体尺寸继续遵守原显示条件。展开请求消费后可正常手动收起，不保留持续强制展开状态。目录和跳转复用既有 owner，没有第二份设置索引。

“还原初始设置…”仅位于系统 → 权限与诊断页面底部的初始设置卡片，Files 的备份组只保留导入／导出；侧栏与 Files 的重复执行入口已删除。确认复用原 revision、草稿、活动任务检查与 Store CAS，保留文件、收藏、标签、历史、远程连接、工作台记录及代码 Registry。“恢复内置工作台”只切回默认组合，两个操作的范围分开说明。

列表／网格／分栏按原数值 owner 分组使用 MaterialSlider。密度从按钮组改为 4 档滑条，仍保存 `relaxed`、`normal`、`compact`、`ultra`，不迁移为数值偏好。拖动先修改本地草稿，松手经原 `set_setting` 和 Settings CAS 保存；其他入口的已保存变化继续同步到非拖动控件。9 个列表字段包含已有记录派生的“上次打开”，缺记录显示 `—`；设置列手柄与文件表头共用 `reorder_list_column`，工具栏拖柄复用同一 `move_to` 模型，分别写回 `listColumns` 和 `toolbarLayout`，保留列宽与工具栏显隐。2026-12-11 按拖动排序要求删除两处上下箭头及私有移动函数，原箭头场景改用真实拖动；Settings CAS、必需名称列、排序、宽度与显隐合同不变。

## Alternatives considered

- 独立终端历史文件或 keymap 文件：方便局部读写，但违背一个配置文档的导入导出要求，放弃。
- 在旧默认绑定上追加覆盖：改动少，却会保留旧快捷键；采用先构建、再完整替换，并恢复 toolkit 绑定。
- 在卡片的 raw key listener 中录制：位置局部直观，但 action 已先执行，不能阻止关窗／退出；采用窗口限定的前置 interceptor。
- 把删除“×”嵌到选择按钮里：视觉简单，但交互嵌套；采用父胶囊与两个并列按钮。
- 对 Otty 使用 `-e`：子命令退出会关闭会话，因此采用新窗口的交互命令接口；不向用户现有 pane 注入输入。
- 非交互 `zsh -f -c` 后再启动 shell：会丢失命令产生的未导出变量和目录上下文，改为同一交互 shell 内执行。
- 把分类滚动和展开留在页面 keyed state：设置页卸载后会丢位置；改为当前 Explorer 的 `SettingsSearch` 持有。把它们写入 Settings 也会让窗口相互干扰并污染导出，因此不采用。
- 对无执行位的脚本一律直接执行或自动 `chmod`：前者令 0600 文本失败，后者修改用户文件；采用 startup owner 按文本首部构造解释器调用，同时保留二进制和原可执行文件的执行合同。

## Consequences

本决定本身无需数据库迁移，缺少新字段的旧 profile 从 Settings 默认值补齐；同轮 AI 设置单独升级至 schema 4。公开 JSON 增加两个偏好键，原脚本数组合同保留，导入继续先验证。终端列表、冲突规则和默认键位在 core，视图持有录制、错误与窗口导航状态。快捷键全局注册的生命周期沿用应用，窗口录制不消费其他窗口事件。

行为和几何验收入口是 `settings-customization`／`settings-customization-reload`，覆盖终端切换／删除、录制冲突／取消、自定义键真正替换默认、文本复制、两种恢复、双列／单列、公开导出和独立进程重启。`terminal-scripts`／`terminal-scripts-reload` 验证实际命令文件执行、选择／取消、启停顺序、删除再编辑、重启和配置导出；详细结果见[反馈验收](../../../../evidence/ui-feedback.md)。AI 的事务记录、备份和回退由[独立决定](2026-12-04-ai-software-settings.md)维护。

本次导航修订的 `settings-position` 报告通过 6 个 marker：指南滚轮输入 −700 后经文件页返回保留位置，三个分类分别保留滚动，两种设置入口一致；组／字段展开请求可消费，高级颜色保留展开及偏移，二窗状态隔离，更多配色跨文件页和分类往返保留。场景同时断言导航不改变 Settings revision／values。独立 `settings-position-palettes` 报告通过对应更多配色 marker。源码入口为 `ui_test/runner/settings_position.rs`；本轮报告由发布 owner 归档，导航证据不替代 Dock 的无窗口恢复或 Windows 实机验收。macOS `terminal_startup_scripts.rs` 保留 0600、shebang／无 shebang、参数字面值、CRLF、二进制错误及命令顺序的真实进程回归。

## Baseline sync

本次选择 amend 既有决定，根 `DESIGN.md` 同步当前还原入口、15 组指南、9 列、滑条分组、窗口临时导航与终端执行合同；双语 README 和插件指南已先行同步用户入口，发布状态与平台验收由相应证据维护。原设置的 revision／验证／保存 owner 保持不变，导入、还原、默认终端和上下文文本快捷键继续保留。临时导航与密度表示未新增持久字段，仍复用原导航 owner 和终端执行器。

</spec-entry>
