# 工具栏顺序与显隐

2026-12-08：本记录中的“全部隐藏移除整组”与 More 可隐藏语义已由[工具栏收纳与常驻更多入口](2026-12-08-toolbar-overflow.md)取代。当前关闭表示收纳到更多，更多始终显示，原 order／hidden 格式保持。

<spec-entry category="coding" keywords="toolbar,settings,order,visibility,workbench" date="2026-12-07" source="用户工具栏截图与排序显隐要求；crates/aether-gpui/src/views/chrome/toolbar.rs；crates/aether-gpui/src/views/settings/list_columns.rs">

## Goal

按用户截图配置 14 个常用工具栏入口的顺序和显示状态，新增可直接使用的设置，保持现有功能和权限合同。

## Architecture

`Settings.toolbarLayout` 是唯一持久布局，包含 `order` 与 `hidden` 两个稳定项目 ID 列表。缺省或空顺序按既有顺序追加未列项目；隐藏独立于顺序，重新显示保留位置。全部隐藏合法，整组不占空白；侧栏设置入口始终可达。布局不会停用功能、撤销权限或更改快捷键。旧硬编码 child 顺序退役，现有动作 renderer 和执行 owner 保持。

设置位于“功能与快捷键 → 工具栏”，逐行包含同义图标、名称、上下箭头与显示开关，底部恢复默认。选择上下箭头而非新增拖拽机制，沿用列表列配置和侧栏编辑器的既有交互。继续使用 Settings CAS、历史、导入导出、多窗口广播及工作台快照；不新增数据库表、Registry 或插件接口。

## Tech Stack

Rust、serde、GPUI Material；现有 Settings Store 和 feature-gated 真实 Window runner。

## Baseline/Authority Refs

- 用户本轮截图与排序／隐藏／设置要求。
- `DESIGN.md` 工具栏与布局合同。
- `settings/list_columns.rs`、`plugins/editor.rs`、`settings/shortcuts.rs` 的设置与排序模式。
- 插件平台 ADR 与 `docs/plugins/README.md`：入口与插件贡献、执行 owner 分离。

## Compatibility Boundary

旧偏好缺字段时完整保留当前 14 项顺序；部分顺序可兼容未来追加的宿主项目；重复、未知 ID、非法类型必须原子拒绝。全部隐藏不影响菜单与快捷键。现有 intentional WIP 仅局部接线，不提交他人文件；不操作 Windows 和旧 provider 会话。

## Verification

- `cargo test --locked -p aether-core --test toolbar_layout`：顺序、显隐、校验、真实 Store CAS／重开、公开导入与工作台。
- `cargo build --locked -p aether-gpui --features visual-test --message-format=json`。
- `toolbar-layout`／`toolbar-layout-reload` 实际 Window：默认、排序、隐藏、全部隐藏、恢复、浅深宽窄和独立进程恢复；保留原菜单和动作回归。
- GPUI lib、相关 Core suites、Clippy、fmt、diff 检查。
- 最新 macOS 默认 release 打包、签名、资源核对、启动；精确清理过期编译普通文件。

## Plan Pressure Test

- Owner：Settings 仍唯一 owner，GPUI 仅投影和触发原动作。
- `settings.rs` 已 990 行，只增加字段与委托校验；布局类型/校验放 `settings/toolbar.rs`。
- 工具栏 705 行，不增加通用动作路由，使用局部 typed match 复用原按钮；设置 UI 独立小文件。
- ArchitectureReviewRequired: yes；TDD Route: strict。

## Tasks

1. 添加真实 Settings／Store／Workbench 合同测试，执行并记录缺失字段的 RED。
2. 实现 typed 布局与唯一校验，接入 Settings 与 Workbench 白名单，执行 GREEN。
3. 添加真实 Window 用户旅程，先验证缺少工具栏设置的 RED；把原按钮逐项渲染，接入排序和显隐；设置页复用开关／上下移动样式。
4. 验证全隐藏／恢复、功能未关闭、真实宽窄渲染与独立重启；修复具体问题，运行相关回归。
5. 同步 DESIGN／使用指南和证据，默认 release 打包并沿原 profile 重启，精确清理旧产物后交付。

## Risks / Retirement

## 追加：官方批量启停与安装默认启用

用户于 2026-12-07 明确要求：官方插件一键全部开启／关闭，插件安装后默认启用。本切片沿原 Registry、审阅和 Store owner 实施，不引入新的安装状态或权限系统。

