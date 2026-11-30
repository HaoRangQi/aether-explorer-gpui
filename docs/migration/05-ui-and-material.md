# 05 · 用真正的 Material 控件重建桌面文件工作台

本文定义新仓库 `aether-explorer-gpui` 的 UI 行为和视觉契约，执行步骤见 [U01–U15 任务卡](tasks/03-ui.md)，具体可调用入口见[应用服务接口清单](references/api-contracts.md)，逐项功能来源见 [features.csv](inventories/features.csv)。当前交付是迁移手册；本文中的新文件、测试、截图和运行命令都是未来实施项，未声称已经实现或运行。

旧 `aether-explorer` 保持完整。新 UI 不加载 React/WebView，不调用旧 Tauri command，不增加旧壳适配层；旧代码用于核对行为、数据含义和测试场景。新依赖方向是 `aether-gpui → aether-core` 与 `aether-platform-macos`。UI 只能发出领域请求、等待服务返回并呈现状态；文件、网络、数据库、Keychain、NSWorkspace 和预览生成都由对应服务执行。

## 1. 先明确要保留什么，改进什么

功能表的 `implemented` 表示当前源码有真实入口和执行路径，不等于此次重跑过其验收。`partial` 表示已有部分能力或入口；`known_bug` 表示有明确缺陷；`planned` 表示未完成的路线图；`excluded` 表示旧项目明确不做。迁移必须覆盖已有能力及已知缺陷的修复，不能因为 README 比源码旧就删掉功能，也不能把所有待办塞进迁移首版。

| 已核对的现状 | 新实现的决定 | 对应卡 |
| --- | --- | --- |
| 普通列表在项目数达到 80 后才虚拟化；分组列表、网格、Miller 子列全量创建项目 | 普通列表、含组头的列表、网格可见行、每个 Miller 列都走虚拟容器；同一份排序和选择模型 | U06–U08 |
| 图片、视频缩略图字段使用原文件 asset URL，网格包含视频元素 | 视口只请求有像素上限的缩略图句柄；滚动离屏后取消待处理请求；视频用静态封面 | U07、U09 |
| 活跃目录每 2.5 秒计算签名；卷列表每 6 秒刷新 | UI 订阅 core 的目录变更与 platform 的卷事件；恢复活跃时请求一次快照，不在每个视图设轮询 | U03、U04 |
| `BUG.md` 记录 Miller 第二列以后预览错绑 | 选择属于独立 pane；预览与动作只解析活跃 pane 的选择，不从根目录倒查 | U05、U08、U09 |
| `FEATURES.md` 称图片自动 2×2，当前 `FileItemRenderer` 实际按普通/媒体独立宽高绘制 | 保留当前真实的普通/媒体尺寸和联动开关；不把过时 2×2 描述当成要恢复的能力 | U07 |
| 快速访问仍用 `QUICK_ACCESS` 固定样例计数 | 不把样例计数带入新产品；收藏、最近使用完整迁移，快速访问继续列为未完成 | U04 |
| 外接卷已有列表、轮询、容量和弹出按钮，旧待办仍说未实现 | 保留这些真实能力；把事件订阅和可靠刷新作为完善项 | U04 |
| `duplicate_as_alias` 实际制作文件副本 | UI 改名“制作副本”，按副本验收；Finder alias 是独立未实现能力 | U10 |
| 原生拖出只有明确提示；跨窗口重叠时置顶不可靠 | 新 UI 接 platform 原生拖放契约；实测 Finder 与重叠窗口，不能沿用 webview 坐标广播 | U03、U10 |
| 旧默认 `blurIntensity=32`、`enableMica=true`；Liquid Glass 默认关闭 | 新安装默认平面 Material、blur=0；玻璃和壁纸保留为可选外观能力。这是有意改变的默认值 | U02、U13 |
| 15 个颜色覆盖、8 个精品调色盘、8 个中国色、自定义调色盘已存在 | 完整迁移；主题收敛为一个 Scheme 和一份工作台 token 投影，避免两个主题来源互相覆盖 | U02 |
| 中文/英文真实资源存在；远程连接、历史等仍有硬编码文案 | 内建中英资源全覆盖，默认中文；保留语言包注册/管理语义，未实现语言不显示为已支持 | U13、U14 |
| AI、历史和撤销含 TS 业务；当前历史面板是 `OperationHistoryPanel` | 业务迁入 core；UI 只有一个 AI 计划入口和一个统一操作历史入口，不复制旧 `AIOpsHistory` 第二套执行器 | U12 |

