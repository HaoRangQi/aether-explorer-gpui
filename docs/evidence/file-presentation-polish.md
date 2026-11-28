# 文件呈现修复记录

日期：2026-11-28（Asia/Shanghai）。本记录只覆盖文件区、文件图标与右侧检查器。源码已冻结，等待 root 统一 cargo 构建和原生窗口验收；本子任务没有执行 cargo、重启用户应用或使用 CUA。

## 对照依据

已阅读 `PRODUCT.md`、`DESIGN.md`，完整阅读原 `files.rs`、`preview.rs`、`appearance.rs` 和 `state/projection.rs`。旧版只读参考包括 `src/components/FileTypeIcon.tsx`、`src/lib/file-icon.ts`、`src/components/explorer/FileItemRenderer.tsx`、`PreviewPanel.tsx` 与 `explorer-utils.ts`。已查看用户提供的三张对照图片：网格、预览和日期。

设计仍消费现有炭灰 surface roles（背景 #292927），没有修改全局主题、seed、用户设置值、toolbar 或侧栏。原版蓝色文件夹和类别色属于文件身份，不随 UI seed 改成绿色线框。

## 具体实现

- `views/appearance/file_icons.rs` 与 `appearance/assets/`：原版五层蓝色文件夹路径逐条复用；原版十种 FinderBadge 形状与配色复用，扩展名标签由原生 GPUI 文本绘制；其余八个图标复用原版引用的 Lucide 0.546.0 矢量。19 个 SVG 编译嵌入，缓存每种矢量的 `Arc<Image>`，无需网络或运行期资源路径。Lucide 许可与来源放在该 assets 目录。
- `views/appearance.rs`：媒体和应用继续使用原有受限后台缩略图服务、并发槽、revision key 和 generation 淘汰；小图请求 256px，大预览请求服务已支持的 512px。失败或等待时使用不超过 80dp 的旧版类别图标。新增检查器、Miller 横向、表格横向的持久滚动句柄与检查器默认应用名缓存，全部由既有 `VisualAssets` 拥有，无 app 字段或新依赖。
- `views/files/grid.rs`：从 `files.rs` 抽出网格呈现，保留原 `GridMetrics`、虚拟行、几何与 pointer 命中记录。普通卡片使用可辨的 surface container、边框、圆形图标底；名称、类型/大小、精确修改日期分层左对齐。100–135dp 小卡片使用紧凑布局，保留可读名称及类型/大小；常规卡片显示秒级日期。自定义 `colorPanelBg` 仍优先。
- `state/projection.rs`：日期精确到 `%Y-%m-%d %H:%M:%S`；最近七天显示“刚刚／今天／昨天／N 天前”，按本地日历边界计算；英文界面显示对应英文。未来或缺失时间不误标为“刚刚”。同时避免超范围时间戳的截断转换。
- `views/files.rs`：列表日期与相对时间在同一固定日期列内分两行；名称、日期、大小、类型表头与内容保持相同宽度。列表最小表宽 560dp，在窄窗口和打开检查器时通过真实横向滚动保留列，不把名称挤没；表头与行同步横滚，竖滚动条留在可见 viewport。列表、网格、Miller 每列与分栏横向均使用 gpui-kit `Scrollbar`，直接连接实际滚动句柄，`Always` 模式仅在溢出时有可拖动 thumb。
- `views/preview.rs`：检查器宽 336dp；图片使用 248dp、`min_h`、`flex_shrink_0` 的预览区，PDF/媒体保留原生附件，文本显示一块内容预览。三类内容只选一个，不再在实际预览下追加重复大图标卡。无可呈现内容的文件只显示一块 112dp 类别图标区。名称、类型、大小、磁盘占用、修改/创建/添加/上次打开日期、位置和 LaunchServices 默认应用可读；打开方式按钮进入现有真实应用选择/设为默认流程。详情与动作整体可滚动，预览不会被详情压成黑条，换选择时滚动回顶部。
- `views/preview/actions.rs`：新增真实“复制到…”目录选择→既有 operation prepare/确认流程；重命名、Trash、Quick Look、Finder、收藏、标签、打开、终端均调用既有 `run_file_action`。启用状态来自统一 `file_actions`，不绕过既有能力检查和确认对话框。复制到另外检查本地来源和 copy capability。
- 菜单协作接线：文件区调用 `build_context_menu`，键盘入口用 `handle_file_key_down`；空白右键在 capture 阶段依据真实 row bounds 清 selection，发生在 Material 菜单 bubble 消费事件之前。行右键选择完成后和空白右键打开前刷新 `refresh_sidebar_tags` 缓存，两种菜单模式都覆盖。原 native 行 stop propagation 保留；Material 行继续向库内触发器传播，避免无条件 stop 导致菜单不打开。

