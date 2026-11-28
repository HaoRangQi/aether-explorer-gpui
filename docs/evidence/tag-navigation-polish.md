# 标签导航与侧栏选中动效候选

日期：2026-11-28（Asia/Shanghai）
Owner：`/root/tag_navigation`
状态：实现候选已交主代理；独立纯模型测试/局部格式检查通过。完整 Cargo 编译、原生视觉与真实输入验收由 root 统一执行，本记录不声称这些已通过。

## 依据与行为

已完整读取 `PRODUCT.md`、`DESIGN.md`、原 `views/chrome.rs` 的 sidebar/nav、`views/expressive.rs`、`Explorer` 字段/初始化/bootstrap/job/navigate/load_pane 相关代码、旧 `src/components/Sidebar.tsx`、旧 `ExplorerView.tsx` 的标签解析/筛选、旧 `explorer-constants.ts`，以及 core 的 `domain/location.rs` 与 `storage/mod.rs` 标签接口。已查看两张用户局部参考图：`orca-paste-1795797580421-943cb69e-28b0-497b-bf00-f6b7ef7d1714.png` 和 `orca-paste-1795798452094-55d7eb2b-5120-43f3-a0f2-ca63fed95b77.png`。

- 恢复“标签”可折叠组，默认展开；红/橙/黄/绿/蓝/紫/灰七个彩色圆点及“所有标签…”入口。28dp 中性圆底承载 12dp 彩色点，沿用原版颜色。
- ID 精确沿用 `tag-red`、`tag-orange`、`tag-yellow`、`tag-green`、`tag-blue`、`tag-purple`、`tag-gray`。颜色依次为 `#ff5f56`、`#ffbd2e`、`#fcd430`、`#27c93f`、`#007aff`、`#bf5af2`、`#8e8e93`。
- 每个颜色入口导航到 `Location::Collection(CollectionId::Tag(TagId(id)))`；现有 `load_pane` 在后台调用 canonical `Store::list_collection`，没有新增标签数据库或假数据源。
- “所有标签…”展开其余已使用的自定义标签，七色已经在其上方可见，所以不会重复显示七色入口。列表从 `Store::all_tags` 读取，启动和每次打开列表都会刷新；空/加载/错误状态均显式显示。自定义标签原文不重命名、大小写不折叠，点击也导航到真实 TagId 集合。
- SQLite 查询只在现有 `Explorer::job` 的 `spawn_blocking` 上执行；同一刷新 job 读取 `all_tags` 和 `tag_assignments`，请求 generation 淘汰较早结果。render 仅消费内存投影。
- 收藏、位置、标签、设备、远程访问五个组可分别折叠。每个标题有明确可见的 disclosure 图标和 `aria_expanded`，不会依赖 hover 才能发现。
- 侧栏改用真实 `MaterialButton` 激活：Tab/Shift+Tab、Enter/Space、原生焦点圈和波纹；上下方向键按焦点顺序移动，组标题左右方向键折叠/展开。行有显式 AX label 和 selected 状态。行和组标题复用库内 `RevealFocus`，新焦点进入离屏项时沿同一 scroll handle 滚入可见区；手动滚动不会被持续拉回。
- 侧栏现在持有持久 `ScrollHandle`，内容 `track_scroll` 与真实 `Scrollbar::vertical(...).mode(Always)` 使用同一 handle，预留 12dp gutter，支持拖拽 thumb。
- 与 menus owner 共享真实标签 toggle：非空多选全部已有该 tag 时移除，否则全部添加；保留所有其它颜色/自定义 tag。写入前后台重新读 `Store::tags_for`，然后调用 `assign_tags`；成功立即更新菜单 checked 的 UI 快照，并刷新 sidebar 与 active collection。批次写失败显式显示已写数量并重新读取真实状态。
- 同一个 `SelectionPill` 位于滚动内容内，36dp 高、14dp 圆角、用户选择背景 token 的 tonal 填色和用户主色/icon token 48% 的 1dp 边框。位置采用固定几何模型；主页→下载等导航通过唯一 `sidebar-selection-position` channel 的 `MotionToken::DefaultSpatial` 滑动，不是每行独立出现的静态灰块。
- 快速重选由现有 GPUI Base 可重定向 transition 从当前绘制状态继续；Reduce Motion 使用库中 spatial-finish 策略；没有新增 timer/frame chain。导航图标继续使用原 `nav_mark` 的 Circle→Cookie7Sided morph。
- 左上 filled“设置”入口保留；没有恢复重复系统/设置行。没有修改 toolbar、files、preview、file_actions、views/mod、vendor 或全局主题；炭灰表面、用户 seed 与根字体配置继续由现有 theme owner 控制。

