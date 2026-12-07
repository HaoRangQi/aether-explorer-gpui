# 壁纸独立开关 - Evidence

Settings 18 项与 Workbench 16 项通过；默认 GPUI lib 263 项通过。全目标 visual-test／ui-profiler Clippy、fmt、默认 arm64 release、deep strict 签名、448 项 ZIP CRC 及普通文件内容比较通过。机器汇总见[build32-checks](../../../evidence/plugin-platform/build32-checks.json)。

[7 个真实 Window 场景共 38 个 markers](../../../evidence/plugin-platform/build32-ui.json)包括真实开关点击、普通／折射关闭与恢复、50% 模糊保留、资源退回固定 SNAPSHOT_OVERHEAD 且零纹理、深色窄窗和独立进程恢复。实看[开关关闭](../../../evidence/plugin-platform/build32-wallpaper-switch-off.png)、[关闭后的主题文件区](../../../evidence/plugin-platform/build32-wallpaper-disabled-files.png)及[重启后恢复](../../../evidence/plugin-platform/build32-wallpaper-reload-on.png)。场景使用隔离 profile、GPUI 实际 Window 输入和内部 render；不将其计作外部 AX 或系统合成验收。

[签名包隔离双启动](../../../evidence/plugin-platform/build32-package-startup.json)与[用户默认 profile 重启](../../../evidence/plugin-platform/build32-user-startup.json)通过。2026-12-07 20:26 由 LaunchServices 沿原 profile 启动 PID 47065，下载文件区打开，Settings、代码插件与工作台原行及 revision 不变。新包 50,566,617 字节；build 31 回退包保留在 `/tmp/aether-build31-before-build32.app`。

架构对齐：沿既有 Settings、load_wallpaper 和 configured_glass 接线，无新 loader、cache、adapter 或派生状态；原玻璃 ADR 和 DESIGN 已同步。现有较长 Settings/app owner 只增加字段声明和匹配键，未引入新的长函数。原生玻璃、显式颜色、旧 profile、工作台和多窗口原广播合同保持。2048 缓存、1× 折射及系统权限依赖保留，Windows 继续暂缓。

[构建产物退役](../../../evidence/plugin-platform/artifact-cleanup-build32.json)按当前成功图与打开文件身份精确删除 1,639 个旧普通文件，回收 2,524,073,984 字节占用；5,927 个当前文件及 7,495 个目录保持。build 32 ZIP 验证后已退役旧 build 31 ZIP，当前 app 与 build 31 回退包保留。

## EvidenceBundleDraft

- Artifact key: toggle-red
- Type: test
- Source: /tmp/aether-build32-wallpaper-panel-red.json
- Summary: 真实 Window 已加载壁纸后新增开关设置被拒绝；Core 默认布尔回归同期 RED，确认缺少独立启用状态。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: toggle-green
- Type: test
- Source: /tmp/aether-build32-core-green.log
- Summary: Settings18与Workbench16通过；263 GPUI库和全target visual-test/ui-profiler Clippy通过；真实开关4+独立重启2已通过，相关壁纸/材质回归继续。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build32-delivery
- Type: test
- Source: docs/evidence/plugin-platform/build32-checks.json
- Summary: 34项Core、263项GPUI、7个Window共38markers和Clippy/fmt/release/签名ZIP通过；隔离双启动及用户原profile重启build32，设置/插件/工作台保持。
- Verifier: root
