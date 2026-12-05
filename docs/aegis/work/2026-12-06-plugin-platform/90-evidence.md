# 插件平台基座、框架与独立开发闭环 - Evidence

当前候选的交付物、命令、结果和平台依赖统一见 `docs/evidence/plugin-platform.md`；以下记录保留切片来源。

## EvidenceBundleDraft

- Artifact key: core-review-repairs
- Type: tests
- Source: crates/aether-core/tests/workbench_profiles.rs;crates/aether-core/tests/plugin_storage.rs;crates/aether-core/tests/shortcuts.rs
- Summary: Core实际布局快照/导出导入/重启/缺包/事务回滚、迁移旧连接INSERT/UPDATE写屏障均RED到GREEN，73相关tests+Clippy；shortcut registry默认无键兼容旧override，26相关tests+Clippy。runtime18生命周期tests已交付。
- Verifier: runtime_lifecycle_acceptance/shortcut_compatibility实际执行，root消费稳定接口

## EvidenceBundleDraft

- Artifact key: gpui-plugin-lifecycle
- Type: real-app-ui
- Source: /tmp/aether-plugin-platform-green/lifecycle.json;/tmp/aether-plugin-platform-green/reload.json;/tmp/aether-plugin-platform-green/captures
- Summary: 当前候选实际GPUI事件+真实Wasm/helper完整13markers PASS，独立进程重启PASS；root实看浅色management、10000末行、Cleanroom value结果及900x700深色方案。覆盖默认provider真实action/恢复内置、shortcut兼容、结果回选/导航late helper、2窗pending保存Conflict、sideLayout A/B、关闭窗口仅自有2task。
- Verifier: root真实运行+view_image，独立review限定8修复closure无新增material

## EvidenceBundleDraft

- Artifact key: final-build-and-package
- Type: tests-package
- Source: docs/evidence/plugin-platform.md
- Summary: workspace 636 passed/4 ignored，最终host两项真实集成、workspace及ui-profiler Clippy、fmt通过；macOS默认features release build21/ad-hoc签名与包内helper外部组件3tests通过，隔离profile首帧/窗口/存活且idle无helper；Windows最终MSVC与8项包合同通过。外部AX/系统截图和Windows原生9夹具/releaseZIP/GUI待目标环境。
- Verifier: root执行并读取完整exit结果；Windows owner交付已消费，最终JSON artifact graph再次exit0

## EvidenceBundleDraft

- Artifact key: artifact-cleanup
- Type: build-cleanup
- Source: docs/evidence/plugin-platform/artifact-cleanup.json
- Summary: 当前6组Cargo JSON产物清单与根二进制副本均保留；无构建进程时逐文件复核并unlink11002过期文件，target27.26→19.60GiB，减少7.66GiB；5267当前产物及全部6016目录结构保留，无cargo clean。
- Verifier: root dry-run列表审阅+路径/inode/mtime/大小校验；完成后当前文件存在性与目录集合一致
