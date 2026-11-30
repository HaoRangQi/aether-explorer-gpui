# 侧栏默认折叠与主题换色修复 - Intent

## TaskIntentDraft

- Requested outcome: 默认展开个人收藏、设备、远程访问，收起类型、位置、标签；主题切换作用于真实绘制颜色
- Goal: 默认展开个人收藏、设备、远程访问，收起类型、位置、标签；主题切换作用于真实绘制颜色
- Success evidence:
- none
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- none
- Scope: SidebarState默认值、主题输入到Material绘制链、相关原生回归和应用更新
- Change kinds:
- bugfix
- Risk hints:
- none

## BaselineReadSetHint

- PRODUCT.md
- DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: 保留用户设置及显式自定义颜色、保留未提交工作、保留既有主题过渡
- Affected layers:
- none
- Owners:
- root
- Invariants:
- none
- Non-goals:
- none

These records are Method Pack drafts / hints, not authoritative runtime decisions.

## Owner与修复边界

PatchShape: 在canonical owner删除错位色相与重复seed解析，不在消费视图硬编码颜色。
CanonicalOwner: theme::palette生成语义色；Explorer::apply_theme读取当前settings；SidebarState定义六分组初态。
UpwardDrillSignal: 主题生成→Material paint→Component bridge→WorkbenchTokens已通过原生真实点击追踪；paint会变化，但偏色规则破坏整套主题一致性。重载settings遗漏seed同步，native RED保留91CBF7而存储已为789262。
Decision: fix owner。旧150/110度伴色覆盖删除；启动/单项设置的重复seed解析删除；保留显式用户覆盖与Material自带过渡，无新fallback。
Pre-Edit Complexity Check: theme模块约300行直接删减；app.rs只集中seed解析，不增加新职责。外观seed控件复用同文件legacy控件的draft刷新做法。
Layer Stop: L2 palette规则及settings输入同步，非平台拒绝或绘制库失效。原生8次对比seed切换与Material目标一致。
ArchitectureReviewRequired: yes。无需新owner、数据库字段、迁移或新的主题框架。
