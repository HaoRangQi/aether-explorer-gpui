# 完成 build 50 非拼音体验优化收尾 - Intent

## TaskIntentDraft

- Requested outcome: 清理历史 release 闭包，验收仍未完成的非拼音优化，生成可恢复 build 50 并推送远端。
- Goal: 在保持 build49 profile 的基础上完成剩余用户体验优化并交付最新 build 50。
- Success evidence:
- release产物无历史重复hash；完整workspace测试、Clippy、fmt与文档检查通过；设置子项导航及列表/工具栏拖动排序真实事件测试通过；build50包与备份验证完成并推送origin/plugins。
- Stop condition: 全部验收项通过，或记录不可跨越的环境/权限阻塞；不把未验证行为描述为完成。
- Non-goals:
- 不修改、验证或发布拼音定位增强；不运行Windows原生GUI；不改用户权限、Finder服务或原有app数据。
- Scope: build50非拼音未完成项：设置子项折叠/跳转、列表列及工具栏拖动排序、菜单栏永久删除与Dock菜单、Windows三色控件源码合同、多窗口默认和相关文案/文档；清理旧release编译产物，完整test/clippy/fmt、UI场景、构建签名包、备份并推送。
- Change kinds:
- feature
- Risk hints:
- 保留当前用户profile和Finder服务；ad-hoc签名与Windows原生GUI可能没有外部验收条件。

## BaselineReadSetHint

- plugins@b82839795bb0c3d517144fab973274d1cfd34e67
- docs/aegis/plans/2026-12-09-feedback-usability.md
- crates/aether-gpui/src/views/settings.rs
- crates/aether-gpui/src/views/settings/list_columns.rs
- crates/aether-gpui/src/views/settings/toolbar.rs

## ImpactStatementDraft

- Compatibility boundary: 保持build49用户profile、Finder服务和操作历史；旧的显式 enableMultiWindow=false 继续尊重；packager ad-hoc signed，未配置Developer ID与公证时明确限制。
- Affected layers:
- Core Settings defaults; GPUI app, native menus, settings navigation and UI runner; macOS release packaging and evidence.
- Owners:
- root
- Invariants:
- 旧profile既有明确配置不可覆盖；多窗口仅影响默认新建路由；永久删除保留既有权限和确认流程；macOS原生三灯不改；Windows不做原生GUI验收；拼音定位本轮暂停。
- Non-goals:
- 不修改、验证或发布拼音定位增强；不运行Windows原生GUI；不改用户权限、Finder服务或原有app数据。

These records are Method Pack drafts / hints, not authoritative runtime decisions.