## 改动位置与 root 接口

- `crates/aether-gpui/src/views/chrome/sidebar.rs`：独立侧栏 owner，包括视图、临时折叠/列表状态、异步标签投影和共用滑动指示层。
- `crates/aether-gpui/src/views/chrome/sidebar/model.rs`：表示层七色 token、自定义标签去重、固定行位置、标签多选 toggle 规则与 7 个纯 Rust 测试。
- `crates/aether-gpui/src/views/chrome/sidebar/tags.rs`：canonical Store 后台投影与标签命令，被 sidebar 和菜单共同消费。
- `crates/aether-gpui/src/views/chrome.rs`：移除旧 `render_sidebar` / `sidebar_item`，新增 `pub(crate) mod sidebar;`，删去不再使用的 `Dialog` import。`render_tabs`、message、status 未改。
- `crates/aether-gpui/src/app.rs`：只新增 `sidebar: SidebarState` 字段/default，并在现有 bootstrap hooks 后调用 `refresh_sidebar_tags(cx)`。不触碰其它 app 逻辑。
- 保持 `render_sidebar(&self, cx)` 调用不变，无需 `views/mod.rs` 新模块声明或 root render 改动。
- 对菜单导出 `pub(crate) sidebar::{TAG_COLORS, TagColor}`（字段 `id/zh/en/rgb`）；提供 `Explorer::toggle_selected_tag(&str, cx)`、`selected_tag_checked(&self, &str) -> bool`、`tags_updating(&self) -> bool`。菜单打开时刷新 Store 快照；按钮按 checked 画勾、按 updating 禁用，激活调用 toggle。已直接与 `/root/menus_keyboard` 协调，未修改其文件。
- 提供 `pub fn refresh_sidebar_tags(&mut self, cx: &mut Context<Self>)`。root 应在 `Dialog::Tag` 保存成功后调用此 hook（把原完成回调的 `_` 改为 `cx`），以及导入标签成功时调用；这样已经展开的自定义列表即时刷新。打开“所有标签”本身已经会刷新，不依赖此 hook 才能使用。

## 已执行验证

TDD Route：纯 model 为 strict；GPUI native 交互/空间动画由 root 统一真实验收。ArchitectureReviewRequired：yes（标签 source-of-truth/消费者边界）。

1. RED：先写测试和空行为实现，再运行 `rustc --edition=2024 --test crates/aether-gpui/src/views/chrome/sidebar/model.rs -o /tmp/aether-sidebar-model-tests && /tmp/aether-sidebar-model-tests`。退出 101：3 失败、1 通过；失败分别为自定义列表未排除/去重、展开时选中位置缺失、折叠后其它组的位置缺失。原七色 ID/颜色测试通过。
2. GREEN：实现 model 后同命令退出 0，4/4 通过。接到 menus helper 追加需求后，先新增三项测试；RED 为 3 失败/4 通过，失败为 checked 全选判断、混选 add 与全选 remove。实现后最终同命令退出 0，7/7 通过。
3. `rustfmt --edition 2024 --check crates/aether-gpui/src/views/chrome/sidebar.rs crates/aether-gpui/src/views/chrome/sidebar/model.rs crates/aether-gpui/src/views/chrome/sidebar/tags.rs` 退出 0。
4. Python 源检查退出 0：七个 ID/hex 与只读旧版 `TAG_COLORS` 精确一致；Store/Tag collection/worker/toggle 真实读写路径存在；公开菜单 API、checked/disabled 接线函数存在；持久 scrollbar/gutter/RevealFocus 接线存在；单一 app 字段/bootstrap hook；ARIA/键盘/空间 token 接线存在；sidebar 中无直接 `std::fs`/`rusqlite`/settings 保存/全局 motion 重配置；旧 chrome 中只剩新模块声明，无重复 sidebar 实现。
5. 未运行 cargo、CUA、应用启动/退出或用户 profile 写入；root 独占构建和 native 验收。

