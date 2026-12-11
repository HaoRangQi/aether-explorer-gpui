# 垂直标签与标签分组 - Intent

## TaskIntentDraft

- Requested outcome: 主人追加垂直标签和垂直标签分组，连同原未完成非拼音项一起交付；拼音仍最后/暂停
- Goal: 在同一浏览标签和窗口转移合同上提供可切换垂直标签、可管理的一层分组和可靠交互
- Success evidence:
- 水平/垂直切换、分组创建/重命名/颜色/折叠/移入移出、标签与整组拖动、拆并窗/关闭恢复通过；原profile和设置保持；新签名包/完整备份/精确推送
- Stop condition: 设计确认后实施并完成验收交付；有真实环境缺口则保留对象和继续条件，不能冒充完成
- Non-goals:
- 不新增另一套文件浏览器，不改文件标签颜色语义，不自动推进拼音，不运行Windows App、不改权限
- Scope: 按已确认方向实现并验收垂直标签与一层标签分组，完成文档、国际化、正常 build 53、原 profile 切换、清理、备份与精确推送；原 48 项保持，拼音增强仍暂停
- Change kinds:
- feature
- Risk hints:
- 标签与组必须保持稳定身份，折叠后激活/拖动边界不能按可见下标误操作；原用户profile和运行App保留

## BaselineReadSetHint

- crates/aether-gpui/src/state/mod.rs
- crates/aether-gpui/src/views/tabs/strip.rs
- crates/aether-gpui/src/state/tab_transfer.rs
- docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md
- docs/aegis/adr/implemented/feature/2026-12-03-recently-closed-tabs.md
- DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: 打开标签与分组沿原进程内会话生命周期；垂直布局偏好沿原 Settings 跨重启保存；保持原 Tab／Pane／关闭恢复和拆并窗合同，不新增打开会话数据库
- Affected layers:
- GPUI标签状态、标签布局、原生拖动与窗口转移；Settings布局偏好；指南/i18n与发布验收
- Owners:
- root
- Invariants:
- 保持现有Tab/Pane/任务/选区/前进后退/拆并窗原合同，水平默认不自动覆盖
- 拼音增强暂停，不修改/验证/纳入新包；磁盘产物每轮结束清理只移回收站
- Non-goals:
- 不新增另一套文件浏览器，不改文件标签颜色语义，不自动推进拼音，不运行Windows App、不改权限

These records are Method Pack drafts / hints, not authoritative runtime decisions.
