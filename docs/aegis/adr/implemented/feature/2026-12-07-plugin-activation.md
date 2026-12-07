# Agent Note: 安装即启用与勾选插件批量启停

Status: implemented

<spec-entry category="arch" keywords="plugins,activation,official,review,cas" date="2026-12-07" source="用户2026-12-07安装默认启用与官方全部开关要求；crates/aether-core/src/plugins/official.rs；crates/aether-plugin-runtime/src/reviewed.rs">

## Problem

安装之后逐个再次启用增加了重复操作。用户先要求统一开启／关闭，后反馈全部安装过大，改为先勾选、再统一启停。侧栏、主题、材质、菜单、语言和代码六类插件分别沿现有 Settings 和代码 Registry 持久化，逐个触发原按钮会产生多次确认及部分完成；直接改 enabled 又会绕过代码权限和互斥约束。

## Decision

声明式包安装成功后启用。侧栏切换到本次安装的布局；主题只开放色板，不自动选色；语言只增加可选项，不自动切换；材质保持总开关和来源偏好，菜单和材质同源冲突原子拒绝。已有持久停用状态不因启动而改变。

代码用户安装入口使用 `review_install_enabled`，在同一个持有真实包字节的 `PreparedPluginInstall` 中规划 Install、准确 Grant 和 SetEnabled。已启用互斥包的停用集合、版本、hash 和权限出现在原审阅中；确认后仍经过真实激活预检与 CAS。取消零写入，更新不继承旧授权或贡献绑定。低层 `review_install`／`install` 保留停用 staging，回退仍撤权停用。

`OfficialPluginChange` 是现有持久状态的批量投影和只读审阅对象。`review_catalog_selection` / `review_selection` 接受明确的包 ID 集合：缺失官方包可规划安装，已安装第三方包也可选择。UI 默认空选，切换分类清除勾选，全选只改变勾选。未选包不变，未变化的 Registry 不写入。原全部操作 API 保留兼容，但 UI 使用“启用所选／禁用所选”。

runtime 的 `PreparedOfficialPlugins` 持有审阅过的真实字节，复用原 `stage_and_check` 逐包预检，全部成功后一次提交；取消、预检失败和陈旧 revision 不改变持久状态。已有包不静默更新，不接管同名第三方来源，不自动设置语言、色板、玻璃总开关、ZIP slot 或 override。启用发生冲突时整批拒绝。禁用只处理勾选的已安装包，沿原运行 owner 取消对应调用。

Store 在同一事务中提交 Settings、侧栏和代码 Registry，验证两个 revision 与代码完整前态。runtime 沿原更新锁，GPUI 沿原审阅弹窗、设置 pending 和广播路径，不新增数据库表或任务系统。

本决定取代[插件平台](../architecture/2026-12-06-plugin-platform.md)中的用户安装后再次启用步骤；代码沙箱、权限、来源、更新身份、低层 staging 和回退边界保持。

## Alternatives considered

- 逐个复用原按钮最少代码，但会多次弹窗，失败后各类状态只完成一部分。
- 安装后在 UI 第二次自动 Grant／Enable 不必扩展确认对象，但实际授权影响没有与安装共同审阅，且两次 CAS 之间可能更新。
- 全部开启时自动禁用第三方可减少冲突操作，却会超出“官方插件”范围，并可能更换用户选定的活动布局或提供方。

## Consequences

用户安装代码插件仍需一次准确权限确认；后续无需逐个再次启用。批量操作仍需一次共同审阅。它只管理插件启停，使用者仍自行选择配色、玻璃效果和压缩提供方。两个持久 owner 沿既有事务协调，不建立重复状态；任何陈旧 revision 都需要重新审阅。

Core 测试覆盖六类默认安装／重装、子集原子性、未选设置和第三方保留、冲突、取消与双 CAS；runtime 测试覆盖确认前无写入、准确权限、互斥影响以及批量停用取消运行；真实 Window 场景覆盖默认空选、仅选法语首次安装、安装即启用、批量取消／启停与独立进程恢复。具体本轮运行结果由交付 evidence 记录维护。

</spec-entry>
