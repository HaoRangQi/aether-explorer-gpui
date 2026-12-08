# 文件图标插件与轻彩图标包 - Evidence

<spec-entry category="quality" keywords="icons,plugins,verification,build38" date="2026-12-08" source="docs/evidence/plugin-platform/build38-checks.json；docs/evidence/plugin-platform/build38-ui.json；docs/evidence/plugin-platform/build38-user-startup.json">

原版图标保留并新增轻彩完整包，已随 macOS build 38 交付。**22:05** 沿原 profile 前台启动，PID **98585**，完整 Settings、代码 Registry 与工作台保持。使用入口为“设置 → 插件 → 文件图标 → 轻彩 → 安装 → 使用”；默认仍是原版，可随时恢复。ZIP 为 `dist/Aether Explorer GPUI-plugins-build38.zip`，50,701,619 字节；build 37 恢复包为 `/tmp/aether-build37-before-build38.app`。

| 检查 | 结果与范围 |
| --- | --- |
| [Core](../../../evidence/plugin-platform/build38-core.log) | 379 项通过；包校验、原子更新、CAS、外部导入、Workbench 缺依赖与官方批量合同 |
| [runtime](../../../evidence/plugin-platform/build38-runtime.log) | 官方批量服务合同 3 项通过 |
| [GPUI 库](../../../evidence/plugin-platform/build38-gpui-lib.log) | 272 项通过，含原版 SVG 字节、徽标和同版本内容更新缓存 |
| [Window](../../../evidence/plugin-platform/build38-ui.json) | 8 场景／40 markers；真实点击、绘制和独立进程重启；114 个搜索入口可视且零配置写入 |
| [Clippy](../../../evidence/plugin-platform/build38-clippy.log) 与 [fmt](../../../evidence/plugin-platform/build38-fmt.log) | Core／runtime／GPUI all-targets、visual-test／ui-profiler、`-D warnings` 与格式检查 exit 0 |
| [release](../../../evidence/plugin-platform/build38-release.log) 与 [visual](../../../evidence/plugin-platform/build38-visual-final.log) | 最终默认 features 主程序／helper 与 Window 测试二进制构建通过 |
| [资源](../../../evidence/plugin-platform/build38-icon-resources.log) | 原版／轻彩 JSON 与生成源一致，原 SVG 不变 |
| [签名包](../../../evidence/plugin-platform/build38-macos-package.json) | arm64、ad-hoc deep strict、455 项 ZIP CRC 和 112 个普通文件逐字节一致 |
| [两次启动](../../../evidence/plugin-platform/build38-package-startup.json) | 最终签名包沿用户数据库隔离副本启动，启动标记齐全、配置保持 |
| [用户重启](../../../evidence/plugin-platform/build38-user-startup.json) | build 37 → 38，沿原 profile 启动，设置／代码插件／工作台记录不变 |
| 文档与 Aegis | `scripts/check-docs.py`、proof bundle 与 workspace check 通过，证据资源已登记 manifest |

实际查看原版与轻彩、浅深网格、深色 List／Miller、标签着色和窄窗插件管理；[轻彩网格](../../../evidence/plugin-platform/build38-icons-soft-grid-light.png)与[管理页](../../../evidence/plugin-platform/build38-icons-plugin-manager-narrow.png)展示真实包内容。[搜索焦点反例](../../../evidence/plugin-platform/build38-settings-search-focus-red.json)推动同步取消录制修复，最终场景确认快捷键未被误保存；[最小网格](../../../evidence/plugin-platform/build38-tag-marks-grid-dark-50.png)确认七色标记完整。

初次失败与最终通过报告分别保留。未变化的图标主体、批量与库测试证据继续有效；最后的搜索交互修正由完整搜索 Window 场景、Clippy 和重建 release 覆盖。外部 AX／系统合成／真实 picker 延续已有权限依赖，Windows 和第二组参考图暂缓；本轮内部窗口与 macOS 交付已完成。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build38-checks
- Type: verification
- Source: docs/evidence/plugin-platform/build38-checks.json
- Summary: Core379、runtime3、GPUI272、8场景40markers、114搜索入口及Clippy/fmt/release通过；实图已查看
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build38-startup
- Type: verification
- Source: docs/evidence/plugin-platform/build38-user-startup.json
- Summary: 22:05原profile启动build38，PID98585；Settings/Registry/Workbench不变，签名ZIP与隔离双启动通过
- Verifier: root
