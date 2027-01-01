//! Windows 的默认主修饰键是 Control；用户显式覆盖保持原样。
pub(super) fn defaults(keys: &[&str]) -> Vec<String> {
    keys.iter()
        .map(|key| {
            key.strip_prefix("cmd-")
                .map_or_else(|| (*key).to_owned(), |suffix| format!("ctrl-{suffix}"))
        })
        .collect()
}

#[test]
fn windows_navigation_and_guide_shortcuts_match_the_command_table() {
    for (id, key) in [
        ("focusSearch", "ctrl-f"),
        ("quickJump", "ctrl-k"),
        ("focusPath", "ctrl-l"),
        ("info", "ctrl-i"),
        ("dualPane", "ctrl-4"),
        ("quickLook", "space"),
    ] {
        let command = super::SHORTCUTS.iter().find(|cmd| cmd.id == id).unwrap();
        assert_eq!(defaults(command.defaults), [key], "{id}");
    }
}
