# Agent Note: AI 调整软件设置：审阅、事务备份与按字段撤回

Status: implemented

<spec-entry category="arch" keywords="AI,Settings,scope,typed-patch,snapshot,rollback,schema4" date="2026-12-04" source="crates/aether-core/src/ai/settings.rs:1;crates/aether-core/src/storage/settings_changes.rs:1;crates/aether-gpui/src/views/ai_settings.rs:1">

## Problem

用户希望同一个 AI 入口既能整理文件，也能用自然语言改变主题、字体和壁纸，并能查看记录、保存备份和回退。直接让模型改配置会绕开类型校验、现有主题应用、并发保护和回退规则。

## Decision

继续以 SQLite 中的 `Settings` 为唯一偏好源。模型只提出受限的新值，core 验证并构造计划，GPUI 展示差异，用户确认后 Store 在同一事务内更新设置、公开快照、差异记录和壁纸引用。文件任务与设置变更分别使用自己的执行路径和历史。

### 作用域与计划身份

每次打开 AI 默认“文件”：有选区时使用打开弹窗时冻结的选区，没有选区时使用当前本地目录已显示且可操作的候选，不递归枚举。界面说明目录、条数和选区／当前目录来源。软件设置作用域只发送四项显示偏好的当前值和用户要求，不发送文件列表或其他配置。两类作用域都要求显式选择已启用的提供商。

首版允许 `mode`（light／dark／auto）、`fontSize`（12–20）、`fontWeight`（300–700）、`wallpaperUrl`（HTTP(S) URL 或空值）。模型 JSON 使用 `schemaVersion: 1`、`summary`、`changes`；字段名未知、重复、类型错误、越界或额外键均整单拒绝。Host 捕获旧值、revision、UUID；模型不能指定这些内容。

生成只准备计划。输入变化、切换作用域、关闭或取消会使旧计划失效。确认绑定精确差异；确认前再次核对 revision 和字段旧值，过期计划要求重新生成。空变更不产生记录。

### 提供商与等待状态

Ollama 在类型选择和配置列表固定首位，新建默认选中；稳定分组排序不修改 Settings 存储顺序或已明确选中的执行提供商。第三方模型推荐 Magpie，按当前公开合同从 `~/.config/magpie/settings.json` 读取可选端口（默认 3425，支持 XDG_CONFIG_HOME），核验 `/api/hello` 的 `name=magpie` 后使用 `/v1`。本机回环请求使用非秘密应用标签，未读取网关私钥。

模型字段为可搜索的单选下拉。刷新走现有 AI 请求客户端、协议解析、取消、超时和响应大小限制；草稿不写 Settings 或 Keychain，沿用旧凭据前校验服务绑定。更改类型、地址、密钥、清除凭据及关闭弹窗使旧请求失效；保存仍走唯一提供商保存入口。模型空列表、无匹配和请求失败各自反馈。

AI 等待动画复用 `LinearProgress` 的可选单段增长模式，8 秒循环、起点保留一个可见波长；无真实完成度时继续报告未知进度，Reduce Motion 固定半宽。原生 `provider-models`、`provider-magpie`、`ai-wave` 验证实际菜单和绘制，模型网络失败及凭据绑定另由 core fixture 验证。

### 事务保存与回退

schema 4 新增 `settings_changes` 和 `settings_wallpapers`。`Store::apply_settings_plan` 原子写入设置、变更前公开快照、差异、时间、前后 revision、计划 ID 和撤回关系；失败整体回滚。相同计划重复确认只返回已提交状态，不重复增加 revision 或记录。快照移除 secret 引用，Keychain 凭据生命周期保持原有所有权。

本次 AI 及其撤回使用该事务入口。手动设置、导入、重置继续使用原 revision／CAS 保存合同，不新增它们的全局日志，也不把文件历史当作设置日志。失败在界面显示实际原因，成功记录才提供撤回和导出。设置记录入口位于 AI 助手、操作历史和 AI 提供商设置页。

`preview_settings_undo` 检查所有触及字段仍等于该记录的 `after`，在当前配置副本上恢复 `before`；其他后来修改的字段保持。触及字段有冲突时整单停止并报告字段与当前值。撤回也需审阅确认，并保存新的快照与关联记录；原记录标记已撤回，撤回记录不能再次撤回。

