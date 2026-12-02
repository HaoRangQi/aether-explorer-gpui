# 为已知目录与已开标签增加快速跳转（已实施）

Status: implemented on 2026-12-02. The source, focused tests, isolated native scenario and evidence are complete on `develop`; no normal application package was replaced.

Goal: 在不扫描全盘、不建立第二份历史的前提下，从收藏、最近位置与所有窗口的已开标签快速到达目标。

Architecture: `Store::favorites/recents`仍是目录来源，`Windows`仍是窗口登记及跨窗激活的唯一入口，Tab仍持有会话。新增一个独立QuickJump UI/state模块，候选仅在弹层生命周期内派生；开目录复用Explorer::navigate，开标签按稳定tab_id激活真实窗口，不按路径重建标签。

Tech Stack: 现有 Rust、GPUI、gpui-kit-material、SQLite读API；无新依赖/schema/外部索引。

Baseline/Authority Refs: [Rustyfiles接入范围](../specs/2026-12-01-rustyfiles-adoption-brief.md)、[快捷传送事实源与Tab所有权](../adr/implemented/architecture/2026-12-01-file-workflow-execution.md)、[标签窗口所有权](../adr/implemented/architecture/2026-11-28-tab-window-transfer.md)、[PRODUCT](../../../PRODUCT.md)、[DESIGN](../../../DESIGN.md)。

Compatibility Boundary: 收藏/最近路径不做大小写折叠、去重使用无损Location稳定键；同名目标呈现父路径；真实path检查、SQLite读取均不阻塞UI。空查询只呈现已知候选。输入法marked text仍由Input组件接管；目录操作只是导航，不触发文件执行。

Verification: 状态单测先行覆盖范围匹配、同名路径区分、来源和边界安全的循环选中；原生测试覆盖打开/过滤/方向键/Enter/Escape、收藏/最近/当前窗与跨窗tab激活、失效候选提示及900×600浅深色。跑 workspace/Clippy/fmt/doc门禁并检查真实GPUI渲染。

ArchitectureReviewRequired: yes。TDD Route: strict（键盘激活对象/异步候选范围和跨窗生命周期）。

## Plan Basis

- Confirmed facts: `Store::recents()`最多500项；`Store::favorites()`有序返回且无查询I/O副作用；多个窗口登记于单一`Windows` global；已有tab可通过`activate_tab`恢复；`navigate`负责目录历史、刷新和最近访问写入。
- Product choices: blank query列已知位置；结果最多显示12行且可键盘遍历；Tab选项明确标为窗口及目录；输入匹配名称、父路径与来源。目录候选合并重复收藏/最近，已开tab保留为可精确激活的独立候选。
- Unknown: 不做全盘搜索，也不猜路径变化后的新位置；未证明可用的远程连接继续交给其既有导航加载路径报错。

## Plan Pressure Test

- Owner / contract / retirement: 新状态只服务快速跳转弹层；删除候选后即释放句柄，保留Store、Windows和Tab作为事实来源。
- Verification scope: model/unit + production event and native window path + actual rendering.
- Task executability: UI file, state helper, constructor/action hook, test runner; no storage migration.
- Pressure result: proceed.

## Plan-Time Complexity Check

- Target files: new `state/quick_jump.rs`, new `views/quick_jump.rs`, `app.rs`, `views/mod.rs`, `views/dialogs.rs`, `views/shortcuts.rs`, native runner and docs.
- Owner fit: pure search/selection stays in state; dialog lifecycle/rendering in dedicated view module; existing app owners provide navigation and active-window registration.
- Add-in-place risk: `app.rs` already large; keep candidate building, input handling and render content out of it. Do not introduce a general command-palette framework.
- Recommendation: one dedicated view module, one pure state helper, thin app wiring.

## Tasks

### Task 1 — Define scope/filter/selection behavior

Files: `crates/aether-gpui/src/state/quick_jump.rs`, `crates/aether-gpui/tests/quick_jump.rs`.

Why: make matching and keyboard selection deterministic before connecting UI.

Impact/Compatibility: pure ephemeral projection; no filesystem or DB calls from state model.

