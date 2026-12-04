# 合并进行中的目录刷新需求

Goal: 连续目录变化不再取消正在执行的读取。当前读取可完成；期间到达的任意多个 watcher invalidation 合并为一次尾随刷新，最终列表能观察到读取期间的最后变化。

Architecture: `Pane`（`state/mod.rs`）拥有单个目录读取的活动/待刷新状态；`app/directory.rs` 是唯一消费 watcher invalidation 并启动读取的位置。平台 WatchService 仍只合并通知，不持有 Pane 状态。显式刷新、导航和标签生命周期仍通过 `Pane::begin` 创建新 generation 并取消旧读取。

Tech Stack: 现有 Rust 状态、tokio UI 任务、GPUI 原生自动测试；不加依赖或持久字段。

Baseline/Authority Refs: [Rustyfiles接入范围](../specs/2026-12-01-rustyfiles-adoption-brief.md)、[目录快照约定](../adr/implemented/architecture/2026-11-28-tab-window-transfer.md)、[当前状态](../../STATUS.md)、[DESIGN](../../../DESIGN.md)。

Compatibility Boundary: 同位置刷新保留旧快照、选择、查询和滚动锚点；entries 与 projection 仍成对提交。导航、关闭、标签转移继续使旧请求失效。事件错误继续进入现有错误状态；不在本切片增量修改 projection、改变 debounce、扩大平台 watcher 或访问非本地位置。

Verification: 先对 Pane 状态机写 RED 回归，证明多个 watcher 请求不会取消当前 CancelToken，终止读取只安排一个补读，新 generation 清除过期 pending；再验证应用 watcher 入口与流式 Finished/Failed、非流式结果收尾；运行定向 core/UI 状态测试、native directory refresh 原生路径、workspace、全 feature Clippy、fmt 与文档门禁。

ArchitectureReviewRequired: yes。TDD Route: strict（并发请求、取消与提交时序属于共享状态所有权）。

## Plan Basis

- Confirmed facts: watcher delivery is capped by an async queue of one; every active-tab invalidation currently calls `load_pane_contents`; `Pane::begin` cancels the previous scan. The directory reader streams `Batch` then terminal `Finished`/`Failed`, while selected non-streaming sources complete through `receive_directory`.
- Assumption: when an invalidation arrives during an in-flight read, that read's filesystem enumeration may already have passed the affected item; one trailing read is sufficient for eventual freshness.
- Unknown not required for this slice: whether partial-path stat updates beat a full rescan; measure after reliable trailing refresh, not before.
- Baseline: directory ownership, entry/projection atomic commit and stateful panes are unchanged. Workspace starts on `develop`; `master` remains at the verified pre-task baseline.

## Plan Pressure Test

- Owner / contract / retirement: keep state in Pane and scheduling in `app/directory.rs`; remove watcher-driven cancellation loops without changing explicit refresh behavior.
- Verification scope: state-machine unit tests and the production event/completion route; UI screenshot is not answer-critical for this non-visual lifecycle behavior.
- Task executability: two source owners and one existing test path, with a pure Pane seam for deterministic slow-read simulation.
- Pressure result: proceed.

## Plan-Time Complexity Check

- Target files: `state/mod.rs` (about 250 lines), `app/directory.rs` (about 450 lines), `tests/ui_state.rs` (about 220 lines), existing native test runner.
- Owner fit: Pane state owns read scope; directory app code owns lifecycle integration; existing core/UI tests own their respective contracts.
- Add-in-place risk: no file reaches 800 lines; lifecycle integration function contains multiple event branches, so keep coordination in a short owner method rather than extending the watcher closure.
- Recommendation: edit the existing owner files with a small Pane state API; do not add a new manager.

## Tasks

### Task 1 — Lock down the Pane refresh contract

Files: `crates/aether-gpui/src/state/mod.rs`, `crates/aether-gpui/tests/ui_state.rs`.

Why: turn the observed cancellation behavior into deterministic evidence without relying on filesystem timing.

Impact/Compatibility: add only transient Pane read-state fields; `begin()` still cancels and advances generation for explicit new work.

