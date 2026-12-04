# 配色卡、工作台与菜单使用同一主题

2026-12-03，`design/ui-demo-review-20261202`，基线 `c45e652`。用户选择 Forest 后发现卡片和实际用色脱节，并要求一并修正右键菜单。本轮继续在该设计分支实施；正常安装包不随源码检查更新。

以下主体保留 `a12a5e1` 的原始验收；用户后续提出菜单颜色太浓，最新菜单配色见文末“菜单柔化回访”，旧菜单截图和色值属于调整前的候选。

## 改动与实际颜色

旧 16 张卡片只把第一色保存为 seed，另外三色只作装饰。现在卡片展示当前模式和自定义覆盖下实际生成的背景、内容、选中与强调色；候选预览和运行主题共用 Scheme 覆盖及 WorkbenchTokens 解析。原有名称、seed、20 个独立颜色入口和保存格式保留。

Material Content 方案保留来源色特征。浅色底布、阅读面和浮层通过同色相与明度建立层次；深色保留炭灰阅读基底，高层容器加入轻微主题色。文件与设置正文均消费 panel token。自定义覆盖仍优先；固定预设缓存只保存 32 个浅深基础方案，不缓存用户覆盖。

以下是 Forest 原生截图中平坦区域的实际 sRGB 像素。来源为 `native-2` 的 2400×1600 原生图，使用 ImageIO 读取原始 sRGB 数据；后续菜单选择色修复不改变这些角色。

| 角色 | Forest 浅色 | Forest 深色 |
| --- | --- | --- |
| 工作台底布 | `#E1F3E0` | `#292927` |
| 文件阅读面 | `#ECFEEB` | `#292927` |
| 交替行 | `#E6F9E5` | `#30302E` |
| 选中背景 | `#B3EEBD` | `#1A512D` |
| 菜单表面 | `#DBEDDA` | `#353D36` |
| 主要强调色 | `#006D36` | `#6BFB9A` |

采样坐标分别为 `(1200,10)`、`(900,1000)`、`(1000,490)`、`(1000,400)`、`(1600,460)`、`(200,145)`，单位为截图像素。原生专项还逐项检查配色卡、真实文件预览、菜单表面和状态层与对应角色的像素差不超过 3/255。

## 验收中修正的问题

- 真实文件预览曾调用会启动缩略图任务的方法。改为只读缓存，缓存缺失使用类型图标；设置预览只读取活动 Pane 的最多 3 个投影条目、选区与交替行。
- Content 的 tertiary container 明度可能与普通表面不同。SSH 指纹块补齐 `ON_TERTIARY_CONTAINER`，不再继承普通正文色。
- 仅覆盖 `colorTextPrimary` 时，实际 hover 文字会继承该值，候选预览却没有继承。先取得真实失败断言，再让 preview 和 apply 共用 Scheme 覆盖；单项继承、显式 hover 优先和缓存隔离均有回归。
- 新浅色底布与旧渐变起点同为 tone 94，会让“色彩氛围”看不出差异。渐变起点改用 `SURFACE_CONTAINER_LOW`，全部内置主题检查两端不同。
- 第一轮菜单专项误把 AX 启用状态要求为 `Some(false)`；GPUI 实际返回 `None`。改为同时检查动作能力为 true、AX 未禁用，保留真实操作验证。
- 既有 Open With 回归写死 Home 后 12 次 Down。新增暂存区等动作后，它激活了其他菜单项。改为沿真实键盘序列定位 CopyPaths 并确认焦点，再检查单文件及多文件剪贴板内容。
- 静态角色测试通过后，实际截图仍发现 Standard 菜单选中行在 Forest 呈青蓝、Ocean 呈紫色。组件新增可选 `selected_roles`，Aether 两处菜单指定 secondary 配对；库默认行为和危险语义保留。最终截图确认 Forest 绿色、Ocean 蓝色，正文、图标、快捷键和状态层一起应用配对。

## 原生证据

