# 目录打开手势与操作指南

<spec-entry category="plan" keywords="directory,gestures,guide,settings,menus" date="2026-12-04" source="用户2026-12-04追加目录Cmd手势与设置操作指南;crates/aether-gpui/src/views/tabs/create.rs;README.md">

Goal：目录 Cmd 单击新标签、Cmd 双击新窗口；设置新增可浏览的操作指南。连同已完成的菜单复制组前移、选择组下移／无标题和双栏移动图标方向，交付 build 20 并推送当前设计分支。

Architecture：目录手势归现有 interaction，相邻目录打开模块复用 tabs/create 的系统双击间隔与代际取消；实际创建仍走 Explorer.new_tab/open_window。设置指南是只读内容，使用现有分类、Surface 与局部展开状态；快捷键从实际配置读取，不新增持久设置或执行器。

Tech Stack：Rust、GPUI、Material Design 3、现有原生 UI runner。

Baseline/Authority Refs：5168585 已完成文档治理并推送；DESIGN.md、README.md、文件操作与双栏 ADR、settings/presentation.rs、tabs/create.rs、list.rs、grid.rs、既有 sidebar/home 目录入口。原 provider 只读；用户当前 profile 继续保留。

Compatibility Boundary：普通文件 Cmd 多选、目录勾选、Shift 范围选择和普通单／双击保持。Cmd 双击第二次按下即取消待开的标签，长按第二击不误开。取消源导航／关闭或弹窗后的过期单击，不打开旧目录。设置原 0–6 分类编号保留，指南追加为 7；指南切换、展开不写入设置。

Verification：严格路线先为目录手势增加真实 GPUI 指针场景并观察无新标签的 RED；随后验证列表／网格／Miller 的单击新标签、双击新窗口且无额外标签、长按第二击、源导航失效及普通选择。指南验证入口、展开收起、中英、浅深、900×600／1200×800 和滚动可达；复用 theme-coherence/native-menus/dual-pane，默认构建、签名、启动实看、文档检查后提交推送。

Plan Pressure Test：目录分派在 list/grid 重复，统一为 interaction 下单一手势 owner；设置现有编号不可移动。用户已经指定手势和指南范围，使用现有模式原位扩展，无新增产品取舍。

Plan-Time Complexity Check：app.rs 已较长，只复用其公开导航入口；新手势放 interaction/directory_open.rs。完整指南放 settings/guide.rs，静态主题内容与渲染相邻；设置页只增加分类和路由。list/grid 仅接入，不复制定时状态。ArchitectureReviewRequired：true，共享手势行为合同纳入现有交互与设置 ADR 原位同步。

实施顺序：

1. 新增 ui_test/runner/directory_gestures.rs，注册 directory-gestures 场景。通过真实 MouseDown/Up 验证 Cmd 单击，运行 visual-test 构建和场景，确认当前代码未创建标签的失败。
2. 在 PointerState 增加目录点击代际；新模块按系统双击间隔延迟单击，第二次 MouseDown 取消，双击只开窗口；源 tab/pane/location 与页面必须仍有效。list/grid 接入，目录入口按相同合同复用。重新运行 directory-gestures 至 GREEN。
3. settings/guide.rs 按浏览与选择、标签窗口、视图搜索、文件操作、预览、双栏、暂存区、收藏标签与首页、网络卷、终端扩展、AI、设置备份与权限、实际快捷键组织可展开内容；保留有决策影响的操作限制。settings.rs 追加分类 7，关于仍为 6。原生场景检查实际内容、布局、切换和滚动。
4. 运行受影响 GPUI 测试、fmt/Clippy、现有菜单双栏回归并实看代表截图；冻结同一 visual 候选后构建默认包。重读最新 profile，只替换核实的开发进程，保留 build 19 回退包。更新 README 中英、DESIGN、STATUS、证据及 manifest，执行 docs/Aegis 检查，中文提交推送并读回远端 HEAD。

Retirement Track：移除 Material 的选择标题与前排选择组，右栏固定向右图标退出；目录 Cmd 点击不再进入文件选择分支。文件的 Cmd 选择及现有导航、窗口创建、schema 4 继续由原 owner 管理。

完成结果：目录手势 8、指南 7、双栏 12、首页 9、主题菜单 8、系统菜单 8，共 52 项原生检查通过；GPUI lib 118 项、Clippy、fmt、默认构建和文档／Aegis 检查通过。build 20 签名启动并实看首页和指南，schema 4／revision 130 与完整设置保持。两篇既有 ADR 已 amend，DESIGN、README 中英、STATUS 与证据 manifest 同步；未新增持久 owner 或 schema。报告、失败轮次与复杂度见 [本轮验收](../../evidence/ui-feedback.md#目录手势操作指南与菜单优先级2026-12-04build-20)，交付记录由包含 `ui-build20-package.json` 的提交定位。

</spec-entry>
