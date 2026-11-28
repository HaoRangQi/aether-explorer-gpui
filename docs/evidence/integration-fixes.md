# Integration fixes observed during execution

## Root file undo path

A new behavioral test actually executed CreateFile and then Undo. It found that remapping a staging root with `commit.path.join(empty_relative)` appends a trailing slash to a regular-file output. Identity checks then failed with ENOTDIR. `operations/execute.rs` now clones the commit path for the root and joins only nonempty child paths. The committed root identity is refreshed after rename.

## Retention racing active undo

`tests/history_concurrency.rs` pauses a real undo at the Trash boundary, then runs retention. The red result deleted the active session. `Store::purge_history` now holds the undo-registration lock through its short SQLite transaction, excludes active IDs and persisted running effects. `delete_history` holds the same lock across check+delete, preventing a new undo from entering that gap. Lock order is undo-registration then SQLite; the filesystem undo does not hold either lock during I/O.

Verification: `cargo test -p aether-core --test history_concurrency --test history_import --test operations` passed 1 + 6 + 11 tests in `history-concurrency-green.log`. These tests use temporary owned files and fake Trash; no user data is removed.

## Imported credential references

New settings tests rejected malformed nested preferences and demonstrated that an imported public provider could retain `secretId`. Import now removes all provider secret references, resets provider revision, and reports that credentials need to be set again. Provider/remote services independently reject Keep when the endpoint identity changes. `settings_validation` 6 and `storage` 3 tests pass.

## UI teardown

The UI owner sampled a capture process and found runtime destruction waiting for blocking watcher receivers before pane cancellation was dropped. Explorer now cancels pane work in Drop; process shared services own the runtime. A fresh actual process exit regression remains required before acceptance.

## Credential save and cleanup

The prepared Keychain account is live work before its reference is committed. A cleanup operation previously treated that account as an orphan and could delete it during save. `Store::credential_operations` now serializes save, delete and cleanup across AI and remote services sharing the canonical Store. Private locked cleanup helpers avoid recursively acquiring the same mutex. Database transactions stay short; the lifecycle mutex, rather than the SQLite connection lock, spans Keychain I/O.

`credential-concurrency-red.log` records both deterministic races failing. `credential-concurrency-green.log` records 15 relevant tests passing, including two paused-save races and endpoint binding. Generic `save_settings` now also queues removed AI references for cleanup in the same settings transaction; the reset UI uses the normal cleanup service after persistence and preserves collections, history and remote connections.

## AI execution journal

`ai::execute_recorded_plan` shares the original binding and dependency loop with `execute_plan`, and records each step through the manual operation journal. A failure while preparing a later step is recorded separately while preserving prior actual effects. Captured source and parent identities are compared to the approved AI bindings before confirmation, rather than silently adopting new objects captured during preparation. Existing nonrecorded callers retain their entry point.

The first integration RED produced zero history entries; the next found a missing preparation-failure row. Both repairs are in the candidate. The latest platform path assertion was corrected for macOS `/var` → `/private/var` canonicalization; final integration GREEN is still required.
