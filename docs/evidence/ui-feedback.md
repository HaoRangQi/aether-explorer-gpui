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

## 磁贴缩小与双语 README（2026-12-04）

按最新截图反馈继续缩小：首页磁贴统一高 48dp，整组最大宽 640dp，保持左对齐和四列 4＋3；色点从 22dp 减至 18dp，文字从 15dp 减至 13dp，圆角从 20dp 减至 16dp。[紧凑首页原生报告](ui-home-compact.json)6 项通过，实际查看浅色 1200dp 与深色 900×600。验收直接限制每块高度与最大宽度，同时检查上下逐列对齐和最近记录首行可见。

根 README 改为中文项目首页，顶部链接完整 `README.en.md`，英文版提供返回中文入口。结构参考 Rustyfiles、Files、Spacedrive 的项目 README：产品简介、真实截图、功能、快速开始、快捷键、构建、数据、贡献和许可证。说明以当前脚本与源码为依据，保留开发预览阶段、独立 profile、跨卷复制保留源及按需远程／AI 请求的实际条件；中英 7 组 shell 示例一致，本地链接、HTML 图像、导航锚点与代码围栏检查通过。

浅深截图由独立空 profile 的真实 GPUI 窗口生成，分别显式设置 light／dark，未编辑图像或使用日常文件内容：[浅色首页](../assets/readme/home-light.png)、[深色首页](../assets/readme/home-dark.png)。

参考原文：<https://raw.githubusercontent.com/gelenmedya/rustyfiles/main/README.md>、<https://raw.githubusercontent.com/files-community/Files/main/.github/README.md>、<https://raw.githubusercontent.com/spacedriveapp/spacedrive/main/README.md>。本轮只借鉴文档组织，不沿用其平台、发布或性能声明。

## 跨窗口文件移动实测（2026-12-04）

用户追加的跨窗口移动已建立独立 `file-windows` 原生场景，复用真实窗口、文件行输入、系统剪贴板、操作预检／确认和共享任务。[最终报告](ui-file-windows.json)6 项通过：

- 窗口 A 剪切、窗口 B 粘贴，预览及取消都不改变源或目标。
- 再次粘贴并确认，`beta.txt` 源项消失，目标内容为原始 `beta fixture\n`。
- 跨窗口应用内文件拖放遵循 `move` 偏好，确认后 `alpha.txt` 源项消失，目标字节一致。
- `ask` 选择框取消后保留 `apricot.txt`，目标无新增。
- 再次拖放，选择“移动到此处”并确认，`apricot.txt` 源项消失，目标字节一致。
- 两侧 watcher 都更新；原目标 `child.txt` 内容保留，关闭测试创建的第二个窗口后只留原窗口。

已查看[移动后的源窗口](ui-file-windows-captures/cross-window-file-source-after.png)与[目标窗口](ui-file-windows-captures/cross-window-file-target-after.png)。输入通过两个原生窗口的 `dispatch_keystroke` 与 `Window::dispatch_event`，不直接调用移动处理函数。该检查覆盖应用内跨窗口拖放，未模拟系统 NSDraggingSession 或硬件鼠标路径。

首轮完成前 4 项后因 `drop-move` 没有测试定位点停止；在原按钮补齐既有 `ui_test::probe` 后，完整场景于 5.672 s 通过。文件移动逻辑未改动；测试 profile、源目标和失败轮次均留在独立 scratch。运行时输出一条 macOS `sandbox_extension_consume` 诊断，后续实际任务、文件字节、目录库存和窗口清理均通过。

## 两列快捷键、复制标签与 AI 软件设置（2026-12-04）

本轮最终首页为七色加“所有标签”的 4＋4 八磁贴；驱动器名称有默认胶囊底，最近名称与父路径同排省略。默认打开和打开方式均在成功后写入唯一最近记录，失败不记录。双语 README 的浅深截图已用独立空 profile 重新生成。

快捷键卡片在 1100dp 及以上窗口两列、窄窗单列，支持录制、冲突提示、单项和全部恢复；终端名称及删除按钮合为同一胶囊。脚本改成逐行输入，允许空行、选择文件、独立勾选与删除，按启用顺序执行并保持全局开关和导入审阅。标签右键新增“复制标签”，在源右侧激活独立副本。

AI 助手默认文件／选区，可切“软件设置”。只接受主题、字号、字重和 HTTP(S) 壁纸，预览不写入；确认后原子保存配置、公开快照、差异与资源引用，设置记录可导出和撤回。按字段撤回保留后来无关偏好，触及字段变化或 revision 过期则拒绝。设置历史入口在 AI 助手、操作历史和 AI 提供商页；记录保留在 profile，界面读取最近 100 条。

| 最终原生报告 | 项数 | 直接验证 |
| --- | --- | --- |
| [首页](ui-home-eight.json) | 9 | 八磁贴等尺寸、宽窄浅深、驱动器胶囊、单行最近、清理与自定义标签 |
| [打开方式与最近记录](ui-open-with-recents.json) | 11 | 默认／替代应用成功入列，失败不记录，级联、复制完整路径 |
| [跨窗口文件移动](ui-file-windows.json) | 6 | 两窗口真实文件结果、取消和 watcher |
| [快捷键／终端](ui-shortcuts-columns.json)及[重启](ui-shortcuts-reload.json) | 5＋1 | 录制替换原键、文本复制、冲突／恢复、双列／单列、终端删除和持久化 |
| [逐行脚本](ui-terminal-scripts.json)及[重启](ui-terminal-scripts-reload.json) | 4＋1 | 添加／输入／选择／取消／删除，真实命令输出顺序、启停、空白和统一导出 |
| [复制标签](ui-duplicate-tab.json) | 1 | 原生菜单取消／复制，新 ID、相同位置／视图和独立导航 |
| [AI 设置](ui-ai-settings.json)及[重启](ui-ai-settings-reload.json) | 5＋1 | 无文件入口、真实 HTTP 请求、预览取消／失效、两窗／草稿／过期冲突、实际备份导出、离线壁纸撤回和恢复 |
| [设置控件回归](ui-settings-controls-final.json) | 7 | 数值、颜色、保存／复位和保留策略；旧弹窗脚本路径由专属行场景取代 |
| [提供商显式选择](ui-ai-provider-explicit.json) | 1 | 没有明确选择时不自动选第一个服务 |

