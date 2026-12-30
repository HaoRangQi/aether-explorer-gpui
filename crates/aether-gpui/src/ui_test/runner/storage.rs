use super::*;
use gpui_kit::test::TestQueryExt as _;

pub(super) mod image;

fn visible_volumes(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Vec<String>> {
    draw(handle, cx)?;
    // 发布构建的 AX 树不提供调试 element_id，按有名称的区域和子组读取实际顺序。
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("storage scenario requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let nodes = tree["nodes"].as_object().context("AX tree has no nodes")?;
    let titles = [crate::i18n::tr("外置磁盘"), crate::i18n::tr("存储空间")];
    let page = nodes
        .values()
        .find(|node| {
            node["aria"]["role"] == "Region" && titles.iter().any(|t| node["aria"]["label"] == *t)
        })
        .context("missing storage region")?;
    let mut volumes = Vec::new();
    for id in page["children"]
        .as_array()
        .context("empty storage region")?
    {
        let row = &nodes[id.as_str().context("invalid child ID")?];
        if row["aria"]["role"] == "Group" {
            volumes.push(
                row["aria"]["label"]
                    .as_str()
                    .context("unnamed volume")?
                    .to_owned(),
            );
        }
    }
    Ok(volumes)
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

    let old = entity.update(cx, |this, cx| -> Result<_> {
        let old = this.storage_generation;
        this.refresh_storage(cx);
        this.receive_storage(old, Ok(Vec::new()));
        ensure!(
            this.storage_loading && this.volumes.iter().any(|v| v.is_root),
            "stale mount inventory cleared the pending refresh or the previous list"
        );
        Ok(old)
    })?;
    wait(handle, entity, cx, "newest inventory", |this| {
        !this.storage_loading
    })
    .await?;
    entity.update(cx, |this, _| {
        this.receive_storage(old, Err("late mount query".into()));
        this.receive_storage(old, Ok(Vec::new()));
    });
    ensure!(
        entity.read_with(cx, |this, _| this.volumes.iter().any(|v| v.is_root)
            && this.error.as_deref() != Some("late mount query"))
    );
    completed.push("late-mount-snapshot-and-error-cannot-replace-current-inventory");

    let mut internal = aether_platform::volumes::storage(Path::new("/"))?;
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
    let mut external = aether_platform::volumes::storage(&path)?;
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
        handle.update(cx, |_, window, _| -> Result<()> {
            let buttons = window.find_all_by_role(Role::Button);
            for (id, label) in [
                (ElementId::from("refresh-volumes"), crate::i18n::tr("刷新")),
                (
                    ElementId::from(("open-volume", 3usize)),
                    format!("{} External fixture", crate::i18n::tr("打开")),
                ),
            ] {
                ensure!(
                    buttons
                        .iter()
                        .any(|b| b.path().contains(&id) && b.label() == Some(label.as_str())),
                    "missing device action label: {label}"
                );
            }
            Ok(())
        })??;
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
