# 菜单与键盘操作修复

2026-11-28（Asia/Shanghai）。实现 owner：`menus_keyboard`。本记录区分纯规则实测与尚待 root 统一进行的构建、原生窗口验收。

## 已接入的行为

- `views/file_actions.rs` 保持唯一能力目录和 `run_file_action` 分发。打开、新标签页、新窗口、打开方式、重命名、复制/剪切/粘贴、制作副本、压缩/解压、终端、简介、名称/路径复制、收藏切换、标签、Quick Look、Finder、Trash、AI 助手与历史均有真实入口。
- 新 `views/contextmenu.rs` 将同一目录投影为 Material 和系统菜单；文件右键、空白右键及工具栏更多菜单各有合适的分组。Material 复用既有 `MenuDensity::Dense`、分组、滚动和焦点机制；宽 256、最高 640 design px。Trash 使用 root 新增的 `destructive` API。
- 文件夹的新标签页/窗口打开文件夹自身；普通文件打开包含它的目录，与旧版 `useExplorerCreateEntries::resolveOpenTarget` 一致。远程位置保留 connection，读目录路径不转成本地写入目标。
- 七色标签行消费 sidebar owner 的 canonical `TAG_COLORS`（`tag-red/orange/yellow/green/blue/purple/gray`）、`selected_tag_checked`、`tags_updating` 和 `toggle_selected_tag`。色点为七个实际 Material toggle button；选中画勾，写入中禁点。系统菜单用真实子菜单接相同 helper。标签切换保留其它颜色及任意自定义标签，由 sidebar owner 的 Store 逻辑完成。
- 收藏项真实切换全部选择：全都已收藏时移除，否则全部加入。后台读取 Store，不在菜单渲染中同步查询数据库。
- `copy`、`move_item`、`rename`、`trash` 各按能力独立 gate，远程本地写操作禁用；写入继续走既有 prepare/review/recorded execution。扩展动作保留 enabled/pending-review 和 prepare/confirm 链。
- `Dialog::Tag` 成功及备份导入成功后刷新 sidebar 标签，Tag 对话框打开后焦点落到标签输入框。更多菜单每次打开刷新标签快照，`more-actions` probe 保留。

## 键盘

新 `views/shortcuts.rs` 注册 `⌘T`（新标签页）、`⌘↓`（打开）、Delete（Trash）、`⌘D`（制作副本）、`⌘⇧C`（复制路径）、F5（刷新）。现有 `⌘N` 也固定走新标签页动作，`⌘⇧N` 继续新窗口；原有 Enter、Space、F2、`⌘⌫`、`⌘C/X/V/A`、`⌘L/F`、`⌘,` 等保留。

- 文件命令只在 Files 页、无 modal、文件列表或工作区自身聚焦时运行。文本框的复制/剪切/粘贴、选择、删除及方向键由 Input 自身处理；未通过文件焦点 gate 的剪贴板动作传播。
- 新 `handle_file_key_down` 继续复用真实 `Selection::click`、typeahead、scroll 和 preview 链；修复清空选择后首次 Down/Right 跳过第一项；增加 Home/End，并保留 grid 列步长及 Shift 范围伸缩。
- `request_close_tab` 在最后标签页有任务、settings_saving 或 settings_dirty 时进入既有 QuitConfirm；modal 打开时先走 close_dialog；关闭多标签页会激活剩余标签并刷新当前 query/目录，不只删数组。
- 保留 root 的 `begin_path_edit` 调用和 Escape 路径编辑分支。`request_quit` 同时考虑 settings_dirty。

## 已实际运行的验证

RED：先用旧行为运行 `shortcut_rules.rs`，4 项测试全部失败：输入聚焦文件命令误入、最后标签页未遵守任务 gate、首次 Down 跳项、Home/End 边界缺失。

GREEN（退出 0）：