共 52 项，输入为真实 GPUI 窗口中的按键和鼠标事件，原生菜单使用既有 AppKit 测试钩子。保存面板打开和取消实际执行，写出路径通过隔离测试 fixture 提供，文件由生产原子写入链生成；没有调用真实外部 AI 服务。跨窗口系统拖放与硬件输入的边界见上一节。

已查看[浅色两列快捷键](ui-settings-finish-captures/shortcut-card-light-1200.png)、[深色单列](ui-settings-finish-captures/shortcut-card-dark-900x600.png)、[终端胶囊](ui-settings-finish-captures/terminal-options-light.png)、[900px 脚本行](ui-settings-finish-captures/terminal-scripts-dark-900.png)、[AI 浅色差异](ui-settings-finish-captures/ai-settings-preview-light.png)、[深色设置记录](ui-settings-finish-captures/ai-settings-history-dark.png)和[窄窗滚动后的壁纸审阅](ui-settings-finish-captures/ai-settings-four-fields-scrolled-900.png)。

验收中发现并修复三个界面问题：空白脚本输入的 label 与 placeholder 重叠，移除重复占位文字；四项 AI 差异让嵌套 flex 区压缩图片至零高度，改为对话框统一滚动并固定图片高度；AI 入口沿用旧文件范围限制，空收藏无法进入软件设置，改为允许打开助手、生成时分别校验作用域。每项均在失败候选保留后复验。壁纸 fixture 的非阻塞 socket 导致大图响应中断属于测试服务问题，切回阻塞 accepted socket 后完成下载与离线回退测试。

核心 AI 7 项覆盖非法字段、事务故障注入、重复确认、撤回冲突、资源引用、v3 升级备份与 secret 引用脱敏；相关迁移与文件边界 39 项通过。GPUI 110 项、平台 24 项通过，未测覆盖率百分比。最终全工作区 all-targets／visual-test Clippy（`-D warnings`）与默认 features 构建通过；Rust 1.99.1 新 lint 提示的两处旧平台测试改为等价迭代／借用写法，平台 24 项复验通过。

架构继续使用唯一 Settings；新增 core 计划／事务和 GPUI 审阅／资源 owner，删除旧硬编码 keymap、Help 弹窗和脚本卡片实现。`app.rs` 从 1306 降至 1290 行，`home.rs` 已降至 800 行以下；新生产模块最大 422 行。测试调度 `runner.rs` 从 794 到 808 行，仅增加场景注册；下次增加场景时可按入口分类拆注册。AI 内容 renderer 和原子事务为较长的单职责块，副作用与持久化已拆开，后续新增字段继续按这一边界扩展。

设置记录不自动清理，崩溃前未提交图像可能留在资源目录；JSON 不携带图片。完整离线恢复需保存数据库和 `settings-wallpapers/`。这些实际边界及 schema 4 恢复已写入[实施决定](../aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)，未沿用旧提案中的全手动日志与自动清理承诺。

## build 15 打包与恢复（2026-12-04）

最终默认 features 的开发包为 `dist/Aether Explorer GPUI.app`，0.1.0 build 15、arm64、ad-hoc，未启用 visual-test。`codesign --verify --deep --strict`、`plutil -lint` 通过；当前原生进程 PID 40884、窗口 136657、1200×801，已查看[实际启动画面](ui-settings-finish-captures/build15-started.png)。收藏默认页与 AI 入口正常显示，stdout／stderr 均为空；交互验收使用同源码的上方原生报告。

先精确核实 build 14 的 PID 91428、可执行路径与打开数据库，再只停止该应用。schema 3→4 前创建的 v3 备份 `integrity_check=ok`，备份中的原设置 payload 和 revision 与升级前完全一致；升级后同样保持 revision 74、Otty、浅色、中文、系统字体 14／400、网格 120% 与收藏启动偏好。未回写早先快照。

build 14 保留为 `dist/Aether Explorer GPUI - before UI build15.app`；最终入口修复前的 build 15 另保留在 `dist/Aether Explorer GPUI - before final UI build15.app`。旧版本恢复需将 v3 备份放入独立 profile，并用 `AETHER_GPUI_DATA_DIR` 指向该恢复目录；不能让旧二进制打开 schema 4。精确本地包、profile、备份路径和校验结果见[机器记录](ui-settings-build15.json)。正常安装包、其他应用和全部旧开发包保留。

## 终端交互与操作效率修正（2026-12-04）

配置终端直接执行全部启用行，简单命令以 `;` 和换行组合成一个命令串，只打开一个窗口。Otty 按所选 bundle 的身份识别，使用该安装内的 CLI；系统 Terminal 的交互 zsh 显示用户命令、保存历史，普通非零退出后仍保留输入、变量和工作目录。选文件行显示转义后的 `./所选脚本`；不限制后缀、不猜解释器、不验证执行权限，手工改命令会清除文件绑定。真实执行夹具为带 shebang 和执行权限的 `startup-demo.sh`。

中文终端错误经结构化 code 映射，并覆盖英文和导入语言包；扩展预览的工作目录等标签同样本地化。AI 标题缩为 18px，长路径单行省略，输入改为真正的文本域：默认 3 行、Enter 换行、拖动至 3–12 行。取消动作统一 tonal 胶囊。

