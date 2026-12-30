//! 编译后改名的完整原版及三种外部结构，在同一宿主验收几何、操作和持久化。
use super::*;
use aether_core::{Location, skin_plugins::SkinPackage};

fn choose(entity: &Entity<Explorer>, id: &str, cx: &mut AsyncApp) {
    entity.update(cx, |this, cx| this.change_skins(|r| r.select(id), cx));
}
fn geometry(handle: AnyWindowHandle) -> Vec<Option<Bounds<Pixels>>> {
    [
        "original-titlebar",
        "window-drag-handle",
        "tabs-strip-region",
        "tree-sidebar",
        "vertical-tabs",
        "original-workspace",
        "file-toolbar",
        "tree-files",
        "tree-preview",
        "tree-status",
        "address-bar",
    ]
    .into_iter()
    .map(|id| settings_controls::bounds(handle, id).ok())
    .collect()
}
pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bytes = std::fs::read(external.join("original.json"))?;
    let copy = SkinPackage::parse(&bytes)?;
    ensure!(
        copy.contributes.skin == default_package().contributes.skin
            && copy.id != default_package().id
    );
    let before = entity.read_with(cx, |this, _| {
        (
            this.tab().id,
            this.local_directory().unwrap(),
            this.tab().pane().selection.selected.clone(),
            this.settings.bool("verticalTabs"),
            this.show_preview,
            SkinRegistry::from_settings(&this.settings).follow_theme,
        )
    });
    entity.update(cx, |this, cx| {
        this.install_skin_bytes(&bytes, None, cx);
        this.notice = Default::default();
        this.show_preview = true;
        this.set_view(ViewMode::List, cx);
    });
    for (width, height, vertical, mode, shot) in [
        (1280., 800., false, "light", "wide"),
        (1280., 800., true, "dark", "dark"),
        (1000., 700., false, "light", "compact"),
        (1000., 700., true, "dark", "compact-dark"),
    ] {
        choose(entity, &default_package().id, cx);
        entity.update(cx, |this, cx| {
            this.set_setting("verticalTabs", vertical.into(), cx);
            this.set_setting("mode", mode.into(), cx);
        });
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 24).await?;
        let original = geometry(handle);
        ensure!(original[0].is_some() && original[7].is_some());
        capture(handle, &format!("original-json-{shot}"), cx).await?;
        choose(entity, &copy.id, cx);
        polish::frames(handle, cx, 24).await?;
        ensure!(
            geometry(handle) == original,
            "External original geometry differs at {width} × {height}, {mode}, vertical={vertical}: {:?} != {:?}",
            geometry(handle),
            original
        );
        ensure!(entity.read_with(cx, |this, _| this.tab().id == before.0
            && this.local_directory().as_ref() == Some(&before.1)
            && this.tab().pane().selection.selected == before.2));
        capture(handle, &format!("original-copy-{shot}"), cx).await?;
    }
    completed.push("original-random-copy-equal-geometry-wide-compact-light-dark-and-tabs");
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    entity.update(cx, |this, cx| {
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("verticalTabs", false.into(), cx);
    });
    polish::frames(handle, cx, 16).await?;
    let count = entity.read_with(cx, |this, _| this.tabs.len());
    click(handle, "new-tab", cx)?;
    polish::frames(handle, cx, 12).await?;
    let added = entity.read_with(cx, |this, _| this.tab().id);
    ensure!(entity.read_with(cx, |this, _| this.tabs.len() == count + 1));
    click(handle, ("close-tab", added), cx)?;
    polish::frames(handle, cx, 12).await?;
    key(handle, "cmd-f", cx)?;
    text(handle, "alpha", cx)?;
    wait(handle, entity, cx, "copy native search", |this| {
        this.tab().pane().projected.indices.len() == 1
    })
    .await?;
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "copy search clear", |this| {
        this.tab().browser().query.is_empty() && this.tab().pane().projected.indices.len() > 1
    })
    .await?;
    let pane = entity.read_with(cx, |this, _| this.tab().pane().id);
    let folder_key = Location::Local(before.1.join("destination")).stable_key();
    let target =
        settings_controls::bounds(handle, format!("template-list-{pane}-{folder_key}-name"))?
            .center();
    pointer(handle, target, Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "copy directory activation", |this| {
        this.local_directory().as_ref() == Some(&before.1.join("destination"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-[", cx)?;
    wait(handle, entity, cx, "copy native back", |this| {
        this.local_directory().as_ref() == Some(&before.1)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    if entity.read_with(cx, |this, _| {
        this.tab().pane().selection.selected != before.2
    }) {
        click(
            handle,
            list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?,
            cx,
        )?;
    }
    click(handle, "settings", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| this.page == Page::Settings));
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 10).await?;
    completed.push("original-copy-native-tabs-search-history-settings-and-selection");

    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.follow_theme = false;
                Ok(())
            },
            cx,
        );
    });
    for (name, rail) in [
        ("arc", "arc-rail"),
        ("finder", "finder-rail"),
        ("explorer", "explorer-rail"),
    ] {
        let path = external.join(format!("{name}.json"));
        let bytes = std::fs::read(&path)?;
        let package = SkinPackage::parse(&bytes)?;
        entity.update(cx, |this, cx| {
            this.install_skin_bytes(&bytes, None, cx);
            this.notice = Default::default();
            this.show_preview = false;
            this.start_skin_trial(path, cx);
            this.set_view(
                if name == "arc" {
                    ViewMode::Grid
                } else {
                    ViewMode::List
                },
                cx,
            );
        });
        wait(handle, entity, cx, "external structural style", |this| {
            this.appearance.skin.as_ref() == &package.contributes.skin
        })
        .await?;
        polish::frames(handle, cx, 20).await?;
        ensure!(
            entity.read_with(cx, |this, _| this.vertical_tabs()) == (name == "arc"),
            "Structural skin {name} kept the user's unrelated tab direction"
        );
        ensure!(
            settings_controls::bounds(
                handle,
                ("tab", entity.read_with(cx, |this, _| this.active_tab))
            )
            .is_ok(),
            "Structural skin {name} did not render its active tab"
        );
        ensure!(
            settings_controls::bounds(handle, rail)?.right()
                <= settings_controls::bounds(handle, "tree-files")?.left()
        );
        ensure!(settings_controls::bounds(handle, "tree-files")?.size.width > px(500.));
        capture(handle, &format!("style-{name}-wide"), cx).await?;
        if name == "arc" {
            click(handle, "canvas-open-tools", cx)?;
            polish::frames(handle, cx, 10).await?;
            click(handle, "tree-List", cx)?;
            click(handle, "canvas-arc-close-tools", cx)?;
        }
        entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
        polish::frames(handle, cx, 20).await?;
        capture(handle, &format!("style-{name}-dark"), cx).await?;
        handle.update(cx, |_, window, _| window.resize(size(px(1000.), px(700.))))?;
        polish::frames(handle, cx, 18).await?;
        ensure!(settings_controls::bounds(handle, "tree-files")?.size.width > px(340.));
        capture(handle, &format!("style-{name}-compact"), cx).await?;
        click(handle, "settings", cx)?;
        polish::frames(handle, cx, 8).await?;
        click(handle, "settings-back-to-files", cx)?;
        polish::frames(handle, cx, 8).await?;
        click(handle, "skin-trial-cancel", cx)?;
        handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
        entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
        polish::frames(handle, cx, 12).await?;
    }
    choose(entity, &default_package().id, cx);
    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.follow_theme = before.5;
                Ok(())
            },
            cx,
        );
        this.set_setting("verticalTabs", before.3.into(), cx);
        this.show_preview = before.4;
        this.set_view(ViewMode::List, cx);
    });
    polish::frames(handle, cx, 12).await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().id == before.0
        && this.local_directory().as_ref() == Some(&before.1)
        && this.tab().pane().selection.selected == before.2));
    completed.push("three-external-structures-one-binary-native-wide-dark-and-compact");
    Ok(())
}

pub(super) fn persisted(
    entity: &Entity<Explorer>,
    external: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    for name in ["original", "arc", "finder", "explorer"] {
        let package = SkinPackage::parse(&std::fs::read(external.join(format!("{name}.json")))?)?;
        ensure!(
            entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|item| item.enabled && item.package == package)),
            "Missing persisted {name}"
        );
    }
    Ok(())
}
