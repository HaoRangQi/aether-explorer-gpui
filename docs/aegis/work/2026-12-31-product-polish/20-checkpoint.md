# P12–P15：交互、多栏、皮肤与操作后果 - Checkpoint

- Task ID: 2026-12-31-product-polish
- [操作步骤](../../plans/2026-12-31-product-polish.md) · [现状、实绘与复跑命令](90-evidence.md)

**P12–P15 已完成。** 以下按时间先后保留各次断点。最新检查点见文末或 [当前状态](todo-checkpoint-draft.json)。

## Checkpoint Update

- Current todo: 本轮准备就绪，等待用户放开 P13–P15 的实施。
- Active slice: P13 断点：移动确认缺少 A 栏 → D 栏方向，尚未完成。
- Completed todos:
  - P12 交互一致性：1c262fa。夜航和竹序的新增栏头断言随 P14 复跑。
  - P13–P15 的步骤、验收组合、实绘对照和隔离复跑入口已整理。
- Evidence refs:
  - docs/aegis/plans/2026-12-31-product-polish.md
  - docs/aegis/work/2026-12-31-product-polish/90-evidence.md
- Blocked on: 用户要求先准备，明确恢复后再改功能。工作区可用。
- Next step: 放开后先核对 6 个在途文件，把空记录断言移回空数据场景，接通来源与目标栏，再做最近工作集。

## DriftCheckDraft

- Scope status: 仅完成准备与证据复核，P13 在途，P14 和 P15 未实施。
- Compatibility status: 保留原版与独立皮肤、图标偏好，未变更产品源码、配置或运行中应用。
- Retirement status: 实施时去掉依靠候选文案判断栏位的做法；复用既有标签、预检、回执与焦点逻辑。
- New risk signals:
  - 最近工作集的空数据断言在有记录时也会触发；布局图标与选中底色接近；Abort 发生冲突时可能没有完整计划。
- Advisory decision: pause-for-user

## Checkpoint Update

- Current todo: P13 多栏体验
- Active slice: 已恢复开发：修正空记录前提，确认方向已可见。
- Completed todos:
- P12 交互一致性：1c262fa。
- 验收准备：eddb88f。
- 跨栏 A → D 移动取消和复制确认通过。
- Evidence refs:
- docs/aegis/plans/2026-12-31-product-polish.md
- docs/aegis/work/2026-12-31-product-polish/90-evidence.md
- Blocked on: none
- Next step: 实现布局菜单的最近工作集，验双向与焦点。

## DriftCheckDraft

- Scope status: 已恢复开发：修正空记录前提，确认方向已可见。
- Compatibility status: 不变更原版默认值、插件协议、持久格式和文件执行规则。
- Retirement status: 候选不再借助显示文案推断栏位。
- New risk signals:
- 一份已保存工作集还没有在菜单显示。
- Advisory decision: continue

## Checkpoint Update

- Current todo: P14 视觉精修
- Active slice: 修复实际像素低对比及窄窗信息裁切。
- Completed todos:
- P12 交互一致性：1c262fa。
- P13 方向和工作集：005e5fa。
- Evidence refs:
- docs/aegis/plans/2026-12-31-product-polish.md
- docs/aegis/work/2026-12-31-product-polish/90-evidence.md
- Blocked on: none
- Next step: 核对明暗、图标活动格和日期滚动。

## DriftCheckDraft

- Scope status: 修复实际像素低对比及窄窗信息裁切。
- Compatibility status: 不变更原版默认值、插件协议、持久格式和文件执行规则。
- Retirement status: 布局图标应跟随实际按钮前景。
- New risk signals:
- 夜航与竹序实际对比不足 1.01:1。
- Advisory decision: continue

## Checkpoint Update

- Current todo: P15 操作安全感与交付
- Active slice: 核对两种预检、删除与回执，复验自定义列。
- Completed todos:
- P12：1c262fa；P13：005e5fa；P14：11edae2。
- Evidence refs:
- docs/aegis/work/2026-12-31-product-polish/90-evidence.md
- Blocked on: none
- Next step: 隔离交互、库测试、格式、Clippy、文档、覆盖率与架构复核。

## DriftCheckDraft

- Scope status: P14 修复完成，P15 接续。
- Compatibility status: 不改皮肤声明、表头、列宽与底部滚动轴合同。
- Retirement status: 去掉选中图标固定前景。
- New risk signals:
- 收起的浏览器保留窗格；核对实际活动栏，而非固定下标。
- Advisory decision: continue

## Checkpoint Update

- Current todo: P12–P15 已完成
- Active slice: 功能、隔离回归、架构复核与双语使用说明。
- Completed todos:
- P12 交互 1c262fa；P13 多栏 005e5fa；P14 可见性 11edae2；P15 操作反馈 204e554。
- Evidence refs:
- docs/aegis/work/2026-12-31-product-polish/90-evidence.md
- docs/aegis/work/2026-12-31-product-polish/99-reflection.md
- Blocked on: none
- Next step: 本地交付后停止，不发布、不启动日常应用。

## DriftCheckDraft

- Scope status: P12–P15 的本地实现与验收完成。
- Compatibility status: 不改变原版默认、配置格式、插件协议或 Core 执行规则。
- Retirement status: 栏位来源改用类型化候选，布局图标继承按钮前景，冲突提示共用只读影响统计。
- New risk signals:
- none
- Advisory decision: continue
