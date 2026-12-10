# Proof Bundle - 2026-12-10-build50-non-pinyin-optimization

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 清理历史 release 闭包，验收仍未完成的非拼音优化，生成可恢复 build 50 并推送远端。
- Scope: build50非拼音未完成项：设置子项折叠/跳转、列表列及工具栏拖动排序、菜单栏永久删除与Dock菜单、Windows三色控件源码合同、多窗口默认和相关文案/文档；清理旧release编译产物，完整test/clippy/fmt、UI场景、构建签名包、备份并推送。

## Impact

- Compatibility boundary: 保持build49用户profile、Finder服务和操作历史；旧的显式 enableMultiWindow=false 继续尊重；packager ad-hoc signed，未配置Developer ID与公证时明确限制。
- Non-goals:
- 不修改、验证或发布拼音定位增强；不运行Windows原生GUI；不改用户权限、Finder服务或原有app数据。

## Evidence Bundle Refs

- docs/aegis/work/2026-12-10-build50-non-pinyin-optimization/evidence-bundle-draft-build51-native-and-regression.json
- docs/aegis/work/2026-12-10-build50-non-pinyin-optimization/evidence-bundle-draft-build51-package-and-profile.json

## Drift Check

- Scope status: 原48项清单保留；本轮仅非拼音优化；无法验收的原截图和外部条件逐项说明
- Compatibility status: 原Settings CAS、列宽/排序/显隐、原密度字符串、原profile、Finder服务和暂停WIP保留；不新增依赖/迁移
- Retirement status: 旧页面导航owner、逐字段侧栏、密度按钮组、重复还原入口、图标80px上限和Windows仅最大化路径已退役
- Advisory decision: continue
