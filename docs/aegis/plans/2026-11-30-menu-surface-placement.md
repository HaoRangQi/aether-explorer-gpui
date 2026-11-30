# 菜单层次与级联窗口边界修复

## Goal
菜单能与正文分辨；父菜单贴顶时子菜单使用完整可用窗口高度，不再仅剩两行。保留默认应用独占首组、悬停、真实图标、键盘与复制文件路径。

## Architecture / Tech Stack
Rust、GPUI、MaterialMenu / MenuPopup、既有Popover负责overlay、外部点击与焦点。共享MenuPopup是唯一几何owner，调用方不加特例。ArchitectureReviewRequired: yes；TDD Route: strict原生几何，light主题表面。

## Baseline / Compatibility
DESIGN.md及2026-11-30-open-with-submenu.md。build5作为可回退包；现有未提交改动和用户profile保留。不改数据、菜单动作、发现App或系统菜单契约。

## Diagnosis / Plan Pressure Test
Standard使用surface-container-low，与正文相同；级联沿用父菜单upward并按owner上方剩余空间限高。修复共享owner，删除这条方向耦合，不增加调用方补丁。menu.rs已有2841行，限于现有geometry块改写，删除旧submenu_need与column_inset重复计算；不做无关拆分。

## Tasks / Verification
1. 原生open-with-placement场景，900×600深色与1200×800浅色，在beta行右键后悬停打开方式；断言前6个App可见、父行不移动、End显现管理入口。先运行记录RED。
2. MenuPopup把级联按窗口限高并独立约束纵向位置；合并包围盒用内边距与anchor offset补偿，保留既有Popover完整点击区域。Standard采用更高主题表面及细边缘，浅深色截图确认。
3. 重跑placement、open-with、icons和standard；cargo test --workspace --all-features --locked；cargo clippy --workspace --all-targets --all-features --locked -- -D warnings；cargo fmt --all -- --check；限定diff check。
4. 正常feature构建；备份当前app/SQLite，正常退出旧app，签名打包build6并重启。确认路径、版本、进程和设置保留，写交付记录。

## Repair / Retirement / Risks
删去子菜单继承父菜单向上方向的高度限制，保留一个窗口几何实现；无第二定位owner或fallback。验证贴顶、普通、靠底、长列表、窄窗与两个入口。overlay包围盒必须涵盖子菜单，避免点击被视为外部。只在候选可运行后替换正式包，旧包保留。

## Execution Result
已完成。RED实际点击复现后修复，50项原生与184项workspace测试通过，Clippy/fmt/diff通过。正常build6已打包、签名、重启，47项设置和revision94不变。上游独立lib测试环境缺口见验证JSON；本次用户主路径已完成。
