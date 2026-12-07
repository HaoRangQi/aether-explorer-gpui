# 主题插件双分类与真实撞色小卡片 - Checkpoint

- Task ID: 2026-12-06-plugin-theme-collections
- Current todo: Root 统一执行集成 GREEN、渲染验收与 macOS build 26。
- Active slice: ui-integration
- Blocked on: 无实现阻塞；最终 Cargo/GUI 由 root 调度，避免与材质切片交错构建。
- Next step: 运行 plugin-themes、同 profile 的 plugin-themes-reload、theme-coherence、theme-coherence-layout、md3-settings，检查输出和代表性浅深截图。
- Frozen source: Core theme_plugins 与 tests、官方 0.2.0 JSON、GPUI theme/plugin 与原 theme owner、外观/预览/自定义配色/插件主题视图、上述 5 个场景的 runner。appearance.rs 已按 root 授权接 MaterialRegistry::has_installed，材质控件实现仍归材质 owner。
- Pending evidence: 最终 workspace/lib tests、visual GREEN、Clippy、release、OS 合成与 AX 之外的自有 Window render。外部 AX 仍 permission_denied，Windows 仍暂停。

## Checkpoint Update

- Current todo: 本轮功能、验收、打包与清理完成；源码交付归当前plugins分支
- Active slice: delivery
- Completed todos:
- build28工作区776/0，最终GPUI260/0，17个Window场景85markers，签名helper29通过；实际用户profile已切换，过期文件清理完成
- Evidence refs:
- docs/evidence/plugin-platform/build28-checks.json
- docs/evidence/plugin-platform/build28-user-startup.json
- Blocked on: none
- Next step: 外部AX/系统合成/真实picker等待系统权限恢复；Windows继续暂停。提交与远端状态以plugins Git历史及工作状态为准。

## DriftCheckDraft

- Scope status: 用户追加工具栏与官方首次批量装启已纳入原计划；本轮仅macOS
- Compatibility status: Settings/Store/Registry和原权限owner保持；旧设置、第三方、CAS及回退兼容已验证
- Retirement status: 硬编码顺序、重复色卡、官方卸载和空库禁用批量入口退役；低层staging与公开卸载API保留
- New risk signals:
- 外部AX仍permission_denied，Windows暂停，均由独立待办承接
- Advisory decision: continue
