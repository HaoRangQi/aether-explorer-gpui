# Shift 勾选框范围选择修复

<spec-entry category="debug" keywords="selection,checkbox,shift" date="2026-12-09" source="用户 Shift 多选截图；crates/aether-gpui/src/views/files/list.rs:143；crates/aether-gpui/src/state/selection.rs:20">
目标：普通勾选仍逐项增减；Shift 按当前可见排序连选锚点至端点，支持扩展、收缩和反向；Cmd+Shift 保留范围外选择。文件、文件夹混选不导航。

架构与技术：Rust、GPUI、gpui-base Checkbox。Pane.selection 和 projected.keys 继续拥有选区与顺序。基础 Checkbox.on_change 已传入 ClickEvent，但 file_checkbox 丢弃事件；文件行 press_file_entry、键盘 select_entry 和 Selection.click 已实现范围选择。仅在共享 file_checkbox 传入修饰键并调用原 Selection.click，不改基础控件、算法、持久设置或数据库。

基线：README.md 浏览手势、DESIGN.md 三视图勾选框、文件操作交互 ADR、file_checkbox、press_file_entry、shortcut_rules 的范围测试。当前 plugins/1a98387 无源码改动，仅原 5 个 .DS_Store，近期 workflow 无重叠任务。兼容普通勾选、表头三态、目录 Cmd 手势、行/键盘选择与各 Pane 独立选区。

TDD Route strict；ArchitectureReviewRequired yes。PatchShape：回调丢失修饰键；CanonicalOwner：file_checkbox；基础控件与 Selection 均已有能力。list.rs 既有渲染较长，本次在回调内增加 Shift 分派并保留单项路径，不增加状态或 fallback。

1. 在 ui_test/runner/shift_selection.rs 新增场景，在 runner.rs 注册 shift-selection。Window::dispatch_event 派发 Shift 鼠标事件，alpha.txt → beta.txt 应选中 alpha/apricot/beta，先在旧生产代码获得 RED。
2. file_checkbox 接收 event，条目 Shift 激活调用 Selection.click(key, projected.keys, event.modifiers().platform, true)，其他逻辑保持。
3. 真实场景覆盖 List/Grid/Miller 扩展、收缩、反向、已选端点、无锚点、混合行/勾选、目录、Cmd+Shift、过滤与双栏，保存实际截图。运行 list-columns、directory-gestures 和默认交互回归。
4. cargo test -p aether-gpui --lib --locked；cargo clippy -p aether-gpui --all-targets --features visual-test,ui-profiler --locked -- -D warnings；cargo fmt --all --check。默认 release 与 visual 构建通过后，scripts/build-app.sh 生成 build 47。
5. 保留 build 46 回退应用，检查签名/ZIP和隔离启动；沿原 profile 重启，保持 Settings/Registry/Workbench；保存证据并精确提交、推送 origin/plugins。

退役：Shift 不再走单项切换；普通点击保留原逐项增减。不引入第二份选区、新依赖或迁移。Windows 沿用户决定暂缓。
</spec-entry>
