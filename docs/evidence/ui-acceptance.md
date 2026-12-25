# GPUI interaction acceptance

> Historical run, November 27, 2026. The remaining work below was recorded at the time of the Miller focus repair. Check [feature coverage](feature-coverage.md) and [delivery status](../STATUS.md) for later results and outstanding native tests.

The feature-gated runner uses real `Window::dispatch_event` pointer events and
`dispatch_keystroke` input. It creates all files beneath an explicit
`AETHER_GPUI_DATA_DIR`; its clipboard is a private named NSPasteboard. It does not
operate on the user's files or replace the user's clipboard.

## Miller accessibility crash — reproduced 2026-11-27

User evidence: `user-preview.log` records the 19:59 crash in GPUI Fast 0.1.19
`window/a11y.rs:529`: `active descendant claimed by multiple nodes in one frame`.

The runner adds `destination/child.txt`, changes to Miller columns, clicks the
parent `destination` directory, waits for its child pane, then clicks
`child.txt`. Both panes retain a focused selection. All panes sit below the
same `file-pane` FocusHandle, so the old row renderer advertised two active
descendants under the same focused ancestor.

```sh
cargo +1.99.1 build -p aether-gpui --features visual-test
AETHER_GPUI_DATA_DIR=/tmp/aether-ui-crash-red-20261127 \
  GPUI_A11Y_ACTIVE=1 RUST_BACKTRACE=1 target/debug/aether-gpui \
  --ui-smoke docs/evidence/ui-crash-red.json \
  > docs/evidence/ui-crash-red.log 2>&1
```

The debug binary reproduced the exact panic immediately after the
`selecting child with parent selection retained` marker. The RED log is
`ui-crash-red.log`. `GPUI_A11Y_ACTIVE=1` activates the actual AccessKit tree in
the framework's test-support mode; no accessibility code is disabled.

The repair is in `views/files.rs`: a row can advertise keyboard focus and
`aria_active_descendant` only when its pane is the tab's `active_pane`. Parent
selection remains visible and keeps its EntryKey. The shared keyboard owner,
ListBox/ListBoxOption roles, labels and selected-state semantics remain intact.

The repaired debug build completed, then the same command ran with
`AETHER_GPUI_DATA_DIR=/tmp/aether-ui-crash-green-20261127` and the output stem
`ui-crash-green`. It exited normally with status 0 at 21:00:13. The report records
`passed: true`, 3,448 ms, and all 12 interaction scenarios, including the parent
and child focus regression, passed. It also passed pointer multiselection,
search editing focus, path/back navigation, create-folder confirmation, native
clipboard copy/move, conflict cancellation, recorded history undo, Settings
return via Cmd-L, grid/Miller navigation, and a second window.

`ui-crash-green.json`, `ui-crash-green.log` and `ui-crash-green.png` are the
evidence. Two native `sandbox_extension_consume` warnings occurred while using
the private clipboard; the copied bytes and move/undo filesystem effects passed.
No panic occurred. The RED deliberately exited abnormally and produced a macOS
crash dialog; it will not be repeated. Later verification uses repaired builds.

## Remaining acceptance work

- Exercise list/grid mode changes, keyboard scrolling and viewport resizing
  using the same row/card geometry as layout and marquee selection.
- Inspect GPU-rendered compact chrome, native titlebar safe area and grid names.
- Complete the existing interaction runner through Settings, Miller columns,
  new windows and remaining feature consumers.
- Reflect actual runtime evidence in `feature-coverage.csv`; native Finder drag,
  VoiceOver speech and external remote services need their own evidence.
