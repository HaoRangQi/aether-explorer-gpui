# Proof Bundle - 2026-12-02-background-snapshots

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 避免扫描中重排使主线程深克隆全部已加载条目，保留快照与投影配对并实测对照
- Scope: DirectoryEntries存储、Pane/投影消费者与原生测量；只改当前develop，不提交推送或替换正常应用

## Impact

- Compatibility boundary: 保持排序筛选分组、选择、滚动、watcher、部分失败与跨窗语义
- Non-goals:
- none

## Evidence Bundle Refs

- docs/aegis/work/2026-12-02-background-snapshots/evidence-bundle-draft-coalescing-before.json
- docs/aegis/work/2026-12-02-background-snapshots/evidence-bundle-draft-coalescing-final.json
- docs/aegis/work/2026-12-02-background-snapshots/evidence-bundle-draft-final-snapshot-evidence.json
- docs/aegis/work/2026-12-02-background-snapshots/evidence-bundle-draft-journal-pause-handoff.json
- docs/aegis/work/2026-12-02-background-snapshots/evidence-bundle-draft-mechanism-and-native.json

## Drift Check

- Scope status: 用户要求保存性能进度并暂停，先插队处理其他任务；整体性能未完成
- Compatibility status: 产品机制既有回归通过；新增journal默认关闭，owner报告visual-test兼容检查通过；原生journal待恢复后验收
- Retirement status: 整表COW及多条过期重试链已退休；本轮仅增加可选既有profiler诊断，无产品调度owner变化
- Advisory decision: pause-for-user