## 已保留的事件与状态

静态比较原文件与 `files.rs`+`files/grid.rs`：所有 row/card `.on_drag`、external drag payload、folder drop target 与 activation `.on_click` 的函数体在去除格式空白后完全相同。ListBoxOption role、活动项条件和 `rows.borrow_mut().insert(row_key, bounds)` probe 数量与原版一致。左键选择、Cmd/Shift 参数、双击激活、Miller 目录激活、marquee、键盘 focus owner、内部/外部拖放和现有 scroll anchor/prepare_scroll 未被样式重建。

有意变化只有上述空白菜单/缓存接线与键盘 handler 名称；原行 native 菜单选择和 stop 逻辑保留。没有编辑 `chrome.rs`、sidebar、`toolbar.rs`、`file_actions.rs`、`views/mod.rs`、`app.rs`、全局 theme、vendor 或旧版源码。

## 本地验证结果

1. `rustfmt --edition 2024 --check`：7 个受影响 Rust 模块全部通过，退出 0（`files.rs`、`files/grid.rs`、`preview.rs`、`preview/actions.rs`、`appearance.rs`、`appearance/file_icons.rs`、`state/projection.rs`）。
2. Python XML 验证：19/19 SVG 可解析，viewBox 和节点存在；文件夹全部五条 path 的 geometry、fill 与 opacity 与原版 TSX 去空白后完全一致。
3. 纯 `rustc --test`：从实际 `icon_spec` 和其单元测试抽取为独立 harness，嵌入原 SVG，测试通过 1/1；覆盖目录、.app、docx、pptx、xlsx、dmg、pdf、zip、webp、rs、未知扩展名与 badge 分类。
4. 纯 `rustc --test`：从实际 `relative_date_label` 抽取独立 harness，测试通过 1/1，包含刚刚、今天、跨午夜昨天、2/7 天前、7 天外和未来时间。
5. 状态/事件函数体比较通过，范围如上。以上 harness 与原始四文件只读快照在 `/tmp/aether-file-presentation-before/`。
6. 另外在源码内保留 `date_tests` 两项与图标分类单元测试，供 root 的正常 cargo 测试运行；本子任务没有冒充 cargo 编译或原生渲染已通过。

源文件规模：没有文件超过 800 行；文件区网格、图标类别和检查器动作各自抽成其所属模块下的子模块。最大受影响呈现块仍是文件 row/card 构造；其事件逻辑保留，下一次新增文件呈现行为应继续在对应子模块内维护。

## root 原生验收步骤

统一构建完成后，用隔离 fixture 窗口进行以下验收；不需要改用户文件：

1. 选择含文件夹、`.app`、DOCX/PDF/ZIP、PNG/WEBP 和普通源码的 fixture。列表、网格、Miller 都应出现原版蓝色层叠文件夹；换 seed 后文件夹仍蓝色，UI 控件换色且炭灰表面不变。
2. 网格默认 144×152、紧凑 100×100、放大卡片分别检查。普通卡片、圆形图标底、名称/类型/日期层次应可辨；长中文名不侵入邻卡。Cmd/Shift、多选框、方向键、双击、拖入目录与向外拖文件仍工作。
3. 列表 normal/relaxed/compact/ultra 检查日期秒数与相对标签，表头对齐。把窗口缩到约 900×600 并打开检查器：列可通过真实横向 scrollbar 看全，竖 scrollbar 保持在可见区域；拖动 thumb、滚轮、键盘跳转后位置一致。
4. 选 PNG/WEBP，检查右侧 248dp 图像区可辨且无重复图标卡；选 PDF/视频检查原生内容；选文本检查单块文本预览。滚动到最底再换文件应回到顶部。
5. 检查器 scrollbar 拖到底可以看到复制到、重命名、Trash、Quick Look、Finder、收藏、标签、打开和终端；用 fixture 验证打开方式显示注册默认应用，点击进入真实选择器。复制到、重命名和 Trash 先验证可取消；需要实际落盘验证时仅使用 fixture 文件。
6. Material/native 两种右键模式分别检查：右键文件保留该项 selection 和标签 cache；右键空白先清 selection，再出现空白目录菜单。检验 `handle_file_key_down` 的既有 shortcut 分发，不再走旧 handler。

尚待 root：全量类型检查/编译、应用真实渲染截图、真实 scrollbar 拖动与原生媒体/动作交互。此状态是“实现与局部自验完成，可统一构建”，不是最终原生验收完成。
