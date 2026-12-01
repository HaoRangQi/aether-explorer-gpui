# 原生菜单重入闪退修复 - Checkpoint

- Task ID: 2026-12-01-native-menu-reentrancy
- Current todo: 补真实NSMenu停留回归并记录RED
- Active slice: diagnose
- Blocked on: none
- Next step: 先运行故障回归，再将两个同步调用点改为既有异步native_dialog_in

## Checkpoint Update

- Current todo: 最终原生菜单与关联回归、正常修复包和文档收尾
- Active slice: verify
- Completed todos:
- 崩溃报告与真实点击RED对齐；平台追踪改为main-run-loop timer加oneshot；两个消费者迁移既有native_dialog_in；七项扩展场景已通过
- Evidence refs:
- docs/evidence/native-menu-red.log
- docs/evidence/native-menu-diagnostic.json
- Blocked on: none
- Next step: 最终含AppKit点击和原生文件动作的场景、工作区检查、build10独立修复包

## Checkpoint Update

- Current todo: 最终文档检查与本地提交
- Active slice: commit
- Completed todos:
- RED和平台修复、两个消费者迁移；菜单8/标准15/标签20通过；201测试、fmt/Clippy与release成功；原生picker失败明确保留
- Evidence refs:
- docs/evidence/native-menu-verification.json
- Blocked on: none
- Next step: 暂存经审阅源码和manifest选定证据，完成文档/Aegis/Note检查并提交；不推送或更新应用

## DriftCheckDraft

- Scope status: 菜单修复完成；用户后续明确授权本地源码提交，不推送或安装
- Compatibility status: 菜单ID、原动作与TaskId/Tab所有权、schema保持
- Retirement status: 同步消费者及占主队列追踪试验已移除，无新fallback
- New risk signals:
- native-pickers AX场景失败且原因未定；正常包未包含修复
- Advisory decision: continue
