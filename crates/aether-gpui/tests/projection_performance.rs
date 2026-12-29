//! Deterministic allocation budgets, plus an opt-in in-memory projection benchmark.
use aether_core::{EntryCapabilities, EntryKey, FileEntry, FileKind, Location, Timestamp};
use aether_gpui::state::projection::{Group, Sort, project_entries};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
    path::PathBuf,
    time::Instant,
};

struct CountedAllocator;

thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

fn count_allocation() {
    let _ = ALLOCATIONS.try_with(|count| {
        if let Some(value) = count.get() {
            count.set(Some(value + 1));
        }
    });
}

// SAFETY: allocation and deallocation are delegated unchanged to System; the
// thread-local counter allocates no memory and never changes returned pointers.
unsafe impl GlobalAlloc for CountedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_allocation();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count_allocation();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count_allocation();
        unsafe { System.realloc(ptr, layout, size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountedAllocator = CountedAllocator;

fn counted<R>(work: impl FnOnce() -> R) -> (R, usize) {
    ALLOCATIONS.with(|count| count.set(Some(0)));
    let result = work();
    let allocations = ALLOCATIONS.with(|count| count.replace(None).unwrap());
    (result, allocations)
}

#[test]
fn appending_to_a_shared_directory_has_a_bounded_entry_copy_budget() {
    use aether_gpui::state::{Pane, directory_delivery::UI_SLICE_LIMIT};
    use std::sync::Arc;

    for count in [4096, 100_003, 100_031] {
        let mut pane = Pane::new(1, Location::Local("/synthetic-projection".into()));
        pane.entries = Arc::new(fixture(count).into());
        let snapshot = pane.entries.clone();
        let batch = fixture(UI_SLICE_LIMIT);
        let (_, allocations) = counted(|| Arc::make_mut(&mut pane.entries).extend(batch));
        println!("SHARED_APPEND entries={count} allocations={allocations}");

        assert_eq!(snapshot.len(), count);
        assert_eq!(pane.entries.len(), count + UI_SLICE_LIMIT);
        assert!(!Arc::ptr_eq(&snapshot, &pane.entries));
        assert!(
            allocations <= UI_SLICE_LIMIT * 8 + 16,
            "{count} existing entries caused {allocations} append allocations"
        );
        assert!(std::ptr::eq(&snapshot[0], &pane.entries[0]));
    }
}

#[test]
fn committing_an_empty_selection_needs_no_directory_sized_index() {
    let keys: Vec<_> = (0..4096_u32).collect();
    let mut selection = aether_gpui::state::selection::Selection::default();
    let (_, empty) = counted(|| selection.retain_visible(&[]));
    let (_, large) = counted(|| selection.retain_visible(&keys));
    assert_eq!(empty, large);
    selection.focused = Some(4097);
    selection.anchor = Some(42);
    selection.retain_visible(&keys);
    assert_eq!((selection.focused, selection.anchor), (None, Some(42)));
}

fn fixture(count: usize) -> Vec<FileEntry> {
    let mut state = 0x1234_5678_u64;
    let mut entries: Vec<_> = (0..count)
        .map(|i| {
            let name = format!(
                "{}-{i:06}.{}",
                ["REPORT", "照片", "İstanbul", "readme", "Résumé", "Σχέδιο"][i % 6],
                ["txt", "jpg", "PDF", "rs", "zip"][i % 5]
            );
            let path = PathBuf::from("/synthetic-projection").join(&name);
            let is_dir = i % 13 == 0;
            FileEntry {
                key: EntryKey(Location::Local(path.clone())),
                path,
                name: name.clone().into(),
                display_name: name,
                kind: if is_dir {
                    FileKind::Directory
                } else {
                    FileKind::File
                },
                is_dir,
                is_symlink: false,
                size_bytes: (i % 7 != 0).then_some((i as u64 * 7919) % 2_000_000_000),
                size_is_approximate: false,
                allocated_bytes: None,
                modified: Some(Timestamp(
                    (1_700_000_000 + (i % 37) as i128 * 86_400) * 1_000_000_000,
                )),
                created: None,
                added: None,
                last_opened: None,
                capabilities: EntryCapabilities::default(),
                identity: None,
            }
        })
        .collect();
    for i in (1..count).rev() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        entries.swap(i, state as usize % (i + 1));
    }
    entries
}

#[test]
fn file_view_keeps_every_entry_once_without_allocating_a_label_per_row() {
    use aether_gpui::state::projection::{ProjectionMetadata, Row, project_entries_with_metadata};
    use aether_plugin_protocol::{PluginManifest, file_view::FileView};
    let entries = fixture(100_000);
    let manifest = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-batch-rename/aether-plugin.json"
    ))
    .unwrap();
    let doc = serde_json::json!({"schemaVersion":1, "title":"Content", "groups":[
        {"prefix":"照片-","label":"Photos"}, {"prefix":"REPORT-","label":"Reports"}], "remainder":"Others"});
    let view = FileView::parse(&serde_json::to_vec(&doc).unwrap(), &manifest).unwrap();
    let metadata = ProjectionMetadata {
        file_view: Some(view.into()),
        ..Default::default()
    };
    let (plain, baseline) =
        counted(|| project_entries(&entries, "", Sort::Name, false, Group::None));
    let (grouped, allocations) = counted(|| {
        project_entries_with_metadata(&entries, "", Sort::Name, false, Group::None, &metadata)
    });
    let headers: Vec<_> = grouped
        .rows
        .iter()
        .filter_map(|row| match row {
            Row::Header(title) => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(headers, ["Photos", "Reports", "Others"]);
    let mut expected = plain.indices;
    expected.sort_by_key(|&i| match entries[i].display_name.split('-').next() {
        Some("照片") => 0,
        Some("REPORT") => 1,
        _ => 2,
    });
    assert_eq!(grouped.indices, expected);
    assert!(
        grouped
            .indices
            .iter()
            .zip(&grouped.keys)
            .all(|(&i, key)| entries[i].key == *key)
    );
    println!(
        "FILE_VIEW entries={} baseline={baseline} grouped={allocations}",
        entries.len()
    );
    assert!(
        allocations <= baseline + 32,
        "Unexpected per-entry allocations"
    );
}

#[test]
fn ten_thousand_snapshot_items_sort_without_allocating_per_entry() {
    use aether_core::SnapshotItem;
    use aether_plugin_protocol::{
        PluginManifest,
        directory::DirectorySource,
        ipc::{TableColumn, TableRow, TableUpdate},
    };
    let manifest = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-archive-preview/aether-plugin.json"
    ))
    .unwrap();
    let schema = DirectorySource::parse(
        include_bytes!("../../../examples/plugin-archive-preview/assets/aether-directory.json"),
        &manifest,
    )
    .unwrap();
    let table = TableUpdate {
        title: "Archive".into(),
        offset: 0,
        complete: true,
        columns: ["name", "kind", "uncompressed-bytes", "compressed-bytes"]
            .into_iter()
            .map(|id| TableColumn {
                id: id.into(),
                title: id.into(),
            })
            .collect(),
        rows: (0..10_000)
            .map(|i| TableRow {
                id: i.to_string(),
                cells: vec![
                    format!("条目-{i}.txt"),
                    "文件".into(),
                    (20_000 - i).to_string(),
                    (i * 7919 % 10_000).to_string(),
                ],
            })
            .collect(),
    };
    let archive = SnapshotItem::build("bulk.zip", &schema, &table).unwrap();
    let entries = archive
        .children()
        .map(|item| item.file_entry())
        .collect::<Vec<_>>();
    let (sorted, allocations) =
        counted(|| project_entries(&entries, "", Sort::Size, false, Group::None));
    assert_eq!(sorted.indices.len(), 10_000);
    assert_eq!(sorted.indices[0], 9999);
    println!("SNAPSHOT entries=10000 sort=Size allocations={allocations}");
    assert!(
        allocations < 100,
        "{allocations} allocations sorting 10,000 items"
    );
    for descending in [false, true] {
        let (packed, allocations) =
            counted(|| project_entries(&entries, "", Sort::Packed, descending, Group::None));
        for (i, &index) in packed.indices.iter().enumerate() {
            let expected = if descending { 9999 - i } else { i };
            assert_eq!(
                archive.for_row(index).unwrap().packed_size(),
                Some(expected as u64)
            );
            assert_eq!(packed.keys[i], entries[index].key);
        }
        println!(
            "SNAPSHOT entries=10000 sort=Packed descending={descending} allocations={allocations}"
        );
        assert!(allocations < 100);
    }
}

