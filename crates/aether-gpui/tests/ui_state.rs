use aether_core::{
    CollectionId, DirectoryEvent, EntryCapabilities, EntryKey, FileEntry, FileKind, Location,
    RequestKey, Timestamp,
};
use aether_gpui::state::{
    Pane, Tab,
    directory_delivery::{self, UI_SLICE_LIMIT},
    projection::{Group, Row, Sort, project_entries},
    selection::Selection,
};
use std::{collections::HashSet, ffi::OsString, path::PathBuf};

fn non_unicode_name(discriminator: u8) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![b'f', discriminator])
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[u16::from(b'f'), 0xd800 | u16::from(discriminator)])
    }
}

fn entry(name: &str, size: Option<u64>, directory: bool) -> FileEntry {
    let path = PathBuf::from("/fixture").join(name);
    FileEntry {
        key: EntryKey(Location::Local(path.clone())),
        path,
        name: name.into(),
        display_name: name.into(),
        kind: if directory {
            FileKind::Directory
        } else {
            FileKind::File
        },
        is_dir: directory,
        is_symlink: false,
        size_bytes: size,
        size_is_approximate: false,
        allocated_bytes: None,
        modified: Some(Timestamp(1_800_000_000_000_000_000)),
        created: None,
        added: None,
        last_opened: None,
        capabilities: EntryCapabilities::default(),
        identity: None,
    }
}

#[test]
fn directory_estimates_show_a_lower_bound_and_participate_in_size_sorting() {
    use aether_gpui::state::projection::format_entry_size;
    let mut folder = entry("folder", Some(4096), true);
    folder.size_is_approximate = true;
    let file = entry("file", Some(7), false);
    assert_eq!(format_entry_size(&folder), "≥ 4.0 KB");
    assert_eq!(format_entry_size(&file), "7 B");
    assert_eq!(
        project_entries(&[folder, file], "", Sort::Size, false, Group::None).indices,
        vec![1, 0]
    );
}

