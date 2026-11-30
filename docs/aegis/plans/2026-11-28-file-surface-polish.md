# Goal

Polish the new-file dialog and the file workspace surfaces requested on 2026-11-28: default-on alternating row shading, one-line date labels, rounded selection focus, stable hover-only scrollbars, Storage in the workspace footer, and an AI toolbar action.

## Architecture

Settings schema/default/import compatibility stays in `aether-core::Settings`; Store loading merges saved values over defaults so existing native profiles inherit new fields. List stripe order is derived by the existing GPUI projection and painted by `views/files.rs`. Dialog layout stays with the app-owned `MaterialDialog` call site. Sidebar destinations remain in `chrome/sidebar.rs`; its storage footer is rendered by `sidebar/storage.rs` using the existing volume snapshot. The AI action uses the existing `FileAction::AI` path in `chrome/toolbar.rs`. Scrollbar rendering continues to use GPUI Base; `views/scrollbars.rs` reveals its paint layer on the owning viewport's group hover.

## Tech Stack

Rust 2024, GPUI 0.11, gpui-kit-material 0.3, serde_json settings, Cargo workspace tests, bundled native app.

## Baseline/Authority Refs

- `PRODUCT.md`
- `DESIGN.md`
- `crates/aether-core/src/settings.rs`
- `crates/aether-gpui/src/state/projection.rs`
- `crates/aether-gpui/src/views/files.rs`
- `crates/aether-gpui/src/views/dialogs.rs`
- `crates/aether-gpui/src/views/chrome/sidebar.rs`
- `crates/aether-gpui/src/views/chrome/toolbar.rs`
- `gpui-base 0.11.0` `ScrollbarMode::Hover` and `gpui-kit-material` `TextField`/`MaterialDialog`

## Compatibility Boundary

Existing settings payloads lacking `alternatingFileRows` inherit the default `true`. The setting is persisted through the existing settings store and can be disabled. File operation preparation, AI selection scope, navigation destinations, user profile, and existing bundles remain unchanged.

## Verification

Run targeted core and projection tests, `cargo fmt -p aether-core -p aether-gpui -- --check`, `cargo test --workspace --locked`, then build an isolated app copy without cleaning or overwriting existing bundles. Relaunch with the existing profile and inspect the dialog, row shading/selection, sidebar, toolbar, and hover scrollbar behavior. Keep fixture UI data under `/tmp`.

## Plan Basis

Facts: `TextField` defaults to 210dp; dialog content is caller-padded while its heading already has 24dp inset; list focus uses a square border; explicit scrollbars use `Always`; Storage is duplicated in Devices and absent from the footer; AI uses an existing file-action route. Assumption: the user wants the familiar faint row contrast rather than a high-contrast zebra pattern. No unresolved product choice changes the implementation.

## Plan Pressure Test

- Owner / contract / retirement: existing Settings, projection, dialogs, files, sidebar, and toolbar remain canonical; duplicate Storage row in Devices is removed when moved to the footer.
- Verification scope: serialized preference behavior, projection stripe order, workspace regression suite, and actual restarted native render.
- Task executability: each task owns a bounded layer and the final build/runtime check is serial.
- Pressure result: proceed.

## Plan-Time Complexity Check

- Target files: settings schema/tests, projection/tests, settings view, file view, dialog view, sidebar, toolbar, explicit scrollbar consumers.
- Existing size / shape signals: `settings.rs` is 781 lines, `sidebar.rs` 737, `files.rs` 642, and `settings.rs` view 640; the edits are small, local additions and none of the large render bodies gains a new abstraction layer.
- Owner fit: current files already own these render and persisted preference behaviors.
- Add-in-place risk: no new shared state machine or fallback; stable scrollbar geometry uses the existing component API.
- Better file boundary: none; a new owner/module would only relocate a few declarative lines.
- Recommendation: edit-in-place.

## Tasks

### 1. Persist default-on alternating rows

Files: `crates/aether-core/src/settings.rs`, `crates/aether-core/tests/settings_validation.rs`, `crates/aether-gpui/src/views/settings.rs`.

Add the preference to the whitelist and bool schema with a `true` default. Test default, false round-trip validation, malformed values, and existing native payloads without the new key. Merge saved settings over defaults in `Store::load_settings`; this does not rewrite the database on reading. Add the switch to Browsing preferences. Verify with `cargo test -p aether-core --test settings_validation alternating_file_rows --locked`.

### 2. Present file rows and dates

Files: `crates/aether-gpui/src/state/projection.rs`, `crates/aether-gpui/src/views/files.rs`.

Carry a parallel alternating-state vector for projected rows, counting entries only so group headers do not change zebra parity. Test entry parity across group headers. Render alternating rows with adjacent Material surface tones; preserve selected fill and round keyboard focus; prevent date and relative-date labels from wrapping. Verify the projection unit test and GPUI compilation.

### 3. Align dialogs and restore workspace entry points

Files: `crates/aether-gpui/src/views/dialogs.rs`, `crates/aether-gpui/src/views/chrome/sidebar.rs`, `crates/aether-gpui/src/views/chrome/toolbar.rs`.

Use a narrower, consistent operation dialog, inset body content to the header grid, expand the entry-name field to available width, and place the target directory in a contained single-line location row. Move Storage from Devices to the workspace footer, retain History, and add an AI icon that calls the existing `FileAction::AI` route.

### 4. Make scrollbar visibility stable

Files: every app-owned explicit `Scrollbar::...` consumer under `crates/aether-gpui/src/views/`.

Use one small presentation wrapper to reveal the existing GPUI scrollbar on viewport group hover. GPUI Base's `Hover` mode only observes the bar itself, so the app wrapper controls visibility while the internal scrollbar remains available when visible. Reserve the 16dp scrollbar gutter in each content viewport or its existing padding; keep scrollbar elements positioned over that reserved area. Do not remove scroll handles, alter scroll ranges, or use display/conditional layout to show and hide bars.

### 5. Rebuild and inspect the restarted app

Build with locked dependencies without `cargo clean` or packaging scripts that delete existing app bundles. Copy the current signed app to a new uniquely named candidate, install/sign the new executable in that candidate, stop only the known preview PID after the candidate verifies, and launch the candidate. Inspect real dialog, zebra setting, one-line dates, selection corners, footer Storage, toolbar AI, and scrollbar hover/gutter behavior. Record actual checks and remaining gaps in `docs/evidence/`.

## Risks

Changing serialized `Settings` needs whitelist and default coverage; old payloads must stay valid. A scrollbar gutter that is not applied to the scroller's content box could still obscure text, so inspect narrow and populated views. Packaging uses a new bundle path to preserve the previous candidate as a rollback.

## Retirement

Retire the duplicate Storage destination from the Devices group. No other legacy action or path is removed; the AI sidebar action is replaced by the toolbar affordance while AI remains available through existing menus and shortcuts.
