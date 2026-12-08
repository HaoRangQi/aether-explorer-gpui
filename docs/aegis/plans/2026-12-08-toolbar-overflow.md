# 工具栏收纳与常驻更多入口

<spec-entry category="arch" keywords="toolbar,overflow,menu,visibility" date="2026-12-08" source="用户2026-12-08工具栏截图反馈；DESIGN.md:37；crates/aether-core/src/settings/toolbar.rs；crates/aether-gpui/src/views/chrome/toolbar/actions.rs">

目标：工具栏开关关闭后把原工具收纳进“更多文件操作”，更多入口始终可见且不可关闭。保留顺序、原功能、权限与快捷键。Finder Services 本轮只回顾此前可行性结论，不实施。

架构与技术：Rust Core ToolbarLayout 继续唯一拥有 order／hidden，visible 投影始终包含 More，overflow 投影按已保存顺序返回其他隐藏项。旧 hidden 含 more 的 JSON 原样可读写，More 的隐藏记录在有效投影中忽略，不新增迁移或 schema。GPUI 设置与更多菜单消费同一投影，原 toolbar action renderer 可输出带名称的收纳控件，任务和排序继续复用现有 Popover／MenuPopup，不建立新状态 owner。

基线与授权：用户已经明确说明关闭等同于移到更多及 More 不可关闭；当前 plugins/8a5d6a3、build 34 正在使用。DESIGN.md 工具栏约定需同步。核对了原工具栏按钮、操作菜单及任务／排序弹层三类既有模式。修复目标由用户直接确定，无待选产品规则。

兼容边界：Settings CAS、public JSON、WorkbenchProfile、文件动作权限与快捷键入口保持；More 可以排序。旧隐藏 More 的配置不会使其消失。新建标签保持原单／双击语义；任务、插件、暂存区、排序／分组和预览均可从收纳入口使用。文件右键菜单保持独立目录。

复杂度：Core toolbar.rs 113 行、设置 toolbar.rs 131 行、动作 actions.rs 132 行、toolbar.rs 598 行；本轮沿各自模块原地调整，小型展示 helper 由 toolbar action owner 持有。菜单仅接收收纳组，无新依赖、schema、通用路由或额外持久状态。退役“全部隐藏移除整个动作组”和允许 More 关闭的语义。

TDD Route: strict；ArchitectureReviewRequired: yes。先补 Core 回归并运行 `cargo test -p aether-core --test toolbar_layout --locked` 观察旧行为 RED，再补 visible／overflow 的最小投影实现；覆盖重复／非法输入仍原子拒绝、旧 JSON、Store 重启、公开导入和工作台应用。

实施与验证：
1. Core tests 验证全部 hidden 仍显示 More、overflow 排除 More 且保留排序；旧数据不被隐式改写。运行上述定向测试。
2. 提取原 toolbar button 展示／回调共用，普通工具栏保持 icon-only，更多里用带名称的 MaterialButton。任务和排序复用同一 trigger 容器；更多菜单按 overflow 添加收纳组，已有同义文件动作避免重复。
3. 设置说明“关闭后收纳到更多，更多始终显示”，More 行以“始终显示”替代开关；中英法俄文案、README／DESIGN 同步。
4. 更新 toolbar-layout 真实 Window 场景：隐藏全部13项仍有 More，逐项收纳且正确打开快速前往／暂存区／任务／插件／排序，预览和隐藏文件可切换；显示后移出收纳组，独立重启保留。实看设置和更多菜单的窄窗截图。继续原菜单和设置回归。
5. `cargo fmt --all -- --check`、GPUI lib、visual-test／ui-profiler 全目标 Clippy 与默认 arm64 release；签名候选隔离启动后交付下一版。只提交本任务文件，按既有授权正常推送 origin/plugins。

修复范围与退役：有效投影必须在 Core 修复，不能只禁用一个开关；原具体工具继续由已有消费者处理。保留旧隐藏字段的理由是备份和工作台格式兼容，其 More 值不再生效。Finder Services、Windows 和外部系统权限依赖保持原范围。

</spec-entry>