#[test]
fn optional_text_columns_sort_real_values_in_both_directions() {
    use aether_gpui::state::projection::{ProjectionMetadata, project_entries_with_metadata};
    let entries = [
        entry("folder", None, true),
        entry("b/B.TXT", Some(2), false),
        entry("c/a.jpg", Some(1), false),
        entry("a/no-extension", Some(3), false),
    ];
    let metadata = ProjectionMetadata {
        tags: [
            (entries[1].key.0.clone(), vec!["Zulu".into()]),
            (entries[2].key.0.clone(), vec!["Alpha".into()]),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    for (sort, ascending) in [
        (Sort::Extension, vec![0, 3, 2, 1]),
        (Sort::Directory, vec![0, 3, 1, 2]),
        (Sort::Tags, vec![0, 3, 2, 1]),
    ] {
        assert_eq!(
            project_entries_with_metadata(&entries, "", sort, false, Group::None, &metadata)
                .indices,
            ascending
        );
        let descending = std::iter::once(0)
            .chain(ascending[1..].iter().rev().copied())
            .collect::<Vec<_>>();
        assert_eq!(
            project_entries_with_metadata(&entries, "", sort, true, Group::None, &metadata).indices,
            descending
        );
    }
}
#[test]
fn late_directory_response_never_matches_a_new_location() {
    let mut tab = Tab::new(Location::Local("/first".into()));
    let old = tab.panes[0].begin(tab.id);
    let old_token = tab.panes[0].cancel.clone();
    tab.navigate(Location::Local("/second".into()), true);
    let new = tab.panes[0].begin(tab.id);
    assert!(old_token.is_cancelled());
    assert!(!tab.accepts(old));
    assert!(tab.accepts(new));
}

#[test]
fn watcher_refreshes_coalesce_behind_an_in_flight_read() {
    let mut pane = Pane::new(1, Location::Local("/first".into()));
    let request = pane.begin(1);
    let active_read = pane.cancel.clone();

    assert!(pane.defer_watcher_refresh());
    assert!(pane.defer_watcher_refresh());
    assert_eq!(pane.generation, request.generation);
    assert!(!active_read.is_cancelled());

    assert!(pane.finish_directory_read());
    assert!(!pane.finish_directory_read());

    let trailing = pane.begin(1);
    assert_eq!(trailing.generation, request.generation + 1);
    assert!(!pane.finish_directory_read());
}

#[test]
fn starting_a_new_directory_request_discards_old_watcher_refresh_demand() {
    let mut pane = Pane::new(1, Location::Local("/first".into()));
    let old = pane.begin(1);
    let old_read = pane.cancel.clone();
    assert!(pane.defer_watcher_refresh());

    let current = pane.begin(1);
    assert!(old_read.is_cancelled());
    assert!(current.generation > old.generation);
    assert!(!pane.finish_directory_read());
}
#[test]
fn replaced_miller_column_has_a_new_scope_even_with_same_names() {
    let mut tab = Tab::new(Location::Local("/root".into()));
    tab.expand_column(0, Location::Local("/root/a".into()));
    let old = tab.panes[1].begin(tab.id);
    tab.expand_column(0, Location::Local("/root/b".into()));
    let current = tab.panes[1].begin(tab.id);
    assert_ne!(old.pane_id, current.pane_id);
    assert!(!tab.accepts(old));
    assert!(tab.accepts(current));
}
#[test]
fn sort_uses_raw_bytes_and_keeps_unknown_sizes_last_in_both_directions() {
    let entries = vec![
        entry("one-megabyte", Some(1_048_576), false),
        entry("folder", None, true),
        entry("900-bytes", Some(900), false),
    ];
    let projection = project_entries(&entries, "", Sort::Size, false, Group::None);
    assert_eq!(projection.indices, vec![2, 0, 1]);
    assert_eq!(
        project_entries(&entries, "", Sort::Size, true, Group::None).indices,
        vec![0, 2, 1]
    );
}
#[test]
fn filtering_removes_hidden_operation_targets_and_reordering_keeps_identity() {
    let entries = vec![
        entry("a.txt", Some(1), false),
        entry("b.txt", Some(2), false),
        entry("c.txt", Some(3), false),
    ];
    let initial = project_entries(&entries, "", Sort::Name, false, Group::None);
    let mut selection = Selection::default();
    selection.click(initial.keys[1].clone(), &initial.keys, false, false);
    let reverse = project_entries(&entries, "", Sort::Name, true, Group::None);
    selection.retain_visible(&reverse.keys);
    let snapshot = selection.selected.clone();
    assert_eq!(*snapshot, HashSet::from([entries[1].key.clone()]));
    let filtered = project_entries(&entries, "c", Sort::Name, false, Group::None);
    selection.retain_visible(&filtered.keys);
    assert!(selection.selected.is_empty());
    assert!(snapshot.contains(&entries[1].key));
}
#[test]
fn size_groups_handle_unknown_and_binary_thresholds() {
    let entries = vec![
        entry("unknown", None, false),
        entry("small", Some(10_485_759), false),
        entry("medium", Some(10_485_760), false),
        entry("large", Some(104_857_600), false),
        entry("huge", Some(1_073_741_824), false),
    ];
    let projection = project_entries(&entries, "", Sort::Name, false, Group::Size);
    assert_eq!(
        projection
            .rows
            .iter()
            .filter(|r| matches!(r, Row::Header(_)))
            .count(),
        5
    );
}

#[test]
fn projection_exposes_media_presence_for_constant_time_grid_layout() {
    let entries = vec![
        entry("cover.jpg", Some(12), false),
        entry("clip.mp4", Some(24), false),
        entry("song.mp3", Some(36), false),
        entry("notes.txt", Some(48), false),
    ];

    let all = project_entries(&entries, "", Sort::Name, false, Group::None);
    assert!(all.has_media);

    let text_only = project_entries(&entries, "notes", Sort::Name, false, Group::None);
    assert!(!text_only.has_media);

    let audio_only = project_entries(&entries, "song", Sort::Name, false, Group::None);
    assert!(!audio_only.has_media);
}

#[test]
fn directory_delivery_slices_batches_before_terminal_events() {
    let request = RequestKey {
        tab_id: 7,
        pane_id: 9,
        generation: 11,
    };
    let entries = (0..(UI_SLICE_LIMIT * 2 + 1))
        .map(|index| entry(&format!("{index}.txt"), Some(index as u64), false))
        .collect::<Vec<_>>();
    let mut delivered = directory_delivery::split_event(DirectoryEvent::Batch { request, entries });
    delivered.extend(directory_delivery::split_event(DirectoryEvent::Finished {
        request,
        total: UI_SLICE_LIMIT * 2 + 1,
        warnings: Vec::new(),
    }));

    assert_eq!(delivered.len(), 4);
    assert!(delivered[..3].iter().all(|event| matches!(event, DirectoryEvent::Batch { entries, .. } if entries.len() <= UI_SLICE_LIMIT)));
    assert!(matches!(
        delivered.last(),
        Some(DirectoryEvent::Finished { .. })
    ));
    assert_eq!(
        delivered
            .iter()
            .filter_map(|event| match event {
                DirectoryEvent::Batch { entries, .. } => Some(entries.len()),
                _ => None,
            })
            .sum::<usize>(),
        UI_SLICE_LIMIT * 2 + 1
    );

    assert!(
        directory_delivery::split_event(DirectoryEvent::Batch {
            request,
            entries: Vec::new(),
        })
        .is_empty()
    );
    let failed = directory_delivery::split_event(DirectoryEvent::Failed {
        request,
        error: aether_core::AppError::new(aether_core::AppErrorKind::Internal, "scan stopped"),
    });
    assert!(
        matches!(&failed[..], [DirectoryEvent::Failed { request: key, error }]
        if *key == request && error.detail == "scan stopped")
    );
}

#[test]
fn directory_blocks_preserve_indexing_iteration_and_retained_snapshots() {
    use aether_gpui::state::directory_entries::DirectoryEntries;
    use std::sync::Arc;

    for count in [0, 1, 63, 64, 65, 127, 128, 129] {
        let entries = (0..count)
            .map(|i| entry(&format!("item-{i}"), Some(i as u64), false))
            .collect::<Vec<_>>();
        let mut current = Arc::new(DirectoryEntries::from(entries.clone()));
        assert_eq!(current.len(), count);
        assert_eq!(current.is_empty(), count == 0);
        assert!(current.get(count).is_none());
        assert!(current.get(usize::MAX).is_none());
        assert_eq!(
            current.iter().map(|e| &e.key).collect::<Vec<_>>(),
            entries.iter().map(|e| &e.key).collect::<Vec<_>>()
        );
        assert_eq!(
            current.iter().rev().map(|e| &e.key).collect::<Vec<_>>(),
            entries.iter().rev().map(|e| &e.key).collect::<Vec<_>>()
        );
        for (i, expected) in entries.iter().enumerate() {
            assert_eq!(current[i].key, expected.key);
        }

        let mut retained = Vec::new();
        for batch_size in [0, 1, 62, 1, 1, 63, 65] {
            let previous = current.clone();
            let start = current.len();
            Arc::make_mut(&mut current).extend(
                (start..start + batch_size)
                    .map(|i| entry(&format!("item-{i}"), Some(i as u64), false)),
            );
            assert_eq!(previous.len(), start);
            assert_eq!(current.len(), start + batch_size);
            for i in 0..start / 64 * 64 {
                assert!(std::ptr::eq(&previous[i], &current[i]));
            }
            retained.push(previous);
        }
        for snapshot in retained {
            for (i, item) in snapshot.iter().enumerate() {
                assert_eq!(item.display_name, format!("item-{i}"));
                assert_eq!(item.key, current[i].key);
            }
        }
    }
}

#[test]
fn directory_snapshot_projection_matches_slice_for_filters_and_metadata() {
    use aether_gpui::state::{
        categories::{Family, Filter},
        directory_entries::DirectoryEntries,
        projection::{
            ProjectionMetadata, project_directory_entries, project_entries_with_metadata,
        },
    };
    let mut entries = (0..131)
        .map(|i| {
            entry(
                &format!(
                    "{}-{i:03}.{}",
                    ["É", "İ", "REPORT"][i % 3],
                    ["jpg", "txt", "rs"][i % 3]
                ),
                (i % 7 != 0).then_some(i as u64 * 17),
                i % 11 == 0,
            )
        })
        .collect::<Vec<_>>();
    entries[64].name = non_unicode_name(0xff);
    entries[64].path = PathBuf::from("/fixture").join(&entries[64].name);
    entries[64].key = EntryKey(Location::Local(entries[64].path.clone()));
    entries[64].display_name = entries[64].name.to_string_lossy().into_owned();
    let snapshot = DirectoryEntries::from(entries.clone());
    let mut metadata = ProjectionMetadata::default();
    metadata
        .tags
        .insert(entries[1].key.0.clone(), vec!["work".into()]);
    metadata
        .applications
        .insert(entries[2].key.clone(), "Editor".into());

    for (sort, group, query, descending, filter) in [
        (Sort::Name, Group::None, "", false, None),
        (Sort::Name, Group::Name, "İ", true, None),
        (
            Sort::Kind,
            Group::Kind,
            "",
            false,
            Some(Filter::Family(Family::Media)),
        ),
        (Sort::Size, Group::Size, "REPORT", true, None),
        (Sort::Unsorted, Group::Application, "", false, None),
        (Sort::Modified, Group::Tags, "", true, None),
    ] {
        metadata.category_filter = filter;
        let expected =
            project_entries_with_metadata(&entries, query, sort, descending, group, &metadata);
        let actual =
            project_directory_entries(&snapshot, query, sort, descending, group, &metadata);
        assert_eq!(actual.indices, expected.indices);
        assert_eq!(actual.keys, expected.keys);
        assert_eq!(format!("{:?}", actual.rows), format!("{:?}", expected.rows));
        assert_eq!(actual.alternating_rows, expected.alternating_rows);
        assert_eq!(actual.category_counts, expected.category_counts);
        assert_eq!(actual.has_media, expected.has_media);
    }
}

#[test]
fn non_utf8_filename_identity_is_never_reconstructed_from_display() {
    let mut item = entry("name", Some(1), false);
    item.name = non_unicode_name(0xff);
    item.path = PathBuf::from("/fixture").join(&item.name);
    item.key = EntryKey(Location::Local(item.path.clone()));
    item.display_name = item.name.to_string_lossy().into_owned();
    let projection = project_entries(&[item.clone()], "", Sort::Name, false, Group::None);
    assert_eq!(projection.keys[0], item.key);
}
#[test]
fn tabs_hold_independent_queries_and_collection_identity() {
    let mut a = Tab::new(Location::Collection(CollectionId::Favorites));
    let b = Tab::new(Location::Collection(CollectionId::Favorites));
    a.browser_mut().query = "report".into();
    assert_ne!(a.id, b.id);
    assert!(b.browser().query.is_empty());
    assert!(matches!(
        b.pane().location,
        Location::Collection(CollectionId::Favorites)
    ));
}

#[test]
fn name_sort_keeps_unicode_folding_raw_ties_and_existing_digit_order() {
    let entries = vec![
        entry("folder", None, true),
        entry("file2", None, false),
        entry("FILE10", None, false),
        entry("İ.txt", None, false),
        entry("i\u{307}.txt", None, false),
        entry("É.txt", None, false),
        entry("é.txt", None, false),
    ];
    assert_eq!(
        project_entries(&entries, "", Sort::Name, false, Group::None).indices,
        [0, 2, 1, 4, 3, 5, 6]
    );
    assert_eq!(
        project_entries(&entries, "", Sort::Name, true, Group::None).indices,
        [0, 6, 5, 3, 4, 1, 2]
    );
    assert_eq!(
        project_entries(&entries, "İ", Sort::Name, false, Group::None).indices,
        [4, 3]
    );
    assert_eq!(
        project_entries(&entries, "É", Sort::Size, false, Group::None).indices,
        [5, 6]
    );
}

#[test]
fn type_sort_keeps_labels_and_raw_name_ties_in_both_directions() {
    let entries = vec![
        entry("picture.PNG", None, false),
        entry("subfolder", None, true),
        entry("code.rs", None, false),
        entry("readme.md", None, false),
        entry("Photo.jpg", None, false),
    ];
    assert_eq!(
        project_entries(&entries, "", Sort::Kind, false, Group::None).indices,
        [1, 4, 0, 3, 2]
    );
    assert_eq!(
        project_entries(&entries, "", Sort::Kind, true, Group::None).indices,
        [1, 2, 3, 0, 4]
    );
}

#[test]
fn cached_grouping_preserves_raw_non_utf8_identity_and_stable_sort_ties() {
    let mut entries = vec![entry("one", None, false); 3];
    for (i, discriminator) in [0xff, 0xfe, 0xfe].into_iter().enumerate() {
        entries[i].name = non_unicode_name(discriminator);
        entries[i].display_name = "same".into();
        entries[i].path = PathBuf::from(format!("/fixture/{i}")).join(&entries[i].name);
        entries[i].key = EntryKey(Location::Local(entries[i].path.clone()));
    }
    for group in [Group::None, Group::Name, Group::Kind, Group::Modified] {
        let sorted = project_entries(&entries, "", Sort::Name, false, group);
        assert_eq!(sorted.indices, [1, 2, 0]);
        assert_eq!(sorted.keys[0], entries[1].key);
        assert_eq!(sorted.keys[1], entries[2].key);
        let unsorted = project_entries(&entries, "", Sort::Unsorted, false, group);
        assert_eq!(unsorted.indices, [0, 1, 2]);
    }
}

#[test]
fn metadata_sort_orders_files_and_directories_together_and_missing_values_last() {
    let mut entries = vec![
        entry("folder", None, true),
        entry("a", None, false),
        entry("b", None, false),
        entry("c", None, false),
    ];
    for (i, timestamp) in [Some(2), Some(3), None, Some(1)].into_iter().enumerate() {
        let timestamp = timestamp.map(Timestamp);
        entries[i].modified = timestamp;
        entries[i].created = timestamp;
        entries[i].added = timestamp;
        entries[i].last_opened = timestamp;
    }
    for sort in [Sort::Modified, Sort::Created, Sort::Added, Sort::LastOpened] {
        assert_eq!(
            project_entries(&entries, "", sort, false, Group::None).indices,
            [3, 0, 1, 2]
        );
        assert_eq!(
            project_entries(&entries, "", sort, true, Group::None).indices,
            [1, 0, 3, 2]
        );
    }
}
