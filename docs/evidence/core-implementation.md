# Core implementation checkpoint — 2026-11-27

The independent GPUI workspace now has a working `aether-core`. Its code is under `crates/aether-core`; the previous application is a read-only source reference.

## Implemented and consumed interfaces

- `domain`: lossless `Location` / `PathRecord` and raw local `PathBuf` / `OsString`, nanosecond timestamps, dev/inode/revision identities, stable typed errors, capabilities, cancellation, directory events, actual operation effects.
- `fs`: local directory scan and 256-item batches, hidden filter, cancellation, metadata, child counts, lightweight directory signature, bounded sensitive-file-aware UTF-8 text preview, exact/budgeted directory size, explicitly requested streaming SHA-256.
- `Store`: one mutex-protected SQLite connection, bundled schema v1, WAL/FULL/foreign keys, optimistic settings revisions, favorites/recent/tags, one-query tag assignment snapshot, public remote configuration, SSH host trust, credential cleanup records, public backup export.
- `operations`: typed immutable preparation/confirmation and one execution chain for creation, copy, move, rename, Trash, ZIP compression and extraction. Outputs use platform atomic no-replace commits. KeepBoth records the actual name. EXDEV copies and retains the source. Explicit Replace preserves the old target before commit and restores it on commit failure.
- `transfer::TransferManager`: process-level task identity, idempotent registration, bounded subscriber channels, queryable snapshots, cooperative cancellation, terminal publication once, and clearing only completed tasks.
- `history`: actual effects and session rows in one SQL transaction; paging/search/source/date filtering; per-effect and per-output undo checkpoints; identity checks; Trash-based reversal of verified new outputs; no automatic undo for replaced objects, Trash, or legacy records.
- `import`: read-only inspect/preview/confirm/commit for the four documented legacy formats and the new public backup format. Source identity is rechecked before commit. Settings, collections, remote mappings, historical rows, and the successful import record commit together. Legacy secrets and secret references are not activated. Imported commands are pending review. Historical reverse operations are display-only.
- `operations::execute_recorded_operation`: writes an in-flight record before mutation, runs the common executor, records staged/actual outputs at checkpoints, and removes the journal entry in the history transaction. Failed history persistence returns an operation warning with actual effects; callers must retry history persistence rather than execute files again.

UI and platform owners received exact APIs while implementation was in progress. `AppServices` owns the runtime, one shared `Store`, `TransferManager`, and shared remote/AI services. The core crate never constructs a Tokio runtime or GUI object.

## Caller examples

```rust
use aether_core::{CancelToken, ConflictStrategy, OperationContext};
use aether_core::operations::{FileOperation, prepare_operation, execute_recorded_operation};

let entries = aether_core::fs::list_directory(path, false, &CancelToken::new())?;
let plan = prepare_operation(
    FileOperation::Copy { sources, target_dir },
    ConflictStrategy::KeepBoth,
)?;
// Display plan.items(), target paths, conflicts and large-batch requirements.
let confirmed = plan.confirm();
let result = execute_recorded_operation(
    &store, &confirmed, &atomic_fs, &trash,
    &OperationContext::default(), "manual", "Copy files",
)?;
// Render each effect's actual_destination, outcome, error and warnings.
```

At startup call `Store::recover_interrupted_operations()` once and show returned records for inspection. This does not replay commands or delete unknown staged objects. Saving a backup uses `import::write_export` after the native Save dialog has obtained replacement consent. Importing uses `inspect_import`, displays `plan.report`, then passes `plan.confirm()` to `commit_import`.

## Validation observed

Toolchain: `cargo +1.99.1` on this macOS host. Fixtures use `tempfile::TempDir`; protocol tests use controlled local servers and synthetic credentials.

`cargo +1.99.1 test -p aether-core` passed 55 tests with no compiler warnings. The subsequent added `recorded_execution_clears_journal_only_after_history_and_rejects_replay` passed in its targeted run, bringing the current tested total to 56. No zero-test target was counted.

Decisive assertions include:

- KeepBoth preserves existing bytes and returns the real output; all 1000 occupied names fail without truncation.
- Abort preflights a batch; same-directory move is skipped.
- EXDEV preserves source content, including Replace fallback; commit failure restores the old target.
- A copy of a symlink remains a symlink; private file mode remains 0600. Platform ACL copying is delegated through `AtomicFs::copy_file_metadata` before bytes are written.
- Pre-cancel creates no output; cancellation after the first item retains that committed item; a task stays Cancelling until its worker reports completion.
- ZIP `newdir/../victim.txt`, a preexisting parent symlink, duplicate destinations, existing output files, and budget overflow do not overwrite or escape. A ZIP placed inside its own input excludes both its output and its staged file.
- Replacing the output inode blocks undo; KeepBoth folder undo acts on `foo copy`, preserving original `foo`.
- An injected second Trash failure records `undo_partial`; retry only processes the remaining outputs.
- Four legacy fixture files import into 3 read-only sessions / 3 effects; duplicate history is merged with current history preferred; repeat import adds no duplicate records; source mutation invalidates the preview; source bytes stay unchanged.
- Remote imported secret references are discarded; public backup round-trip preserves favorites/tags/recent and contains no usable secret references.
- In-flight restart recovery marks Interrupted without replay; a recorded completed operation ID cannot execute again.

A local APFS volume rejected a non-UTF-8 filename with EILSEQ. Lossless byte serialization is independently verified by the domain test. The real directory fixture uses Unicode on this filesystem; actual non-UTF-8 browsing on a filesystem that permits it is not established by the APFS test.

## Acceptance limits and review targets

This checkpoint establishes core behavior with synthetic fixtures. Real dual-volume EXDEV, injected process termination at every filesystem/SQLite boundary, 100,000-entry UI performance, and real Finder/Keychain/Trash behavior require their platform/integration evidence.

In-flight recovery is deliberately inspect-only. Its journal records stage intent and committed effects at checkpoints; it is not a cross-filesystem ACID log and does not claim automatic crash rollback. Filesystem-side success followed by database failure is exposed as a warning with a retryable result.

The independent review should focus on race boundaries in staged cleanup, directory-parent replacement, multi-output undo interruptions, Replace compensation, and source mutation during directory recursion. The implementation uses anchored platform primitives for output traversal and final commits; identity checks are local-object/revision checks, not content authenticity proofs.

Settings nested validation is owned by the root integrator. AI and remote protocol code is owned by the platform worker; their tests were included in the complete core run, while their protocol and native integration evidence remains in their own handoff.
