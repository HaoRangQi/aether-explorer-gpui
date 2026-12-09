# 图标设置与内置默认图标 - Evidence

<spec-entry category="quality" keywords="icons,settings,plugins,verification,build39" date="2026-12-09" source="docs/evidence/plugin-platform/build39-checks.json；docs/evidence/plugin-platform/build39-ui.json；docs/evidence/plugin-platform/build39-user-startup.json">

设置 → 外观 → 图标始终提供“默认图标”；在插件页安装并启用轻彩后增加“图标－轻彩”，启用不自动选择。默认图标为 Core 内置资源，已移出插件目录与生命周期。旧 `official.icons-original` 注册项、活动引用和工作台 ID 兼容为默认，读取不写回设置。

macOS **0.1.0 build 39** 于 **2026-12-09 11:27** 沿原 profile 前台启动，PID **14428**；Settings、代码 Registry 和 Workbench 保持。交付 ZIP 为 `dist/Aether Explorer GPUI-plugins-build39.zip`，50,710,338 字节；恢复包为 `/tmp/aether-build38-before-build39.app`。

| 检查 | 结果与范围 |
| --- | --- |
| [Core](../../../evidence/plugin-platform/build39-core.log) | 381 项通过；默认非插件、保留 ID 拒绝安装、旧注册与工作台兼容、CAS、批量和持久化 |
| [runtime](../../../evidence/plugin-platform/build39-runtime.log) | 官方批量服务合同 3 项通过 |
| [GPUI 库](../../../evidence/plugin-platform/build39-gpui-lib.log) | 272 项通过，原 SVG 字节、徽标和缓存合同保持 |
| [真实 Window](../../../evidence/plugin-platform/build39-ui.json) | 7 场景、36 markers；选择、启停、多窗、第三方、批量、独立重启与 115 个设置搜索入口 |
| [Clippy](../../../evidence/plugin-platform/build39-clippy.log)／[fmt](../../../evidence/plugin-platform/build39-fmt.log) | all-targets、visual-test／ui-profiler、`-D warnings` 和格式检查 exit 0 |
| [资源](../../../evidence/plugin-platform/build39-icon-resources.log)／[release](../../../evidence/plugin-platform/build39-release.log)／[visual](../../../evidence/plugin-platform/build39-visual-final.log) | 资源与生成源一致，最终主程序、helper 和 Window 测试二进制构建通过 |
| [签名 ZIP](../../../evidence/plugin-platform/build39-macos-package.json) | arm64、ad-hoc deep strict、453 项 CRC、111 个普通文件逐字节一致；插件目录只有轻彩 |
| [两次隔离启动](../../../evidence/plugin-platform/build39-package-startup.json)／[用户启动](../../../evidence/plugin-platform/build39-user-startup.json) | 启动标记齐全，原配置、代码插件与工作台保持 |
| 文档与工作记录 | `python3 scripts/check-docs.py`、Aegis `bundle`／`check` 和 `git diff --cached --check` 均 exit 0；30 份 build 39 证据已登记并精确暂存 |

已实际查看[默认单选项](../../../evidence/plugin-platform/build39-icons-settings-default-only.png)、[轻彩选中](../../../evidence/plugin-platform/build39-icons-settings-soft-selected.png)、[900px 深色设置页](../../../evidence/plugin-platform/build39-icons-settings-narrow-dark.png)和[插件管理](../../../evidence/plugin-platform/build39-icons-plugin-manager-narrow.png)。两套真实预览和选中状态清楚，选项与管理动作无横向溢出。文件缩略图、文件夹标签着色和七色圆点继续由真实绘制断言覆盖。

保留[Core RED](../../../evidence/plugin-platform/build39-core-red.log)与[UI RED](../../../evidence/plugin-platform/build39-icons-ui-red.json)，实现后通过。[搜索首次运行](../../../evidence/plugin-platform/build39-settings-search-first-pass.json)曾等待跳转绘制超时；补充失败状态、目标边界及截图诊断后，[完整复跑](../../../evidence/plugin-platform/build39-settings-search.json)通过 14 项，未复现超时。未据此修改生产搜索行为，测试偶发超时原因尚未确认。

验收沿用同一候选的有效测试与构建证据；本次接续仅补文档和证据登记。Windows、外部 AX／系统合成／真实 picker 的既有环境依赖保持，第二组配色及 Finder Services 不属于本轮实施。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build39-checks
- Type: verification
- Source: docs/evidence/plugin-platform/build39-checks.json
- Summary: Core381、runtime3、GPUI272、7Window36markers、115搜索入口及Clippy/fmt/release通过；浅色与窄深色实图已查看；搜索首轮超时记录保留
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build39-startup
- Type: verification
- Source: docs/evidence/plugin-platform/build39-user-startup.json
- Summary: 2026-12-09 11:27原profile启动build39，PID14428；Settings/Registry/Workbench不变，签名ZIP与隔离双启动通过
- Verifier: root