依据：README（旧项目路径：`../../../README.md`）、FEATURES（旧项目路径：`../../../FEATURES.md`）、TODO（旧项目路径：`../../../TODO.md`）、BUG（旧项目路径：`../../../BUG.md`）、列表状态（旧项目路径：`../../../src/components/explorer/useExplorerState.ts`）、目录加载（旧项目路径：`../../../src/components/explorer/useExplorerDirectoryData.ts`）、文件渲染（旧项目路径：`../../../src/components/explorer/FileItemRenderer.tsx`）、外观默认值（旧项目路径：`../../../src/lib/settings.ts`）、外观设置（旧项目路径：`../../../src/components/settings/AppearanceSettings.tsx`）。

## 2. 固定组件来源，按职责使用

首选并锁定 `gpui-kit 0.11.0`、`gpui-kit-material 0.3.0`，默认 backend 为 `gpui-fast 0.1.19`。Kit 原名 `gpui-component`，发布包仍有 `gpui_kit::component` 等模块；不能从旧教程拼接另一份 GPUI 类型。依赖 owner 负责最终 Cargo feature graph 和 lockfile，UI 卡使用该结果，不另加不同 backend 的直接依赖。

Material 0.3.0 是真实组件层：Kit 提供输入、焦点、窗口、overlay 等基础行为，Material 提供控件外观、状态层、动效。新 UI 要实际实例化下表控件。只把 Kit 默认蓝色改成 Material 色板不能完成 U01 或 U02。

| 工作台区域/功能 | 首选发布控件 | 应用仍必须负责的行为 |
| --- | --- | --- |
| 新建、确认、取消、重试、连接测试 | `MaterialButton`、`IconButton` | 命令是否可用、请求去重、忙碌状态、动作结果 |
| 搜索、路径编辑、重命名、远程连接表单 | `SearchField`、`TextField` + Kit 输入状态 | IME、输入提交、校验、请求代次；不得使用 `specimen` 只读展示代替编辑器 |
| 视图模式、主题模式、来源过滤 | `ConnectedButtonGroup` 或 `MaterialRadioGroup` | 稳定值与本地化标签分离；键盘行为跟所选控件一致 |
| 隐藏文件、预览、Quick Look、多窗口等开关 | `MaterialSwitch` | 受控值以服务提交结果为准；提交失败恢复并显示原因 |
| 颜色、标签、筛选条件 | `FilterChip`、`InputChip`、`ChipSet` | 标签 ID、批量范围、空状态；颜色不是唯一状态提示 |
| 宽高、间距、模糊、透明度 | `MaterialSlider` + 数值输入 | 单位、上下界、键盘步长、拖动结束后持久化 |
| 应用内右键与“打开方式”子菜单 | `MaterialContextMenu`、`MaterialMenu`、`MenuPopup` | 一个 ActionId 集合、目标快照、菜单锚点、可用性；系统菜单模式使用同一集合 |
| 新建/重命名/冲突/重置/关闭确认 | `MaterialDialog` | 焦点困锁、初始焦点、取消、错误不关闭、成功后恢复焦点 |
| 属性、AI 计划、传输详情 | `MaterialSideSheet` 或 Kit 可调整 pane | 面板会话、布局、可见性；不是移动端 bottom sheet |
| 传输/AI 进度、目录等待 | `LinearProgress`、`CircularProgress`、`LoadingIndicator` | 未知总量用不定进度；显示真实字节/项数；减少动态效果模式 |
| 短反馈、工具提示、任务数 | `Snackbar`、`MaterialTooltip`、`Badge` | 错误要能持久查看；tooltip 不代替 accessible name |
| 侧栏分组、设置分类、次级页签 | `NavigationDrawer`、`ListItem`、`MaterialTabs` | 收藏/卷/remote 的领域 ID；不会把手机 NavigationBar 强塞给桌面文件浏览器 |
| 窗口内标签栏、顶部工具栏 | Kit 标签/拖动基础 + `Toolbar`、Material 按钮；适合处使用 `MaterialTabs` | 拖出、跨窗口认领、关闭保护、标签宽度与溢出，不假设 MaterialTabs 自带可分离标签 |
| 文件表格、Miller 列、网格 | Kit `DataTable` / `v_virtual_list` / 等高虚拟容器 + 应用文件行 | 虚拟化、选择、组头、框选、预览优先级、稠密桌面布局 |
| 历史日期筛选 | `DatePicker`，或有校验的 `TextField` | 使用本地时区的闭区间显示、core 查询边界、非法日期提示 |