“导出变更前配置”通过既有原生保存面板和原子文件操作写出 `aether-gpui` JSON bundle。取消不写文件，导出失败不影响已经提交的内部快照。恢复整份 JSON 仍走独立的导入预览／确认，单次撤回不回滚整个数据库。

设置记录在 profile 内保留，界面读取最近 100 条；文件操作历史的保留天数不清理它们。本轮没有实现设置日志自动清理或全量历史分页。

记录以不可压缩的独立条目展示，16dp 内边距和条目间距；标题／状态、时间与 revision、字段前后值、操作区分别分组。状态直接读取原记录的 `undone_by`／`undo_of`，长值显示省略号，记录和导出保留完整值。文件、软件设置、设置记录三个入口的 Tonal 与 `aria_selected` 跟随现有 scope／history 状态，任何时刻只有当前内容入口选中，不增设另一份选择状态。

### 壁纸资源与多窗口

新链接必须是无凭据的 HTTP(S) URL。确认前通过既有下载限制和 Quick Look 图像解码链准备资源，拒绝非图像响应及图标替代结果。旧值和新值所需图像复制为 profile 内 `settings-wallpapers/` 的不可变 PNG，持久引用随设置事务提交。取消或准备失败清理本次未提交资源；成功后保留，以便断网撤回和进程重启加载。用户原图不修改。

进程在资源准备与数据库提交之间崩溃可能留下无引用 PNG；本轮不自动清理这些文件。JSON 只含来源 URL／原路径，不打包图片；完整离线备份需连同 `settings-wallpapers/` 保存。保留资源不依赖可淘汰缩略图缓存。

提交成功后按 profile 广播已提交 Settings／revision，复用主题、字体和壁纸应用链，窗口文件浏览状态保持。另一窗口有设置保存、滑块拖动或偏好编辑草稿时，生成／确认会被阻止；广播撞上草稿时暂存新值，结束编辑后重新协调并提示重新检查，避免整份旧文档覆盖新提交。

### 升级与恢复

本项功能在 schema 4 引入。[现行迁移](../../../../../crates/aether-core/src/storage/migrations.rs)会在升级已有的 schema 1–6 文件数据库前创建包含已提交 WAL 的一致性备份，按需迁移到 schema 7，提交前检查外键；备份或迁移失败不继续。旧版本不能直接打开超出其支持范围的数据库。恢复旧二进制时，用迁移前备份建立独立恢复 profile，再用 `AETHER_GPUI_DATA_DIR` 启动，保留升级后的原 profile 供新版本继续使用。

## Alternatives considered

- 模型直接编辑 JSON：实现短，但丢失验证、精确确认、保存副作用和并发规则，放弃。
- 每次复制并恢复整个数据库：会撤销无关文件记录、收藏和暂存区，保留为灾难恢复手段，不用于单次偏好撤回。
- 先迁移所有手动设置至全局日志服务：影响大量既有保存与凭据合同。当前选择在 Store 内增加受限 AI 事务，复用 Settings 校验与 CAS；将来扩大日志范围需独立迁移和验收。

## Consequences

AI 设置变更与撤回共用 Store 事务，手动设置和导入仍保留原保存合同。schema 4 的旧版恢复需要迁移前备份；离线壁纸恢复还需保留 profile 内的资源文件。

### Verification

核心 `ai_settings` 7 项覆盖字段限制、预览／取消、原子日志失败、重复确认、冲突、无关后续偏好、壁纸引用、v3 迁移备份与 secret 引用脱敏。原生 `ai-settings` 覆盖本地 HTTP 提供商真实请求、作用域／输入失效、两窗口主题与字体同步、草稿阻止、过期计划拒绝、真实 JSON 导出、图片错误、取消清理和断网撤回；`ai-settings-reload` 使用同 profile 的独立进程检查恢复。证据见[本轮验收](../../../../evidence/ui-feedback.md)。

build 18 的同场景扩展至 6 项，新增三个入口唯一高亮、两条记录不压缩重叠、操作区可达与浅深宽窄布局断言；撤回、导出和壁纸回归继续通过。

## Baseline sync

`DESIGN.md`、双语 README、`docs/STATUS.md` 和续作工作记录同步四字段边界、schema 4、实际设置记录入口、保留策略和恢复条件。此决定取代同日“仅方案”的 proposed 记录；用户追加授权已扩大为完整实施。设置定制共用的数据源见[设置定制决定](2026-12-04-settings-customization.md)。

</spec-entry>
