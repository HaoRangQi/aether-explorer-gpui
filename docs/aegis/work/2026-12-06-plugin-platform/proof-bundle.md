# Proof Bundle - 2026-12-06-plugin-platform

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 在plugins分支实现可正式使用的插件平台：完成稳定的基座与框架，再以外部插件开发者身份完整开发、运行并迭代真实插件，按真实问题修复平台与公开合同。
- Scope: 在本地plugins分支完成插件平台设计、框架、SDK/运行时、开发工具、公开文档、独立开发插件与真实应用验证；根据开发障碍改进框架，重复独立开发验收直到通过。

## Impact

- Compatibility boundary: 保留现有sidebar schema v1导入数据、origin/provenance和按ID覆盖语义；原设置与profile升级需可恢复；仅加核心入口/管理恢复能力所必需者留在基座。
- Non-goals:
- 未有具体需求不建设云市场/账户、多个不相关runtime与通用低代码/任意GPUI注入；不假定一次迁出所有现有功能。
- 仅写实验、静态设计原型、封装现有内置行为调用或只在应用仓库内开发都不算完成。

## Evidence Bundle Refs

- docs/aegis/work/2026-12-06-plugin-platform/evidence-bundle-draft-artifact-cleanup.json
- docs/aegis/work/2026-12-06-plugin-platform/evidence-bundle-draft-core-review-repairs.json
- docs/aegis/work/2026-12-06-plugin-platform/evidence-bundle-draft-final-build-and-package.json
- docs/aegis/work/2026-12-06-plugin-platform/evidence-bundle-draft-gpui-plugin-lifecycle.json

## Drift Check

- Scope status: 完整插件首版、公开开发和应用回修、最终本机包验证及精确产物清理完成；交付范围与平台待验分开记录
- Compatibility status: Core Store/TransferManager/原快捷键registry唯一owner；v1/Settings JSON兼容；布局快照/DB旧writer屏障/多窗口真实消费已验证
- Retirement status: 旧物理Settings写插件、workbench硬编码快捷键、late-result重开与通配包复制已退役；保留公开v1映射/内置默认/QuickLook，并由ADR说明退出条件
- Advisory decision: continue
