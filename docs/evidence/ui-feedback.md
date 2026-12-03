# 文件工作台与设置：累计反馈验收

2026-12-03，分支 `design/ui-demo-review-20261202`，基线 `20de526`。本轮承接 37 项界面与交互反馈；应用仍以隔离 profile 预览，正常安装包未替换。

## 文件浏览与首页

双栏是独立布局，每侧可选列表、网格或 Miller 分栏。列表默认显示勾选框，支持全选、取消与反选；名称、大小、类型、修改时间、创建时间、扩展名、所在目录、标签共 8 种字段，显隐、顺序和拖动后的列宽由设置保存。名称列必须保留，拖动过程中显示草稿宽度，松手保存一次，Escape 取消。

首页按颜色标签、驱动器、最近使用排列。七色标签按追加反馈改为固定四列、4＋3 两行快捷磁贴，七块同宽同高、上下对齐，第二行第四格留空；实心色标、左对齐名称及圆角表面跟随主题，最近记录未选中勾选框轮廓减淡。最近文件和目录可勾选移除记录，也可清空全部记录。清理保留原文件、标签与收藏；长路径省略显示，时间与清理入口保持可达。默认新配置进入首页，已有明确启动目录与收藏偏好保留。

类型从设置的分类根目录开始扫描，结果按目录分组。多媒体父项点击后自动展开子分类；同名文件通过目录分组辨认。收藏图标、标签文件夹色和侧栏展开状态都反映真实状态。

图片网格为所有可见媒体请求真实缩略图，主体图片与名称分区，移除角落重复缩略图。双栏、分组、选中、键盘焦点、勾选框与缩放复用相同卡片。分组标题先显示末级目录名，父路径辅助省略，完整路径由 tooltip 提供。Miller 的水平滚动条按真实视口布局，列标题加粗，拖到末端可操作最后一列，两侧横向滚动相互独立。

窄窗口或大字号下，目录标题与展示模式保持一行，13 个常用动作另起一行。900×600 下的默认字体及 20 px／700 字体均检查了 17 个控件的实际点击区域与关键动作，保留足够的文件浏览区域。

## 设置、主题与菜单

外观大类以独立标题、间隔和 tonal surface 区分，内部尺寸与配色保持紧凑多列；字体选择保持三列。字号 12–20、字重 300–700 使用滑块，应用文字与 Material 控件共享设置。15 项颜色覆盖只展开正在调整的一项，设置导航图标统一底形，返回文件使用主操作样式。

右键、三点、打开方式和空白区域菜单共用柔和主题色，保留危险动作区别；原生菜单的七色标签由 AppKit 图像实际绘制。菜单可通过外部点击、Escape 或窗口失活关闭。路径编辑与快速前往有默认边框。滚动条使用 10 px 边槽和 4/6 px 滑块，默认弱对比，悬停提高可见性。

设置导航滚动内容首尾保留阴影空间，覆盖宽窄窗口的全部分类。紧凑字体选择的行高必须覆盖 Material 的点击区域，避免相邻行命中重叠。

## 操作、详情与安全

小型单行弹窗可按 Enter 提交。普通重命名、新建文件完成输入后直接预检并执行，使用同一 recorded task 路线；无效名称、文件与目录同名冲突仍返回明确错误，重复 Enter 不创建重复任务。新建目录及通用批量计划保留原审阅流程。

文件详情按图像、名称、属性、操作组织。图片按面板宽度自然缩放，长图从顶部裁切；图框使用信息面板的实际剩余高度，并为名称和详情留出空间，最高 420 px。图片和“完整预览”按钮都进入 Quick Look。名称、大小、时间和完整路径提供复制及成功反馈。操作历史改为查询页面，支持搜索、类型／状态筛选、分页及直接操作摘要，中文页面使用结构化中文结果。

权限帮助按实际拒绝状态出现，可重新选择目录、前往系统设置或重试。磁盘弹出需明确卷名确认，系统和内部卷不提供弹出入口，执行前重新核对挂载身份。