| 场景 | 通过 | 覆盖 |
| --- | --- | --- |
| [主题与菜单](theme-coherence-native.json) | 8 | Forest／Ocean 浅深，候选与应用像素、真实文件预览、空白／文件右键、hover、勾选、禁用、级联和操作入口 |
| [英文窄窗口](theme-coherence-layout.json) | 2 | 900×600 下全部 16 张卡的边界与无重叠，浅深渐变开关前后真实背景像素 |
| [打开方式](theme-coherence-open-with.json) | 9 | 悬停与键盘级联、默认应用、当前文件派发、管理入口、单文件／多文件路径复制、文件夹禁用 |
| [主题侧栏](theme-coherence-sidebar.json) | 5 | 换色、输入、覆盖、角色桥接、快速切换与重载 |
| [进程重启](theme-coherence-reload.json) | 1 | 同 profile 恢复已保存设置 |
| [MD3 设置](theme-coherence-settings.json) | 9 | 外观、文件行为、草稿、保存配色、空预览、分类动效与 Reduce Motion |
| [原生菜单](theme-coherence-native-menus.json) | 8 | 显式系统菜单路径和窗口生命周期 |

共 42 项通过。主题／布局／Open With 使用最终菜单候选；侧栏、设置和系统菜单证据来自本轮此前候选，其覆盖的行为未受最后菜单选择角色和渐变起点修正影响。

实际 PNG 已逐类目视。深色阅读基底保持炭灰，菜单浮层与文件区可辨；浅色底布、内容与选区形成同色系明度层次；窄窗口卡片与英文操作没有横向溢出。截图保留如下：

| 观察对象 | 原生截图 |
| --- | --- |
| Forest 真实配色卡 | [浅色](theme-coherence-captures/theme-forest-light-palette.png)、[深色](theme-coherence-captures/theme-forest-dark-palette.png) |
| 文件选区与右键 | [浅色](theme-coherence-captures/theme-forest-light-context.png)、[深色](theme-coherence-captures/theme-forest-dark-context.png) |
| 打开方式、禁用与勾选 | [级联](theme-coherence-captures/theme-forest-light-cascade.png)、[Forest 禁用](theme-coherence-captures/theme-forest-dark-disabled.png)、[Ocean 勾选](theme-coherence-captures/theme-ocean-dark-blank.png) |
| 英文 900×600 配色卡 | [浅色](theme-coherence-captures/theme-en-light-900-palettes-4.png)、[深色](theme-coherence-captures/theme-en-dark-900-palettes-12.png) |
| 色彩氛围开启 | [浅色](theme-coherence-captures/theme-en-light-900-gradient.png)、[深色](theme-coherence-captures/theme-en-dark-900-gradient.png) |

## 构建检查与复验

Workspace 34 套共 280 项通过、0 失败、2 项既有忽略。其中主题 6 项覆盖全部 20 个 seed 与 16 个预设的浅深对比度、同色系选区、15 项覆盖、单项继承、缓存隔离及炭灰基底。最终 visual-test 构建、全 feature Clippy、默认 feature 编译、格式、文档检查器的 12 项单元测试与正式索引／链接／证据清单检查通过。

vendor 新增的角色优先级单元测试尚未执行：独立 `--manifest-path vendor/gpui-kit-material/Cargo.toml --lib` 入口在编译测试库时遭遇既有 9 个 conformance 素材缺失，以及 `theme.rs:447/530` 的 `&str`／`SharedString` 比较错误，共 11 项。应用实际消费的库构建通过，新增菜单角色由上述最终原生像素与操作专项覆盖；库维护时需恢复这些测试素材和类型兼容后再运行该单测。

本机原始运行根目录为 `/Users/macos/Library/Application Support/orca/chat-scratch/7bc691934c8e355e8b92badf024b177c/theme-coherence-20261203/`，唯一 Cargo target 为相邻 `gpui-build/`。构建使用 Rust `+1.99.1`、`--locked --offline`、关闭 dev/test debug 与 incremental、2 个构建任务。原生场景使用独立 `AETHER_GPUI_DATA_DIR`、`GPUI_A11Y_ACTIVE=1`、`AETHER_UI_SCENARIO` 和 `AETHER_UI_POLISH_CAPTURE_DIR`，执行二进制 `--ui-smoke <report.json>`。只看退出码不足以认定通过，须同时核对报告 `passed`、完整检查清单与 `error`。

```sh
cargo +1.99.1 build --locked --offline -p aether-gpui --features visual-test
cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/visual-test
cargo +1.99.1 clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo +1.99.1 check --workspace --all-targets --locked --offline
cargo +1.99.1 fmt --all -- --check
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
```

## 架构与维护

