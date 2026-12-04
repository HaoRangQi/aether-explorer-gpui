# Agent Note: 统一配置内的终端历史与可定制快捷键

Status: implemented

<spec-entry category="arch" keywords="Settings,shortcutOverrides,terminalOptions,keymap,import-export" date="2026-12-04" source="crates/aether-core/src/settings/shortcuts.rs:20;crates/aether-core/src/settings/terminals.rs:25;crates/aether-gpui/src/views/shortcuts/bindings.rs:29;crates/aether-gpui/src/views/settings/shortcuts.rs:6">

## Problem

用户需要保留和删除自选终端，并在设置卡片中修改快捷键、恢复默认。若分别保存终端列表和 UI keymap，会使导入导出遗漏，也会让默认说明、冲突校验和实际键位逐渐不一致。

## Decision

`Settings` 是唯一偏好文档，持久化在 SQLite `settings.payload_json`，不新增第二份配置文件。公开导出继续是一个 `aether-gpui` JSON bundle，其中 `settings` 包含全部偏好；终端历史和自定义键位也经既有导入预览／确认进入同一文档。Keychain 密钥不导出，文件暂存区等业务数据仍按原合同保存，不混成偏好。

`terminalOptions` 默认 `null`，沿用本机已安装选项；首次选择或移除后固化完整数组，使显式移除的项不被下次发现重新加回。系统 Terminal 始终第一项、不可删除，系统 `.app` 路径别名也受保护；最多 32 项，支持已知终端和绝对 `.app` 路径。切换不丢历史，删除当前项回到 Terminal。名称与删除按钮为同一个圆角胶囊内的两个独立控件，避免嵌套按钮和误触联动。“选择其他应用…”始终是全宽 tonal 按钮。

`settings/shortcuts.rs` 的 38 项命令目录唯一持有稳定 ID、action、作用域、默认键和中英文名称。`shortcutOverrides` 只保存覆盖，空对象表示全默认。核心验证统一解析修饰键顺序，检查未知命令、非法组合、重复和冲突；导航、取消、缩放及 macOS 保留组合不接受覆盖。原有 FilePane／Explorer 上下文继续生效，文本框保留自己的复制、剪切、选择和导航。新增 `Cmd+Z` 在 Explorer 上下文注册，处理时仍核对文件工作区焦点；路径编辑退出后的工作区可撤销文件，文本输入由控件自己的撤销优先处理。

应用 `views/shortcuts/bindings.rs` 在注册应用绑定前保存 toolkit 原始绑定。启动、重载和成功保存时，先从核心目录构建完整候选，构建成功后一次替换为 toolkit＋应用绑定，缓存已应用覆盖。删除原 `app.rs` 硬编码列表，避免旧默认键继续生效。

设置页以连续紧凑行展示键位，窗口宽度达到 1100dp 时两列，否则单列；默认行高 40dp、按键胶囊宽 112dp、高 32dp，正文保持 14dp。点击进入录制，Escape 取消，冲突显示行上方错误；单项或全部恢复只清除对应覆盖，不改其他偏好。帮助入口跳转设置卡片，旧 Help 弹窗及渲染分支已删除。

终端脚本在 `settings/scripts.rs` 中逐行编辑：添加空白行、独立启停、选文件和删除。`terminalScripts` 仍是唯一持久值，空行跳过，按勾选顺序合并为一次启动；简单行以分号和换行衔接，多行 shell 片段保留结构。全局禁用及导入 `pendingReview` 继续生效。异步文件选择核对原列表，列表变化时要求重选；删除或导入后输入实体跟随 Settings。选择文件可保存可选 `scriptPath`，手工改写清除此绑定；不限制后缀、不检查执行权限、不猜解释器，在当前目录生成经过转义的 `./脚本名`。终端负责执行错误。