永久删除默认关闭，启用后放在移到废纸篓下方，并使用独立确认。确认前冻结对象范围和身份，拒绝根目录、父子重叠、跨挂载和外部替换；符号链接只处理链接自身。取消、部分失败及恢复冲突均保留真实结果，不提供撤销。具体安全合同和数据库恢复步骤见[永久删除 ADR](../aegis/adr/implemented/feature/2026-12-03-permanent-delete-history.md)。

schema v3 为历史增加独立删除类型。原 `INSERT OR IGNORE` 会把 CHECK 失败当作无写入的成功，本轮改为只有重复 ID 幂等，其余写入错误返回失败。旧 v1/v2 迁移前创建包含 WAL 的一致性备份，事务重建表后验证外键；设置、收藏、历史 effects 和暂存区保留。

## 37 项验收映射

| 反馈 | 具体结果与主要验收 |
| --- | --- |
| 01 导入入口、03 双栏粒度 | 工具栏移除导入，菜单保留；双栏独立于三种展示。`dual-pane` |
| 02 原生色点、04 菜单关闭、07 权限 | AppKit 七色图像、外部／Escape／失活关闭、按需恢复。`native-experience` |
| 05 自动展开、06 全局类型 | 分类根范围扫描、按目录展示、分组键盘与缩放。`global-types` |
| 08 文件夹标签色 | List/Grid/Miller 使用真实标签色。`native-experience` |
| 09–14 字体／字号／密度／颜色／图标／返回 | 三列字体、字号字重滑块、紧凑多列、统一图标和主动作。`settings-density` |
| 15–16 表头、列与选择 | 8 字段配置、列宽保存及重启、默认 checkbox 和选择组。`list-columns` / `list-columns-reload` |
| 17–20 Enter、重命名、历史与国际化 | 直接操作、冲突恢复、中文摘要与查询分页。`dialog-history` |
| 21 菜单跟主题 | 右键与操作菜单共享低彩度表面。`theme-coherence` |
| 22–24 边框、收藏状态、行文字 | 输入默认边框、实空图标、主值字号字重一致。`quick-jump` / `list-columns` |
| 25–26 弹盘、永久删除 | 卷名确认／身份重验；默认关闭／独立确认／不可撤销历史。核心及原生专项 |
| 27–29 开合图标、设置层次、滚动条 | 状态图标、独立大类表面、柔和窄边槽。`settings-density` / 实际截图 |
| 30–31 首页、导航裁切 | 标签→驱动器→最近；仅清记录，首末导航阴影留白。`home` / `settings-density` |
| 32–33 媒体图片卡 | 多图实际加载、主体大图、去角落重复小图。`grid-media` |
| 34–35 预览与复制 | 图片充分使用面板宽度、详情完整复制及反馈。`preview` |
| 36 Miller | 可操作水平滚动条、末列可达、标题增强。`grid-media` |
| 37 新建文件 | Enter／按钮直执、重复提交防护、同名冲突。`dialog-history` |

## 验证记录

核心与 macOS 平台全套测试退出 0，既有隔离原生终端 fixture 按原标记忽略。应用 `visual-test` lib 109 项通过。永久删除最后一次结构整理后的 12 项安全测试与 3 项迁移测试通过，覆盖硬链接、不可读对象、符号链接、外部身份变化、取消、部分恢复、历史写入、WAL 备份与失败回滚。

原生报告必须同时满足 `passed: true`、`error: null`；进程退出 0 本身不代表通过。采用本任务修复后仍有效的同候选证据，不重复与新增修改无关的场景。