`Table` 是静态组合表格，不带虚拟化；`DataTable` 才有相应机制。`FeedLayout` 是自适应排列工具，0.3.0 明确不自带虚拟化；不得用它全量渲染图库，再把“GPU 绘制”当作完成性能要求。

U01 先建立组件演示页，验证真实控件的输入、选择、菜单、对话框与焦点，再组合文件工作台。演示页使用正式依赖和真实状态事件，禁止只有图片或无事件的静态样板。

## 3. 一个 Scheme，完整覆盖 Kit 与文件行

主题 owner 是 `aether-gpui/src/theme/`。持久化输入由 core Store 提供；同进程窗口共享主题设置。不要给每个窗口创建一份互相独立的 Material 全局主题。

顺序固定为：读取设置 → 解析系统外观 → 以强调色/预设生成 Scheme → 应用有语义的用户覆盖 → 初始化 Material 与 Kit 投影 → 第一次打开 Root。主题变更时由主题 owner 推进过渡，随后补齐工作台 token。只保留一个待执行的主题动画回调；不得在 `render` 中持久化设置或重复初始化主题。

发布源码提供 `theme::init_component_theme` 和 `theme::advance_component_theme`；后者要求从事件/下一帧回调调用，不能从 `Render` 调用。这里只固定调用时机，具体签名从锁定包 rustdoc 读取。

| 语义 | Material 来源 | 需要显式补齐的 Kit / 工作台状态 |
| --- | --- | --- |
| 主背景与文字 | `SURFACE`、`ON_SURFACE`、`ON_SURFACE_VARIANT` | 文件区、侧栏、空状态、预览正文 |
| 选中行 | `SECONDARY_CONTAINER`、`ON_SECONDARY_CONTAINER` | `list_active`、`table_active`；失焦仍可辨识；键盘 focus ring 另绘制 |
| hover | `ON_SURFACE` 的状态层叠加当前底色 | `list_hover`、`table_hover`；不能把选中行的文字变回低对比色 |
| 条纹/分组/表头 | `SURFACE_CONTAINER_LOW` / `SURFACE_CONTAINER` | `list_even`、`table_even`、`list_head`、`table_head`、`table_head_foreground` |
| 行边界、选中边界 | `OUTLINE_VARIANT`、`PRIMARY` | `table_row_border`、`list_active_border`、`table_active_border` |
| 搜索和文本选择 | `SURFACE_CONTAINER_HIGH`、`PRIMARY` | 输入框、caret、文本 selection；不要把文本选区与文件选区共用状态 |
| 危险/失败 | `ERROR`、`ON_ERROR` / error container | 冲突、权限拒绝、失败任务；保留文字和图标 |

Material 的桥接已写入基本颜色、caret、selection、scrollbar、table_head，但没有替应用覆盖上述全部列表/表格状态。U02 必须检查最终生效值；只证明 Scheme 颜色存在不算验收。

15 个现有覆盖字段必须可导入、编辑、重置并保存。映射固定如下，不将它们悄悄合并掉：