空白右键保留已选文件；粘贴根据系统文件剪贴板启停，禁用时颜色变浅且点击无操作。列表全部 8 列均支持升降序，并显示排序状态。新建与压缩提供可编辑默认名称，单文件压缩默认 `原文件名.zip`，重名自动递增；提交名称后直接预检执行，错误留在原输入框。废纸篓直接执行并记录共享任务和历史；MacTrash 没有可靠恢复 token，应用内如实显示不可撤销，恢复仍由 Finder 处理。

| 最终原生报告 | 项数 | 验证内容 |
| --- | --- | --- |
| [终端入口](ui-build16-terminal.json)及[进程重启](ui-build16-terminal-reload.json) | 5＋1 | 添加、编辑、选取真实脚本、顺序、禁用、导出、无确认、本地化与持久化 |
| [追加 UI](ui-build16-followups.json) | 10 | 空白右键与 AI 选区、三行文本域及拖动、文件剪贴板灰态、默认与自定义压缩、名称边界、直接 Trash、全部 8 列升降序、预览与隐藏文件按钮的选中状态 |
| [名称与历史](ui-build16-dialog-history.json) | 13 | 重命名／新建直接执行、冲突保留、标签、历史筛选分页、弹卷身份复查 |
| [AI 设置](ui-build16-ai-settings.json) | 5 | 本地 HTTP fixture 经生产链验证差异、输入失效、两窗同步、备份导出、按字段撤回及断网壁纸恢复 |
| [完整流程](ui-build16-standard.json) | 15 | 文件选择、搜索、导航、新建、剪贴板复制移动、冲突取消、真实历史撤回、AI 文件计划和新窗口 |

共 49 项原生检查。输入为 GPUI 窗口事件和原生按键；文件操作使用隔离文件，AI 使用本地服务，完整流程的撤回对象是复制／移动与 AI 文件操作。真实 [Terminal](ui-build16-system-terminal.json) 和 [Otty](ui-build16-otty.json) 另经生产派发入口打开新窗口、执行真实脚本，确认失败后的 shell 进程仍存活。平台 PTY 回归还发送了第二条命令，验证变量和目录保留、别名加载及真实用户目录中的 Terminal 会话历史。Otty 现有 pane 的输入 IPC 被用户禁用，测试未修改该配置；新窗口以 `--command` 派发并只读截图。

已实际查看[三行输入](ui-build16-captures/ai-three-line-input.png)、[拖动放大](ui-build16-captures/ai-expanded-input.png)、[深色窄窗](ui-build16-captures/ai-dark-900x600.png)、[粘贴禁用](ui-build16-captures/paste-disabled.png)／[启用](ui-build16-captures/paste-enabled.png)、[排序标记](ui-build16-captures/sortable-column-headings.png)、[压缩默认名](ui-build16-captures/archive-default-name.png)、[中文提示](ui-build16-captures/terminal-error-zh.png)、[真实 Terminal](ui-build16-captures/system-terminal.png)和[真实 Otty](ui-build16-captures/otty.png)。

最后追加的两个工具栏按钮沿用 List 的 Tonal 胶囊：开启预览侧栏或显示隐藏文件时呈现选中底色，关闭恢复 Standard。原生检查覆盖真实隐藏文件显隐及侧栏 X 关闭后的状态同步；[浅色关闭](ui-build16-captures/toolbar-toggles-off-light.png)、[开启](ui-build16-captures/toolbar-toggles-on-light.png)、[恢复](ui-build16-captures/toolbar-toggles-restored-light.png)和[深色关闭](ui-build16-captures/toolbar-toggles-off-dark.png)、[开启](ui-build16-captures/toolbar-toggles-on-dark.png)、[恢复](ui-build16-captures/toolbar-toggles-restored-dark.png)六张实际画面均已查看。

真实验证暴露并修复两项平台问题：Terminal 的系统 rc 在临时 ZDOTDIR 创建会话目录，造成历史路径错误与清理报错；现在恢复真实目录后按正常顺序加载系统／用户 rc。Otty 新窗口实际启动耗时 3.75 秒，超过 CLI 默认 3 秒而误报超时；现使用 15 秒应答时间，只有未启动 code 3 才启动应用后有限重试，不对已派发超时重开窗口。

最后回归另纠正两处测试前提：原生脚本 fixture 加载本机 shell 配置，第二条输出比 6 秒期限晚约 0.4 秒，实际两行结果正确；测试改用夹具 ZDOTDIR，生产用户 rc 路径由上述真实终端和 PTY 验证。标准流程按旧固定菜单序号点成“全选”，现复用按菜单项身份定位并检查键盘焦点的既有 helper，随后 15 项通过。失败报告保留在 scratch 的 `terminal-final` 和 `standard-build16-final`，没有将它们计入通过数。

Finder 复用仅完成[可行性研究](../finder-services-feasibility.md)：系统 Services 可以由 AppKit 动态筛选，推荐增加当前选区文件 URL 的 responder 桥接；Finder Sync 专属菜单没有供任意文件管理器全部托管的公开合同，本轮未实现或调用服务。

架构与当前 `DESIGN.md` 及[设置定制决定](../aegis/adr/implemented/feature/2026-12-04-settings-customization.md)对齐：Settings 继续唯一持久配置，命令组合和终端生命周期归平台，文件操作复用现有预检、共享任务和历史。删除非交互启动与日常终端／Trash 的多余确认；保留普通扩展显式确认、导入审阅和永久删除的独立确认。

复杂度：`settings.rs` 861→867 行，仅增加原有脚本字段校验；`app.rs` 1290→1289 行；测试调度 `runner.rs` 808→816 行。平台原 `extension.rs` 638→704 行，交互启动、Otty 和命令组合分别归独立模块，未建立第二个执行 owner。较长 UI renderer 继续复用已有组件；新增逻辑集中在当前职责，后续扩展测试场景时再拆分调度。vendor 独立套件仍有既有缺失素材／类型错误，本轮依赖应用消费者检查和真实弹层验收，未声称其独立套件通过。