- 官方页顶部两个同样式按钮。全部开启包含缺失官方包的安装（按下方截图反馈修正）；全部关闭仅处理已安装官方包。四类状态一次审阅并在现有数据库事务中双 CAS 提交；取消、冲突、陈旧 revision 均不产生部分结果。
- 启用不自动选择主题色板、Liquid Glass 总开关、ZIP provider 或 override。侧栏仍单选；第三方活动布局、同源材质或代码互斥冲突明确拒绝，不暗选胜者或停用第三方。
- 声明式安装／重装默认启用；材质冲突原子拒绝。代码用户安装入口将安装、准确授权、启用合并为一次审阅；取消不安装，更新不继承旧授权。底层 quarantine install API 保持停用，用于导入、验证和开发者 staging。
- 复杂度：Core 新 `plugins/official.rs` 只拥有批量投影和只读审阅对象；原 `storage/plugin_platform.rs` 拥有原子提交，runtime 沿既有更新锁和撤任务 owner；GPUI `plugins/official.rs` 只拥有按钮和提交接线。已有较长 runtime/reviewed 不再堆入批量规则。
- TDD Route: strict；ArchitectureReviewRequired: yes。先新增 Core 真实 Store 测试：四类、第三方保留、冲突、双 CAS、取消／空库、默认安装；再补真实 Window 安装默认启用、批量取消／启停、重启及功能使用。
- 验证：`cargo test --locked -p aether-core --test official_plugins`；runtime lifecycle；GPUI lib；`plugin-official`、`plugin-rows`、主题／材质与批量重启真实 Window。收尾统一 macOS build28、默认 release、签名、原 profile 重启、精准清理并按用户既有授权提交推送 `origin/plugins`。
- 退役：用户安装后再次点击启用的旧步骤及文案；保留低层未审阅包的停用 staging。原生外部 AX／系统合成仍依赖真实系统权限，Windows 继续暂停。

实际多窗口场景发现普通手动设置成功保存没有广播，原广播只从 AI 提交触发。修复原保存成功 owner：将已提交快照发送到已有窗口，目的端统一复用工作台接收器的单调 revision 和编辑中 pending 规则，移除 AI 广播中的重复判断。只广播持久快照，不重新写入源窗口草稿；接收显示隐藏文件的变化时重载各文件面板。增加真实第二窗口同步、在途保存延后、真实 Store CAS 拒绝旧保存，以及隐藏文件实际列表消费测试。随后回归 AI 设置与工作台广播路径。

浮层触发器被隐藏后不能留下可见浮层；布局修改在设置页完成，返回文件页原浮层应已关闭。旧工作台缺字段恢复内置默认，不能残留上一方案布局。全隐藏必须去除空工具栏容器。保留 `commandOrder` 为插件工作台命令顺序，不将它复用于宿主工具栏。

</spec-entry>
# 2026-12-07 截图反馈修正：首次使用也能全部开启

<spec-entry category="quality" keywords="plugins,bulk-install,activation,first-run" date="2026-12-07" source="用户截图：没有已安装插件时全部开启灰色；crates/aether-gpui/src/views/plugins/official.rs">

原实现错误地把“仅已安装”当作约束。全部开启应在空安装状态可点击：从当前可信官方目录读取缺失的包，一次审阅安装、准确权限与启用，再原子提交。取消、包验证失败、第三方同名占用、互斥或任一 CAS 陈旧均不改变持久状态。全部关闭仍只停用已安装官方包并撤权。主题、材质和压缩的功能选择保持用户偏好。

Plan Basis：沿本计划、插件平台 ADR、安装启用 ADR 和现有 prepared package 安装合同。TDD Route 为 strict；ArchitectureReviewRequired 为 yes。Core 的 official.rs 拥有跨 Registry 的纯计划，runtime 的 prepared 对象持有包字节并复用现有安装预检，Store 保持唯一双 CAS 提交。GPUI 仅读取可信目录与显示审阅。

Files：Core plugins/official.rs 和 tests/official_plugins.rs；runtime installation.rs、reviewed.rs 和专属 official.rs；GPUI plugins/official.rs、reviewed.rs 与 plugin_rows.rs；直接相关文档。安装文件准备从原 install_prepared_locked 提取，不复制验证或新增持久 owner。

Tasks：先补空状态真实 Window 旅程和 runtime/Core 取消、准确授权、失败原子性反例；运行确认 RED；实现缺失包计划与统一预检/原子提交；运行 `cargo test -p aether-core --test official_plugins --locked`、`cargo test -p aether-plugin-runtime --locked` 及真实 plugin-rows/reload；完成原 preview/material 回归、新 macOS 包与重启，最后按用户授权提交并推送 origin/plugins。

Retirement：移除空安装时禁用“全部开启”的分支和“仅变更已安装”的审阅说明。原 staging install、第三方保留、冲突拒绝、权限及 CAS 边界继续保留。不通过逐个写入实现批量安装。

</spec-entry>
