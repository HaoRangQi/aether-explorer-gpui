# 文件标签圆点与配色入口开关 - Reflection

<spec-entry category="quality" keywords="tags,palettes,architecture,complexity,verification" date="2026-12-08" source="crates/aether-gpui/src/views/files/tags.rs；crates/aether-core/src/settings.rs；docs/evidence/plugin-platform/build37-ui.json">

目标已满足：文件颜色标签显示对应圆点，更多配色默认隐藏且可重新打开，build 37 已按原配置重启。原主题包 30 款颜色、分类和解析器未改，第二组参考图、Windows 与 Finder Services 沿原范围保留。

架构对齐（Architecture Alignment）：结果 aligned。标签仍由 Store 和现有 sidebar 投影提供，颜色仍由 TAG_COLORS 定义；新增 renderer 被 List、Miller、Grid 和 Home 共用。Settings 是显示偏好的唯一持久 owner，原验证、CAS、多窗广播、公开导入导出与 Workbench 快照共同携带该布尔值。关闭不进入主题修改链，旧调用者和旧数据的主题语义保持。DESIGN 与主题／插件指南已同步。

ADR 回填：Trigger yes；Suggested action skip；Baseline sync 已完成。此次是可逆的局部布尔偏好和显示复用，未改变 schema、公共 API、依赖方向或 owner，不满足另立长期架构决定的创建门槛。

复杂度增量：新增共享 renderer 59 行；Grid 498 行、List 664 行。原有 Home 833 行（+7）、Settings 1,027 行（+2）没有新职责，仅接线与字段；没有文件新跨越 800 行。最大现有源文件变更是 search_catalog 的净 +40 行，其中 36 行为回归测试。新增的条件只对应是否有颜色标签和是否显示配色库；不新增 fallback、adapter 或持久状态。净复杂度 increased-with-justification：一个用户要求的显示偏好与一个共享显示函数。治理建议 monitor，维持共享 renderer 的唯一实现，无需为了本轮拆分原有大文件。

修复与退役：旧网格紧凑状态仍强制显示副标题，导致七色标记与勾选框争抢空间；统一紧凑卡片仅显示名称，标记从图标左边缘向右排并固定紧凑位置。删除仅按已安装包显示配色库的旧条件，改由显示偏好和安装状态共同决定；保留原主题库、保存配置和主题解析，这是用户以后重新开启功能所需的正式路径。

验证中两项旧测试先失败：搜索输入的焦点通知需要落定；中途切换设置分类会让已展开控件的探针失效。测试分别等待真实焦点／退出录制，以及在初始 fixture 明确开启配色库。修正后 113 个搜索入口和完整 MD3 设置回归通过，未修改相应生产逻辑。最小网格的实际布局缺陷则由生产修复解决，并以实图和几何检查共同验证。

证据使用：直接读取本轮命令日志、JSON 报告、源码 diff 和实际截图；上一轮摘要仅用于定位既有工具会话和包。未读取或修改旧 provider transcript。工作记录与 proof bundle 整理证据，不代替功能验收。残余边界为原有外部系统权限和暂缓的 Windows；本轮所需功能、持久性与 macOS 重启已完成。

</spec-entry>