```sh
rustc --edition=2024 --test crates/aether-gpui/src/views/shortcut_rules.rs -o /tmp/aether-shortcut-rules-tests
/tmp/aether-shortcut-rules-tests
# 7 passed; 0 failed

rustc --edition=2024 --test crates/aether-gpui/src/state/interaction.rs -o /tmp/aether-existing-interaction-tests
/tmp/aether-existing-interaction-tests
# 3 passed; 0 failed
```

7 项含真实 `state/selection.rs` 的选择回归与 Shift 范围伸缩消费者测试，生产 handler 直接消费这些导航和焦点规则。旧 interaction 的拖拽修饰键、grid 边界、typeahead 回归也通过。

已用 `rustfmt --edition 2024 --config skip_children=true` 解析并格式化本人新/改主要源码。一次早期对 `views/mod.rs` 未设置 skip_children 的调用可能递归重排了其它 views 的格式；已即时通知 root，没有回滚共享区。

## Root 的统一构建与原生验收

本 owner 按分工没有运行 cargo、CUA 或关闭预览。root 需要把统一编译结果、原生截图或 runner 证据追加到这里/总证据后，才能称原生体验验收完成。

接线核对：

- app 的 `register_keymap` 末尾调用 `views::shortcuts::register(cx)`；`show_dialog` 按 Rename/Trash/Compress 各自能力 gate（root 已接）。
- file-pane 使用 `build_context_menu`、`handle_file_key_down`（files owner 已接）；空白右键在 capture 阶段仅当指针不落在行 bounds 才清选择，行右键完成选择后仍 bubble 到 Material trigger。
- 每次右键打开前刷新 sidebar 标签；刷新放事件处理而不是 menu builder，避免 render/job/notify 循环（root/files owner 接线）。
- 页签关闭按钮也调用 `request_close_tab`，与 `⌘W` 一致（root 负责）。

原生步骤：

1. 对同一个测试目录分别用 Material/system 菜单右键普通文件、文件夹、ZIP、多选、空白；核对紧凑分组、图标、shortcut 文案、disabled 状态，普通文件的新标签/窗口定位 parent，文件夹定位自身。
2. 在列表/Grid/Columns 中清选择后按 Down，应选第一项；连续 Down、Shift+Down、Shift+Up 验证范围伸缩，Home/End 验证边界。试 Enter、Space、F2 与 Escape，确保 runner 的按 key/整行交互仍可使用。
3. 选文件后 `⌘L`、`⌘F`；在 path/search/rename/tag/provider 等输入框分别输入字母、空格、Enter，并试 `⌘A/C/X/V`、`⌘⌫`、方向键，核对只改文本，不删除/打开/全选底层文件。`⌘L` 在原面包屑一行切换，Escape 取消。
4. 用无破坏性的测试副本验证 `⌘C/X/V`、`⌘D`、Trash review 的确认/取消、ZIP 压缩/解压、终端、打开方式、Quick Look、Finder、复制文件名和路径。远程目录核对可读导航与本地写项禁用。
5. 给两个文件不同自定义标签，只给一个红色；多选点红色应给两个都加且保留自定义标签，再点红色应只移除红色。逐个试七色，重复打开并重启后检查 Store/Sidebar 一致；写入中按钮应禁用。
6. 收藏切换、AI 助手、操作历史和已批准扩展动作检查实际入口；扩展有 confirm 时仍需确认。
7. `⌘T`/`⌘N` 新标签、`⌘⇧N` 新窗口，`⌘W` 在多标签页正常关/激活；最后标签页存在真实 task 或未保存设置时弹 gate，取消后窗口和任务保持。页签关闭按钮执行同一保护。

## 维护边界

菜单表示已从 file_actions 拆出；新增的 source owner 没有跨 800 行。旧 app::key_down 和 state::interaction::arrow_index 在新回调接线后不再处于活动导航路径，root 可删除旧 app 方法以消除重复算法。尚未运行的原生检查不会被纯规则测试替代。
