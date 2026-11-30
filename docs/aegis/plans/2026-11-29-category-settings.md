# 分层类型与设置页改进实现计划

## Goal
完成二级类型筛选与有清晰层次的设置页，正常打包重启。

## Architecture
`state/categories.rs`唯一拥有扩展名分类、父子关系和计数；`Projection`携带同一entries快照的类型计数。`Pane`（隶属`Tab`）拥有临时筛选，目录导航重置，刷新/窗口转移保留。侧栏只消费计数并派发筛选；现有后台投影校验输入category，拒绝旧结果。设置继续消费既有键与Material控件，只改变布局与分组。

## Tech Stack
Rust、GPUI、gpui-kit-material、既有SQLite设置；无新增依赖。

## Baseline/Authority Refs
用户六张截图与本轮文字、PRODUCT.md、DESIGN.md、app/directory.rs、state/projection.rs、views/chrome/sidebar.rs、views/settings及既有目录快照一致性约束。

## Compatibility Boundary
保留EntryKey、文件路径与操作、设置键值、profile、现有未提交变更、持久化和标签转移。root拥有分类/外层页面/runner/打包；独立settings owner只处理设置文件。无提交、推送或全盘索引。

## Verification
`cargo test -p aether-gpui --test categories --locked`先RED后GREEN；`cargo test --workspace --all-features --locked`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`。用visual-test二进制隔离profile运行`AETHER_UI_SCENARIO=category-settings ... --ui-smoke <report>`及standard/polish；截图实看。正常产品`cargo build -p aether-gpui --locked`、既有bundle结构/签名/ZIP、pid-pinned正常退出与启动、SQLite设置读回。

## Tasks
1. 补分类与投影/标签生命周期测试，观察失败；统一taxonomy和后台计数，扩展metadata携带筛选并加入迟到结果检查；stream批次也按同规则过滤。
2. 接侧栏二级组、计数、折叠/展开，活动筛选条与空态；根层设置页隐藏文件导航。交互runner覆盖真实点击、筛选与查询交集、选择清除、刷新与新位置重置。
3. 设置独立owner改进页面导航、分组卡片与控件行、外观信息层级、按需展开细调，保持所有设置键与动作。返回后root先核对需求与契约再审源码并实际渲染迭代。
4. 统一回归、实际截图检查，修复验收阻断缺陷；同步DESIGN/ADR；正常包签名交付，保留运行窗口与证据。

## Complexity / Retirement / Risk
app.rs1151行仅接现有状态与调用，不扩展分类映射。sidebar689行将新分类行渲染放在独立sidebar/categories.rs；settings656行抽离重复surface/navigation而非堆积另一套设置状态。保留project_entries入口，用ProjectionMetadata的category输入扩展现有函数，避免新增兼容投影路径。移除旧kind_label/icon_name扩展名表，统一使用taxonomy。计数是加载条目范围；不声称递归/全盘覆盖。签名仍是本机ad-hoc，不包含Apple公证。

## 2026-11-30追加：打开方式级联菜单
- 需求：默认应用在第一行独立一档，分隔线后是其余兼容应用；底部管理入口保留选择其他应用/设为默认的已有对话框。无默认时不伪造默认项，无兼容应用时保留管理入口。点击应用直接打开当前选中的本地文件。
- 选择：复用LaunchServices与现有MenuPopup级联，给MaterialContextMenu透传同一能力；不做独立浮窗或重写NSMenu。共享MenuEntry列表向Material与原生菜单供数，id对应应用原索引。
- 文件：views/contextmenu/open_with.rs拥有顺序/分组及菜单动作；contextmenu.rs接两个菜单投影；files.rs与operations.rs接级联生命周期；file_actions.rs复用现有启动job；platform workspace确保默认App不会被兼容列表漏掉。vendor menu仅桥接现有级联API，并补原生交互验证。
- TDD Route: strict顺序、空态、默认项去重/索引与主交互；light展示。先用当前菜单缺少级联的native测试取RED，再实现，观察GREEN。
- 复杂度边界：contextmenu367/file_actions653行，独立小owner避免向大路由继续堆逻辑；vendor menu已有MenuPopup级联，ContextMenu只透传，不新增布局引擎。旧菜单直接弹对话框路径由级联取代，管理/预览入口继续使用对话框。
- 验证：open-with专项真实右键、键盘进入/返回、默认隔离/管理/切换选择与直接启动；fmt/tests/Clippy，category-settings/standard/polish/zoom/notices；实际截图。正常build3打包签名、profile备份、重启验收延续原计划。
