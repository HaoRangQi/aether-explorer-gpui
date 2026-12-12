# 补齐中文文件定位与交付收口 - Evidence

本轮证据按 matcher／缓冲／目录缓存、真实窗口事件、主题兼容与交付阶段记录。源码和独立 profile 的检查不替代正常包与原 profile 的最终验收。

## EvidenceBundleDraft

- Artifact key: source-tests
- Type: test
- Source: /tmp/aether-build56-workspace-tests.log
- Summary: workspace 899通过/0失败/25忽略；GPUI314；MSVC all-targets Clippy和feature workspace Clippy均通过；四语1364键/1.0.5和占位符一致
- Verifier: root

## EvidenceBundleDraft

- Artifact key: escape-root
- Type: test
- Source: /tmp/aether-build56-escape-red2.json
- Summary: Escape动作抢先消费，prefix z残留RED；将clear移到canonical Escape动作后，真实UI对应marker通过
- Verifier: root

## EvidenceBundleDraft

- Artifact key: pinyin-ui
- Type: ui-test
- Source: /tmp/aether-build56-pinyin-final.json
- Summary: 完整13 markers通过，10k首键33.640ms/后续48.684ms，实看最后行选区与滚动正确；前三视图/焦点/Escape/Tab/过滤/改名/双栏及IME文本协议；后续主题修复不改此路径
- Verifier: root

## EvidenceBundleDraft

- Artifact key: surface-contrast
- Type: test
- Source: /tmp/aether-build56-gpui-final2-tests.log
- Summary: 新增全容器对比度RED复现mountain-coral浅色白字浅底；统一Scheme对比度替换不可读派生容器GREEN；GPUI318通过，旧主题完整Scheme保存恢复通过。原无条件替换造成海盐色与保存恢复回归，已撤回该配置。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: elegance-ui
- Type: ui-test
- Source: /tmp/aether-build56-elegance-final.json
- Summary: 全部10浅10深、60参考色样像素、独立安装启停、保存完整Scheme恢复通过；同profile独立进程reload1marker通过；实际看深底浅色表头/隔行修复和深色窄窗。MSVC全目标Clippy退出0。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: final-source-tests
- Type: test
- Source: /tmp/aether-build56-workspace-final-tests.log
- Summary: release workspace908通过/0失败/25忽略，GPUI318。最新WindowsMSVC全目标Clippy通过；Python45通过/9原生Windows跳过，四语1364/1.0.5占位符一致。

## Build57 closeout update

- Source commit: `e9b9784`.
- Non-pinyin source, contract, formatting, documentation, Core/GPUI targeted tests and both requested Clippy checks passed.
- Pinyin matcher and buffer tests passed as the final source check. A fresh `pinyin-typeahead` UI smoke was attempted last, but the current desktop session left the hidden smoke process waiting without a report; it was terminated and is not counted as passed.
- Candidate package evidence: `docs/evidence/plugin-platform/build57-delivery.json`.
- Verifier: root

## 2026-12-12 continuation and user pause

- The user asked to pause pinyin and complete other optimizations first. No pinyin implementation or verification was continued after that instruction.
- The previous build57 `pinyin-typeahead` smoke still has no accepted report. Build56's 92 state tests and 13-marker UI result remain historical evidence only, not a build57 UI pass.
- The normal build57 App was launched from `dist/` with the original profile; its UI smoke was not run as part of this continuation. The profile database reports integrity `ok` and `active_operations=0`.
- The macOS desktop is screen-locked, so accessibility/input inspection of the live profile window was refused. The screenshot showed the Home view, but is not treated as interaction evidence.
- Current state: pinyin is paused by user; resume only after an explicit request.

## 2026-12-12 resumed UI verification

- User resumed the remaining optimization work. No pinyin source was changed.
- Built the current `aether-gpui` runner with the `visual-test` feature in an isolated release target; Cargo fingerprint confirms the feature.
- Smoke report: `passed: false`, elapsed 2,014 ms, `completed: []`, error `native pinyin test window did not activate`. The CUA window check concurrently returned `screen_locked`; the screenshot only shows the initial fixture window. This is an environment precondition failure, not an accepted pinyin UI run.
- Report and screenshot: `docs/evidence/plugin-platform/build57-pinyin-smoke-20261212.json` and `.png`. The test used an isolated profile; its SQLite integrity is `ok`. The original profile remains untouched by this runner.
- Next: after the desktop is unlocked, rerun this same full scenario and verify its markers and 10k-directory measurements.