| 旧设置键 | 新语义落点 |
| --- | --- |
| `colorIcon` | 文件/导航普通图标前景 |
| `colorSelectedFg`、`colorSelectedBg` | 文件选中行前景、背景；同步对应 Kit active token |
| `colorHoverFg`、`colorHoverBg` | hover 前景、背景；同步对应 Kit hover token |
| `colorPanelBg` | 侧栏、预览及工具面板底色 |
| `colorTextPrimary`、`colorTextSecondary` | 工作台主/次文字；对应可映射的 Scheme on-surface roles |
| `colorBorder`、`colorDivider` | 控件边界、内容分隔线 |
| `colorShadow` | 可选 overlay/elevation 阴影 |
| `colorActiveIconBg` | 当前导航/激活图标底色 |
| `colorTagSelected` | 标签筛选选中状态 |
| `colorSearchBg` | 搜索输入容器 |
| `colorAppBg` | 无壁纸时的应用背景 |

这些覆盖组成同一份 `ThemeSnapshot` 的工作台部分；控件可由 Scheme 表达的值先写 Scheme，再投影。不能在组件 render 内散布另一组 HEX 常量。主题切换不得丢掉覆盖；“重置当前覆盖”与“重置全部设置”必须分开。低对比自定义组合给出可见提示和单项恢复按钮，不无声替换用户输入。

强调色继续接受 `#RRGGBB`；6 色预设、8 套精品盘、8 套中国色及最多 24 套自定义盘都保留。动态色使用已知 seed；0.3.0 不含从壁纸图像量化提取 seed 的完整算法，因此本次不宣称自动壁纸取色。

### 字体是必须补齐的库缺口

旧应用可列出系统字体并选择。Material 0.3.0 的主题桥接会把 Kit 字体改回 Material `TypeRole` 的固定 family，输入框也存在直接设置 family 的路径。仅在最外层设置字体，不能证明控件已应用用户字体。

U02 owner 负责核对发布包的字体 hook；若缺失，维护一个只提供字体覆盖 hook 的最小 Material fork/patch：保留 0.3.0 的来源、许可、上游 revision 和可审阅 diff，锁定本地 vendor 或固定 revision，不跟随 `main`。hook 应同时服务 Material 文字、真实输入与 Kit 主题桥接；不改颜色、事件或控件行为。没有这个 hook 及按钮、输入、菜单中文回归证据，U02 不得完成。新字体不可用时显示系统字体和原因，保留用户配置值，以便字体重新安装后恢复。

### 平面默认与可选玻璃

新安装默认 flat Material，blur=0、Liquid Glass=false。旧设置的玻璃偏好只在用户主动导入时迁入，由平台能力报告决定是否可用。兼容 macOS 版本的系统材质、macOS 26+ Liquid Glass、壁纸 blur 是三种不同能力；设置项不得互相冒充。

文件行、表头、搜索和正文保持足够稳定的不透明表面；可选材质放在窗口 chrome/侧栏等确有分组意义的区域。平台返回 `Unsupported` 时关闭不可应用的开关并保留解释；系统 Reduce Transparency 启用时使用平面主题。不得通过多个半透明面板叠加掩盖平台未实现的效果。

## 4. 状态与异步结果的归属

| 状态 | 唯一 owner | 生命周期 |
| --- | --- | --- |
| 设置、收藏、最近使用、本地标签、连接配置、统一历史 | core 的 SQLite Store | 应用级持久数据；凭据由平台安全存储保存 |
| 目录/查询/传输/AI/撤销服务与事件 | core | 应用级；任务不依附某个弹窗 |
| 唯一 async runtime、服务实例与窗口注册表 | app composition root | 进程级；UI 不创建额外 Tokio runtime |
| 窗口布局、overlay 栈、焦点返回目标 | `WindowState`（`src/state/`） | 每窗口；关闭时释放 subscriptions |
| 位置、历史索引、视图模式、查询、滚动锚点 | `TabState`（`src/state/`） | 每标签；不活跃时保留轻量状态而不继续绘制整棵文件树 |
| 每个 Miller 列的位置、snapshot、加载代次、选区 | `PaneState` + UI SelectionState 模型 | 每列；左侧导航改变时销毁右侧旧分支 |
| 暂存重命名文字、表单草稿、IME composition | 具体输入 view | 关闭/取消草稿时释放；不得被后台目录刷新覆写 |

