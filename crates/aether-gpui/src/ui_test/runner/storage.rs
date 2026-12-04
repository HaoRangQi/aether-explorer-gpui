use super::*;
use gpui_kit::test::TestQueryExt as _;

fn visible_volumes(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Vec<String>> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("storage scenario requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let mut rows = tree["nodes"]
        .as_object()
        .context("AX tree has no nodes")?
        .values()
        .filter(|node| {
            node["element_id"]
                .as_str()
                .is_some_and(|id| id.starts_with("NamedInteger(\"storage-volume\","))
        })
        .filter_map(|node| {
            Some((
                node["element_id"].as_str()?.to_owned(),
                node["aria"]["label"].as_str()?.to_owned(),
            ))
        })
        .collect::<Vec<_>>();
    rows.sort();
    Ok(rows.into_iter().map(|(_, label)| label).collect())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    zoom::scroll(
        handle,
        point(px(120.), px(450.)),
        ScrollDelta::Pixels(point(px(0.), px(-600.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "volumes", cx)?;
    wait(handle, entity, cx, "external volume refresh", |this| {
        !this.storage_loading
    })
    .await?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page
            == Page::ExternalVolumes)?,
        "External volumes did not open a device page: {:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.page,
            this.local_directory()
        ))?
    );
    let live = inspect(handle, entity, cx, |this, _, _| this.volumes.clone())?;
    let expected = live
        .iter()
        .filter(|volume| volume.is_external)
        .map(|volume| volume.name.clone())
        .collect::<Vec<_>>();
    ensure!(
        visible_volumes(handle, cx)? == expected,
        "live external page does not match platform metadata"
    );
    ensure!(
        handle.update(cx, |_, window, _| window
            .find_all_by_role(Role::Button)
            .iter()
            .any(|button| button.path().contains(&ElementId::from("volumes"))
                && button.selected() == Some(true)))?,
        "external sidebar entry is not selected"
    );
    completed.push("external-sidebar-opens-device-page-and-renders-only-platform-external-volumes");

    let mut internal = aether_platform_macos::volumes::storage(Path::new("/"))?;
    internal.name = "Macintosh HD".into();
    let mut recovery = internal.clone();
    recovery.name = "Recovery".into();
    recovery.path = "/Volumes/Recovery".into();
    recovery.is_root = false;
    let mut snapshot = recovery.clone();
    snapshot.name = "com.apple.TimeMachine.localsnapshots".into();
    let hidden = vec![internal, recovery, snapshot];
    let path = root.join("external-device-fixture");
    std::fs::create_dir(&path)?;
    std::fs::write(path.join("external.txt"), b"external device open fixture")?;
    let mut external = aether_platform_macos::volumes::storage(&path)?;
    external.name = "External fixture".into();
    external.path = path.clone();
    external.is_root = false;
    external.is_external = true;
    external.can_eject = false;

    for (mode, width, height) in [("light", 1200., 800.), ("dark", 900., 600.)] {
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!(mode), cx);
            this.volumes = hidden.clone();
        });
        settings_controls::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 15).await?;
        ensure!(
            visible_volumes(handle, cx)?.is_empty(),
            "system volumes leaked into external page"
        );
        let empty = theme_menus::bounds(handle, "external-volumes-empty")?;
        ensure!(
            empty.left() >= px(0.) && empty.right() <= px(width),
            "external empty state clips"
        );
        polish::capture(handle, &format!("external-empty-{mode}"), cx)?;
        entity.update(cx, |this, cx| {
            this.volumes.push(external.clone());
            cx.notify();
        });
        polish::frames(handle, cx, 12).await?;
        polish::capture(handle, &format!("external-device-{mode}"), cx)?;
        let visible = visible_volumes(handle, cx)?;
        ensure!(
            visible == ["External fixture"],
            "non-ejectable external volume inventory: {visible:?}; state={:?}",
            inspect(handle, entity, cx, |this, _, _| this
                .volumes
                .iter()
                .map(|v| (&v.name, v.is_external))
                .map(|(name, external)| (name.clone(), external))
                .collect::<Vec<_>>())?
        );
        let open = theme_menus::bounds(handle, ("open-volume", 3usize))?;
        ensure!(
            open.right() <= px(width) && open.bottom() <= px(height),
            "external Open action clips"
        );
    }
    completed.push(
        "external-empty-and-device-states-exclude-system-recovery-snapshots-in-light-and-dark",
    );
    click(handle, ("open-volume", 3usize), cx)?;
    wait(
        handle,
        entity,
        cx,
        "external volume opens in file browser",
        |this| {
            this.page == Page::Files
                && this.local_directory().as_deref() == Some(path.as_path())
                && this.tab().pane().loading == LoadState::Ready
        },
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .entries
            .iter()
            .any(|entry| entry.display_name == "external.txt"))?,
        "opened device did not load real fixture files"
    );
    completed.push("external-open-navigates-to-the-selected-volume-and-loads-files");

    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "volumes", cx)?;
    wait(
        handle,
        entity,
        cx,
        "external page rereads mounted volumes",
        |this| !this.storage_loading,
    )
    .await?;
    entity.update(cx, |this, cx| {
        this.volumes = hidden;
        cx.notify();
    });
    polish::frames(handle, cx, 5).await?;
    click(handle, "refresh-volumes", cx)?;
    wait(handle, entity, cx, "manual device refresh", |this| {
        !this.storage_loading
    })
    .await?;
    ensure!(
        visible_volumes(handle, cx)? == expected,
        "Refresh did not restore the live filtered inventory"
    );
    click(handle, "storage", cx)?;
    wait(handle, entity, cx, "storage overview refresh", |this| {
        !this.storage_loading
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Storage)?,
        "storage overview changed contract"
    );
    ensure!(
        visible_volumes(handle, cx)?
            .iter()
            .any(|name| name == "Macintosh HD"),
        "storage overview lost the system disk"
    );
    completed
        .push("device-refresh-rereads-platform-inventory-and-storage-overview-retains-system-disk");
    Ok(())
}
