# 图像信息插件与真实输入开发回验 - Reflection

<spec-entry category="quality" keywords="plugins,image-info,csv,bom,discovery,verification,cleanup" date="2026-12-06" source="docs/evidence/plugin-platform/build24-development.json；crates/aether-gpui/src/views/plugins/runtime.rs；crates/aether-gpui/src/views/plugins/results.rs；examples/plugin-data-preview/src/parser/csv.rs">

目标已满足：沿公开 SDK 独立完成第七款功能，再在外部开发和实际应用中修复三类真实问题，交付 macOS build 24；没有把 Windows 暂缓或原生系统权限依赖冒充通过。

CSV 的规范化应在入口统一完成。仅让严格校验器识别 BOM，仍受第三方 parser 首次 Read 分块影响；先用单字节 Reader 反例区分两层，再移除完整起始 BOM，原严格语法与 typed 错误保持。未增加双份 BOM 状态机。

插件的补丁版本迫使实际安装路径暴露缺口。目录只是纯投影，不应按 ID 隐藏不同版本，也不应擅自把随附版本解释成更新。现保留明确手动入口，真正替换仍归 Runtime／Core，实际验证清授权、停用和回退。表头问题则属于共同布局 owner，只分离标题与调宽控件，没有新列宽状态或表格平台。

架构对齐：API 0.1／WIT 与文件、任务、权限、Store 唯一 owner 未变；新算法仅位于 guest。ADR Action 为 amend 原平台记录，不新建架构决定；DESIGN 和公开指南已同步，独立 SDK-only 构建、修改标题的包内实际运行证明依赖方向。新图像生产文件 41／103／81 行；runtime 621→661、结果视图 430→450，主要为局部投影／布局与回归，长渲染函数继续监控，新增功能仍放独立 owner。

修复与退役已闭合：旧 BOM 字节入口、按 ID 整项隐藏、标题按钮同行挤压均删除；无新自动升级、权限继承、fallback 或 adapter。清理只依据各用途最新成功图与文件身份，保留占用文件和全部目录。中途 4,893 文件约 7.21 GiB、最终 3,427 文件约 4.92 GiB 的结果均读回；只有新包测试和重启通过后才退役 build 23 ZIP。

验证为 B 级信心：workspace 660／0／16、GPUI 七完整流程和已查看画面、18 项签名 helper 组件检查、12 CSV native、11 图像 native、Clippy／fmt／Python，以及签名归档和默认进程重启共同覆盖本轮结果。16 项 workspace 忽略中的 12 个组件夹具已单独执行，其余四项仍按原环境边界保留；外部 AX／系统合成／真实 picker 尚无新的权限通过，正式发行的 Developer ID／notarization 也未执行。停止状态为本切片 done，不声称所有未来插件问题已穷尽。

</spec-entry>

Method Pack output does not grant completion authority.
