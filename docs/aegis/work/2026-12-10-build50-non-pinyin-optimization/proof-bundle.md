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
- docs/aegis/work/2026-12-10-build50-non-pinyin-optimization/evidence-bundle-draft-build51-remote-and-dock.json

## Drift Check

- Scope status: 本机非拼音优化和交付完成，48项原范围保留；拼音增强暂停，正式环境项明确保留
- Compatibility status: 原profile、Settings CAS、用户记录/Finder服务和旧显式偏好保持；实际文件视图和Dock入口已观察
- Retirement status: 旧导航owner/密度按钮/重复还原/图标上限/Windows仅最大化路径退役；历史缓存移回收站
- Advisory decision: continue