## 粘贴冲突、撤销、模型与单段波浪（2026-12-04，build 17）

普通粘贴、复制／移动和拖放在预检后直接提交任务；同名时显示“文件名已存在”，提供同时保留、跳过、替换和取消，点击处理方式后立即执行。Enter 保留选择窗口。新操作重新检查冲突，不沿用上次替换；同目录复制禁用替换自身。弹窗期间源或目标对象被外部替换会停止执行，失败返回后恢复文件工作区焦点。

`⌘Z` 从 Store 查询最近可撤销的原生记录，复用原有 revision、身份校验和历史撤销任务；不受历史面板筛选／分页影响。路径等文本输入继续使用文字撤销。替换、永久删除和没有恢复 token 的 MacTrash 不提供应用内撤销。

Ollama 在新增类型和已配置列表优先，新建默认选中，执行仍要求明确选择提供商。模型刷新读取草稿，单选下拉支持搜索、空态和错误；草稿不提前写 Settings 或 Keychain，更改服务身份、凭据或关闭弹窗使旧请求失效。Magpie 推荐入口核验本机网关后实际读取模型列表，无推理请求。

AI 等待只有一个连续波浪，从左侧可见波形缓慢增长，8 秒后满宽循环；未知进度辅助功能语义保留。Reduce Motion 固定半宽。结构化错误在 UI 线程按当前语言／导入包转换，保留原文件名、路径和模型正文；导入 API 的原诊断字符串合同继续有效。

| 最终原生报告 | 项数 | 验证内容 |
| --- | --- | --- |
| [粘贴与撤销](ui-build17-paste-undo.json) | 9 | 普通直执、文字焦点、复制／移动撤销、四选项、策略不继承、同目录和外部替换保护 |
| [标准流程](ui-build17-standard.json) | 15 | 原生剪贴板、名称输入、文件结果、历史撤回、AI 文件计划与新窗口 |
| [跨窗口文件操作](ui-build17-file-windows.json) | 6 | 两窗冲突取消、剪切与拖放直执、真实字节和 watcher |
| [快捷传送](ui-build17-quick-transfer.json)、[结果定位](ui-build17-quick-transfer-results.json)、[所有权](ui-build17-quick-transfer-ownership.json) | 10＋6＋5 | 显式目标选择、结果身份、剪切上下文、并发任务与来源位置保持 |
| [名称与历史](ui-build17-dialog-history.json) | 13 | 新建／重命名、局部错误恢复、历史筛选分页、弹卷身份 |
| [追加 UI](ui-build17-followups.json) | 10 | 三行文本域／拖动、选区、粘贴灰态、压缩名称、Trash、8 列排序与工具栏开关 |
| [AI 设置](ui-build17-ai-settings.json) | 5 | HTTP fixture、差异审阅、两窗、备份、冲突撤回与离线壁纸 |
| [布局与交互](ui-build17-polish.json) | 19 | 原生键盘焦点、1200×800／900×600 弹窗、滚动条、Miller、Reduce Motion 与可访问名称 |
| [模型选择](ui-build17-provider-models.json) | 4 | Ollama 顺序、刷新去重、真实搜索单选、保存编辑、空态／错误和过期请求 |
| [Magpie](ui-build17-provider-magpie.json) | 1 | 真实本机网关发现与模型读取 |
| [冲突本地化](ui-build17-localization.json) | 1 | 同一真实冲突的中英文标题及取消不改原文件 |
| [波浪](ui-build17-ai-wave.json) | 2 | 0／4／7.4／8.4 秒像素采样的单段增长循环与减少动态效果 |

共 14 份报告、106 项，全部 `passed: true`、`error: null`。实际查看[同名处理](ui-build17-captures/paste-name-conflict.png)、[搜索单选](ui-build17-captures/provider-model-search.png)、[深色保存后编辑](ui-build17-captures/provider-saved-model-dark.png)和[窄窗提供商](ui-build17-captures/provider-dialog-narrow.png)。波浪的[起点](ui-build17-captures/ai-wave-start.png)、[中段](ui-build17-captures/ai-wave-middle.png)、[接近满宽](ui-build17-captures/ai-wave-near-full.png)、[下一轮](ui-build17-captures/ai-wave-next-cycle.png)及[静态模式](ui-build17-captures/ai-wave-reduced-motion.png)保留为夹具证据。跨窗输入仍为应用内事件，不包含系统 NSDraggingSession 或硬件鼠标路径。

此前 `paste-undo-final` 通过外部替换保护后暴露失败返回焦点未恢复，已在预检完成分支恢复焦点；本次 9 项完整通过。曾误用默认 features 二进制导致 smoke 超时，没有把该轮当作生产失败或通过。最终先等待 visual build 退出 0，再保存独立候选，后续默认构建不会覆盖它。`polish-build17` 的旧菜单固定序号已改为既有 `activate_action` 按动作定位，并在新默认名称上明确全选输入；补齐该场景要求的 `GPUI_A11Y_ACTIVE=1` 后 19 项通过。失败轮次保留在 scratch。

工作区测试和 all-targets／visual-test Clippy（`-D warnings`）通过。工作区 3 项忽略分别为投影 microbenchmark、显式真实终端和重开终端测试；真实 Terminal／Otty 与 PTY 证据见上一节。末次 GPUI lib 116 项通过，默认 features 构建及格式通过；未测覆盖率百分比。vendor 独立套件的既有问题沿用上一节边界。

## build 17 开发包与启动首页

`dist/Aether Explorer GPUI.app` 为 0.1.0 build 17、arm64、默认 features、ad-hoc；`codesign --verify --deep --strict`、`plutil -lint` 通过。应用 PID 25197、窗口 138758、1200×801 已启动并实看：首页、八磁贴、真实驱动器和最近记录正常，stdout／stderr 为 0 字节。真实 profile 画面只保存在本地，版本库保留上方隔离夹具截图。