`theme` 仍是颜色生成、覆盖和动画的唯一入口，菜单继续使用既有动作目录、MaterialMenu/MenuPopup 和平台路径。没有新增配置格式、I/O owner 或菜单执行器。更新已有[主题 ADR](../aegis/adr/implemented/bug-fix/2026-11-30-sidebar-theme-coherence.md)和 `DESIGN.md`，记录 Content、真实预览、轻染高层表面、渐变起点与菜单可选角色。

删除装饰四色数组和重复的候选覆盖解析。新增的固定预设缓存最多 32 项，不保留用户输入；系统菜单与自定义覆盖作为既有用户功能保留。配色卡 helper 归入已有 `theme_preview` 模块，`catalogs.rs` 从 861 行降到 844 行；本轮没有新增超过 800 行的应用源码文件。主题模块从 280 行增到 452 行，增长主要为行为回归；预览模块从 200 行增到 300 行。vendor 的菜单文件增加 33 行，范围限于配对颜色解析，原有交互状态机保持。后续扩展设置目录时应继续按页面拆分现有大模块，本轮无需增设中间层。

## 预览交付

2026-12-03 已使用原独立预览 profile 启动最终候选，保存的 Forest seed `#4ADE80`、中文与 Material 菜单偏好保持。恢复 GKD-XA 目录后，实际截图确认背景层次，并以原生右键打开文件菜单。交付时进程为 `25382`、窗口为 `130611`；这些标识仅表示交付时点。原进程当时已无窗口，经正常终止请求退出后才复用 profile。用户日常安装包未替换。

## 菜单柔化回访

2026-12-03，基线 `a12a5e1`。用户反馈“右键菜单颜色太浓了，辣眼睛”。只调整菜单局部：浅色取 surface-container-low、深色取 surface-container-high，再保留 20% RGB 色偏；勾选背景改为 secondary 的 12% 状态层，前景统一 on-surface。普通 hover 仍是 8% on-surface，危险项与禁用语义保持。theme::menu_colors 从当前 paint 派生，没有修改全局背景、主题保存或文件选区。

MaterialMenu 新增可选 surface_color/selected_colors，已有 selected_roles 继续有效，最后一次选择配色调用生效；库默认不变。文件右键、操作菜单与打开方式共用 themed_menu，保证长菜单滚动面、短菜单分组和级联使用同一底色。

新增回归在旧配色下实际失败；最终 36 种内置配色 × 浅深模式验证底色 HCT chroma ≤ 6、选中 chroma ≤ 16、选中与底色 tone 差 3–12，正文、辅助文字、危险项、选中与 hover 文字对比度均至少 4.5:1。主题 7 项和整个 aether-gpui lib 90 项通过，visual-test 构建、应用全 target／feature Clippy 与应用及 vendor 格式检查通过。

[本轮原生专项](menu-softening-native.json) 8/8 通过，耗时 165 秒，`passed=true`、`error=null`。Forest／Ocean 的浅深色菜单实际像素、hover、勾选、禁用危险项、打开方式级联、Escape／焦点、标签与暂存区入口均通过。实际查看了两种主题的浅深截图以及子菜单、禁用项和勾选项；精选 [Forest 浅色](menu-softening-captures/theme-forest-light-context.png)、[Forest 深色](menu-softening-captures/theme-forest-dark-context.png)、[Ocean 深色勾选](menu-softening-captures/theme-ocean-dark-blank.png)。

复验命令沿用上文环境和唯一 Cargo target，单元范围为 `cargo +1.99.1 test --locked --offline -p aether-gpui --lib --features visual-test`，原生场景为 `theme-coherence`。本轮原始产物位于相邻 `menu-softening-20261203/native/`。vendor lib 既有缺失素材与类型错误未改变，本轮未重复运行该失败入口；新 builder 单元源码已补齐，实际颜色与交互由应用原生专项覆盖。

维护上新增 1 个纯配色 helper 与 1 个共享菜单 builder，移除两处重复样式；菜单颜色角色与实际色值用单个枚举表达优先级。未新增数据、I/O、焦点或动画 owner。theme 模块仍小于 800 行；vendor 只扩展既有绘制入口，无需另设菜单框架。

已正常退出旧预览并沿用同 profile 重启，保存的樱粉 `#E8B2CD`、中文与 Material 菜单偏好保持，打开 GKD-XA 目录。实际查看[重启后的樱粉右键菜单](menu-softening-captures/pink-preview-restarted.png)，留在窗口供用户体验；交付时 PID `87589`、窗口 `130874`。正常安装包未替换。