Repair Track: root cause is every `Pane::begin` cancelling its prior read when a watcher event is treated like a manual refresh. Canonical owner is Pane's request lifecycle.

Retirement Track: retire direct watcher-event calls to unconditional `load_pane_contents`; keep manual/navigation cancellation unchanged.

Steps:

1. [x] Write tests for multiple invalidations during a read, single pending follow-up, and new-generation cleanup.
2. [x] Run `cargo test -p aether-gpui --test ui_state --locked` and confirm failure because the refresh-state API is absent (RED: missing lifecycle methods).
3. [x] Add `defer_watcher_refresh()` and `finish_directory_read()` to Pane; `begin()` sets reading and clears pending.
4. [x] Re-run the targeted test and require the new lifecycle cases to pass (13 passed).
5. [x] Confirm the existing `late_directory_response_never_matches_a_new_location` test still passes.

### Task 2 — Wire exactly one trailing read

Files: `crates/aether-gpui/src/app/directory.rs`, `crates/aether-gpui/src/ui_test/runner/tab_windows.rs` or the directory-focused runner selected by the current test harness.

Why: receive watcher invalidations during slow scans without starving the reader.

Impact/Compatibility: only watcher-originated refreshes are coalesced. Explicit refresh/navigation retains the existing cancellation semantics and scroll anchor handling.

Steps:

1. [x] Route the live watcher callback through a short `request_watcher_refresh` owner method; when Pane is reading, record pending without advancing generation; otherwise start a same-pane preserving refresh.
2. [x] Mark Pane read completion for streaming `Finished`/`Failed` and non-streaming `receive_directory` success/failure.
3. [x] If completion consumes a pending invalidation, immediately start one preserving trailing read, thereby advancing generation exactly once.
4. [x] Add a native test that starts a controlled in-flight read, injects repeated watcher invalidations, confirms generation/token stability, completes that read, then waits for a trailing read to expose a file created during it.
5. [x] Run `cargo test -p aether-gpui --test ui_state --locked` and `AETHER_GPUI_DATA_DIR=<isolated> GPUI_HEADLESS=1 AETHER_UI_SCENARIO=tab-windows target/debug/aether-gpui --ui-smoke <report.json>` (13 state tests; 21 native checks passed in 6.1 s).

### Task 3 — Regression and state synchronization

Files: `crates/aether-gpui/src/ui_test/runner/tab_windows.rs`, `DESIGN.md`, `docs/STATUS.md`, `docs/aegis/INDEX.md`, `docs/aegis/work/2026-12-01-rustyfiles-adoption/*`, `docs/evidence/manifest.json`, `README.md` only if user-facing branch guidance needs update.

Why: keep current ownership and development-branch instructions consistent with behavior.

Impact/Compatibility: source of truth remains Pane plus existing directory reader. No normal app package, database, Rustyfiles checkout, or master branch changes.

Steps:

1. [x] Add one implemented decision recording the selected owner, alternatives, consequences and trigger for later incremental updates.
2. [x] Update the adoption spec, research matrix, DESIGN and STATUS with the implemented behavior and evidence boundary.
3. [ ] Run the final workspace, Clippy, fmt and documentation gates.
4. [ ] Inspect the complete relevant diff and confirm branch refs still match the chosen workflow (`develop` carries local edits; `master` remains the shared baseline).
5. [x] Record remaining candidates honestly; do not imply all 23 mechanisms were adopted.

## Risks

- Any read path missing a terminal callback could leave the Pane marked active. Cover both streaming and non-streaming paths and inspect task-join/error handling.
- Starting the trailing scan before an old asynchronous projection commits intentionally invalidates that projection through RequestKey; entries remain paired with the previously committed projection until the new projection commits.
- Inactive tabs retain current behavior: activation already starts fresh reads for every column.

## Retirement

Old behavior: every invalidation unconditionally began another read, cancelling any current scan. Delete that watcher path. Retain `Pane::begin` cancellation for explicit navigation/refresh, and keep full rescans as the safe fallback when event detail is incomplete.