## 2026-12-12 second UI verification attempt

- Artifact key: pinyin-ui-rerun.
- Type: isolated ui-test precondition result.
- Source: `docs/evidence/plugin-platform/build57-pinyin-smoke-rerun-20261212.json`.
- Summary: elapsed 2,037 ms, `completed=[]`, error `native pinyin test window did not activate`; CUA reported `screen_locked` during the attempt. No scenario marker or 10k measurement ran. This is not a feature assertion failure and is not an accepted pass.
- Scope: fresh isolated profile; the build57 original profile and running application were not used by this runner. The temporary runner target and isolated profile were later moved to Trash without emptying it.
- Next: rerun the full build57 UI scenario and 10k measurements after unlocking the desktop.
- Verifier: root.

## 2026-12-12 release state regression

- Artifact key: pinyin-state-tests-build57.
- Type: release unit-test suite.
- Source: `docs/evidence/plugin-platform/build57-pinyin-state-tests-20261212.json`.
- Command: `CARGO_TARGET_DIR=/tmp/aether-build57-pinyin-state-target cargo test --locked --offline --release -p aether-gpui --lib state:: -- --test-threads=1`.
- Result: exit 0; 92 passed, 0 failed, 228 filtered out. Includes pinyin matching/buffer and directory shared-chunk caching, alongside the other GPUI state regressions.
- Scope: state-level only; native UI interactions and 10k cold/warm measurements remain unverified until the desktop is unlocked.
- Cleanup: the temporary target was moved to Trash without emptying it; the running build57 app/profile were not touched.
- Verifier: root.

## 2026-12-12 direct-dispatch full pinyin scenario

- Artifact key: pinyin-ui-direct-dispatch-build57.
- Type: isolated GPUI UI runner; non-activating direct key/pointer dispatch.
- Source: `docs/evidence/plugin-platform/build57-pinyin-direct-dispatch-20261212.json`; measurements: `docs/evidence/plugin-platform/build57-pinyin-direct-dispatch-20261212.measurements.json`; `render_to_image` snapshot: `docs/evidence/plugin-platform/build57-pinyin-direct-dispatch-20261212.png`.
- Command: `AETHER_UI_SCENARIO=pinyin-typeahead AETHER_UI_WINDOW_MODE=direct-dispatch AETHER_GPUI_DATA_DIR=<isolated-profile> <visual-test-runner> --ui-smoke <report.json>`.
- Result: `passed: true`, 13/13 markers, including file-focus leave/return, text/IME protocol, all three layouts, dual panes and 10k selection/scroll. Release GPUI lib suite with `visual-test`: 322 passed, 0 failed.
- Measurement: 10,000 entries; first key 37.408167 ms, warm key 50.542542 ms; selected `重庆报告.md`; `scroll_y=-399454.5`.
- Limits: GPUI dispatch and app-rendered snapshot only; `nativeWindowActivationExercised=false`; no AppKit activation or system IME candidate-window automation. Does not replace those native checks.
- Verifier: root.

## 2026-12-12 native-window pinyin scenario

- Artifact key: pinyin-ui-native-build58.
- Type: isolated release `visual-test` runner in native window mode.
- Source: `docs/evidence/plugin-platform/build58-pinyin-native-20261212.json`; measurements: `docs/evidence/plugin-platform/build58-pinyin-native-20261212.measurements.json`; `render_to_image` snapshot: `docs/evidence/plugin-platform/build58-pinyin-native-20261212.png`.
- Command: `AETHER_UI_SCENARIO=pinyin-typeahead AETHER_UI_WINDOW_MODE=native AETHER_GPUI_DATA_DIR=/tmp/aether-build58-native-pinyin-profile /tmp/aether-build58-native-pinyin-target/release/aether-gpui --ui-smoke /tmp/aether-build58-native-pinyin/native-report.json` (created the output directory before launch).
- Result: `passed: true`, `nativeWindowActivationExercised: true`, 13/13 markers, no error. Includes list/grid/Miller modes, repeated letters and timeout, file-focus leave/return, Tab, filtered descending projection, path and rename isolation, the existing `TestInput` preedit/commit protocol, dual panes and 10k selection/scroll.
- Measurement: 10,000 entries; first key **33.129125 ms**, warm key **49.373625 ms**; selected `重庆报告.md`; `scroll_y=-399454.5`.
- Snapshot review: the archived PNG shows the native test window on the final 10k fixture, final-row selection and scroll status.
- Limits: native window activation and GPUI production dispatch were exercised, but the IME scenario uses `TestInput`; a real macOS system input-method candidate window was not automated or verified.
- Separate host-input probe: started the packaged build58 executable against an isolated profile and synthetic directory, while the host's configured selected input source was Tencent Wetype Pinyin. Foreground CUA key events for `zhongqing` appeared as literal search text and produced no candidate-window evidence. This is inconclusive because the input injection route may bypass the system IME; it is neither a product-failure finding nor a system-IME pass. The isolated app process was closed and its temporary profile/fixture were moved to Trash.
- Verifier: root.