启动读取既有 `defaultHomePath`，源码默认本来就是 `aether://home`。按此次用户要求通过 Store CAS 将当前预览的收藏启动页改为首页，revision 109→110，完整 values 读回与“原配置仅此一项变化”一致；打包启动后 revision 和 payload 再次完全一致。Otty、浅色、中文、系统字体 14／400 和网格 120% 保留。维护用临时 example 已删除。

第一次打包在交换应用前的 SQLite WAL 只读检查停止，build 16 未被移动；确认数据库可写且 query-only 查询正常后，脚本改用 `mode=rw` 初始化 WAL sidecar 并立即开启 `query_only`，未执行数据写入。原 staging 保存在 scratch，再次打包成功。build 16 留在 `dist/Aether Explorer GPUI - before UI build17.app`；回退时仅停止当前开发应用、保留 build 17、恢复 build 16，并指向相同 schema 4 profile，不恢复旧设置快照。详见[机器记录](ui-build17-package.json)。

## 外置磁盘、首页、AI 记录与空白菜单（2026-12-04，build 18）

侧栏“外置磁盘”改用独立设备页面，复用现有存储渲染、卷列表与后台刷新。平台用 NSURL 的 internal／root／local／browsable 属性、挂载位置、快照标志和 DiskArbitration 设备协议判断 `is_external`；系统／不可浏览恢复卷、快照、网络和磁盘映像不列为外置盘，未知属性不猜测。可弹出性保持独立，非可弹出的外置卷仍可打开；显示名称不参与分类，测试允许名为 Recovery 的真实外置设备。首页及存储总览保留原卷列表。

本机只读系统探测确认 `/` 为内部系统卷、`/Volumes/Recovery` 为内部且不可浏览，当前没有真实外置盘。平台单测覆盖分类、未知属性、映像和原生协议读取；原生场景注入内置／恢复／快照和外置夹具，验证过滤、浅深空态、真实目录打开及刷新恢复系统列表，没有挂载测试磁盘或执行真实弹盘。

AI 设置记录使用不可压缩条目，16dp 内边距和条目间距，标题／状态、时间 revision、字段前后值与操作区分组。状态消费原撤回关系，长值单行省略，完整历史及导出保持。文件、软件设置、设置记录只有当前内容入口使用 Tonal 与选中语义。首页驱动器名称使用轻淡中性底，最近名称与路径相隔 32dp，仍保持单行和截断。

空白右键保留勾选并显示空白菜单，文件右键显示文件菜单；两种菜单按 Directory／Selection 命中目标派发，Material 与系统菜单共用。空白处的新标签、新窗口和终端使用当前目录，“取消选择”依据真实选区启用；原快捷键仍作用于选区。

| 本轮有效原生报告 | 项数 | 验证内容 |
| --- | --- | --- |
| [AI 设置](ui-build18-ai-settings.json) | 6 | 三入口唯一高亮、多记录分组／操作区、浅深宽窄、撤回导出及壁纸 |
| [首页](ui-build18-home.json) | 9 | 名称与路径间距、四列磁贴、最近记录操作及卷打开 |
| [外置磁盘](ui-build18-storage.json) | 4 | 真实侧栏入口、过滤／空态、夹具打开、刷新和原总览 |
| [终端](ui-build18-terminal.json) | 5 | 脚本行、顺序启停、无确认派发、JSON 与中英文错误 |
| [名称与历史](ui-build18-dialog-history.json) | 13 | 直接操作、错误恢复、历史筛选分页与弹卷身份复查 |
| [标准流程](ui-build18-standard.json) | 15 | 剪贴板、文件结果、撤回、AI 文件操作与新窗口 |
| [追加 UI](ui-build18-followups.json) | 13 | 三视图菜单目标、保留勾选／取消选择、新标签目录、系统菜单及前轮 UI |
| [主题菜单](ui-build18-theme-coherence.json) | 8 | 两组浅深主题、级联／禁用像素、空白菜单、Escape 焦点和既有入口 |

共 8 份最终报告、73 项全部通过，`error: null`。独立[菜单专项](ui-build18-context-targets.json) 2 项也通过，与追加 UI 中两项重复，未计入 73 项。前轮 build 17 的 106 项保留为原候选证据，本轮只重验受影响范围。

已实看首页[浅色宽窗](ui-build18-captures/home-light-1200.png)、[浅色窄窗](ui-build18-captures/home-light-900.png)、[深色窄窗](ui-build18-captures/home-dark-900.png)和[900×600](ui-build18-captures/home-dark-900x600.png)；AI 记录[浅色多条](ui-build18-captures/ai-history-records-light-1200.png)和[深色滚动](ui-build18-captures/ai-history-records-scrolled-dark.png)分组清楚。外置页的[空态](ui-build18-captures/external-empty-light.png)、[深色空态](ui-build18-captures/external-empty-dark.png)、[浅色夹具](ui-build18-captures/external-device-light.png)、[深色夹具](ui-build18-captures/external-device-dark.png)均正常；List／Grid／Miller 的[空白菜单](ui-build18-captures/blank-menu-checked-cmd2.png)保留选区且动作正确。

测试过程曾因旧场景名 `theme-menus` 回落到标准流程，现按实际内容归档为 standard；正确的 `theme-coherence` 已单独通过 8 项。最初外置测试只查交互快照，遗漏已有 AX Group，改读完整 AX 树后验证正确列表。三视图夹具需先明确清空同路径恢复的选区；Grid 在关闭浮层后立即重开得到空菜单，等待关闭动画后完整通过，没有把这些无效轮次计为通过或扩大为生产修复。