| 场景 | 已完成记录 |
| --- | --- |
| 双栏布局 | [round3，12 项通过](ui-feedback-dual-pane.json)。 |
| 列配置与选择 | [round3，8 项通过](ui-feedback-list-columns.json)；[round4 同 profile 重启，1 项通过](ui-feedback-list-columns-reload.json)。 |
| 快速前往 | [round3，6 项通过](ui-feedback-quick-jump.json)。 |
| 菜单主题 | [round2，8 项通过](ui-feedback-theme-coherence.json)；其后菜单配色未变。 |
| 永久删除 | [round4，3 项通过](ui-feedback-permanent-delete.json)，含默认关闭、取消和真实历史。 |
| 新建／重命名／历史／弹盘 | [round4，13 项通过](ui-feedback-dialog-history.json)。 |
| 全局类型与分组 | [round5，6 项通过](ui-feedback-global-types.json)。 |
| 首页 | [round5，6 项通过](ui-feedback-home.json)，包含 900×600 首屏及清理入口检查。 |
| 图片网格、Miller 与工具栏 | [round5，6 项通过](ui-feedback-grid-media.json)，新分组标题及窄窗／大字号工具栏实际截图已查看。 |
| 预览与复制 | [round8，6 项通过](ui-feedback-preview.json)，含全宽自然比例顶裁、图片／按钮两种 Quick Look 入口、完整复制、实际滚动与关闭；默认及 20 px／700 截图已查看。 |
| 设置密度 | [round5，7 项通过](ui-feedback-settings-density.json)，三列字体、导航阴影、字号字重及浅深色截图已查看。 |
| 原生体验 | [round9，9 项通过](ui-feedback-native-experience.json)，含真实窗口失焦关闭、AppKit 七色色点、三视图文件夹标签色、权限拒绝／重试／路径输入焦点／选择取消及返回复查；5 张实际画面已查看。 |
| 设置控件 | [round5，8 项通过](ui-feedback-settings-controls.json)，包含实际拖动、键盘、持久化和布局。 |
| 选择器与文件操作回归 | round4：[原生选择器 6 项](ui-feedback-native-pickers.json)、[快捷传送 10 项](ui-feedback-quick-transfer.json)、[操作审阅 3 项](ui-feedback-operation-review.json)通过。 |

17 份原生报告全部通过，共 118 项检查。最终候选的 visual-test 构建、应用全部 targets／features 的 Clippy（`-D warnings`）、默认 all-targets 检查、workspace 格式及 24 个修改过的 vendor Rust 文件格式检查均通过。文档链接、证据清单和 Aegis 索引检查通过，文档检查器 12 项单元测试通过。[汇总](ui-feedback-verification.json)记录检查范围和重启结果。

round7 的原生激活失败来自 Mac 锁屏；系统解锁后 round9 完整通过，原始诊断仍保留在本机。vendor 独立 lib 测试仍有既有缺失素材及类型错误；本轮组件改动通过应用消费者的编译和原生交互验证，不把该独立测试写成通过。

| 预览图像与文字 | 当前实际渲染 |
| --- | --- |
| 深色窄窗长图 | [面板全宽、顶部裁切与紧凑详情](ui-feedback-captures/preview-portrait-dark-900.png) |
| 字号 20 px、字重 700 | [图片、完整预览按钮与名称同屏](ui-feedback-captures/preview-large-type-20-700.png) |
| 原隔离 profile 重启 | [Forest 主题、首页标签／驱动器／最近使用](ui-feedback-captures/preview-restarted-home.png) |

## 隔离预览已重启

以下为 37 项反馈完成时的重启记录；其后字体滚轮修复见文末补充。

2026-12-03 22:02:29（Asia/Shanghai），原隔离预览已更新为本轮二进制，PID `47614`、窗口 `134041`，1200×800。重启前核对旧 PID `84924` 的命令与已打开数据库，只停止该预览；正常安装应用继续运行。

沿用原 `md3-settings-20261203/preview-l3y00xez/profile`：设置 revision 仍为 54，浅色 Forest 强调色 `#6EAAA0`、中文、系统字体、网格 120% 和收藏启动偏好保留。启动后通过侧栏打开首页，实际查看标签一行、驱动器、最近使用与清理入口，启动日志为空。schema 从 2 升到 3，自动生成 `aether.sqlite3.v2-backup-69f5f565-7c6a-45b2-995f-73a2b8bed408.sqlite3`；备份 schema 2、revision 54、权限 0600，`integrity_check` 为 `ok`。恢复步骤沿用永久删除 ADR。

## 本机复验