目录服务事件使用 `RequestKey { tab_id, pane_id, generation }`；UI controller 本地保有 window、Location 和 scope 生命周期，预览 key 另带 entry identity。每 pane 的 generation 独立递增；移除列只取消对应 scope，根导航取消该 Tab 原有全部 pane 与预览。只接收当前 owner 仍存在、generation 与身份均匹配的结果。取消请求和丢弃迟到结果都要做；不能以“已取消”推断任务绝不回调。

`Location` 固定为 `Local(PathBuf)`、`Remote { connection, path }`、`Collection` 三类。标题、面包屑、操作能力来自领域值；UI 字符串只用于展示。远程路径不是本地 PathBuf，也不按本地路径 canonicalize；`aether://favorites` 等旧字符串只用于导入解析，不进入新 UI 的分支判断。

空目录、无搜索结果、加载中、部分加载、权限阻止、路径丢失、远程连接失败分别是状态，不能用一个空数组推断全部情况。旧列表还在显示时请求下一位置，旧条目须标为旧快照且禁用写动作；新 snapshot 通过后一次切换到新 owner。

## 5. 稠密桌面布局，不缩小整套 Material

窗口初始 1200×800，最小 900×600。默认左侧导航 220 px，可调 160–320；右侧属性面板 320 px，可调 260–480。顶部是窗口标签、导航/路径、搜索/视图/操作，不放大型营销标题。窄窗口先折叠次要工具到“更多”，然后允许隐藏侧栏或预览；不能把文件名挤成几个字符而所有侧栏仍固定展开。

列表保留四档行内容高度：relaxed 60、normal 44、compact 36、ultra 28 px；旧实现另有 8 px 间隙。新实现统一由 `RowMetrics` 给出“内容高度+间距”的总 pitch，默认减少不必要卡片间隙；虚拟化计算、命中测试和键盘滚动必须使用同一个 pitch。密度只改变数据行，不把对话框文字、按钮命中区或整个窗口按 70% 缩小。

Material `TextFieldDensity::Compact` 的发布值是 48 dp；不要裁成 28 px 的行内输入。重命名可以用贴近条目的 48 dp 编辑浮层，或有原生输入行为的 Kit 紧凑输入；保留同样校验和焦点契约。Material 控件的最小命中区不得重叠相邻文件行；极致密度中的行选择属于数据行，必要时用 Kit 的紧凑选择基础，外部设置和对话框仍使用真实 Material 控件。

正文与文件名默认至少 13 px，辅助文字通常 12 px，缩放至 200% 时布局可滚动且不隐藏主要动作。名称列优先占剩余空间；大小右对齐并用稳定数字宽度；日期可显示短格式，完整值放属性面板和可访问描述。中文、emoji、超长文件名可截断但不得把操作目标改成截断文本。

网格保留普通宽高 100–400、间距 4–64、媒体独立宽高与联动开关；列视图保留列宽 200–600、条目高 40–120。普通/媒体卡片共用计算出的单元格 pitch，内容在单元格内按设置尺寸呈现，以避免任意跨度把虚拟化变成二维装箱问题。保持从左至右、从上至下的可预测键盘顺序。

## 6. 选择、键盘、焦点与中文输入

selection 至少携带 `selected_keys`、`anchor`、`focused_key`、`pane_id`。同一文件在两个窗口或两个列分支出现，不共享选区。展示索引不是身份。排序后 selected_keys 仍指向相同 entry；范围选择按当前可见顺序；过滤后先把操作选区收敛到仍可见的条目，避免删除看不见的文件。

| 用户动作 | 必须发生的变化 |
| --- | --- |
| 单击 A | 当前 pane 选区变为 A，anchor/focus=A |
| Cmd+单击 B | 切换 B 是否选中；不改变其他 pane |
| Shift+单击 D | 按当前可见顺序选中 anchor 到 D；组头不计入范围 |
| Cmd+A | 选择当前 pane 的全部已展示查询结果；分页未完整时由 core 提供完整结果身份集合或明确“选择已加载”，不能伪称全选 |
| 点击空白、Escape | 按当前上下文清除选区/关闭顶层 overlay，不跨窗口清除 |
| 框选 | 依据布局模型求相交项目，不能只读已挂载节点；Cmd 追加；自动滚动后仍能选中离开初始视口的项 |
| 在 Miller 左列选另一目录 | 右侧旧分支取消并移除；新分支独立 selection；旧异步响应丢弃 |
| 重命名后服务返回新身份 | 用服务结果更新 selection 和预览目标，不能把文件名当 ID 拼接 |