`cargo +1.99.1 test -p aether-platform-macos -p aether-gpui --lib --locked --offline`：平台 33 项、GPUI 117 项通过。`cargo +1.99.1 clippy --workspace --all-targets --features aether-gpui/visual-test --locked --offline -- -D warnings`、`cargo +1.99.1 fmt --all -- --check` 和默认 features 构建通过。测试等待调整不改变生产候选；visual 可执行文件冻结后才进行默认构建。覆盖率百分比未测，真实外置盘插拔和弹出仍未覆盖。

## build 18 开发包与恢复

默认 features 的 0.1.0 build 18、arm64、ad-hoc 包已写入 `dist/Aether Explorer GPUI.app`。签名、plist 校验通过。打包前核对 build 17 的 PID 25197 和打开的 profile，再仅停止该进程；停止后读取最终设置并沿同一 profile 启动。新 PID 7729、窗口 139169，schema 4、revision 110 与完整 payload 均保持，stdout／stderr 为 0 字节。

默认包窗口最初因 macOS 锁屏／屏幕休眠而未完成实看，`cua-driver` 返回 `screen_locked`，没有发送输入。2026-12-04 续作时已解锁，对同一 PID 7729／窗口 139169 核对并实看完整加载后的首页；本地截图 `/tmp/aether-review19-before-final.png`，此项依赖已关闭。

build 17 保存为 `dist/Aether Explorer GPUI - before UI build18.app`；回退只交换应用包并使用同一 schema 4 profile，保留当前偏好，不恢复旧配置快照。真实 profile 截图留在本地。详见[包与启动记录](ui-build18-package.json)。

## 十项追加反馈修复（2026-12-04，build 19）

1. 通知 X 悬停同时暂停自动消失和圆环，移开后按剩余时间继续；同文替换及静止鼠标下替换使用独立按钮身份。
2. Material 菜单采用局部 MenuDensity::Desktop，32dp 行高、小号文字与 18dp 图标；NSMenu 使用 12pt 字体及 14pt 图标，级联与原动作保持。
3. MacTrash 保存 NSFileManager 返回的精确项目 URL，core 核对原父目录及项目身份后通过私有暂存、不覆盖移动真实恢复。原位置占用或回执被换对象时明确失败，不报恢复成功；占位移开后可重试。旧无回执记录不可恢复，Cmd+Z 不跨过最近不可撤销操作。
4. ZIP 在私有目录验证和解压，再复用 commit 提交顶层输出；KeepBoth／Skip／Replace 生效，保留实际输出及撤销身份。通知与历史统一从实际执行／undo_state 汇总，成功在前，失败数和原因最后以 error 色显示。
5. 时间升降序按真实日期混排文件和目录，取消时间排序中的无条件目录优先。
6. 未知大小 `—` 与缺失日期固定最后，不受升降序反转影响。
7. 编辑路径改用与个人目录一致的 Cookie7Sided 花瓣底形，保留原输入与点击入口。
8. SMB 支持主机／共享地址、macOS 系统认证及共享选择，挂载后应用内浏览，多共享开多个标签；保存地址与用户名，重连继续系统挂载，密码不写入配置。
9. 详情页复制图标静态 45% 强度、悬停恢复，复制反馈和缺失值禁用保持。
10. 永久删除沿用每次独立确认，普通 Enter 不触发；移到废纸篓不确认。

| 有效原生报告 | 项数 | 主要证据 |
| --- | --- | --- |
| [通知](ui-build19-notices.json) | 7 | 剩余时间、进度暂停、替换、Reduce Motion 和无绘制帧到期 |
| [追加复核](ui-build19-review-fixes.json) | 5 | 32dp 菜单、菜单 Trash 后 Cmd+Z、占位失败和重试、SMB 多共享及保存重连 |
| [永久删除](ui-build19-permanent-delete.json) | 3 | 默认关闭、独立确认、取消／Enter 保留文件与真实删除 |
| [预览](ui-build19-preview.json) | 6 | 浅深宽窄、真实完整复制、滚动后操作、字号字重和关闭 |
| [粘贴撤销](ui-build19-paste-undo.json) | 9 | 四种冲突选择、真实字节、焦点及源／目标替换保护 |
| [结果定位](ui-build19-quick-transfer-results.json) | 6 | 实际输出、撤销后无定位、并发刷新与替换对象 |
| [主题菜单](ui-build19-theme-coherence.json) | 8 | 浅深主题、级联、禁用像素、键盘与空白菜单 |
| [系统菜单](ui-build19-native-menus.json) | 8 | AppKit 指针、重开取消、真实动作、拆窗合并与主线程活性 |

共 8 份报告、52 项全部 passed，error 为 null。实际查看[暂停通知](ui-build19-captures/notice-hover-paused.png)、[恢复失败原因](ui-build19-captures/review-failed-undo-reason.png)、[紧凑菜单与路径花瓣](ui-build19-captures/review-compact-menu-and-path-petal.png)、[SMB 表单](ui-build19-captures/review-smb-connect-form.png)、[挂载后双标签](ui-build19-captures/review-smb-mounted-in-app.png)、[复制按钮浅色](ui-build19-captures/preview-landscape-light-1200.png)／[深色](ui-build19-captures/preview-landscape-dark-1200.png)及[删除确认](ui-build19-captures/permanent-delete-confirmation.png)。SMB 截图底部保留的是前一步恢复冲突的手动关闭错误栏。菜单的[浅色级联](ui-build19-captures/theme-forest-light-cascade.png)与[深色级联](ui-build19-captures/theme-forest-dark-cascade.png)也已实看。

SMB 使用隔离挂载返回夹具，经生产保存、重新打开 Store、点击已保存连接和应用内目录加载链验证；未连接用户示例服务器，真实 NAS 的认证、断连和网络兼容性尚未测试。平台 API 签名与取消合同已核对本机 Apple NetFS.h。真实系统 Trash 测试使用临时文件和目录，仅访问本次回执，不列举用户废纸篓。