原始日志、AX、截图和隔离 profile 位于 `/Users/macos/Library/Application Support/orca/chat-scratch/7bc691934c8e355e8b92badf024b177c/ui-feedback-20261203/`；唯一 target 是同级 `gpui-build/`。构建与原生窗口串行，避免候选或窗口相互干扰。

```sh
env CARGO_TARGET_DIR='<scratch>/gpui-build' CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 \
  cargo +1.99.1 build --locked --offline -p aether-gpui --features visual-test
env GPUI_A11Y_ACTIVE=1 AETHER_GPUI_DATA_DIR='<isolated-profile>' \
  AETHER_UI_SCENARIO='<scenario>' AETHER_UI_POLISH_CAPTURE_DIR='<captures>' \
  '<scratch>/gpui-build/debug/aether-gpui' --ui-smoke '<report.json>'
```

`list-columns-reload` 复用 `list-columns` 的 profile，验证真实进程重启后的配置。文件操作场景仅使用隔离夹具；卷弹出由平台 capture 路线验证命令，不卸载用户磁盘。

## 字体列表滚轮修复补充（2026-12-03）

build 10 的字体列表漏接嵌套滚动隔离：同一个滚轮事件先移动字体列表，再继续移动外层设置页。[修复前原生回归](ui-font-scroll-red.json)记录一次向下 96 px 后，内层从 0 变为 −96 px，外层同时从 −2147 变为 −2243 px。

字体列表现复用组件库既有 `contain_scroll`，由原生滚动处理更新内层后阻止传播。列表顶部和底部也保持隔离；鼠标移到列表外仍可正常滚动设置页。

[修复后原生回归](ui-font-scroll-green.json)完成 8 项检查，`passed: true`、`error: null`。新增检查在浅色／深色、1200×800／900×600 下分别验证像素滚动、行滚动、上滚、顶部／底部边界、实际字体按钮位移及外层独立滚动；原有字体选择、保存、复位、字号／字重和导航检查继续通过。浅色宽窗和深色窄窗的实际字体画面已查看。应用 all-targets／visual-test Clippy（`-D warnings`）、工作区格式和差异空白检查通过。

## 编辑按钮与表头轮廓补充（2026-12-03）

路径编辑按钮改用 Material 的 `Square`／`Wide` 圆角矩形，以主题图标色的 22% 透明度画细边，保留默认可见的轻轮廓。表头竖分隔线降为 `OUTLINE_VARIANT` 的 25%，底线 30%。末列右边界默认透明，剩余宽度与末列视觉连续；悬停／拖动时才显示淡色手柄，列宽、排序和配置的原合同保留。

[列表原生回归](ui-outline-green.json)9 项通过，包含最后一列拖宽 36 px、预览阶段不保存、松手保存一次且不改变排序，以及既有列显隐／顺序、名称拖宽和双栏横滚。默认表头、末列悬停和路径编辑的实际渲染已查看。

## 首页两行磁贴与勾选框补充（2026-12-03）

七色入口改为四列、两行的圆角磁贴，4＋3 排列，七块同宽同高、上下对齐，第二行第四格留空，保留实心色标与主题表面。按 12 月 4 日截图反馈修正第二排拉伸，验收比较全部七块的尺寸及上下列边线。普通窗口高 64 px；窗口高度不超过 650 px 时压为 48 px，并收紧外边距和区块间距。首轮在 900×600 下发现最近记录被裁切，已修正布局，并将验收加强为首条记录完整可见。

首页全选和逐行勾选框的静态未选中轮廓采用 `OUTLINE` 的 72% 透明度。选中填充、勾号、悬停、焦点、错误与禁用状态继续使用组件原有角色。该覆盖为显式可选 API，其他调用者维持原样。

[首页原生报告](ui-home-tiles.json)6 项通过，覆盖两行等宽／无重叠、宽窄浅深布局、最近记录选择与清理、颜色标签和驱动器导航。实际查看[浅色 900 px](ui-home-tiles-captures/home-light-900.png)及[深色 900×600](ui-home-tiles-captures/home-dark-900x600.png)。

