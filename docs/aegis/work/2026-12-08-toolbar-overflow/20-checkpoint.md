# 工具栏收纳与常驻更多入口 - Checkpoint

- Task ID: 2026-12-08-toolbar-overflow
- Current todo: 先验证旧布局会隐藏更多的RED
- Active slice: core-red
- Blocked on: none
- Next step: Core常驻更多与overflow投影测试，随后原控件复用收纳菜单

## Checkpoint Update

- Current todo: Core 7项通过；真实Window收纳与旧工具栏回归进行中
- Active slice: window-validation
- Completed todos:
- Core测试先RED（旧More被隐藏）后GREEN；旧JSON保持，visible与overflow分区完整
- Evidence refs:
- /tmp/aether-build35-toolbar-red.log
- /tmp/aether-build35-toolbar-green.log
- Blocked on: none
- Next step: 完成菜单内任务与排序交互、快捷键和重启验证；随后默认签名包交付

## Checkpoint Update

- Current todo: 工具栏及原生回归已通过，等待与六组配色一起交付build35
- Active slice: package-delivery
- Completed todos:
- toolbar14/reload1/tooltips4/native-experience9全部通过；新标签焦点修复验证，原生目标夹具修正
- Evidence refs:
- /tmp/aether-build35-toolbar-layout.json
- /tmp/aether-build35-native-experience.json
- Blocked on: none
- Next step: 统一build35默认候选与原profile启动，归档提交

## Checkpoint Update

- Current todo: 功能与交付验收完成，收尾提交推送
- Active slice: git-delivery
- Completed todos:
- 关闭13项按序收纳，More常驻；原动作、多窗、快捷键及独立重启通过。
- Core368、GPUI272、9Window48markers、Clippy/fmt/release/签名ZIP/双启动通过；12:24原profile启动build35 PID12092，配置不变。
- Evidence refs:
- docs/evidence/plugin-platform/build35-checks.json
- docs/evidence/plugin-platform/build35-ui.json
- docs/evidence/plugin-platform/build35-user-startup.json
- Blocked on: none
- Next step: 精确提交本轮源码和证据，正常推送origin/plugins；最终提交与远端读回存入work_state。

## DriftCheckDraft

- Scope status: 仅第一张图6组及已授权工具栏收纳，全部交付验收完成。
- Compatibility status: 旧24款逐字段冻结；现有选择、持久合同、快照恢复及ToolbarLayout JSON保持。
- Retirement status: 旧两类算法保留；退役全部隐藏即移除动作组和More可关闭的有效行为；无新持久owner。
- New risk signals:
- 无未解决的本轮风险；外部系统权限、Windows和第二组参考图仍在原范围之外。
- Advisory decision: continue

## Checkpoint Update

- Current todo: build36已交付，完成文档检查与提交推送
- Active slice: git-delivery
- Completed todos:
- 原图底色重分配为0.4.1，六款浅深卡片及移开鼠标的选中行已实看；Core368/GPUI272/Clippy/fmt/visual通过。
- 新跑5Window20markers，复用4Window28markers；签名ZIP和隔离双启动通过，12:44原profile启动build36 PID42496，配置保持。
- Evidence refs:
- docs/evidence/plugin-platform/build36-checks.json
- docs/evidence/plugin-platform/build36-ui.json
- docs/evidence/plugin-platform/build36-user-startup.json
- Blocked on: none
- Next step: 精确暂存本轮源码、记录和证据，通过docs gate后正常提交推送origin/plugins。

## DriftCheckDraft

- Scope status: 第一张图6款已按原图底色修正并交付build36；工具栏收纳合并交付。原任务范围保持。
- Compatibility status: 旧24款、30源色样、Settings owner和快照合同保持；0.4.1显式更新不替用户切色；ToolbarLayout原JSON保持。
- Retirement status: build35配色视觉结论撤回，历史功能证据保留；旧两类算法按用户冻结。More可隐藏与关闭即失去入口的有效行为已退役。
- New risk signals:
- 六组实际颜色分配已直接查看；外部系统权限和Windows仍由原独立待办承接，未计入本轮通过。
- Advisory decision: continue
