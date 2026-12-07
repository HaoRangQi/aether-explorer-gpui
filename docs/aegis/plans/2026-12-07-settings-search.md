# 设置快速搜索与定位跳转

<spec-entry category="arch" keywords="settings,search,navigation,anchor" date="2026-12-07" source="用户设置标题下搜索与跳转截图；既有设置搜索可行性研究；crates/aether-gpui/src/views/settings.rs">

目标：在设置侧栏标题下常驻搜索框，主区显示匹配设置、分类路径与结果数量；点击或上下键选择后 Enter 跳转。清空和 Escape 返回正常设置，设置页 Cmd/Ctrl+F 聚焦搜索。搜索不保存配置、不改选区或文件搜索、不联网。

架构：Rust／GPUI。`settings/search_catalog.rs` 持有静态设置描述、匹配排序与实际安装状态过滤，`settings/search.rs` 持有窗口内查询、选择、待定位与短暂高亮。复用原 InputState、Material SearchField 和 ScrollHandle。生产锚点由现有设置行／区域的布局回调提供，跳转沿原分类编号并展开高级颜色等区域；不读取 ui_test::BOUNDS。

基线：[设计约定](../../../DESIGN.md)、[build32 壁纸开关](2026-12-07-wallpaper-toggle.md)、`settings/presentation.rs`、`settings/numeric.rs`、`settings/text_edit.rs`、`gpui-base::ElementExt::on_prepaint` 和现有字体搜索订阅。原分类 0–8、设置保存与现有展开行为保持。

验证与任务（TDD Route: strict；ArchitectureReviewRequired: yes）：

1. 匹配 RED：中文、英文大小写、多词、空查询、结果稳定且不重复、动态材质可用性与插件入口；再最小实现索引。`cargo test -p aether-gpui --lib search_catalog --locked`。
2. 将设置搜索输入加入原 form 与订阅。结果点击清查询、切分类、展开目标并沿产品 ScrollHandle 定位；高亮约 3 秒，只改变视图状态。已有开关／数值／文本／颜色行共享锚点，特殊区域显式接入，不复制 renderer。
3. 真实 Window 覆盖中文壁纸、英文关键词、颜色隐藏项展开、跨分类、快捷键、零结果、Escape、上下键／Enter、宽窄浅深，以及搜索和跳转零设置写入；遍历可用索引验证目标锚点可见。已有设置场景回归，实看最终画面。
4. `cargo test -p aether-gpui --lib --locked`、全目标 visual-test／ui-profiler Clippy、fmt 和文档检查；默认 arm64 release build33 签名，隔离启动后沿原用户 profile 重启。保留 build32 的壁纸开关与 Finder Services 只读结论，按先前交付方式提交推送。

复杂度与边界：索引和交互各自独立 owner，Settings/app 只接字段、订阅及已有 FocusSearch 分支。不新增数据库、并行菜单或通用搜索框架。动态功能缺失时给插件入口；隐藏于当前材质来源的参数不声称可直接编辑。退役“只能逐分类人工找设置”的限制，保留原分类入口。

</spec-entry>