## 文件滚动与顶栏新窗口补充（2026-12-03）

列表和 Miller 内容区只消费纵向滚轮分量，纯横输入忽略，到达上下边界也不再带动外层横向容器。底部 10 px 轨道接受横／纵滚轮，并保留原生滑块拖动。普通列表的横轨同步扣除右侧纵滚条 gutter，使轨道宽度与实际 ScrollHandle 视口一致；否则拖至最右端仍会少 10 px 行程。滚动条显隐改用透明度，避免 GPUI 的隐藏状态提前移除拖动／释放监听，导致末次拖动丢失。双栏每侧保留自己的滚动位置。原有 `⌘`＋滚轮缩放在 Capture 阶段先处理，继续有效。

顶栏“＋”单击在系统双击间隔结束后新建默认标签，遵循用户首页／默认目录；双击沿用 `NewWindow`，打开当前活动位置，原窗口不多留标签，快速三击不重复开窗。第二次按下即取消首击，即使持续按住也不会先开标签；监听采用按钮上方不阻断输入的透明层，避免被 Material 按钮命中层遮断。Enter、Space 和 `⌘T` 仍即时执行。

[新标签按钮原生报告](ui-new-tab-button.json)5 项通过，覆盖默认首页、自定义目录、键盘即时执行、双击／三击及第二击长按；新窗口沿用相同 profile 和共享服务，关闭后严格只保留原窗口。[列表回归](ui-scroll-axes-list.json)10 项通过，包含两轴隔离、边界滚动及拖动至最右端的严格误差检查；[Miller／媒体回归](ui-scroll-axes-miller.json)7 项通过，含内容双轴输入、底部横条双轴滚轮、拖动至末列及左右栏位置隔离。

## build 12 打包与实际启动（2026-12-04）

上述最终四份报告合计 28 项检查通过。续作时直接读回原始报告与最终源码，补归档四列对齐后的 Home 报告和浅深截图，未重复运行已有效的原生场景。默认 features dev 构建完成于 21.36 s，最新 all-targets／visual-test Clippy（`-D warnings`）完成于 13.30 s；workspace 格式、vendor checkbox 定向格式和差异空白检查通过。

本地 `dist/Aether Explorer GPUI.app` 已更新为 0.1.0 build 12：arm64、默认 features、不含 `visual-test`、ad-hoc 签名，`codesign --verify --deep --strict` 与 `plutil -lint` 通过。旧 build 11 保留在 `dist/Aether Explorer GPUI - before UI build12.app`。先核对旧 PID `2043` 的完整可执行路径及已打开数据库，再仅停止该预览并切换开发包。

00:17:43（Asia/Shanghai）启动 build 12，PID `80966`、窗口 `134988`。原隔离 profile 的 schema 3、revision 59、Aurora `#5EEAD4` 浅色、中文、系统字体 14／400、网格 120% 和收藏启动偏好保留。[实际打包窗口](ui-home-tiles-captures/build12-started.png)显示收藏空态、完整工具栏与导航，启动 stdout／stderr 均为空；首页浅深布局由上方最终原生截图验证。

Orca GUI 自动化两次读取窗口均返回 Accessibility 权限错误，期间权限查询显示已授权，未修改系统授权或通过其他身份执行窗口操作。单独的 Screen Recording 路径可用，已捕获并查看实际应用窗口。打包后的按钮操作未重跑；同一源码候选的 28 项原生交互报告继续作为行为证据。Downloads 的系统目录授权问题仍由原跟进项记录，本轮未验证其恢复。机器可读记录见[build 12 交付证据](ui-home-scroll-build12.json)。

实现继续使用既有 Home、ScrollHandle 与 NewWindow 路径；双击计时收纳到独立 46 行模块，未新增依赖、数据库格式或窗口创建 owner。复杂度增量集中在交互回归；`home.rs` 从 761 行增至 801 行，仍归同一首页模块，本轮不追加布局抽象。架构与当前 `DESIGN.md` 对齐，未引入新的兼容或回退路径。
