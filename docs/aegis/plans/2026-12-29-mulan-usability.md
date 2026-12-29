# 暮岚：保留路径空间与完整导航

<spec-entry category="arch" keywords="skins,sidebar,search,navigation" date="2026-12-29" source="用户本轮三项反馈；crates/aether-gpui/src/views/shell.rs；docs/aegis/adr/implemented/architecture/2026-12-29-structural-skins.md">

## 目标、基线与边界

Goal：皮肤完整命名为「暮岚」；竖标签药丸左右各留 12 dp；搜索默认单图标，点击或 Cmd/Ctrl+F 展开，关闭后清除筛选并归还路径空间；设备、标签以及原有其余导航都有入口。

Architecture：继续使用两种 Shell 合同；SidebarState 只增加当前导航面板及菜单开关，真实目录、标签、设备与激活行为仍使用原 owner。搜索展开由已有输入焦点和 query 派生，不新建查询 owner。Tech Stack：Rust、GPUI Kit、现有 macOS 隐藏内屏 runner。

Baseline/Authority Refs：用户反馈、DESIGN.md「界面皮肤」、docs/plugins/skin-plugins.md、结构皮肤 ADR，以及原版侧栏／工具栏／视图菜单三种相邻模式。Compatibility Boundary：原版布局和偏好、现有 sidebar 插件排序／隐藏规则、包 ID、岚彩图标包名称均保持；无新协议和持久化迁移。仅本地提交，不发布，不操作用户现有预览，Windows 暂缓。

## 原因、所有权与复杂度

Root Cause：sidebar Shell 用目录树完全取代原导航组；宽窗固定搜索框、窄窗固定额外搜索行；竖标签容器没有横向 inset。CanonicalOwner：Shell 组合、toolbar/sidebar_shell、SidebarState 和共享分组渲染。PatchShape：恢复 canonical 分组消费，不复制设备扫描／标签 Store。

Plan Pressure Test：可见「目录／设备／标签」切换；更多菜单列出其余可见分组，选中后复用同一可滚动分组视图；设备面板还保留存储／历史。原版和暮岚共用分组和激活逻辑。已有自定义 sidebar 隐藏分组仍不显示。

Pre-Edit Complexity Check：sidebar.rs 已有较长渲染块，将其滚动分组展示抽到 sections.rs；导航面板组合独立在 panels.rs，目录树 tree.rs 不增加其他业务。toolbar.rs 只修正共享搜索的焦点退出行为；sidebar_shell.rs 负责按需布局。ArchitectureReviewRequired：yes；TDD Route：strict。

## 实施与验证

1. 在 ui_test/runner/skins/usability.rs 增加先红的真实几何与入口断言，由 skins.rs 调用；在 Core skin_surfaces 增加包全名断言。运行 `cargo test --offline -p aether-core --test skin_surfaces` 和 `python3 -B scripts/check_plugin_ui.py --skin-directory target/mulan-usability-fixtures --output target/mulan-usability-red`，确认缺少名称、留白、收起搜索及导航入口。
2. 修正包名、容器 inset、搜索按焦点／query 展开（窄窗展开时才占额外行），Esc／关闭清除搜索并返回文件焦点。抽出共享分组滚动视图，增加导航面板选择器；不复制激活、标签更新或设备枚举。扩展原生用例验证设备页、真实标签导航、更多菜单、返回目录树与原版回归。
3. 运行 Core／GPUI 定向测试、Python 门禁测试、fmt、普通与 visual-test 构建及 Clippy；用同一独立 runner 验证 skins／skins-reload 并实际查看浅深色、窄窗、设备、标签与搜索截图。同步当前指南／DESIGN／STATUS 与既有 ADR，记录证据；仅暂存本轮文件，本地中文提交。另开独立 profile 的新版预览供用户查看。

## 风险与退役

Repair Track：完整导航重新接回共享组件，搜索退出不留下不可见筛选，药丸 inset 不改变标签身份／关闭／拖放。Retirement Track：删除固定搜索框和窄窗常驻搜索行；不保留第二条实现。不改历史证据中的旧称。回滚面为本轮 UI 文件与包显示名；保留用户正在使用的旧预览。实际验收与剩余缺口在本计划末尾补充。

