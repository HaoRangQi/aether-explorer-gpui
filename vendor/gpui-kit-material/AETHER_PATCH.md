# Aether local Material patches

Upstream: gpui-kit-material 0.3.0, commit dd1318612317b589edb45ceb56b0cd17fb9b5389, MIT AND Apache-2.0. Upstream notices are retained.

Aether preserves the original app's system-font preference. The published Material crate uses Roboto directly in its controls and Component theme bridge. This local patch adds UI-thread-local `tokens::typography::set_font_family(Option<SharedString>)`, resolves it at each text styling call, and projects the same family into Kit. Strings are reference counted; changing fonts does not leak static strings.

`set_font_weight` also accepts the application's regular weight from 300 to 700. Each Material role resolves its weight relative to that regular value, retaining the difference between body, label and heading roles. Reference type-scale constants remain unchanged; application text size uses the existing rem scale. The `settings-density` native scenario checks the real controls, saved settings, reset behavior and 20 px / 700 rendering; see the [UI feedback verification](../../docs/evidence/ui-feedback.md).

The font regression entry point is `CARGO_TARGET_DIR="$PWD/target" cargo test --manifest-path vendor/gpui-kit-material/Cargo.toml --test application_font` from the app root. Actual input/control fonts also require the app visual check.

`MaterialCheckbox::unselected_outline_color` optionally overrides only the enabled, unchecked static outline. Home uses it for a quieter recent-record selector. Checked, mixed, hover, focus, error and disabled colors retain the component's existing state roles; consumers that omit the option keep their original appearance. The application's `home` native scenario covers selection and recent-record cleanup, with light/dark visual inspection.

Remove this patch when upstream provides an equivalent font override hook and the application is migrated to it. Do not edit the global Cargo cache.

## Menus

`src/components/menu.rs` also carries Aether's menu integration: context-menu cascading support, item-hover forwarding, an 8dp scrolling gutter, higher Standard theme surfaces with a fine outline, and independent window-height constraints for cascading menus. The existing MenuPopup and single Popover continue to own focus, keyboard navigation and outside dismissal. Cascading height no longer inherits the parent's opening direction; combined bounds and anchor compensation keep the parent stationary and submenu presses inside the overlay.

The application-native scenarios `open-with-placement`, `open-with` and `open-with-icons` cover clipped-item activation, long and short lists, both entry points, hover, keyboard, real icons and light/dark rendering. See the [build 6 verification report](../../docs/evidence/menu-placement-verification.json). A standalone upstream lib-test invocation is currently blocked by missing conformance fixtures and existing theme test type errors; it is not reported as passing.

Optional `surface_color` and `selected_colors` let Aether supply its muted menu palette without changing global theme roles. `selected_roles` remains available; the last selection setter wins. All selected content and state layers use the paired foreground, with destructive error roles taking priority. Unconfigured menus keep their existing colors. The `theme-coherence` native scenario checks actual surface, hover, selection, disabled danger ink and cascading pixels; see the [theme verification](../../docs/evidence/theme-coherence.md).

`MenuPopup::dismiss_on_blur` optionally closes on native window deactivation. The keyed popup state owns the activation subscription and current callback, so the subscription survives renders. A closed cascade stops contributing hit bounds after its exit motion finishes. The native `native-experience` scenario exercises outside clicks, Escape and a real second-window activation.

Scrollbars use a transparent track, 35% outline ink at rest and 60% foreground-variant ink on hover. Menu thumbs are 3 dp at rest and 5 dp on hover within the existing 8 dp gutter.

Retire individual menu changes when equivalent upstream behavior is adopted and these native scenarios still pass. Keep upstream provenance and notices intact; do not replace this vendored source by editing Cargo's global cache.

## Progress

`LinearProgress::growing_wave(Duration)` adds an opt-in single wave anchored at the left, growing to full width and repeating. Aether's AI waiting indicator uses eight seconds per cycle. The initial segment contains one visible wavelength, accessibility still reports indeterminate activity, and Reduce Motion holds a static half-width wave. Existing measured and two-segment callers retain their behavior. The `ai-wave` native scenario samples actual pixels at the start, middle, near-full width, and next cycle. Retire this option when upstream offers equivalent single-segment growth and the consumer passes that scenario.

## Dialog spacing and focus

Dialogs without a toolkit headline no longer reserve an empty 24dp header. This lets Aether provide the compact AI title inside its scrolling body. The dialog still has an explicit accessibility label, and action placement and focus behavior remain shared. Light 1200×800 and dark 900×600 native AI captures cover this path. Remove the conditional when upstream adopts equivalent header spacing.

`MaterialDialog::initial_focus` focuses a nominated child after the first open frame. Subsequent renders retain the person's focus, and closing restores the trigger. Aether uses this for single-line name dialogs so Enter reaches the field's submission handler. The `dialog-history`, `settings-controls`, `native-pickers` and `operation-review` native scenarios verify the consumers. The standalone vendor test suite also has an existing missing `gpui-pre-web/src/ime_edit.rs` path; targeted source formatting and consumer checks remain the usable verification route.
