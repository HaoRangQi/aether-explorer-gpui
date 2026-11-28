# Application font override

Upstream: gpui-kit-material 0.3.0, commit dd1318612317b589edb45ceb56b0cd17fb9b5389, MIT AND Apache-2.0. Upstream notices are retained.

Aether preserves the original app's system-font preference. The published Material crate uses Roboto directly in its controls and Component theme bridge. This local patch adds UI-thread-local `tokens::typography::set_font_family(Option<SharedString>)`, resolves it at each text styling call, and projects the same family into Kit. Constant Material size/weight/line-height metrics are unchanged. Strings are reference counted; changing fonts does not leak static strings.

Regression: `CARGO_TARGET_DIR="$PWD/target" cargo test --manifest-path vendor/gpui-kit-material/Cargo.toml --test application_font` from the app root. The test checks every type role and restoring the upstream default. Actual input/control fonts also require the app visual check.

Remove this patch when upstream provides an equivalent font override hook and the application is migrated to it. Do not edit the global Cargo cache.
