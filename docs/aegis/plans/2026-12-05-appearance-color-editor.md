<spec-entry category="arch" keywords="appearance,color-editor,palettes" date="2026-12-05" source="用户三项外观反馈；DESIGN.md；crates/aether-gpui/src/views/settings/colors.rs">

Goal：保存、重置和已保存配置选择位于高级颜色下方；用二维色盘、彩虹色相条、棋盘透明度条替换四条普通滑块；应用配置同步所有色样和打开的调色器。
Architecture：Settings 继续是唯一持久状态，窗口局部 HSV 草稿只负责交互；松手提交一次，键盘每步提交。当前配置由强调色和全部 15 项覆盖与快照比较派生，不增加 active ID。复用现有配色保存、同名替换、删除、批量验证和主题解析。
Tech Stack：Rust、GPUI canvas、gpui-base Slider、既有 Material 控件。
Baseline/Authority Refs：053b816；DESIGN.md；colors/presets.rs、numeric.rs、catalogs.rs、theme_preview.rs、settings_controls.rs 的现有模式。当前只有 5 个既有 .DS_Store，预览窗口和配置保留。
Compatibility Boundary：六位强调色、RGBA 覆盖、null 恢复主题、旧配色、导入导出、透明玻璃快捷操作不变。内置预设继续只换 seed 并保留覆盖。Windows 旧审查继续暂停。
Verification：appearance-color-editor 实际窗口旅程先 RED 再 GREEN；HSV 边界和配色匹配单测；旧 settings-controls、md3-settings、appearance-transparency 消费路径更新；宽窄及浅深截图、宿主与 Windows 构建、fmt、Clippy 和文档检查。

## 编辑边界与顺序

TDD Route：strict。ArchitectureReviewRequired：true。Pre-Edit Complexity：colors.rs 现有长 renderer 分离为行展示、草稿状态、二维色盘及彩色条；catalogs.rs 只保留内置库，新增 palettes.rs 承载保存配置呈现。Settings 无新增持久 owner，所有外部修改按 source 同步草稿。黑色/灰色时保留交互中的色相。

1. 新增 runner/appearance_color_editor.rs 并注册场景。窗口不展开“更多配色”即能定位保存；展开高级后可操作二维色盘；运行宿主 build 与新场景确认旧布局失败。
2. 实现窗口局部 HSV 状态、二维平面和 Hue/Alpha 彩色轨道。支持指针拖出边界、释放、键盘；主题恢复/配置选择同步值。新增 HSV 转换角点及往返测试。
3. 把保存/重置及配置列表移至高级颜色下方。每项显示名称、多色色样和选中状态；当前值不匹配保存快照时显示未保存。测试缺失项恢复 null、alpha 保留、同名替换和删除。
4. 更新既有窗口场景的 HSL 操作及折叠断言；运行新旧针对性场景并看实际截图，修复交互与布局缺陷。构建命令：`cargo build -p aether-gpui --features ui-profiler --locked --quiet`；窗口用独立 AETHER_GPUI_DATA_DIR 和 `AETHER_UI_SCENARIO=appearance-color-editor`；Windows：`cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet`。
5. 同步 DESIGN 与验收证据，精确本地提交、不 push；保留用户配置刷新预览窗口，仅保留最新两平台二进制并清理 Cargo 缓存。

Retirement：删除旧 HSL 四滑块 UI 与对应窗口操作，删除“更多配色”中的保存入口。保留既有 schema 和保存/批量校验链。风险主要是拖动草稿被外部同步覆盖、释放丢失或重复保存，以及切换配置后已展开控件仍显示旧值，均通过真实窗口交互验证。

</spec-entry>
