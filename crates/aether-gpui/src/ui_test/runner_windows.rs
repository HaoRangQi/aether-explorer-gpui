//! Windows explicitly refuses the existing interactive smoke runner.
//! Its scenarios currently depend on macOS-native input, menu, dialog, and share contracts.
use aether_platform::AppPaths;
use gpui_kit::{AnyWindowHandle, App, Entity};
use std::path::PathBuf;

const UNSUPPORTED: &str =
    "The interactive UI smoke runner is not implemented for Windows; no UI test was run.";

pub fn fixture(_: &AppPaths) -> anyhow::Result<PathBuf> {
    anyhow::bail!("{}", UNSUPPORTED)
}

pub fn install(_: AnyWindowHandle, _: Entity<crate::app::Explorer>, _: PathBuf, _: &mut App) {
    // `fixture` rejects --ui-smoke before window creation. Keep this impossible
    // path loud in case startup flow changes, rather than silently passing.
    panic!("{UNSUPPORTED}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn requesting_fixture_fails_instead_of_claiming_a_windows_smoke_pass() {
        let paths = AppPaths::from_home(Path::new(r"C:\fixture-user"));
        let error = fixture(&paths).expect_err("Windows smoke must be explicit unsupported");
        assert!(error.to_string().contains("not implemented for Windows"));
        assert!(error.to_string().contains("no UI test was run"));
    }
}
