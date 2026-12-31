# P12–P15：交互、多栏、皮肤与操作后果 - Checkpoint

- Task ID: 2026-12-31-product-polish
- [操作步骤](../../plans/2026-12-31-product-polish.md) · [现状、实绘与复跑命令](90-evidence.md)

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