工作区 `cargo +1.99.1 test --workspace --locked --offline` 退出 0，GPUI lib 118、平台 lib 34 项通过。最后针对机械 Entry 修正及回执替换测试执行 archive 8、history_import 10、trash_restore 1，共 19 项通过。3 项既有忽略仍为性能 benchmark 和两个真实终端场景；本轮未测覆盖率百分比。all-targets／visual-test Clippy（-D warnings）、默认 features 构建、fmt、文档与 Aegis 检查通过。vendor 独立套件的既有素材／类型问题保持前轮边界，当前菜单由消费者编译及真实弹层验证。

失败轮次如实保留：前会话原生 hover 因按钮阻止父层事件而失败，改为直接绑定 MaterialButton；静止鼠标替换由 serial 按钮身份修正。菜单 Trash 后 Cmd+Z 的焦点失效在预检返回时修复。主题回归首次被 100 秒外部上限截断，完整运行耗时 111549ms 后通过；系统菜单首次重开失败，补诊断并在 GPUI_A11Y_ACTIVE=1 的完整原生运行中 8 项通过，同一生产菜单代码未再复现该失败。失败报告保留在本地 `/tmp/aether-review19-final/`，不计入通过数。

架构对齐：core 仍拥有事务、身份、冲突和历史，平台拥有 Trash／NetFS／NSMenu，GPUI 只协调交互和显示。现有文件操作及通知 ADR 已修订，README 中英、DESIGN 和 STATUS 同步；SMB 的系统挂载取舍记于 DESIGN，未另建重复 ADR。删除丢弃 Trash 回执、跳过撤销屏障、extract 忽略策略、撤销沿用旧 outcome 和不可暂停计时的旧分支，无 schema 升级或第二执行器。

复杂度：唯一被修改且超过 800 行的生产文件 app.rs 从 1314 到 1338 行，新增连接取消状态及 SMB 导航派发仍属 Explorer 协调职责，没有新跨线文件。较大的解压提交块归 operations/extract.rs（130 行），恢复归 history/trash.rs（75 行），结果归 file_tasks/summary.rs（78 行），SMB 平台／UI 分为 156／146 行。新增复杂度来自系统挂载边界和可验证恢复，保留一个 commit 和一份 Store；后续增加网络协议时关注 Explorer 协调增长，本轮不扩展重构。

## build 19 开发包与恢复

默认 features、0.1.0 build 19、arm64、ad-hoc 应用已交付至 `dist/Aether Explorer GPUI.app`。构建后独立暂存签名，codesign 深度严格检查及 plutil 通过，再核实 build 18 的 PID／可执行文件／profile，只停止该开发进程并交换应用。旧包保存在 `dist/Aether Explorer GPUI - before UI build19.app`。

打包前重读当前设置，实际为 schema 4、revision 112；沿原 profile 启动后完整 payload 与 revision 相同，Otty、浅色、中文、系统字体 14／400、网格 120% 和首页保持。PID 23940／窗口 139994，1200×801 首页已完整加载并实看，原生三点菜单打开和 Escape 关闭亦已验证。stdout 为 0 字节；stderr 仅有系统 TSM Caps Lock 诊断，未观察到应用错误。初次固定 3 秒的 lsof 检查早于数据库打开，稍后对同一进程读回精确 profile 成功，没有重启或改写设置。

恢复时核实当前开发进程后仅停止 build 19，保留新包，将 build 18 回放到主应用路径，沿相同 schema 4 profile 启动，不恢复旧设置快照。真实 profile 的截图和完整前后快照留在本地。机器数据见[build 19 记录](ui-build19-package.json)。

## 目录手势、操作指南与菜单优先级（2026-12-04，build 20）

目录 `⌘`＋单击在新标签页打开，`⌘`＋双击只开一个新窗口。`interaction/directory_open.rs` 统一接收 List／Grid／Miller、侧栏真实目录和首页驱动器／最近目录；按系统双击间隔等待首击，第二次 MouseDown 立即使待开标签失效。执行前核对源窗口、页面、tab、pane、location 和弹窗状态，沿原 `new_tab`／`open_window` 创建。文件 Cmd 多选、目录勾选、Shift 范围选择及普通打开保持。

设置原分类 0–6 不变，追加分类 7“操作指南”。14 个主题覆盖浏览选择、标签窗口、导航搜索、视图排序缩放、首页收藏标签、复制移动归档、任务撤销删除、双栏、暂存区、预览系统、网络磁盘、终端扩展、AI 和备份权限；末组读取 `SHORTCUTS` 与当前覆盖，显示实际键位并跳转既有修改入口。各组可独立或全部展开，首组默认展开，窗口 keyed state 不写 Settings。内容跟随中英、主题与字号。

Material 与系统菜单继续共用 `menu_groups`。复制、剪切、复制到、移动到、制作副本、加入暂存区紧接打开组；全选、取消选择、反选移至下方，删除 Material 的“选择”标题。双栏移动按钮左栏使用 `arrow_forward`，右栏使用 `arrow_back`，明确指向目标栏。

| 最终有效报告 | 项数 | 主要证据 |
| --- | --- | --- |
| [目录手势](ui-build20-directory-gestures.json) | 8 | 三视图首击新标签、双击只开一个窗口、文件多选、导航失效、第二击长按、侧栏和 Home 最近目录 |
| [操作指南](ui-build20-operation-guide.json) | 7 | 分类入口、中文浅宽／深窄、英文浅窄／深宽、展开收起／滚动、实际自定义键位与跳转、旧分类编号 |
| [双栏](ui-build20-dual-pane.json) | 12 | 独立状态、跨栏实际传送、历史、宽窄布局、滚动与 Miller 链 |
| [首页](ui-build20-home.json) | 9 | 文件记录、四列磁贴、宽窄、记录移除与清空、标签和驱动器打开 |
| [主题菜单](ui-build20-theme-coherence.json) | 8 | Copy／AddToTray 位于 SelectAll 前，浅深主题、级联、禁用态及原入口 |
| [系统菜单](ui-build20-native-menus.json) | 8 | 同一传送动作实际顺序、AppKit 追踪、取消重开、派发及窗口合并 |