2026-12-04 追加反馈修订：日常配置终端入口直接执行，普通扩展仍遵循自己的 `confirmExecution`。平台 `terminal/startup.rs` 唯一组合命令，Otty 按所选 bundle 的 `io.appmakes.otty` 身份识别，通过同一安装的 `otty-cli window new --cwd --command --timeout 15000` 创建一个正常 shell。默认 IPC 3 秒在真实启动 3.75 秒时误报超时，因此延长等待；只对尚未运行的 code 3 启动应用后重试，不重试已派发但应答超时的请求。

其他已有终端通过临时 ZDOTDIR 启动交互 zsh，按正常顺序加载系统和用户启动文件，再在一次性 `precmd` 显示、记入历史并执行原命令。系统 rc 也在真实 ZDOTDIR 下读取，避免 Terminal 的会话／历史被写入临时目录。普通非零退出后保留变量、目录和输入能力；临时资源只归本次启动。终端错误保留结构化 code 到 UI，再按语言／导入语言包呈现，不把诊断英文直接展示为提示。

录制通过 GPUI `intercept_keystrokes` 在 action 分发之前拦截，订阅随 Explorer 生命周期释放，并按窗口 ID 隔离。原生回归证实普通 `capture_key_down` 位于快捷键 action 之后，录入 `⌘W` 会先关闭窗口；该拦截路径已替换，不能再退回 raw key listener。修饰键单独按下不保存，成功键位沿用 GPUI `unparse` 输出，核心在校验和绑定时规范化顺序。

## 操作指南

2026-12-04 追加操作指南：设置在原 0–6 分类之后追加只读分类 7，保留原编号及快捷键帮助入口。14 个功能主题可独立或全部展开；快捷键清单读取 `SHORTCUTS` 和当前覆盖，避免自定义后显示过期默认值。内容与渲染归 `settings/guide`，展开状态归当前窗口 keyed state，不保存至 Settings；复用当前主题、字号、中英文与设置滚动容器。

## Alternatives considered

- 独立终端历史文件或 keymap 文件：方便局部读写，但违背一个配置文档的导入导出要求，放弃。
- 在旧默认绑定上追加覆盖：改动少，却会保留旧快捷键；采用先构建、再完整替换，并恢复 toolkit 绑定。
- 在卡片的 raw key listener 中录制：位置局部直观，但 action 已先执行，不能阻止关窗／退出；采用窗口限定的前置 interceptor。
- 把删除“×”嵌到选择按钮里：视觉简单，但交互嵌套；采用父胶囊与两个并列按钮。
- 对 Otty 使用 `-e`：子命令退出会关闭会话，因此采用新窗口的交互命令接口；不向用户现有 pane 注入输入。
- 非交互 `zsh -f -c` 后再启动 shell：会丢失命令产生的未导出变量和目录上下文，改为同一交互 shell 内执行。

## Consequences

本决定本身无需数据库迁移，缺少新字段的旧 profile 从 Settings 默认值补齐；同轮 AI 设置单独升级至 schema 4。公开 JSON 增加两个偏好键，原脚本数组合同保留，导入继续先验证。终端列表、冲突规则和默认键位在 core，视图只持录制和错误状态。快捷键全局注册的生命周期沿用应用，窗口录制不消费其他窗口事件。

行为和几何验收入口是 `settings-customization`／`settings-customization-reload`，覆盖终端切换／删除、录制冲突／取消、自定义键真正替换默认、文本复制、两种恢复、双列／单列、公开导出和独立进程重启。`terminal-scripts`／`terminal-scripts-reload` 验证实际命令文件执行、选择／取消、启停顺序、删除再编辑、重启和配置导出；详细结果见[反馈验收](../../../../evidence/ui-feedback.md)。AI 的事务记录、备份和回退由[独立决定](2026-12-04-ai-software-settings.md)维护。

## Baseline sync

根 `DESIGN.md`、双语 README 和 `docs/STATUS.md` 同步当前入口、配置来源和导出边界。原设置的 revision／验证／保存 owner 保持不变，导入、重置、默认终端和上下文文本快捷键继续保留。

</spec-entry>