快捷键保留：Cmd+N、Cmd+W、Cmd+Q、Cmd+C/X/V/A、Cmd+Delete、Cmd+I、Cmd+R、Cmd+1/2/3、Cmd+Shift+.、Cmd+[ / ]、Cmd+↑/↓、Cmd+Shift+R、空格、Enter、方向键、Escape、`?`。具体已有绑定见 keyboard-shortcuts.ts（旧项目路径：`../../../src/lib/keyboard-shortcuts.ts`）。普通 Backspace/Delete 在文件区执行旧有废纸篓语义，在输入框中只编辑文字；任何删除均为移至废纸篓。

事件优先级固定：系统/输入法处理 → 当前文本输入 → 顶层菜单或对话框 → 活跃文件 pane → 窗口级动作。IME marked text 活跃时，Enter/Space/Escape/方向键不得触发打开、Quick Look、关闭或移动选区。typeahead 只在文件区 focus 且无 composition 时处理，保留 700 ms 窗口和重复字母循环定位；搜索框使用 150 ms debounce，清空立即生效。

焦点顺序为侧栏 → 标签/导航工具 → 路径/搜索 → 文件区 → 预览/状态操作；文件区采用一个可导航焦点区域，不能让上万文件每个都进入 Tab 顺序。对话框打开保存触发者 focus，关闭后恢复；触发者已销毁则回活跃 pane。切换视图保持 focused_key 并滚入视口，切换窗口不偷取另一窗口焦点。

## 7. 三视图与预览的具体选择

普通列表首选 Kit DataTable，排序/选择都由单一领域模型提供，不让 TableState 与业务状态各自裁决。若 DataTable 对当前多选、组头高度和框选的发布 API 无法满足同一语义，分组模式使用 Kit `v_virtual_list` 扁平化 `GroupHeader | EntryRow`；两种容器消费同一 `ProjectedEntryKeys` 和 ActionId，不能复制两个文件操作器。

分组保留源码已有 name/kind/application/lastOpened/added/modified/created/size/tags/none。FEATURES 曾写“按扩展名”，源码没有独立扩展名选项；在盘点中保留这个差异，不能宣称已实现。时间、大小和类型比较用原始值，格式化只在绘制时执行。分组精确定义：name取首个字素的大写形式；application只分应用/非应用；四种日期按用户本地日历日期分组，未知单列；tags仍按第一个标签分组。size分未知、小于10MiB、10MiB至不足100MiB、100MiB至不足1GiB、至少1GiB；这是修正旧显示字符串解析导致同字节大小可能落入不同组的问题。core Batch 保留扫描顺序，Finished 只携带 total/warnings；UI 取得完整模型后按“目录优先+所选字段”稳定排序，不等一个不存在的重排全量entries事件。用户操作期间始终按EntryKey保持选择。排序/过滤/分组投影由UI唯一 `project_entries` 函数负责，返回 `ProjectedEntryKeys`，core不另给排序helper。大投影在app受限后台任务执行并按pane/projection generation回UI；render不能阻塞式处理整目录。

网格按虚拟行组织，行内项目数由可用宽度和 pitch 得到。重排时以首个可见 entry 为滚动锚点。缩略图请求只覆盖可见行及有限 overscan；键盘、框选和拖动命中都使用同一几何数据。Miller 每列独立虚拟化，横向滚动不重新请求所有已载入列。

