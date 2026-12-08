# 工具栏收纳与常驻更多入口 - Reflection

<spec-entry category="learning" keywords="toolbar,overflow,focus,menu,verification" date="2026-12-08" source="crates/aether-core/src/settings/toolbar.rs；crates/aether-gpui/src/views/chrome/toolbar/actions.rs；docs/evidence/plugin-platform/build36-checks.json；docs/evidence/plugin-platform/build35-ui.json">

结果：关闭工具栏开关后，13 项工具按原顺序收进“更多文件操作”；More 常驻不可关闭。工具仍使用原动作、权限、快捷键、排序和持久同步，设置明确说明规则。六组配色经用户反馈重新分配后，最终交付为 build 36，12:44 沿用户原 profile 启动 PID 42496，配置保持。

验证：build 36 Core 368、GPUI 272 全部通过。工具栏生产代码未变，复用 build 35 的 toolbar-layout 14、reload 1、tooltips 4、native-experience 9 markers；与 build 36 新跑主题 5 场景／20 markers 合为 9 场景／48 markers，报告区分来源。实际收纳后快速前往、暂存区、任务、插件、排序、预览、隐藏文件、新建标签、多窗与独立重启均已验证；设置说明和全部收纳菜单已实看。Clippy、fmt 通过；默认 release 复用 build 35，build 36 的签名 ZIP 和双启动重新验证。build 35 配色视觉已被用户否定，其工具栏有效证据保留。

原因与修正：单纯隐藏按钮会使功能失去入口，且旧 JSON 可隐藏 More。Core visible／overflow 两个互补投影修复所有消费者，JSON 继续原样读写。真实场景发现隐藏的新建标签触发器随菜单消失后失去焦点，原 quick_create 完成后恢复文件区焦点，快捷键回归通过。原生标签夹具选中文件却保持 Directory 目标，已在直接菜单调用前设为 Selection；生产原生菜单未改。

测试保留原 RED：菜单根节点在 AX 树中但不属于测试元素查询，收纳交互改用实际生产几何；候选启动与窗口输入串行，避免焦点争用。菜单自定义项高度仍为设计单位，由 MaterialMenu 内部 rem 缩放，未再次乘字体比例。

架构对齐：原 ToolbarLayout 拥有布局，原 action renderer 同时服务工具栏与收纳菜单；任务 Popover 和排序 MenuPopup 保持各自 owner。没有新状态机、schema 或依赖。退役全部隐藏即移除整组和允许 More 消失的有效语义；旧 hidden.more 为导入和工作台兼容保留，无新增迁移。DESIGN、原工具栏计划、README、中英法俄文案及插件平台 ADR 已同步。

复杂度：toolbar/actions.rs 131→203 行，主要是共用呈现 helper 与原 match 分支；最长渲染函数约 150 行，按已有动作分支组织，未来动作仍由各自 owner 实现，建议 monitor。新 toolbar_overflow.rs 37 行，Core toolbar.rs 112→119 行；生产文件无新增超过 800 行。合并分支保留具体控件状态，避免通用命令框架。

功能与交付验收目标 satisfied，置信度 B。Finder Services 仅研究，Windows 暂停；外部 AX／系统合成／真实 picker 的权限依赖保持。提交和远程读回结果由 canonical work_state 记录。

</spec-entry>
