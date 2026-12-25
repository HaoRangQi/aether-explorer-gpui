use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "window bootstrap", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.settings.bool("permissionOnboardingShown")
    })
    .await?;
    let expected = size(px(1040.), px(680.));
    if std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("window-layout-reload") {
        let actual = inspect(handle, entity, cx, |_, window, _| window.bounds())?;
        ensure!(actual.size == expected, "relaunch bounds: {actual:?}");
        completed.push("relaunch-restores-previous-window-size");
        return Ok(());
    }
    polish::frames(handle, cx, 5).await?;
    handle.update(cx, |_, window, _| {
        window.activate_window();
        window.resize(expected);
    })?;
    wait(handle, entity, cx, "persisted window dimensions", |this| {
        this.services
            .store
            .load_settings()
            .ok()
            .and_then(|s| s.window_bounds())
            .is_some_and(|(_, _, w, h)| w == 1040. && h == 680.)
    })
    .await?;
    completed.push("resize-persists-after-debounce");
    let long = root.join("long-list");
    std::fs::create_dir(&long)?;
    for i in 0..90 {
        std::fs::write(long.join(format!("item-{i:02}.txt")), "fixture")?;
    }
    go(handle, entity, &long, cx).await?;
    polish::frames(handle, cx, 6).await?;
    entity.update(cx, |this, cx| {
        this.tab()
            .pane()
            .set_scroll_offset(point(px(0.), px(-400.)));
        cx.notify();
    });
    polish::frames(handle, cx, 6).await?;
    let y = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().scroll_offset().y
    })?;
    ensure!(y < px(-100.), "list did not scroll: {y:?}");
    let empty = root.join("move-target");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.navigate(aether_core::Location::Local(empty.clone()), window, cx);
        })
    })?;
    wait(handle, entity, cx, "empty directory", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.local_directory().as_ref() == Some(&empty)
    })
    .await?;
    polish::frames(handle, cx, 6).await?;
    polish::capture(handle, "empty-folder", cx)?;
    click(handle, ("empty-action", 0usize), cx)?;
    wait(handle, entity, cx, "new folder", |this| {
        this.dialog == Some(Dialog::NewFolder)
    })
    .await?;
    key(handle, "escape", cx)?;
    wait(handle, entity, cx, "cancel folder creation", |this| {
        this.dialog.is_none()
    })
    .await?;
    completed.push("empty-local-directory-can-create-folder");
    for (delta, path) in [(-1, &long), (1, &empty), (-1, &long)] {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.navigate_history(delta, window, cx))
        })?;
        wait(handle, entity, cx, "history location", |this| {
            this.tab().pane().loading == LoadState::Ready
                && this.local_directory().as_ref() == Some(path)
        })
        .await?;
        polish::frames(handle, cx, 6).await?;
        let actual = inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().scroll_offset().y
        })?;
        let expected = if delta < 0 { y } else { px(0.) };
        ensure!(
            f32::from(actual - expected).abs() < 2.,
            "history scroll: expected {expected:?}, got {actual:?}"
        );
    }
    completed.push("history-restores-each-directory-scroll-offset");
    key(handle, "cmd-f", cx)?;
    text(handle, "no-matching-entry", cx)?;
    wait(handle, entity, cx, "empty search", |this| {
        !this.tab().browser().query.is_empty() && this.tab().pane().projected.indices.is_empty()
    })
    .await?;
    polish::frames(handle, cx, 6).await?;
    polish::capture(handle, "empty-search", cx)?;
    click(handle, ("empty-action", 0usize), cx)?;
    wait(handle, entity, cx, "reset search", |this| {
        this.tab().browser().query.is_empty() && this.tab().pane().projected.indices.len() == 90
    })
    .await?;
    completed.push("empty-search-restores-list");
    for (lang, mode) in [("zh", "light"), ("en", "dark")] {
        entity.update(cx, |this, cx| {
            this.page = Page::Settings;
            this.settings_section = 6;
            this.set_setting("language", json!(lang), cx);
            this.set_setting("mode", json!(mode), cx);
            cx.notify();
        });
        polish::frames(handle, cx, 12).await?;
        let error = inspect(handle, entity, cx, |this, _, _| this.error.clone())?;
        ensure!(error.is_none(), "about {lang} error: {error:?}");
        polish::capture(handle, &format!("about-{lang}"), cx)?;
    }
    completed.push("about-and-feedback-compact-light-dark");
    Ok(())
}
