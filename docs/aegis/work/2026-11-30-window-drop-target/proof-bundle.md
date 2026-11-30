# Proof Bundle - 2026-11-30-window-drop-target

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 整窗拖动只有进入目标标签栏才触发合并；非标签区松手保留新窗口落点
- Scope: views/tabs唯一手势协调器、对应原生回归、设计/状态/证据及本地build7交付

## Impact

- Compatibility boundary: 不改原生monitor、文件拖放、设置或数据格式；单标签body拒收与Escape恢复保持
- Non-goals:
- 推送、外部应用操作、修改用户设置；用户已明确授权本地提交

## Evidence Bundle Refs

- docs/aegis/work/2026-11-30-window-drop-target/evidence-bundle-draft-final-verification.json

## Drift Check

- Scope status: 仅既有落点owner及对应测试、文档和本地交付；用户另已授权本地提交
- Compatibility status: 保留单标签内容区拒收、Escape/失效恢复、模态保护及所有权；61项原生派发通过
- Retirement status: 替换over_app无目标统一拒收；保留真正strip拒收和失败恢复，不新增owner/adapter/fallback
- Advisory decision: continue
