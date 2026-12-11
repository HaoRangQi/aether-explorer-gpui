use super::*;
use aether_core::{CollectionId, Location};

fn tabs() -> Vec<Tab> {
    (0..4)
        .map(|_| Tab::new(Location::Collection(CollectionId::Favorites)))
        .collect()
}

#[test]
fn group_names_and_identity_are_validated_without_conflating_equal_names() {
    assert!(TabGroup::new("  ", GroupColor::Blue).is_none());
    assert!(TabGroup::new("bad\nname", GroupColor::Blue).is_none());
    assert!(TabGroup::new(&"x".repeat(81), GroupColor::Blue).is_none());
    let first = TabGroup::new("  Work  ", GroupColor::Blue).unwrap();
    let second = TabGroup::new("Work", GroupColor::Green).unwrap();
    assert_eq!(first.borrow().name, "Work");
    assert_ne!(first.borrow().id, second.borrow().id);
}

#[test]
fn assigning_and_dissolving_groups_preserves_every_tab_and_active_identity() {
    let mut tabs = tabs();
    let original = tabs.iter().map(|tab| tab.id).collect::<Vec<_>>();
    let group = TabGroup::new("Work", GroupColor::Blue).unwrap();
    let mut active = 2;
    assert!(assign(
        &mut tabs,
        &mut active,
        &[original[0], original[2]],
        Some(group.clone())
    ));
    assert_eq!(
        tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(),
        [original[0], original[2], original[1], original[3]]
    );
    assert_eq!(tabs[active].id, original[2]);
    let before = tabs.iter().map(|tab| tab.id).collect::<Vec<_>>();
    assert!(!assign(
        &mut tabs,
        &mut active,
        &[original[0], u64::MAX],
        None
    ));
    assert!(!assign(
        &mut tabs,
        &mut active,
        &[original[0], original[0]],
        None
    ));
    assert_eq!(tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(), before);
    dissolve(&mut tabs, group.borrow().id);
    assert!(tabs.iter().all(|tab| tab.group.is_none()));
    assert_eq!(tabs[active].id, original[2]);
}

#[test]
fn collapsed_rows_keep_original_insertion_boundaries_and_group_counts() {
    let mut tabs = tabs();
    let ids = tabs.iter().map(|tab| tab.id).collect::<Vec<_>>();
    let group = TabGroup::new("Work", GroupColor::Blue).unwrap();
    let id = group.borrow().id;
    let mut active = 0;
    assign(&mut tabs, &mut active, &[ids[1], ids[2]], Some(group));
    assert_eq!(
        rows(&tabs, &HashSet::from([id])),
        [
            TabRow::Tab(0),
            TabRow::Group {
                id,
                start: 1,
                end: 3,
                count: 2
            },
            TabRow::Tab(3),
        ]
    );
    assert_eq!(rows(&tabs, &HashSet::new()).len(), 5);
    assert_eq!(groups(&tabs).len(), 1);
}

#[test]
fn group_metadata_follows_partial_window_transfers_and_closed_tab_restore() {
    let mut tabs = tabs();
    let group = TabGroup::new("Work", GroupColor::Purple).unwrap();
    let id = tabs[1].id;
    tabs[1].group = Some(group.clone());
    let record = crate::state::closed_tabs::ClosedTab::capture(0, &tabs[1]);
    let restored = record.restore();
    assert_ne!(restored.id, id);
    assert!(Rc::ptr_eq(restored.group.as_ref().unwrap(), &group));
    let mut active = 0;
    let batch = crate::state::tab_transfer::take(&mut tabs, &mut active, &[id]).unwrap();
    let mut destination = Vec::new();
    crate::state::tab_transfer::insert(&mut destination, &mut active, batch, 0);
    assert!(Rc::ptr_eq(
        destination[active].group.as_ref().unwrap(),
        &group
    ));
    group.borrow_mut().name = "Shared name".into();
    assert_eq!(restored.group.unwrap().borrow().name, "Shared name");
}

#[test]
fn whole_group_reorder_keeps_member_order_and_active_identity() {
    let mut tabs = tabs();
    let ids: Vec<_> = tabs.iter().map(|tab| tab.id).collect();
    let group = TabGroup::new("Work", GroupColor::Blue).unwrap();
    let mut active = 1;
    assign(&mut tabs, &mut active, &[ids[1], ids[2]], Some(group));
    assert!(crate::state::tab_transfer::reorder_batch(
        &mut tabs,
        &mut active,
        &[ids[1], ids[2]],
        4
    ));
    assert_eq!(
        tabs.iter().map(|tab| tab.id).collect::<Vec<_>>(),
        [ids[0], ids[3], ids[1], ids[2]]
    );
    assert_eq!(tabs[active].id, ids[1]);
    assert!(!crate::state::tab_transfer::reorder_batch(
        &mut tabs,
        &mut active,
        &[u64::MAX],
        0
    ));
    assert_eq!(tabs[active].id, ids[1]);
}