预览目标是 `active_pane.selection.focused_key` 对应 entry。0 项显示空说明；多项显示数量和可汇总属性，单项才自动加载内容。图片显示受限缩略图和尺寸，PDF 至少保留首页并由平台 PDFKit PDFView 承载，视频保留封面/时长及应用内播放、暂停、seek、静音控制。图库中的视频始终静态，属性面板只给当前单项建立 AVKit AVPlayerView；切选择、关闭预览或隐藏其标签时停止播放并释放/挂起原生handle。NSView/native handle留在主线程平台owner，不进入core DTO或Send任务。文本由 core 敏感路径规则与长度上限保护。`PermissionDenied`、`Unsupported`、`Truncated`、`Cancelled` 和解码失败都可区分。不能把失败显示成空文本。

平台状态栏入口也需保留：显示主窗口、新建窗口、刷新工作台、检查更新、退出和左击显示。它与Dock图标菜单是两项能力；后者仍是待办。状态栏事件进入同一AppAction，仅当前焦点窗口消费需要窗口上下文的动作。关闭最后窗口不取消后台传输；Cmd+Q有任务时提供等待完成/取消任务后退出/取消退出，收到core终态确认后才退出。存储空间页保留真实根卷/挂载卷容量、手动刷新、弹出结果；旧示例分类文案不变成假的容量分析。

远程完整集成单独由U15负责，在本地原型可用之后接入，不阻塞U04–U06的本地基本闭环。远程第一版仅浏览：连接配置、测试、保存/删除、目录导航、基础元数据、三视图和搜索排序需要保留；远程写入、下载、打开文件、内容预览、Quick Look、AI 修改不在已实现能力内，不新增。右键和快捷键都从 capability 决定禁用及理由，避免只禁用可见按钮而仍能用快捷键调用。

## 8. 操作、传输、AI、历史与设置

所有文件写入口先构造同一 `AppAction`：toolbar、右键、系统菜单、快捷键、拖放、AI 最终执行均落 core 计划/执行服务。UI 不循环直接 `fs::rename`。新建/重命名保留原始输入供校验；冲突呈现跳过、替换、保留两者、取消，服务重新校验目标。超过 5000 个路径仍二次确认。拖放修饰键及跨窗口 copy/move/ask 偏好由动作解析统一处理：Option强制复制、Shift强制移动、Cmd翻转当前copy/move意图；向Finder原生拖出仍按平台Files Copy契约。

传输面板持有任务订阅，不拥有任务。关闭面板任务继续，重新打开读取最新快照；取消显示 cancelling，收到终态前不能显示已取消。结果分开显示 copied、moved、copied_cross_device、skipped_same_dir、skipped_conflicts、failed。跨卷移动的既定语义是复制并保留源，文案必须是“已复制，源保留”，不能只显示“移动成功”。完成摘要保持可查看，不因短暂 snackbar 消失而丢失失败原因。

AI 面板状态固定为 idle → generating → previewing → executing → done/partial/failed；取消生成回到可编辑状态，执行中关闭面板不能销毁任务。只向服务提交用户指令和明确作用范围，显示提供商、模型、操作数、源/目标和风险提示。模型返回的文本只呈现，不能直接成为调用代码。执行按钮只接 core 已校验计划及版本；执行前目录变更导致计划过期，返回预览并要求刷新。当前支持 rename/mkdir/move/trash/compress；不在 UI 自行增加远程写或任意命令。

统一历史保留 manual/ai 筛选、文件名搜索、日期范围、10/20/50 真分页、默认 7 天/最多 90 天保留、详情与删除记录。撤销按钮由 core 的 `can_undo` 和理由决定；结果分别呈现 undone/undo_partial/undo_failed，失败项可追查。包含 trash 的记录明确“需从废纸篓手动恢复”。删除历史记录不执行文件删除。

设置分为外观、文件行为、功能/快捷键、扩展、AI providers、权限/诊断、关于/更新；每类独立 view。保留版本/构建信息与问题反馈链接；新应用标识与链接来自应用元数据，不能显示Tauri技术栈旧文案。保留终端选择/启动命令/自定义命令、受限右键扩展、默认目录、多窗口、跨窗口拖放偏好、folder size、Quick Look、设置导入导出/重置、缓存清理、日志目录/脱敏诊断/最近崩溃、更新检查/安装入口。U13更新界面先按固定UpdatePlatform契约用fake验证NotConfigured/Checking/Available/Failed；生产接线I01和安装更新实测I05要求P11，两者消费平台统一Sparkle标准控制器。设置和系统菜单复用同一实例，不在UI另写下载替换安装器，fake证据不能作为真实更新完成证据。旧终端启动脚本有已知 bug；新 UI 显示平台执行结果，不能把终端出现当成脚本执行成功。