Steps:

1. [x] Write failing tests for case-insensitive matching over title/parent/source, duplicate display names with distinct parent context, stable empty-query order, and wrapped up/down selection.
2. [x] Run the focused test before implementation and use the missing API failure as the RED checkpoint.
3. [x] Implement bounded visible indices and deterministic selection with 0 results safe.
4. [x] Re-run the focused tests and confirm RED→GREEN.
5. [x] Run `cargo test -p aether-gpui --test quick_jump --test ui_state --locked`.

### Task 2 — Build bounded known-location candidates

Files: `crates/aether-gpui/src/views/quick_jump.rs`, `crates/aether-gpui/src/app.rs`, `crates/aether-gpui/src/views/native.rs` only if the existing registry needs a read-only accessor.

Why: search known directories/tabs without scanning unknown disk areas.

Impact/Compatibility: favorites and recents stay the only persistent directory stores; collect all windows only on opening the palette; recent DB and path checks run through existing background executor.

Steps:

1. [x] Create candidate types for location and exact open-tab targets, plus visible/selected/loading/generation state.
2. [x] Load favorites and at most 500 recents in the existing background job; retain unavailable favorites and skip stale recents without blocking UI.
3. [x] Collect each open tab from the `Windows` weak entity registry; label window/tab context and keep same-path tabs separately selectable.
4. [x] Merge duplicate directory favorites/recents by lossless `Location::stable_key` and fold their source labels into an open-tab candidate.
5. [x] Guard async results by dialog generation; close/reopen cannot let old candidates overwrite the new query.

### Task 3 — Ship the palette interaction in Material style

Files: `crates/aether-gpui/src/views/quick_jump.rs`, `app.rs`, `views/mod.rs`, `views/dialogs.rs`, `views/shortcuts.rs`, native runner.

Why: replace repeated path/history/tab hunting with one keyboard-first interaction.

Impact/Compatibility: use existing Material dialog, input focus and semantic tokens; no file actions or changes to current global search.

Steps:

1. [x] Add `Cmd+K` and a discoverable “快速前往…” toolbar action.
2. [x] Open the modal with input focus, blank-query suggestions, selected row, source label and parent path; cap the visible rows for 900×600.
3. [x] Wire Change, ArrowUp/ArrowDown, Enter and Escape to the ephemeral state and dialog lifecycle.
4. [x] Navigate folder candidates through `navigate`; activate tab candidates through the registered window and exact `tab_id`.
5. [x] Add native runner assertions for scope, path filtering, current/other-window activation, stale/offline entries and Escape.
6. [x] Build the visual-test binary and inspect 900×600 light/dark native renders in an isolated profile.

### Task 4 — Close the candidate and evidence loop

Files: `DESIGN.md`, adoption brief, research table, `docs/STATUS.md`, implemented decision, `docs/aegis/INDEX.md`, evidence manifest and focused test report.

Why: let future work distinguish implemented navigation from proposals.

Impact/Compatibility: only update current claims with actual evidence; normal build remains build 8 until separately authorized packaging.

Steps:

1. [x] Record why scoped candidates beat full-disk indexing and how stale target data is rejected at activation.
2. [x] Update the adoption status, research matrix, design notes and evidence index with exact evidence/limitations.
3. [x] Run workspace, Clippy, fmt and documentation gates.
4. [x] Re-read the full diff; confirm source and evidence remain on `develop` and the normal package is untouched.
5. [x] Leave path-local refresh, safe retry and persistent shelf listed separately; do not claim the whole 23-item catalog is implemented.

## Risks / Retirement

- Store favorites/recents include locations with different platform status; background checks must never retain SQLite locks or block UI.
- Window closures can invalidate a candidate handle; before activation, resolve stable `tab_id` again inside the registered live entity. If missing, dismiss with a concise error and do not navigate by stale path.
- If remote directory reconnect behavior is not reliable, omit it from known-location candidates until connection identity can be checked.
- Palette selection state is temporary; candidate rebuild resets it, and closing clears target handles. No parallel command registry or persisted duplicate history is allowed.
