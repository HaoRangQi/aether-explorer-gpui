# 文件标签圆点与配色入口开关 - Evidence

<spec-entry category="quality" keywords="tags,palettes,verification,build37" date="2026-12-08" source="docs/evidence/plugin-platform/build37-checks.json；docs/evidence/plugin-platform/build37-ui.json；docs/evidence/plugin-platform/build37-user-startup.json">

文件颜色标签圆点与“显示更多配色”默认关闭已随 macOS build 37 交付。**20:35** 沿原 profile 前台启动，PID **26220**，下载目录打开，完整 Settings、代码插件 Registry 和工作台记录保持。ZIP 为 `dist/Aether Explorer GPUI-plugins-build37.zip`，50,591,252 字节；build 36 恢复包位于 `/tmp/aether-build36-before-build37.app`。

| 检查 | 结果与范围 |
| --- | --- |
| [Core](../../../evidence/plugin-platform/build37-core.log) | 38 项通过：显示偏好 4、设置验证 18、工作台 16；含旧 profile、错误类型、重启、导入导出与主题保留 |
| [GPUI 库](../../../evidence/plugin-platform/build37-lib.log) | 270 项通过，含隐藏库搜索目标与开关索引 |
| [Window](../../../evidence/plugin-platform/build37-ui.json) | 5 场景／31 markers 通过；真实鼠标事件、键盘与实际绘制，设置目录遍历 113 个入口 |
| [Clippy](../../../evidence/plugin-platform/build37-clippy-final.log) 与 fmt | Core／GPUI all-targets、visual-test／ui-profiler、`-D warnings` 及 `cargo fmt --all -- --check` 均 exit 0 |
| [release](../../../evidence/plugin-platform/build37-release.log) 与 [visual](../../../evidence/plugin-platform/build37-visual-regression.log) | 默认 features 主程序／helper，以及最终测试二进制构建通过 |
| [签名包](../../../evidence/plugin-platform/build37-macos-package.json) | arm64、ad-hoc deep strict、448 项 ZIP CRC 和 110 个普通文件逐字节比对通过 |
| [两次启动](../../../evidence/plugin-platform/build37-package-startup.json) | 用户数据库隔离副本中连续启动，四项启动标记齐全，配置记录不变 |
| [用户重启](../../../evidence/plugin-platform/build37-user-startup.json) | 仅替换目标应用，沿原 profile 启动 build 37，原配置保持 |
| 文档与 Aegis | `python3 scripts/check-docs.py`、proof bundle 与 workspace check 均 exit 0，计划索引已补齐 |

实际查看列表、Miller、浅深网格、50% 网格七色标记、首页最近文件、窄窗开关与隐藏后的外观页。[最小网格截图](../../../evidence/plugin-platform/build37-tag-marks-grid-dark-50.png)确认标记完整且避开勾选框；[开关截图](../../../evidence/plugin-platform/build37-palettes-switch-off-narrow.png)与[隐藏后截图](../../../evidence/plugin-platform/build37-palettes-hidden-selected-theme.png)确认入口消失且原主题仍生效。

首次失败报告保留，最终结果记录修正后的完整回归。外部 AX／系统合成／真实 picker 延续原有权限依赖，未计为通过；Windows 与第二组参考图暂缓。可信度 B：本轮功能、应用内部实际窗口与签名包已验，外部系统路径保留明确边界。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build37-checks
- Type: verification
- Source: docs/evidence/plugin-platform/build37-checks.json
- Summary: Core38、GPUI270、5场景31markers、Clippy/fmt/release和实际截图通过
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build37-startup
- Type: verification
- Source: docs/evidence/plugin-platform/build37-user-startup.json
- Summary: 20:35原profile启动build37，PID26220，Settings/Registry/Workbench保持
- Verifier: root