原生验收追加发现：非本地标签集合使目录树回到个人目录，旧根消失。修正在 NavigationTree 的现有根选择处：非本地页面保留上次本地根，首次无根时才用个人目录；原生往返测试验证目录树真实入口重新出现，避免用缓存几何点击。

## 用户实测追加：搜索按钮与双栏状态

用户发现空搜索的 X 点击后重新展开，以及双栏按钮激活后不明显。既有 runner 把 mouse-down 和 mouse-up 放在同一次 update，未覆盖两者之间发生焦点变化与重绘。追加先红反例：分开发送按下／抬起并等待真实帧，检查搜索保持关闭；切换双栏后同时检查真实布局和按钮容器像素，覆盖浅深色。

PatchShape：在 sidebar toolbar 的控件身份与外观组合处修复；搜索输入、查询和双栏继续由原 owner 管理。参考原版双栏、共享 toolbar_action_button 与预览切换三种既有模式。不修改 Material 依赖，不加持久展开字段。TDD Route：strict；先获取新增反例，再实施最小修正并重跑 skins / skins-reload。

反例 `target/mulan-controls-red2/skins.json` 同时确认：1200／900 dp 下 mouse-up 会重开空搜索；双栏浅色容器像素始终为 `[248, 243, 247]`，深色始终为 `[46, 45, 47]`。搜索的关闭／打开共用一个控件 ID，失焦重绘后把同一次点击的抬起交给了新动作。修复为独立动作身份，不添加展开状态；双栏改为消费现有 toolbar_action_button 的受控 Tonal 选中样式，删除本处重复按钮构造。

`target/mulan-controls-green` 中分帧搜索已通过；双栏实际截图已有正确底色，像素断言却取到了 Material 的 48 dp 命中区上缘空白。按实际容器改为中心向上 12 dp，仍避开字形，生产代码不追加第二次修补。

## 最终验收

`target/mulan-controls-green2`：skins 16 项、skins-reload 1 项通过，18 张规定原图齐全；已查看浅深色双栏高亮。普通构建、Clippy 通过。Core skin_surfaces 8 项、GPUI 定向 20 项的既有证据仍有效；本轮 Python 门禁随后追加侧键合同，15 项通过。

鼠标侧键接入统一 root 后，同一最终二进制再次通过 skins 16 项、skins-reload 1 项及 dual-pane 12 项；证据为 `target/mouse-history-green`。实际可操作的「Aether 暮岚侧键预览.app」包含本计划全部修正，独立 profile，PID 86776、window 2265；已查看实际预览截图 `target/mouse-history-green/preview.png`，目录／设备／标签、图标式搜索、标签留白及岚彩图标均正确。旧预览不变，定位记录见 `target/mouse-history-preview.json`。

架构对齐：aligned；既有结构皮肤 ADR 已 amend，DESIGN、指南和 STATUS 已同步。SidebarState 只增加展示状态，目录、设备、标签、选区与任务仍使用原 owner。搜索不增加持久展开状态；固定宽框、窄窗常驻搜索行、重复侧栏分组和原 sidebar 双栏按钮构造已退役。保留原版作为产品能力，不是临时 fallback。

Complexity Delta：原 sidebar.rs 从 669 行降到 583 行；新 panels.rs 142 行负责导航面板组合，sections.rs 110 行抽取共享分组。最大的新增生产块是约 130 行的单一导航视图组合，无业务数据复制。原 app.rs 1736 行增加 2 行 Blur 通知，toolbar.rs 808 行增加 6 行搜索退出，均已超过 800 行但未新增跨线文件；root 和 runner 的增量见侧键计划。净复杂度因新增可达入口略增，重复实现减少；建议 monitor 这些既有长文件，不拆分历史／查询 owner。

Goal Closure：satisfied；macOS 隐藏内屏与独立预览完成。系统文件选择器、硬件鼠标映射和 Windows 实机不属于本轮自动验收。仅本地提交，不发布。

</spec-entry>
