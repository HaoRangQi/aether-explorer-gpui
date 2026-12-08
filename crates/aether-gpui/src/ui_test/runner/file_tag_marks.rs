use super::*;
use crate::state::tags::TAG_COLORS;
use aether_core::Location;

async fn refreshed(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "tag projection", |this| {
        !this.tags_updating()
            && !this.sidebar.projection_pending_for_test()
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .retain(|(window, _), _| *window != handle.window_id())
    });
    entity.update(cx, |_, cx| cx.notify());
    polish::frames(handle, cx, 8).await
}

fn marks(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    expected: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    let location = Location::Local(path.into());
    let context = inspect(handle, entity, cx, |this, _, _| {
        if this.page == Page::Home {
            "home".into()
        } else {
            format!(
                "{}-{}",
                if this.tab().mode() == ViewMode::Grid {
                    "grid"
                } else {
                    "list"
                },
                this.tab().pane().id
            )
        }
    })?;
    let prefix = format!("file-tags:{context}:{}", location.stable_key());
    for tag in TAG_COLORS {
        let bounds = theme_menus::bounds(handle, format!("{prefix}:{}", tag.id));
        if expected.contains(&tag.id) {
            let bounds = bounds?;
            theme_menus::paint_matches(
                handle,
                bounds.center(),
                rgb(tag.rgb),
                "file tag color",
                cx,
            )?;
            if context != "home" {
                let row = inspect(handle, entity, cx, |this, _, _| {
                    this.pointer
                        .rows
                        .borrow()
                        .get(&(
                            this.tab().pane().id,
                            aether_core::EntryKey(location.clone()),
                        ))
                        .copied()
                })?
                .context("tagged file row")?;
                ensure!(
                    row.contains(&bounds.origin) && row.contains(&bounds.bottom_right()),
                    "tag dot escaped file bounds: {row:?} / {bounds:?}"
                );
                if context.starts_with("grid-") {
                    let item = context.strip_prefix("grid-").unwrap();
                    let caption = theme_menus::bounds(
                        handle,
                        format!("grid-caption-{item}-{}", location.stable_key()),
                    )?;
                    ensure!(
                        bounds.bottom() <= caption.top(),
                        "tag marker overlaps filename caption"
                    );
                }
            }
        } else {
            ensure!(
                bounds.is_err(),
                "unexpected {} dot on {}",
                tag.id,
                path.display()
            );
        }
    }
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let alpha = root.join("alpha.txt");
    let beta = root.join("beta.txt");
    let custom = root.join("apricot.txt");
    let photo = root.join("tagged-image.png");
    std::fs::write(
        &photo,
        include_bytes!("../fixtures/grid-blue-landscape.png"),
    )?;
    store.assign_tags(
        &Location::Local(beta.clone()),
        &TAG_COLORS
            .iter()
            .map(|tag| tag.id.into())
            .collect::<Vec<_>>(),
    )?;
    store.assign_tags(&Location::Local(custom.clone()), &["project-review".into()])?;
    store.assign_tags(
        &Location::Local(photo.clone()),
        &["tag-purple".into(), "tag-yellow".into()],
    )?;
    entity.update(cx, |this, cx| {
        this.refresh_sidebar_tags(cx);
        this.load_active(cx);
        this.set_setting("mode", "light".into(), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    refreshed(handle, entity, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    for tag in ["tag-red", "tag-blue"] {
        entity.update(cx, |this, cx| this.toggle_selected_tag(tag, cx));
        refreshed(handle, entity, cx).await?;
    }
    theme_menus::move_pointer(handle, point(px(4.), px(4.)), cx).await?;
    marks(handle, entity, &alpha, &["tag-red", "tag-blue"], cx)?;
    marks(handle, entity, &custom, &[], cx)?;
    polish::capture(handle, "tag-marks-list-light", cx)?;
    completed
        .push("production-tag-additions-paint-exact-red-and-blue-without-coloring-custom-tags");

    let all = TAG_COLORS.iter().map(|tag| tag.id).collect::<Vec<_>>();
    for (shortcut, name) in [("cmd-2", "grid"), ("cmd-3", "columns")] {
        key(handle, shortcut, cx)?;
        refreshed(handle, entity, cx).await?;
        marks(handle, entity, &alpha, &["tag-red", "tag-blue"], cx)?;
        marks(handle, entity, &beta, &all, cx)?;
        marks(handle, entity, &photo, &["tag-yellow", "tag-purple"], cx)?;
        polish::capture(handle, &format!("tag-marks-{name}-light"), cx)?;
    }
    completed.push("grid-media-and-miller-show-all-assigned-colors-inside-each-file");

    key(handle, "cmd-2", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("mode", "dark".into(), cx);
        this.set_setting("gridZoom", json!(50), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(650.))))?;
    refreshed(handle, entity, cx).await?;
    marks(handle, entity, &beta, &all, cx)?;
    marks(handle, entity, &photo, &["tag-yellow", "tag-purple"], cx)?;
    polish::capture(handle, "tag-marks-grid-dark-50", cx)?;
    completed.push("seven-color-markers-fit-the-smallest-grid-in-dark-mode");

    key(handle, "cmd-1", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    entity.update(cx, |this, cx| this.toggle_selected_tag("tag-red", cx));
    refreshed(handle, entity, cx).await?;
    marks(handle, entity, &alpha, &["tag-blue"], cx)?;
    entity.update(cx, |this, cx| this.toggle_selected_tag("tag-blue", cx));
    refreshed(handle, entity, cx).await?;
    marks(handle, entity, &alpha, &[], cx)?;
    ensure!(store.tags_for(&Location::Local(alpha.clone()))?.is_empty());
    completed.push("removing-one-and-then-last-tag-removes-only-the-corresponding-markers");

    store.record_recent(&Location::Local(beta.clone()))?;
    click(handle, "sidebar-home", cx)?;
    wait(handle, entity, cx, "tagged recent", |this| {
        this.page == Page::Home && !this.home.loading
    })
    .await?;
    refreshed(handle, entity, cx).await?;
    marks(handle, entity, &beta, &all, cx)?;
    polish::capture(handle, "tag-marks-home-dark", cx)?;
    completed.push("home-recents-reuse-the-same-colored-tag-markers");
    Ok(())
}