#[test]
fn derived_sort_keys_have_a_linear_allocation_budget() {
    let entries = fixture(4096);
    let mut exceeded = Vec::new();
    for (sort, group) in [
        (Sort::Name, Group::None),
        (Sort::Kind, Group::None),
        (Sort::Name, Group::Modified),
    ] {
        let (projection, allocations) =
            counted(|| project_entries(&entries, "", sort, false, group));
        assert_eq!(projection.indices.len(), entries.len());
        if allocations > entries.len() * 20 + 256 {
            exceeded.push(format!("{sort:?}/{group:?}: {allocations} allocations"));
        }
    }
    assert!(exceeded.is_empty(), "{}", exceeded.join("; "));
}

#[test]
#[ignore = "opt-in synthetic microbenchmark; no filesystem or rendered-frame timing"]
fn benchmark_projection() {
    for count in [1_000, 10_000, 100_000] {
        let entries = fixture(count);
        for (sort, group, query) in [
            (Sort::Name, Group::None, ""),
            (Sort::Kind, Group::None, ""),
            (Sort::Name, Group::Modified, ""),
            (Sort::Unsorted, Group::None, ""),
            (Sort::Size, Group::None, "report"),
        ] {
            black_box(project_entries(&entries, query, sort, false, group));
            let mut times_ms = Vec::new();
            let mut allocations = Vec::new();
            for _ in 0..5 {
                let start = Instant::now();
                let (projection, n) =
                    counted(|| black_box(project_entries(&entries, query, sort, false, group)));
                times_ms.push(start.elapsed().as_secs_f64() * 1000.0);
                allocations.push(n);
                assert!(projection.indices.len() <= count);
                drop(projection);
            }
            let mut ordered = times_ms.clone();
            ordered.sort_by(f64::total_cmp);
            println!(
                "PROJECTION_BENCH {}",
                serde_json::json!({
                    "entries": count,
                    "sort": format!("{sort:?}"),
                    "group": format!("{group:?}"),
                    "query": query,
                    "median_ms": ordered[2],
                    "samples_ms": times_ms,
                    "allocations": allocations,
                })
            );
        }
    }
}
