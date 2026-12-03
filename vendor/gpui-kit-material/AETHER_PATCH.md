# Aether local Material patches

Upstream: gpui-kit-material 0.3.0, commit dd1318612317b589edb45ceb56b0cd17fb9b5389, MIT AND Apache-2.0. Upstream notices are retained.

Aether preserves the original app's system-font preference. The published Material crate uses Roboto directly in its controls and Component theme bridge. This local patch adds UI-thread-local `tokens::typography::set_font_family(Option<SharedString>)`, resolves it at each text styling call, and projects the same family into Kit. Constant Material size/weight/line-height metrics are unchanged. Strings are reference counted; changing fonts does not leak static strings.

The font regression entry point is `CARGO_TARGET_DIR="$PWD/target" cargo test --manifest-path vendor/gpui-kit-material/Cargo.toml --test application_font` from the app root. Actual input/control fonts also require the app visual check.

Remove this patch when upstream provides an equivalent font override hook and the application is migrated to it. Do not edit the global Cargo cache.

## Menus

`src/components/menu.rs` also carries Aether's menu integration: context-menu cascading support, item-hover forwarding, an 8dp scrolling gutter, higher Standard theme surfaces with a fine outline, and independent window-height constraints for cascading menus. The existing MenuPopup and single Popover continue to own focus, keyboard navigation and outside dismissal. Cascading height no longer inherits the parent's opening direction; combined bounds and anchor compensation keep the parent stationary and submenu presses inside the overlay.

The application-native scenarios `open-with-placement`, `open-with` and `open-with-icons` cover clipped-item activation, long and short lists, both entry points, hover, keyboard, real icons and light/dark rendering. See the [build 6 verification report](../../docs/evidence/menu-placement-verification.json). A standalone upstream lib-test invocation is currently blocked by missing conformance fixtures and existing theme test type errors; it is not reported as passing.

Optional `surface_color` and `selected_colors` let Aether supply its muted menu palette without changing global theme roles. `selected_roles` remains available; the last selection setter wins. All selected content and state layers use the paired foreground, with destructive error roles taking priority. Unconfigured menus keep their existing colors. The `theme-coherence` native scenario checks actual surface, hover, selection, disabled danger ink and cascading pixels; see the [theme verification](../../docs/evidence/theme-coherence.md).

Retire individual menu changes when equivalent upstream behavior is adopted and these native scenarios still pass. Keep upstream provenance and notices intact; do not replace this vendored source by editing Cargo's global cache.