共 6 份报告、52 项全部 `passed: true`、`error: null`。前四组来自 `/tmp/aether-build20-final/` 冻结候选；菜单两组来自 `/tmp/aether-build20-validation/`，其后变更仅为方向图标、指南测试探针及扩大手势覆盖，菜单代码与断言未改，沿用有效证据。运行输入为 GPUI `dispatch_event(MouseDown/MouseUp)` 与 `dispatch_keystroke`；系统菜单组另使用 AppKit postEvent。硬件鼠标／系统拖放路径未在本轮扩大验证。

实看[宽窗双栏](ui-build20-captures/dual-pane-wide.png)和[窄窗双栏](ui-build20-captures/dual-pane-narrow.png)，右栏底部箭头确实朝左；[浅色菜单](ui-build20-captures/theme-forest-light-context.png)与[深色菜单](ui-build20-captures/theme-forest-dark-context.png)复制组前移。[中文浅宽](ui-build20-captures/guide-zh-light-1200.png)、[中文深窄](ui-build20-captures/guide-zh-dark-900.png)、[英文浅窄](ui-build20-captures/guide-en-light-900.png)、[英文深宽](ui-build20-captures/guide-en-dark-1200.png)和[当前快捷键](ui-build20-captures/guide-shortcuts-zh-dark.png)均可读、可滚动。实际覆盖键位另由最后一项 AX 断言核对。版本库只归档隔离夹具画面。

失败轮次保留：新增手势 RED 按预期失败于没有新标签；首次修复后导航测试因空目录夹具不满足既有 go 助手的非空要求而超时，补 `visible.txt` 后通过。指南首轮入口和四组布局通过，最后跳转因按钮未注册 rendered bounds 失败，沿原按钮加 inert probe 后 7 项完整通过。最初尝试 `drive_file_move_rtl`，截图仍朝右，实看后改用明确左右箭头，最终截图替换该无效候选。失败报告仍保留 scratch，不计入通过数。

`cargo test --locked -p aether-gpui --lib`：118 项通过，0 ignored。`cargo clippy --locked -p aether-gpui --all-targets --features visual-test -- -D warnings`、`cargo fmt --all -- --check`、默认 `cargo build --locked -p aether-gpui` 通过。原生复验使用冻结的 visual-test 可执行文件、独立 `AETHER_GPUI_DATA_DIR`、`AETHER_UI_SCENARIO` 与 `--ui-smoke <report>`，截图由 `AETHER_UI_POLISH_CAPTURE_DIR` 保存，系统菜单启用 `GPUI_A11Y_ACTIVE=1`。文档检查、Aegis workspace 及 Agent Note tree／format 检查通过。覆盖率百分比未测，真实 NAS、外置盘和历史性能验收仍沿既有边界。置信度 B。

架构对齐：共享手势归原 interaction，tab／窗口仍由原 owner 创建；指南只读，当前键位归 core `SHORTCUTS`／Settings，展开归窗口。执行器、Store、schema 4 及原分类编号未变。ADR 创建门判断新取舍可逆，不新建记录；对既有文件操作与设置 ADR 作 amend，DESIGN、双语 README、STATUS 和 manifest 同步当前行为，不新增重复 baseline 或修改治理基线。

复杂度增量：新手势 owner 93 行，指南 renderer／静态内容分为 189／407 行。sidebar.rs 791→802、home.rs 783→810，均新跨 800 行，只在原目录行接入共享手势，无第二份定时器或业务状态；最大增量生产块是单一指南 renderer，按现有 Material 结构组织。runner.rs 849→853 仅注册两场景。新增异步代际和有效性分支由双击去重及过期动作合同要求，没有新增 fallback。净复杂度随两个功能合理增加；建议 monitor，后续增长时按 sidebar／Home 既有区块拆渲染，不在本轮扩展重构。

治理闭环：修复目录打开手势、指南可发现性、菜单优先级与移动方向；移除前排选择组、选择标题及右栏固定向右图标。目录 Cmd 点击退出旧选择分支，文件 Cmd 选择和普通导航保留；无需退休持久兼容层。相关旧标题／图标及重复定时状态已检查。物理鼠标和既有真实设备依赖保留为明确未测边界。

## build 20 开发包与恢复

默认 features、0.1.0 build 20、arm64、ad-hoc 应用已交付至 `dist/Aether Explorer GPUI.app`。在独立 staging 完成签名、`codesign --verify --deep --strict`、`plutil -lint` 及架构核对后，精确核实 build 19 的可执行文件、PID 23940 和数据库路径，只停止该开发进程。停止后重读最新配置，为 schema 4、revision 130；沿同一 profile 启动后完整 revision／payload 保持，Otty、浅色、中文、系统字体 14／400、首页和网格 120% 均保持。

新 PID 15525／窗口 140308、1366×912，通过 cua-driver 实看加载完成的首页、驱动器和最近记录，随后从真实设置分类打开操作指南，正文与新手势清晰可读。stdout／stderr 启动时均为 0 字节；完整设置快照与真实 profile 两张截图仅存 `/tmp/aether-build20-package/`。验收 session 已结束，应用保留运行于指南页。

build 19 保存为 `dist/Aether Explorer GPUI - before UI build20.app`。回退时核实并停止当前开发进程，保留 build 20 包，将 build 19 回放主应用路径，再沿最新 schema 4 profile 启动；不恢复旧设置快照。机器数据见[build 20 记录](ui-build20-package.json)。
