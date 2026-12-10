use super::{
    Action, GoDesktop, GoDownloads, GoHomeDirectory, MenuItem, NewTab, NewWindow, PermanentDelete,
    ShowQuickJump, ShowSettings, TrashFiles, UnavailablePermanentDelete, dock_menu_items,
    file_menu_items, window_close_allowed,
};

fn action_is<A: Action>(item: &MenuItem) -> bool {
    matches!(item, MenuItem::Action { action, .. } if action.as_any().is::<A>())
}

#[test]
fn file_menu_keeps_permanent_delete_immediately_after_trash() {
    let items = file_menu_items(true);
    let trash = items.iter().position(action_is::<TrashFiles>).unwrap();
    assert!(action_is::<PermanentDelete>(&items[trash + 1]));
}

#[test]
fn file_menu_disables_permanent_delete_when_the_preference_is_off() {
    for enabled in [false, true] {
        let items = file_menu_items(enabled);
        let item = items
            .iter()
            .find(|item| {
                action_is::<PermanentDelete>(item) || action_is::<UnavailablePermanentDelete>(item)
            })
            .unwrap();
        assert!(matches!(item, MenuItem::Action { disabled, .. } if *disabled != enabled));
        assert_eq!(action_is::<PermanentDelete>(item), enabled);
    }
}

#[test]
fn dock_menu_reuses_window_tab_settings_and_quick_jump_actions() {
    let items = dock_menu_items();
    assert!(action_is::<NewWindow>(&items[0]));
    assert!(action_is::<NewTab>(&items[1]));
    assert!(action_is::<ShowSettings>(items.last().unwrap()));
    let MenuItem::Submenu(go) = &items[3] else {
        panic!("Dock menu must have a Go submenu");
    };
    assert_eq!(go.items.len(), 4);
    assert!(action_is::<GoHomeDirectory>(&go.items[0]));
    assert!(action_is::<GoDesktop>(&go.items[1]));
    assert!(action_is::<GoDownloads>(&go.items[2]));
    assert!(action_is::<ShowQuickJump>(&go.items[3]));
}

#[test]
fn every_window_close_risk_requires_confirmation() {
    assert!(window_close_allowed(true, false, false, false, false));
    assert!(!window_close_allowed(true, true, false, false, false));
    assert!(!window_close_allowed(true, false, true, false, false));
    assert!(!window_close_allowed(true, false, false, true, false));
    assert!(!window_close_allowed(true, false, false, false, true));
}

#[test]
fn empty_transferred_windows_keep_the_existing_close_contract() {
    assert!(window_close_allowed(false, true, true, true, true));
}