## 2026-12-12 IME 代码链路核对

- App-side wiring: `crates/aether-gpui/src/app.rs:234-235` creates the directory search `InputState`; `crates/aether-gpui/src/views/chrome/toolbar.rs:486-514` renders it as the `directory-search` `SearchField`. The field therefore uses the same GPUI text-input state rather than a custom raw-key-only widget.
- macOS bridge: `gpui-fast-macos 0.1.19` is locked in `Cargo.lock`. Its `src/window.rs:214-248` registers the native view as `NSTextInputClient`; `:3753-3798` forwards AppKit `insertText`, `setMarkedText` and `unmarkText` to the active GPUI input handler. In the same file, `:2889-2912` identifies composition-based input sources, and `:2971-2989` routes printable keys to the IME first when that source is active and the input handler prefers text input. The input element installs `ElementInputHandler` at `gpui-base 0.11.0/src/input/base/element.rs:4079-4088`; `src/input/base/state.rs:4813-4816` accepts text input only while the field is focused.
- Finding: the product source has a complete system-IME integration path; this code review did not find a missing `NSTextInputClient` connection in the search control. It is therefore not supported to classify the observed literal CUA text as a product defect.
- Test boundary: `crates/aether-gpui/src/ui_test/runner/pinyin_typeahead.rs:294-319` constructs `gpui_kit::test::TestInput` around an `ElementInputHandler` and calls `compose_text` / `commit_text` directly. This explicitly exercises the text-input handler's marked-text and commit behavior without asking macOS to open or operate an input-method candidate window. The build58 native-window runner consequently proves AppKit window activation and the GPUI input protocol, not system IME candidate UI.
- Live probe: with Tencent Wetype Pinyin selected, CUA foreground key injection produced literal `zhongqing` in the isolated build58 search field, with no verifiable candidate-window evidence. Since that outcome does not establish whether CUA delivered keys through the host IME, the real candidate-window/selection behavior remains unverified; this is a test-path limitation, not evidence of a source-level product wiring defect.
- Verifier: root; source review against the locked Cargo registry versions and the archived build58 runner report.

## 2026-12-12 真实 macOS 系统 IME 验收

- Artifact key: system-ime-build58.
- Type: host-level native IME acceptance.
- Source: `docs/evidence/plugin-platform/build58-system-ime-acceptance-20261212.json`.
- Input source: macOS built-in Simplified Pinyin, `com.apple.inputmethod.SCIM.ITABC`.
- Procedure: focused the directory search field in build58, sent real foreground keyboard events `c h o n g q i n g`, verified the macOS candidate window, then pressed Space to commit.
- Result: candidate window visible; the search field AX value became `重庆`; the filtered file list contained `重庆报告.md`.
- Screenshots: `docs/evidence/plugin-platform/build58-system-ime-candidates-20261212.png` shows the candidate UI; `docs/evidence/plugin-platform/build58-system-ime-committed-20261212.png` shows committed Chinese text and the matching result.
- Boundary: this is separate from the `TestInput`-based UI runner, and confirms the host system IME candidate/commit path for this build and search field. It does not establish formal code signing, notarization, public update, or TCC continuity.
- Verifier: root; screenshots reviewed after archive.

## 2026-12-12 build58 formal release status

- Current local delivery remains ad-hoc build58, recorded in `docs/evidence/plugin-platform/build58-delivery.json`.
- Formal release preflight remains blocked: `security find-identity -v -p codesigning` reports 0 valid identities and `release-macos.py check` rejects ad-hoc signing.
- Required external release inputs: Developer ID Application certificate/private key, saved notarytool profile, product Sparkle account and matching public key, and production HTTPS feed/download URLs.
- Verified but not equivalent to a production release: real Sparkle archive/signature integration including tamper rejection. Product notarization, N→N+1 update, and TCC continuity remain unverified.
- Verifier: root; current build58 release record and existing preflight/integration evidence.
