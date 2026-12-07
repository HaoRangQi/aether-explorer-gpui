# 侧栏设置归位与工作台方案排版 - Evidence

<spec-entry category="quality" keywords="settings,plugins,language,theme,font,scrollbar,macos" date="2026-12-07" source="docs/evidence/plugin-platform/build29-checks.json；docs/evidence/plugin-platform/build29-ui.json；docs/evidence/plugin-platform/build29-user-startup.json">

本轮从 `plugins/45a70e4` 继续交付 macOS build 29。侧栏编辑迁入外观，工作台表单对齐；菜单与法俄语言成为声明式插件，勾选子集经原审阅／双 CAS 启停。明确选色替换旧细节，随后细调优先；中国色 0.3.0 的 12 款传统色拉开浅深背景差异。字体按需搜索、失效最近记录置灰、连续滚动条稳定性同时完成。

workspace 791 passed／0 failed／25 ignored；最后生产修复后的 GPUI lib 262 passed／0 failed。最终 Clippy、fmt、release、deep strict 签名、ZIP CRC 和普通文件逐字节检查通过；29 项包内 helper 检查覆盖当前及旧 API 组件。详细结果见[检查汇总](../../../evidence/plugin-platform/build29-checks.json)。实际 Window 覆盖四语言及重启、六类安装／子集／取消、主题切换、字体输入和内部滚动、原生菜单、平台任务、侧栏工作台恢复、不可用记录与 12 帧连续滚动；[场景报告](../../../evidence/plugin-platform/build29-ui.json)保留逐项 markers。

真实使用修复字体搜索事件阶段误用绘制状态 API、可更新插件的重复 AX ID，以及搜索提示／文件类型的语言刷新。过时的设置网格测试按实际四组颜色校正，允许只有一行的三列分组；翻译文本没有 AX label 时从原消费者读回并检查实际截图。平台迟到结果测试使用 8 MiB 文件，2.93 秒完成并保持导航；此前 16 MiB 场景在约 12.98 MiB 时流关闭，未证明具体 trap，也不声称解决插件容量限制。

[新包](../../../evidence/plugin-platform/build29-macos-package.json)为 arm64 默认 features、ad-hoc 签名，包含法俄各 1,093 条消息。[隔离双启动](../../../evidence/plugin-platform/build29-package-startup.json)与[默认用户 profile 替换](../../../evidence/plugin-platform/build29-user-startup.json)验证首帧、原生窗口、schema 7、数据库完整性和原设置／插件／工作台保持；新进程由 LaunchServices 持有。旧产物按[当前成功图清理](../../../evidence/plugin-platform/artifact-cleanup-build29.json)，退役范围见[dist 记录](../../../evidence/plugin-platform/build29-dist-cleanup.json)。

全局设置搜索仅研究；壁纸研究已写进应用内操作指南，说明 18% 混色、不透明文件区、独立 alpha、2048 缓存与 1× 折射。合成引擎未改。外部 AX／系统合成／真实 picker 仍依赖权限恢复；Windows 构建、打包和验收继续按用户要求暂停。

ArchitectureAlignment：Settings、Store、Registry、TransferManager 与平台菜单仍为原 owner。语言复用 languageOptions，菜单保留 bool 兼容；没有新表、新执行宿主或翻译存储。旧全开 UI、插件页侧栏编辑、滚动外层透明度已退役，兼容 API 和 imported 语言保留。新语言／菜单模块各 249／248 行，批量 UI 243 行，外观 765 行；既有 settings.rs 995→1023 行、app.rs 1487→1500 行只承接对应验证和接线，新增颜色／语言规则拆入已有 settings 子目录。home.rs 811→826 行仅改最近记录表现；没有生产文件新跨越 800 行。长渲染函数继续监控，不为本次交付增加额外框架或拆分任务。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build29-candidate
- Type: verification
- Source: docs/evidence/plugin-platform/build29-checks.json
- Summary: workspace791/0、最终GPUI262/0、Clippy/fmt、19个Window场景104markers、签名helper29/0、arm64签名ZIP、隔离双启动和默认profile替换通过；截图已实看，旧产物已精确清理
- Verifier: root
