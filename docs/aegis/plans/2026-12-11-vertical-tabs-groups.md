# 垂直标签与一层分组实施计划

<spec-entry category="quality" keywords="tabs,vertical-tabs,groups,tdd,delivery" date="2026-12-11" source="主人追加垂直标签与分组并要求继续；2026-12-11-vertical-tabs-groups-design.md；plugins@274301d">

## 目标与不可变合同

沿原 `Explorer.tabs`／`Tab` 增加一层组关系和可切换左侧垂直栏；默认水平，布局偏好沿 Settings 保存，组与打开标签沿当前进程生命周期。复用原 transfer、ClosedTabs、任务和主题，不新建浏览器／数据库。拼音增强仍暂停。build 52 原 profile 进程保留到新包验证和正常切换；每次构建结束及时把过期产物移入回收站。

## Owner 与复杂度

- `state/tab_groups.rs`：稳定组身份、轻量共享元数据、显示行投影、分组／解散／规范顺序；Tab 保存组引用，没有第二份成员列表。
- `views/tabs/item.rs`：水平／垂直共享单标签绘制及原拖动／文件drop／关闭；从 strip 原有代码提取，避免重复。
- `views/tabs/vertical.rs`：可收起栏、组头／数量、垂直滚动和稳定落点；top strip 只保留顶部chrome。
- `views/tabs/groups.rs`：组编辑弹窗、菜单和操作；不把分组逻辑堆入 app.rs。
- `state/tab_transfer.rs`／`views/tabs/transfer.rs`／`gestures.rs`：原入口扩展批次重排和指定组落点，保留先验证后提交。关闭恢复记录组引用，原Tab/Pane身份规则不改。
- `Settings`／workbench／search_catalog／appearance：新增 `verticalTabs` 与 `verticalTabsCollapsed` 布局偏好；运行中组不进入 Settings。指南和四语同步。

原 app.rs 为 1538 行，保持只注册两个标签导航 action／一个 Dialog variant和轻量调用。新实现落在已有标签模块；不扩大跨模块fallback或状态源。

## T1：状态与设置 RED

先增加 Settings 两个布尔键的默认／旧profile／导出导入测试。新增组状态测试覆盖稳定ID、命名限制、可见行与折叠、加入／移出／解散、组内与整组顺序、活动身份，以及 partial batch transfer 和最近关闭恢复。运行当前代码记录 RED，再补最小模型。

命令：`cargo test -p aether-core --test settings_validation --release --locked --offline`；`cargo test -p aether-gpui --lib --features visual-test,ui-profiler --release --locked --offline`。初次依赖编译有实际成本，后续保持同一feature缓存。

## T2：共享Tab组关系和转移

组元数据由同一 Rc owner 持有，Tab 指向稳定组；折叠集合属于窗口 TabUi。组名最大 80 字符，trim 后非空且无控制符。赋组和批次重排保持所有Tab/活动ID，规范组成员连续顺序。ClosedTab 快照保留组引用，新Tab恢复仍生成fresh id。原 At insertion继续保留组，用户拖到组／未分组区通过明确 IntoGroup目标，仅单标签改变组关系，整组保持元数据。

## T3：水平／垂直共享渲染

提取原标签卡片至 item；水平仍原48dp chrome、34dp卡片，垂直40dp行。垂直展开220dp、收起56dp，可见组头／折叠／数量／管理菜单；活动组头高亮，激活成员自动展开。记录每个可见行的原始前后boundary和group，不能用可见行数当tabs下标。标签rail含真正未分组末尾drop区；拖动边缘滚动按方向处理。上方品牌抓手仍只产生整窗意图。

## T4：菜单／编辑／键盘

原标签菜单添加切换垂直、新建／移入／移出组；组头可新建组内标签、重命名／颜色／解散、整组拆窗。组编辑沿原MaterialDialog/name输入，取消零写入。Ctrl+Tab／Ctrl+Shift+Tab激活原Tab顺序，自动展开所属组，输入框和模态不误触。关闭按钮保持原任务／草稿保护。

## T5：真实窗口验收

新增 `vertical-tabs` 场景：设置与顶栏切换、创建组、重命名／颜色、折叠、加入／移出、组内／跨组／整组拖动、收起栏与长文本；新标签入组、Ctrl+Tab；关闭再恢复；单Tab／整组拆窗与并窗、Escape和失效目标保护。覆盖窄900×600／常规1200×800、浅深、原文件drop/工具栏/设置可达性。复用原 tab_windows runner；对改动的拖动合同运行相关原场景，不重复其他有效的61markers。

## T6：国际化、基线与交付

新增静态UI／guide键同步 en.tsv 和法俄日韩语言包；现有旧key/value不随意改，版本递增。README、GUIDE、DESIGN和既有tab ADR amend；新增功能进入原优化验收清单，不删除48项。

检查 macOS lib tests/相关UI、workspace Clippy/fmt、MSVC all-targets check/Clippy、语言占位符和docs/index门禁。打包递增 build53侧边候选，验证签名/ZIP、在线profile与build52回退备份后正常退出旧进程，沿原profile启动实看。target仅留最新两个程序，dist仅当前App/ZIP。精确commit/push/readback和最终完整Gitbundle闭合。

## 失败与退役

同窗重排、跨窗转移、关闭恢复必须通过稳定ID；组行几何或目标失效时取消而不是猜下标。转移失败保留源；group解散不删除文件、不计入关闭历史。旧水平卡片重复代码直接提取，不留第二描画路径；水平布局保留为显式可切换选项。既有平台签名／Windows实机条件独立保留。

</spec-entry>
