# Agent Note: 打开自选终端目录后恢复最小化窗口

Status: implemented

## Problem

Otty 1.6.5 已运行且缩入 Dock 时，`open -a /Applications/Otty.app -- directory` 成功创建目标目录标签并激活应用，却没有恢复窗口。实测同一进程 PID72370、窗口37886 在该调用后仍 `onscreen=false`。随后单独 `open -a /Applications/Otty.app`，原窗口恢复为 `onscreen=true`，标签数量保持10。根因是文件打开事件与应用 reopen 事件的职责不同，进程激活并不等于窗口恢复。

## Decision

`terminal/extension.rs` 的自选应用派发先复用 `workspace::open_with` 打开目录，再对同一应用路径发送无文档的 reopen 请求。目录成功打开后才请求恢复，两个调用均等待系统服务返回并传播错误。路径继续作为独立参数，不成为 shell 或 AppleScript 源码。不对 Otty 名称特判，不启动第二实例，不读取或修改其它应用窗口，不改变普通 Open With 的行为。终端配置、工作目录选择和确认机制保持。

## Alternatives considered

- 仅使用现有目录打开事件：保留单次调用，但实际复现证明只激活进程，窗口仍在 Dock。
- AppleScript / Accessibility 直接取消最小化：可以精确操纵窗口，但增加跨应用授权与通用脚本兼容要求；应用自身的 reopen 已能完成本案，故不用。
- 调用 Otty 专用 CLI：原生 IPC 可用，但只覆盖这一款自选应用，增加独立适配 owner，故不用。
- 强制启动新实例：可显示新窗口，但改变原有终端会话语义，故不用。

## Consequences

终端派发多一次短生命周期系统 `open` 调用，无重试、延迟、轮询、配置项或数据库迁移。原先仅打开目录的终端派发路径被替换；普通文件的 `workspace::open_with` 保留其原职责。恢复由目标应用处理，因此应用必须正常实现标准 reopen 行为；Otty 的原窗口已实测可恢复。

独立原生 fixture 在自己的进程里创建并最小化窗口；真实 `prepare_extension/execute_confirmed` 路径旧版记录目标目录到达但窗口仍最小化（RED）。修复后连续两次最小化→打开目录→恢复、可见、激活全部通过（GREEN），包含中文、引号和 `$()` 的目录。运行：`cargo test -p aether-platform-macos --locked --test terminal_reopen -- --ignored --nocapture`。测试不要求 Accessibility / Automation，不修改用户终端会话。

同日原生选择框崩溃由[异步面板修复](2026-11-29-native-picker-reentrancy.md)独立处理，两个问题链路不同。既有 notes 中无其它终端恢复决定；不新增第二个持久化或应用激活状态 owner。
