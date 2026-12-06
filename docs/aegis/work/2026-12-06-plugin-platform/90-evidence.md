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

## EvidenceBundleDraft

- Artifact key: metadata-no-grants
- Type: real-component-and-app
- Source: docs/evidence/plugin-platform/metadata.json
- Summary: 独立公共SDK metadata组件39,385bytes、真实host两项和GPUI四markers通过；修无capability停用状态、安装提示和侧栏空态，build22包内host2+preview3通过。
- Verifier: root运行真实helper/broker并实际检查三张render；定向Clippy/fmt通过

## EvidenceBundleDraft

- Artifact key: native-tests-and-cleanup
- Type: native-tests-and-build-cleanup
- Source: docs/evidence/plugin-platform/windows-native-tests.json;docs/evidence/plugin-platform/windows-vm-cleanup.json;docs/evidence/plugin-platform/artifact-cleanup.json
- Summary: Windows原生PS17/Rust78通过，VC++runtime修复后真实guest6项定向复验通过；用户要求移除x86-64 TCG验收环境已完成。target删除5124旧文件，当前8777文件和7629目录不变，可用约35.8GiB。Windowsrelease主程序/ZIP/GUI及macOS外部AX/系统合成/picker仍待目标环境。
- Verifier: root读取原生逐suite结果；QMP/CLI移除并核对进程、占用及文件；Cargo最新成功图dry-run审阅，精确文件identity与目录集合复核

## EvidenceBundleDraft

- Artifact key: official-core-and-review
- Type: tests
- Source: /tmp/aether-official-gpui-green.jsonl
- Summary: 六包真实host6与SDK-only cleanroom1通过；Core主题及方案72通过；GPUI243通过，含目录重载失败缓存反例。最终UI、签名和最新候选回归继续推进。
- Verifier: root读取实际log、JSON报告和当前源码

## EvidenceBundleDraft

- Artifact key: build23-bundle
- Type: signed-release
- Source: docs/evidence/plugin-platform/build23-bundled-tests.json
- Summary: build23默认features arm64 release，deep strict/ad-hoc与helper JIT读回通过，六包+32色资源精确归档；包内helper真实official6+recovery4通过；隔离profile首帧/独立进程重启/DB integrity/schema6通过。AX fresh permission_denied，不计系统合成/picker。
- Verifier: root执行scripts/build-app.sh及包清单/签名/真实helper/实际进程检查

## EvidenceBundleDraft

- Artifact key: official-final-ui-and-cleanup
- Type: real-app-and-cleanup
- Source: docs/evidence/plugin-platform/official-ui.json
- Summary: 六官方功能完整4流程通过，含比较末列首屏和8列文本横向滚动；主题7+独立重启1、经典窄窗浅深2通过并实看。workspace660/0/15、guest39、包内真实12通过，Clippy/fmt/Python19通过。最终四图保护5644文件、5886目录，精确删除11773过期文件，target24.407→14.186GiB。
- Verifier: root运行实际窗口/签名helper，检查render与日志；清理锁/图/identity/lsof前后重验
