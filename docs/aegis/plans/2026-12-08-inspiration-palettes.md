# 六组灵感配色

<spec-entry category="arch" keywords="theme,inspiration,palettes,freeze,colors" date="2026-12-08" source="用户第一张六组参考图；用户明确暂不处理第二组；crates/aether-core/src/theme_plugins.rs；crates/aether-gpui/src/theme/plugin.rs">

## Goal

在现有主题包新增“灵感配色”分类，依次提供海盐月石、银灰麦金、藏紫森金、橄榄玫瑰、暮紫兰影、苔绿鸢尾六组。每组保留五个参考色样并用于浅深界面的背景、阅读面、文字、选中或强调。传统色和传统色撞色各12款的ID、顺序、类别、色值及生成路径冻结。第二张暂不处理。

## Architecture / Tech Stack

沿用Rust/Serde、Settings CAS、ThemeRegistry、GPUI小卡片和主题角色解析。ThemeCategory增加inspiration；ThemePalette增加可选colors，含5个swatches及light/dark受限颜色映射。映射只接受原COLOR_ROLES的15个键与#RRGGBB，不接受任意设置；仅inspiration可携带且必须携带该字段。基础seed和surfaceSeed仍决定其余Scheme角色。

主题owner在生成与解析时将当前模式的主题颜色作为默认值，再叠加用户细调；不把主题默认颜色写入Settings。原with_overrides和resolve_with继续负责角色消费。保存配色使用现有15项快照和两个种子，因此无新增持久owner，无新增数据库schema。真实应用与候选预览使用同一合成路径。

## Baseline / Authority Refs

DESIGN.md主题与插件合同；docs/plugins/theme-plugins.md；Core主题解析/生命周期测试；theme/plugin.rs双色合成；views/settings/palettes.rs与text_edit.rs快照；views/plugins/themes.rs小卡片；plugins/themes/chinese-colors.json 0.3.0。

## Compatibility Boundary

官方包更新至0.4.0，仅追加6款和包级说明。用0.3.0固定fixture断言旧24款逐字段相等。旧包不需要colors，已安装旧版保留显式“安装随附版本”，不静默更新用户包或当前主题。保存的快照与工作台沿原合同恢复，缺包工作台仍按已有seed回退。工具栏原任务独立收尾，最终签名包包含两项；不实施Services，不执行Windows构建。

## Verification / Tasks

1. Core：新增分类解析、角色白名单、缺模式/坏颜色/错误分类拒绝、冻结数据、安装保留当前选择与Store往返。先运行 `cargo test -p aether-core --locked --test theme_plugins` 观察RED，再增加可选合同与6款数据，运行同命令及theme_selection/theme_surface_settings/workbench_profiles。
2. GPUI：在theme/plugin.rs和独立测试中验证六款浅深的五色色样、预览与应用一致、文字对比、用户覆盖优先。保存恢复测试复用现有真实快照生产函数，比对全部WorkbenchTokens与Scheme角色；旧颜色测试保持。运行 `cargo test -p aether-gpui --lib --features visual-test,ui-profiler --locked`。
3. UI：原卡片新增一组标题和五色色样条；以真实Window验证三组12/12/6、显式升级、6款应用、宽窄浅深和重启。沿plugin-themes测试更新版本与数量；新增独立inspiration场景，避免把生产状态注入当点击验收。
4. 交付：检查fmt/Clippy、默认release、签名与包资源，沿现有build35候选/部署脚本完成原profile启动。记录和归档有效结果、实际截图；更新公开合同、状态和Aegis记录，精确提交本轮文件并正常推送。

## Plan Pressure Test / Complexity

Medium；TDD Route=strict；ArchitectureReviewRequired=yes。Core新增颜色合同由theme_plugins/colors.rs承接；GPUI默认颜色合成归原theme/plugin.rs，不扩张800+行的mod.rs，仅接线。至少三种既有模式已读：主题分类校验、双色预览、保存快照。新字段是五色主题的必要扩展，不替换原算法，无新状态机/回退平台。旧两类路径保留是用户明确冻结要求；不退役。ADR在现有插件平台决定中增补此可选合同。

## Risks

参考图部分HEX与RGB不一致：结合色块及可读数值选定30色，并在数据说明记录采用值。颜色按浅深角色分配；可读性需要实际截图与对比测试。原native-experience失败单独诊断，不能用配色通过覆盖该失败。所有GUI场景串行执行，避免原生窗口抢焦点。

## 用户实看后的配色修正

2026-12-08，用户否定 build 35 的视觉效果，要求先辨认原图每组底色调再确定颜色位置。此前测试仅证明数据生效和文字可读，不能证明配色方向合格；build 35 的配色验收撤回，提交推送暂缓。

已直接查看原始六组拼图。确定底色关系：海盐为青蓝与骨白，银灰麦金为暖银灰与麦金，藏紫森金为森林绿与紫金，橄榄玫瑰为鼠尾草绿／象牙白与灰粉，暮紫兰影为葡萄紫／兰紫与淡粉，苔绿鸢尾为苔绿／银灰与鸢尾蓝。先分配大面积底色、阅读面，再安排强调、选中和文字；原五色色样保持。

已定位具体原因：海盐 colorAppBg 与 surfaceSeed 不同色系，生成的容器仍带骨白种子的棕黄色；数款浅色背景泛化为米白或灰白，藏紫的普通正文又全部使用金色。修正 owner 为新增 6 款 JSON 配色，重选 surfaceSeed 与角色分配，不扩展引擎和快照合同。新增冷色表面回归先验证 RED；再跑既有完整颜色／快照测试和六款实际窗口截图，检查根背景、工具栏、内容区、选中态的关系。旧 24 款及第二组边界不变。主题版本更新至 0.4.1，交付 build 36，保留显式更新入口。

</spec-entry>