## root 的原生验收步骤

1. 统一编译候选后，在保留用户 seed/profile 的窗口核对左上设置仍为 filled，旧重复系统/设置行未回来；炭灰背景不偏蓝黑。
2. 1200×800 和最小 900×600 检查侧栏滚动、五组标题/图标/文字；拖拽右侧 scrollbar thumb，确认内容对应滚动、文字不进入 12dp gutter；滚动到“标签”核对七色圆点和所有标签入口。折叠收藏/位置后标签应上移且无残留选中框。
3. 从个人目录→下载→文稿快速点击，观察同一个圆角边框/tonal 填色框跨行滑动；在约一半行程重选应从当前位置反向，结束后图标/文字与框对齐；最后没有持续空闲动画。
4. 侧栏滚动后重复选择颜色，确认框随内容滚动且与相同行对齐，未飘在 viewport 固定位置。
5. 在隔离 fixture 为文件 A 通过现有标签对话框赋 `tag-red, Project A`，文件 B 赋 `tag-blue, 旅行`。点击红色应只列 A，蓝色只列 B；七色未赋值颜色应正常显示空集合，不显示整个目录。
6. 打开“所有标签…”应显示 Store 的 `Project A` 和 `旅行`；点击每个自定义入口只列对应文件。重新保存/导入标签并刷新后，列表与真实 Store 一致，不重复七色。空数据库显示“暂无自定义标签”。
7. 在文件多选 A+B 打开菜单：若仅 A 有红色，红色不显示全选勾，激活后 A/B 都有红色，且 Project A/旅行/蓝色均保留。再次激活红色则同时移除红色，其他标签仍在。写期间按钮 disabled；菜单重开时 checked 反映最新 Store。
8. Tab/Shift+Tab 聚焦侧栏按钮，Enter/Space 可激活；上下移动焦点，组标题左右折叠/展开，离屏焦点项应自动进入可见区。焦点圈应清楚；AX 有按钮标签、选中状态和组 expanded 状态；没有增加 pane active-descendant owner。
9. 系统开启 Reduce Motion 后重复主页→下载，滑动/shape 应直接完成，选中框仍清楚；关闭后恢复空间过渡。不要把全局设置写死来做这个检查。
10. 中英文检查长自定义标签省略、不撑宽侧栏；深浅主题与当前 seed 都保持可读。现有远程、存储、AI、历史入口继续实际可触发。

## 边界与复杂度

架构对齐：恢复原产品标签导航消费者；SQLite `Store` 仍为唯一事实来源，UI 持有可刷新的临时投影。没有新 schema/collection 约定，没有 `tag-all` 的假 union 集合；“所有标签”定义为含七色与自定义项的标签目录入口。ADR Backfill：本 slice 恢复既有产品/Store 边界，无新持久架构决策，skip；无需修改冻结 core 契约。

复杂度变化：从多职责 chrome 中移除原约 296 行侧栏，将导航视图收敛到 `sidebar.rs`（最终本轮 730 行），Store 命令放 `tags.rs`（129 行）；新增 `model.rs`（215 行）承载纯规则与测试。声明式 catalog 和 render 块仍较长但各文件低于 800 行；建议 monitor 而不加新的泛化导航框架。app 只增加 3 行。

残留验证责任：菜单实际调用与 Dialog/导入成功 hook 由 menus/root 接入；Cargo 类型检查及以上 native 验收尚未在本子任务执行；root 统一完成。固定行几何必须以实际 native bounds 校准；如 MaterialButton 布局与 36/28dp 模型不一致，应在该 owner 内修复后重验，不改全局 theme。

标签写入并发边界：`tags_updating` 防止同窗口并发 toggle，core `assign_tags` 每个项目为事务；多项目批次允许显式 partial 结果。跨窗口 read-modify-write 不具备新增的原子批量事务承诺，沿用现有 Store API 边界。菜单 checked 是最近一次 Store 快照，真正 toggle 始终重新读取 Store。
