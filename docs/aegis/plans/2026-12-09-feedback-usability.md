# 文件操作与设置体验修正

<spec-entry category="quality" keywords="tasks,terminal,grid,settings,zoom,secret" date="2026-12-09" source="用户六项追加与文件视图分组截图；crates/aether-gpui/src/views/tasks.rs；crates/aether-gpui/src/views/settings/appearance.rs；crates/aether-gpui/src/views/providers/editor.rs">
目标：复制粘贴展示真实进度和可找到的完成任务；网格非媒体图标去圆形底板、放大并保持左上布局；已选择的非可执行脚本可经解释器执行；API Key 可显隐；Cmd+滚轮缩放默认开启且可关闭；返回设置保留分类、滚动和展开位置；列表/网格/分栏分别分组并统一滑条。

范围与设计：沿 Material 控件、Core Settings CAS、Pane 选区、共享 TransferManager/Store 与原终端启动 owner。列表密度保留 relaxed/normal/compact/ultra 四个存储值，仅以四档离散 MaterialSlider 表示。列表组放缩放/密度；网格组放缩放/宽高/间距/媒体尺寸；分栏组放缩放/宽高，标题和分隔线区分。新 wheelZoomEnabled 默认 true，仅限制鼠标修饰键+滚轮，不关闭键盘 +/- 或设置滑条。设置位置为窗口内临时状态，不污染用户偏好/导出/工作台。API Key 显隐只改变当前输入的 masked，关闭弹窗后恢复隐藏，不读取已保存凭据。卡片保留外形、复选框、媒体封面与标签，只去图标的圆底。

诊断：paste 入队完整但面板过滤终态、未展示 bytes；终端 scriptPath 已保存但直接 exec 0600 文件会失败；设置 keyed ScrollHandle 随页面卸载丢失。由原 owner 修复，不造任务历史第二份存储，不延时/虚构进度，不 chmod 用户脚本。

TDD Route strict；ArchitectureReviewRequired yes。root 负责设置/网格/密钥及集成；terminal_script_fix 负责原生终端脚本合同及测试；transfer_progress 负责 Core progress 与任务面板及测试。技能 dispatching-parallel-agents 明确允许独立域并行。共享 app.rs、runner.rs、翻译、INDEX、manifest、总体文档由 root 独占。所有 worker 不重启 app、不修改真实用户文件、不 commit/push。

步骤：各 owner 先读三个现有模式并最小 RED；修原 owner 后测试 GREEN。root 增真实窗口场景检查滚轮开关保存/导出与重启、三组滑条/密度、返回位置、Key 显隐/重开隐藏、网格图标几何和媒体邻居。运行终端与任务 worker 的独立场景以及 Shift 相邻回归。完成 GPUI/Core/平台定向测试、Clippy/fmt 后统一打包 build 48，签名ZIP、隔离启动并沿用户原 profile 重启；用户工作中的 build46 保持到最后统一切换。build47 已构建验收但尚未替换运行进程。

退役：完成任务被全部过滤、复制进度只显示 top-level 条目、绑定脚本总是直接 exec、设置位置只由挂载状态持有、密度按钮组和无分组尺寸混排的旧路径分别移除。原 task/history、持久密度值与已有主题/插件/用户文件保留。拼音方案已按本规范实施；Windows 继续只做源码合同与 CI 检查，不做原生 GUI 验收。仍待正式 Developer ID 候选包上的签名、公证、更新和 TCC/FDA 连续性证据。
</spec-entry>