SQLite Store 是设置和历史的持久化 owner；UI 只持有草稿与保存中/失败状态。密码、AI API key、私钥口令用掩码与“保留/替换/清除”三态编辑，导出不含秘密。字段为空不应悄悄清除已保存秘密。导入先验证再预览变更摘要并确认；旧数据导入是显式操作，不在启动时写旧仓库的配置。

## 9. 国际化、无障碍与验收证据

所有 ActionId、设置键、entry ID 固定；标签和错误消息来自资源表。迁移中英资源时同时迁移变量、复数和日期/数值格式，不能只复制汉字。默认中文，跟随系统语言是独立开关；第三方语言包仅含数据，无执行代码。ja/ko/de 当前只是可用槽位，完整翻译未提供时不标 100% 或自动启用。当前 Material 无 RTL；本次支持中英 LTR，未来 RTL 语言不能靠镜像布局冒充支持。

每个交互元素有稳定而唯一的 ID、正确 role、name、selected/checked/disabled/expanded 等实际状态。不要依赖一段可见文字自然出现在 Accessibility tree。重复文件名的 accessible name 保留名称，描述补所在目录/类型，不将私钥、口令或 AI secret 放入树。组头不是文件，选择计数只计算文件项。

Material 自审明确：47 行中 45 行有实现，0 行达到其 production-ready 标准，真实辅助技术 pass 未完成，RTL 未支持，200% 文字缩放缺少逐控件验证。因此 U14 的 VoiceOver、键盘、中文 IME、缩放和实际 render 是本项目必做验收，不能被上游单元测试代替。

每张 U 卡把自动结果写入新仓库 `docs/evidence/Uxx.md`，包含命令、退出状态、断言对象、实际渲染截图及未通过项。截图至少包含 light/dark、900×600/1200×800、中文/英文；完整矩阵由 U14 收口，前面卡只补本卡改变的证据。必须可见确认：真实控件操作有效、没有文本裁切、焦点可见、目标身份正确、后台事件不污染其他标签。

性能验收使用项目统一的性能任务与数据集，UI 卡先验证有界渲染计数和请求范围。不要把“虚拟化函数已调用”或“能打开页面”报告为性能已经优于原应用。

## 10. 发布源码证据入口

以下链接是实现时的证据入口。任务卡中的新类型名是应用设计名，不宣称是库 API；需要 GPUI builder 签名时从锁定版本复制最小已发布示例，再接入应用状态。

- [gpui-kit 0.11.0 发布文档](https://docs.rs/gpui-kit/0.11.0/gpui_kit/)，[v0.11.0 源码](https://github.com/longbridge/gpui-kit/tree/e97fe438129c5e4ccab504f2e6fafd9a4e396bba)。
- [gpui-kit-material 0.3.0 发布文档](https://docs.rs/gpui-kit-material/0.3.0/gpui_kit_material/)，发布包 `.cargo_vcs_info.json` 对应 [dd131861 源码](https://github.com/mizorewww/gpui-kit-material/tree/dd1318612317b589edb45ceb56b0cd17fb9b5389)。
- [Material 初始化与受控 Switch 示例](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/crates/material/src/lib.rs)。
- [Material 主题桥接和调用时机](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/crates/material/src/theme.rs)。
- [输入框密度、受控输入、字体设置](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/crates/material/src/components/text_field.rs)。
- [Material 覆盖审计](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/docs/COVERAGE.md)。该文件末尾“尚不能发布 crates.io”的描述已被 0.3.0 发布事实取代；控件与辅助技术的未验证项仍需逐项验收，不能把过时发布段落当成安装阻塞。
- [Kit Table 与 DataTable 的区别](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/website/component/table.md)，[虚拟列表文档](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/website/component/virtual-list.md)。
