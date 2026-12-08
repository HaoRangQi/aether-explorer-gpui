# 文件图标插件与轻彩图标包 - Reflection

<spec-entry category="quality" keywords="icons,plugins,svg,architecture,complexity,verification" date="2026-12-08" source="crates/aether-core/src/icon_plugins.rs；crates/aether-gpui/src/views/appearance/file_icons.rs；docs/aegis/plans/2026-12-08-icon-plugins.md">

原版文件／文件夹 SVG 保留，轻彩以相同数据合同提供完整 19 类图标。安装与选择分开，用户明确“使用”才切换；禁用或卸载活动包恢复原版。照片、视频和应用真实缩略图继续优先，文件夹标签换色和文件圆点保留。

架构对齐（Architecture Alignment）：结果 aligned。Core 的 `IconPackage`、`IconRegistry` 与 SVG 校验分别拥有格式、生命周期和静态几何边界；持久化仍由 Settings／Store CAS 拥有。Workbench 只保存 ID，缺包回原版并报告，不隐式安装。官方批量操作沿既有双 CAS，不建立第二套持久状态或代码执行路径。没有数据库 schema 或新依赖。

ADR 回填：Trigger yes；Suggested action create；Baseline sync 已完成。[文件图标包决定](../../adr/implemented/feature/2026-12-08-icon-plugins.md)、DESIGN 与开发指南记录完整数据包而非宿主枚举的选择、静态 SVG 子集与兼容边界。

复杂度增量：Core 包定义 197 行、Registry 159 行、SVG 校验 114 行，GPUI 插件行 188 行；共享文件 renderer 含测试 330 行。原 Settings、Workbench、official 和 app owner 仅接字段与既有流程。每窗在设置同步点派生 Arc 包和有界缓存，文件项不解析注册表或访问磁盘；同版本不同内容也刷新缓存。净复杂度 increased-with-justification：增加一个可由第三方导入的完整能力，格式与渲染集中维护；无需为本轮拆分既有大 owner。

退役与保留：原全线程固定 SVG 缓存由每窗活动图标包缓存替代；原 SVG 源文件、类型映射、扩展名徽标和主题包不变。两套 JSON 随应用分发，生成源留在脚本中，`--check` 拒绝资源漂移。外部设置导入会去掉 bundled 来源，官方包不会覆盖同 ID 本地来源。

验证修正：RED 先确认旧 Settings 不接受 `iconPlugins`，再发现 serde 允许数组冒充 FileIcon，已补显式对象校验。首轮三视图测试直接设置页面未恢复焦点，改走真实返回文件／视图按钮并断言模式。批量预检逐包允许启动和退出，测试原来给整批固定 40 秒，现按安装数量计算等待上限；产品超时保持。另一次批量状态断言失败未捕获底层原因，记录保持，补充诊断后完整场景与独立重启通过，未据此改动生产逻辑。

搜索回归暴露了实际交互缺陷：有界等待 6 秒后输入框仍是 `focused=true`、快捷键录制仍是 `Some("copy")`，并非单纯等候不足。快速离开并返回输入框时，单独依赖异步 Focus 事件无法确保退出录制。搜索框现在在左键按下时立即取消录制，原 Focus 事件继续处理键盘聚焦；测试保持真实点击和设置零写入断言，并增加从空“我的插件”分类搜索图标、跳到官方包的检查。

证据使用：直接读取当前源码 diff、命令日志、JSON 报告与实际 Window 截图；上下文摘要用于恢复位置，未恢复或修改旧 provider transcript。外部 AX／系统合成／真实 picker 的已有权限依赖继续保留，Windows、第二组参考配色和 Finder Services 沿原范围暂缓。

</spec-entry>
