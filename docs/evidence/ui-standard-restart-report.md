# UI Standard Restart Regression

Date: 2026-11-28 (Asia/Shanghai)

## Dialog input diagnosis

The original failure was reproducible after opening **New folder**. The runner
dispatched the menu keystrokes correctly, but `name` was not focused. The
field remained unfocused after an extra render frame. `MaterialDialog` takes
focus for its modal host on the first render, overwriting the pre-render
`show_dialog` focus request. Search and path fields accepted the same
`Window::dispatch_keystroke` input path, so the input synthesizer was not the
cause.

The product now focuses dialog fields from `Context::on_next_frame`, followed
by a nested `Window::defer` so the field wins after the modal host's focus
defer. The headless runner calls `Window::simulate_next_frame` after each
draw, matching the native frame callback. New folder, AI, tag, remote, and
provider dialogs use their actual first fields.

## Evidence

| Check | Result | Evidence |
| --- | --- | --- |
| Workspace tests | 150 tests, 0 failures | `cargo-test-final.log` |
| Standard runner before packaging | PASS, 15 scenarios | `ui-standard-final.json` |
| Polish runner before packaging | PASS, 11 scenarios | `ui-polish-final.json` |
| Debug app bundle build | PASS | `ui-standard-restart-build.log` |
| Bundle signature | PASS (`codesign --verify --deep --strict`, exit 0) | `ui-standard-restart-build.log` |
| Standard runner on restarted bundle | PASS, 15 scenarios | `ui-standard-restart-bundle.json` / `.png` |
| Polish runner on restarted bundle | PASS, 11 scenarios | `ui-polish-restart-bundle.json` / `.png` |

The feature-gated runner binary was temporarily installed into the restarted
bundle only for the two smoke runs. The product binary was then restored,
the bundle was re-signed and verified, and the product bundle was started
again as PID `52450`. The final product executable mtime is `2026-11-28
03:19:20`.

The smoke runs use isolated fixtures under `/tmp`; the default user profile
was not replaced. macOS emitted two `sandbox_extension_consume` warnings
while exercising the private clipboard fixture; copy/move bytes and all
task/history assertions passed.

The normal product bundle does not include the `visual-test` feature, so it
cannot self-run `--ui-smoke`; the temporary feature-gated swap above is the
bundle-level standard-flow verification. The final running bundle is the
normal product binary.
