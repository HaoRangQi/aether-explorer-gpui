# 明暗主题调度完整配色绑定

Status: recorded-from-work

<spec-entry category="arch" keywords="theme,bindings,schedule,contrast,zoom,settings" date="2026-12-13" source="docs/aegis/plans/2026-12-13-theme-bindings-ui.md；docs/aegis/work/2026-12-13-theme-bindings-ui/90-evidence.md；crates/aether-core/src/settings/theme_bindings.rs">

## Context

用户需要浅深主题分别绑定完整配色，主题只决定配色显示时机；基础色、国风雅色及用户自定义都应在切换时保持所见所得。既有 `mode` 仅有自动／浅色／深色，活动配色只保留一份。若按槽派生亮暗配色，会改变用户所选色板；若只存插件 ID 或当前 seed，删除自定义项、升级或卸载主题包后无法完整恢复 15 项颜色角色与精确色板行为。

## Decision

`Settings` 继续是配色、浅深绑定和切换方式的唯一持久 owner。新增 `themeBindings.light` 与 `themeBindings.dark` 两份有界快照，保存名称、seed、可选 surface seed、15 个颜色角色、exact 标记与可恢复的插件引用；活动颜色仍投影到原有设置字段，旧消费者、导入／导出、CAS 及 Workbench 仍沿原路径。配色快照不依赖配色库条目仍然存在。

`mode` 默认 `auto`，另可固定 `light`／`dark` 或使用 `schedule`。自动模式取现有系统外观观察；定时模式使用本地 24 小时制浅／深起始时间，支持跨午夜并拒绝相同时间。现有窗口激活与 15 秒墙钟复查负责休眠／唤醒和本地时段校正；无新调度服务或数据库表。初次读取缺少绑定的新旧配置保留已有配色并迁入当前槽，另一槽采用白色／黑色默认值；不重置布局、插件或用户文件。

主题解析不以当前浅／深槽改写色板。自动正文颜色根据实际阅读表面选取，精确配色沿已有全部 Material 角色映射；选中及悬停文字也需与各自背景满足 4.5:1。明确的用户文字颜色保留。列表缩放改为 50%–200%，分栏仍为 70%–200%；现有快捷键、滚轮、设置控件、持久化和行几何继续使用原缩放 owner。

## Alternatives considered

- 按浅／深模式将同一主题重新生成两套色：会改变每套主题的实际色相或角色值，违背所见所得；不采用。
- 只保存配色 ID／插件 ID：依赖库条目和插件持续安装，不能在删条目、卸载或更新后恢复完整快照；不采用。
- 新建独立主题数据库／调度器：重复 Settings 的配置、CAS、导入导出与生命周期 owner；不采用。
- 让 `mode` 只保留跟随系统与固定两档：无法满足用户自定义昼夜时段；本地时间模式复用现有窗口生命周期和低频复查更简单。

## Consequences

公开 Settings 与 Workbench 增加绑定、模式和时间字段，但没有数据库 schema 迁移。新字段验证整份两槽快照、角色、色值和时间；缺失旧字段按已有外观迁移，不破坏历史值。渲染仍经过同一主题解析链；`Explorer.theme_binding_slot` 仅表示当前应用槽，不成为持久状态来源。已保存配色和插件包更新继续明确操作，避免静默修改用户偏好。

## Compatibility boundary

旧 `accentColor`、`surfaceSeed`、15 个颜色角色、主题 Registry 和自定义配色仍由 `Settings` 持有；旧数据库沿同一 Settings JSON 保存。白／黑仅是浅／深绑定默认，不强制用户切换模式。主题包快照即使脱离插件 Registry 仍可恢复颜色；插件引用仅在包有效时复活。列表、网格、分栏各自保留缩放值，且不改历史 profile 的其他数值。

官方雅色的既有 `official.chinese-elegance` 1.1.0 与 `official.chinese-elegance-v2` 2.0.0 使用独立包身份，可并存安装和启用。新包不覆盖旧包，也不自动迁移旧包启用状态或活动配色；只有用户明确选择时才改变 Settings 中的配色快照。2.0.0 将每组三色色样中的最浅色用于表面，其余两色用于点缀，文字按实际对比度选黑或白。

## Retirement impact

被取代的是单份活动配色与浅／深主题模式间接决定 Scheme 明暗的行为；其当前值在旧配置初读时被显式迁入活动槽。按配色包 `dark` 字段自动改色的渲染分支退役，绑定配色使用固定快照。列表缩放原 70% 下限改为 50%，分栏旧 70% 下限保留。无额外 fallback、数据库或第二主题 owner。

## Baseline sync

`DESIGN.md` 更新主题绑定、时间调度、颜色可读性、列表行高、缩放合同及官方雅色两个包 ID 的共存边界；`docs/migration/features/05-settings-field-contract.md` 更新持久配置语义与列表边界。实现细节、完整回归和包验收记录见本次工作证据。Settings 仍为唯一持久 owner，主题解析仍是唯一颜色 consumer 链，既有插件和存储边界保持。

## Evidence

- [实现计划](../../../plans/2026-12-13-theme-bindings-ui.md)
- [本次验收证据](../../../work/2026-12-13-theme-bindings-ui/90-evidence.md)

</spec-entry>
