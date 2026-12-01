# 原生菜单重入闪退修复

## Goal
修复右上角三点菜单点击闪退，保留原菜单、取消与标签转移动作；同根因文件原生菜单一并覆盖。

## Architecture / Tech Stack
Rust、GPUI、AppKit NSMenu。平台菜单桥接准备并持有原生对象，既有 `native_dialog_in` 等待oneshot；一次性main-run-loop timer启动追踪，结束后回到窗口/实体更新派发动作。ArchitectureReviewRequired: yes；TDD Route: strict。

## Baseline / Compatibility
`DESIGN.md`、标签转移ADR、原生picker重入ADR与2026-12-01 19:05 build8崩溃报告。保留快捷传送、菜单稳定ID、原Tab转移入口、正常用户profile。用户随后要求“完成提交”，本轮收尾包含本地源码提交，不推送、不替换正常应用。

## Diagnosis / Plan Pressure Test
崩溃链：strip点击 → tab_menu → 同步NSMenu追踪循环 → 250ms原生状态轮询 → AppCell::borrow_mut panic。文件原生菜单另一个调用点同样持有借用。正确owner是平台追踪生命周期；不能在轮询处加try_borrow跳过，其他GPUI任务仍会重入。

PatchShape：平台API返回不借用参数的owned future；两个调用点使用既有native_dialog_in。CanonicalOwner：menu.rs。UpwardDrillSignal：AppKit嵌套事件循环与GPUI借用契约。Decision：fix owner。既有异步选择框先例说明任务直接追踪必须位于cx.update之外。

Pre-Edit Complexity：menu.rs约120行、native.rs约220行、transfer.rs约330行、contextmenu.rs约420行；原位改签名和回调，不增加新的调度owner、fallback或全局状态。测试hook仅test-support。

## Tasks / Verification
1. 新增native-menus回归和test-support菜单探针。点击真正三点入口后停留超过250ms，期间更新GPUI、取消；记录未修复panic为RED。再覆盖重复打开、禁用动作、拆窗、子菜单转移与文件原生菜单。
2. `popup_for_view`同步准备并retain原生view/window/menu/target/位置，返回owned future。首次poll只建立oneshot与main-run-loop timer，timer在GPUI任务退出main dispatch queue后启动追踪，结束后交付ID。两个消费者调用 `native_dialog_in`，回调保持原动作派发与验证逻辑。删除原同步入口。直接在future内追踪的试验虽释放AppCell，仍占用main dispatch queue；已退役。
3. `cargo build --locked -p aether-gpui --features visual-test`；隔离profile运行 `AETHER_UI_SCENARIO=native-menus ... --ui-smoke <report>`；确认停留、取消、动作与窗口关闭边界。跑标准、tab-windows及native-pickers关联回归。
4. `cargo test --workspace --locked`、`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`。正常release构建独立修复包，签名与隔离启动；查看真实菜单渲染，更新状态/证据/ADR。

## Repair / Retirement / Risks
Repair：平台owned future解除嵌套循环期间的AppCell借用。Retirement：移除全部同步popup调用，不保留吞panic或忙时跳过的后门。原生view和window持有至菜单关闭；回调通过原窗口句柄与弱实体进入，窗口已关闭则自然不派发。菜单停留期间状态可能更新，既有动作及commit继续验证；需回归禁用项与失效窗口。

## Execution
源码修复和提交验证已完成：RED复现、菜单8项、标准15项、标签窗口20项、工作区201项与1项既有忽略、最终fmt和全feature Clippy、正常release构建。原生选择框关联回归在首项检查前因AX树不可用失败，原因尚未确定。隔离QA包已运行；未生成新产品包、安装或重启，未把可能陈旧的最终PNG作为通过证据。具体边界见[证据记录](../work/2026-12-01-native-menu-reentrancy/90-evidence.md)。
