<spec-entry category="debug" keywords="terminal,script,shebang,permission" date="2026-12-09" source="crates/aether-platform-macos/src/terminal/startup.rs;用户2026-12-09终端permission denied截图">

# 选入终端脚本的非执行文件权限修复

Goal：选择普通文本脚本后，终端能执行脚本；不要求用户设置执行位，不修改文件内容或权限。

Architecture：Settings 的可选 `scriptPath` 保持唯一文件意图。macOS `terminal/startup.rs` 继续拥有启动命令组合，并在执行时区分文件调用与手写 shell 文本。UI 只保存和显示经过转义的文件路径；Windows PowerShell 合同保持。

Tech Stack：Rust、macOS、zsh、已有 `tempfile` 测试工具。

Baseline/Authority Refs：`2026-12-04-settings-customization.md` 中的终端脚本合同、`2026-12-04-terminal-interactive.md`、用户最新权限错误反馈和 root 的执行授权。最新反馈替代旧的“无论权限均直接执行文件”语义。

Compatibility Boundary：已可执行文件仍直接调用；手写命令原样执行；扩展名不决定解释器；当前目录内的文件仍以 `./文件名` 表达。未启用、待审阅、空白行和全局开关继续生效。无 shebang 的文本文件使用 `/bin/zsh`；非执行二进制、缺失或不可读文件继续交由终端报告错误。shebang 的解释器与参数均按字面参数转义，脚本内容不能成为启动 shell 源码。

Verification：`cargo +1.99.1 test -p aether-platform-macos --locked --offline --test terminal_startup_scripts` 先 RED 后 GREEN；随后运行 macOS terminal 单测、核心 settings_customization 与 Windows terminal_commands 定向回归。root 运行实际 GPUI `terminal-scripts` 场景及最终打包检查。

Plan Pressure Test：执行 owner 是现有平台 startup 模块；无新持久字段、公开 API 或解释器注册表。测试运行临时脚本，不运行用户脚本；只给测试夹具设置权限。Repair Track 是文件意图在启动阶段按权限／shebang 正确生成调用；Retirement Track 是退出非执行文本脚本的无条件直接调用，保留其余直接路径合同。

Plan-Time Complexity Check：`startup.rs` 原 157 行，职责集中；私有文件调用 helper 放在该 owner 内，真实进程测试放入独立 integration 文件，避免扩大 UI 或 shared core。

执行步骤：

1. 临时 0600 中文／空格／引号路径复现直接执行返回 126 与 `permission denied`；新增使用真实 `startup_commands` 的进程测试并记录 RED。
2. 读取非执行文件的有限前缀；已有执行位不改写，文本 shebang 按 macOS 的空白分词规则保留解释器参数，缺省文本用 `/bin/zsh`。路径与解释器参数分别转义。
3. 覆盖 shebang 的 `env bash`、`env -S`、多参数、字面引号／`$()`；覆盖无 shebang、不限后缀、执行位不变、可执行原语义、二进制与手写命令。
4. 把专属 GPUI 场景中的选入脚本夹具改为 0600，交 root 检查实际选择和执行链；核对定向回归与 fmt，不构建／重启主应用或提交。

风险与集成：有限前缀只用于判断文本与读取 shebang，解释器不存在时仍由终端输出错误。root 按最终实现同步既有 ADR／DESIGN 的旧描述，完成真实 Window 与发布。此次不改 Windows 执行策略，也不增加按后缀猜 Python／Node 的行为。

</spec-entry>
