use super::*;
use crate::views::tabs::ns_view;
use aether_platform_macos::window_drag::{self as native, ScreenRect};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "quick-jump fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;

    let saved_favorite = root.join("saved-favorite");
    let saved_recent = root.join("saved-recent-only");
    let offline_favorite = root.join("offline-favorite");
    let offline_recent = root.join("offline-recent");
    for path in [
        &saved_favorite,
        &saved_recent,
        &offline_favorite,
        &offline_recent,
    ] {
        std::fs::create_dir(path)?;
    }
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let favorite = aether_core::Location::Local(saved_favorite.clone());
    let favorite_offline = aether_core::Location::Local(offline_favorite.clone());
    let recent = aether_core::Location::Local(saved_recent.clone());
    let recent_offline = aether_core::Location::Local(offline_recent.clone());
    let store_thread = std::thread::spawn(move || -> Result<()> {
        store.set_favorite(&favorite, true)?;
        store.set_favorite(&favorite_offline, true)?;
        store.record_recent(&favorite)?;
        store.record_recent(&recent)?;
        store.record_recent(&recent_offline)?;
        Ok(())
    });
    store_thread.join().expect("seed saved locations")?;
    std::fs::remove_dir(&offline_favorite)?;
    std::fs::remove_dir(&offline_recent)?;

    let first_tab = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    key(handle, "cmd-t", cx)?;
    go(handle, entity, &root.join("destination"), cx).await?;

    key(handle, "cmd-k", cx)?;
    wait(handle, entity, cx, "quick-jump dialog", |this| {
        this.dialog == Some(Dialog::QuickJump)
            && !this.quick_jump.loading
            && this.quick_jump.visible.len() >= 4
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let matches_path = |entry: &crate::views::quick_jump::QuickJumpEntry, path: &Path| {
                entry.location == aether_core::Location::Local(path.to_owned())
            };
            let entries = &this.quick_jump.entries;
            entries
                .iter()
                .filter(|entry| matches_path(entry, &saved_favorite))
                .count()
                == 1
                && entries.iter().any(|entry| {
                    matches_path(entry, &saved_favorite)
                        && entry.text.source.contains("收藏")
                        && entry.text.source.contains("最近使用")
                })
                && entries.iter().any(|entry| {
                    matches_path(entry, &saved_recent) && entry.text.source.contains("最近使用")
                })
                && entries.iter().any(|entry| {
                    matches_path(entry, &offline_favorite)
                        && entry.unavailable
                        && entry.text.source.contains("当前不可达")
                })
                && !entries
                    .iter()
                    .any(|entry| matches_path(entry, &offline_recent))
        })?,
        "quick-jump did not merge recent/favorite candidates or preserve offline favorite behavior"
    );
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this
            .quick_jump_input
            .focus_handle(cx)
            .is_focused(window))?,
        "quick-jump did not focus its input"
    );
    handle.update(cx, |_, window, _| unsafe {
        native::set_frame(
            ns_view(window).expect("quick-jump native view"),
            ScreenRect {
                x: 100.,
                y: 100.,
                width: 900.,
                height: 600.,
            },
        )
    })??;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.settings
                .set("mode", serde_json::json!("light"))
                .unwrap();
            this.apply_theme(cx);
        })
    })?;
    super::polish::frames(handle, cx, 40).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.dark
            && this.settings.string("mode") == "light")?,
        "quick-jump light capture did not settle on light mode"
    );
    super::polish::capture(handle, "quick-jump-open", cx)?;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.settings
                .set("mode", serde_json::json!("dark"))
                .unwrap();
            this.apply_theme(cx);
        })
    })?;
    super::polish::frames(handle, cx, 40).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dark
            && this.settings.string("mode") == "dark")?,
        "quick-jump dark capture did not settle on dark mode"
    );
    super::polish::capture(handle, "quick-jump-open-dark", cx)?;
    completed.push("quick-jump-opens-with-current-window-tabs-and-focuses-input");

    text(handle, &root.file_name().unwrap().to_string_lossy(), cx)?;
    wait(handle, entity, cx, "quick-jump filtered tab", |this| {
        this.dialog == Some(Dialog::QuickJump)
            && this.quick_jump.visible.iter().any(|index| {
                this.quick_jump.entries[*index].location
                    == aether_core::Location::Local(root.to_owned())
            })
    })
    .await?;
    key(handle, "down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .quick_jump
            .selected_entry()
            .is_some_and(|entry| {
                entry.location == aether_core::Location::Local(root.to_owned())
            }))?,
        "quick-jump down did not select the source tab"
    );
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "quick-jump tab activation", |this| {
        this.dialog.is_none()
            && this.tab().id == first_tab
            && this.local_directory().as_deref() == Some(root)
    })
    .await?;
    completed.push("quick-jump-filters-by-path-and-activates-exact-tab");

    key(handle, "cmd-k", cx)?;
    wait(
        handle,
        entity,
        cx,
        "quick-jump offline favorite dialog",
        |this| {
            this.dialog == Some(Dialog::QuickJump)
                && !this.quick_jump.loading
                && this.quick_jump.visible.len() >= 4
        },
    )
    .await?;
    text(handle, "offline-favorite", cx)?;
    wait(handle, entity, cx, "quick-jump offline favorite", |this| {
        this.quick_jump.visible.len() == 1
            && this
                .quick_jump
                .selected_entry()
                .is_some_and(|entry| entry.unavailable)
    })
    .await?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.dialog == Some(Dialog::QuickJump) && this.dialog_error.is_some()
        })?,
        "unavailable favorite should remain visible and refuse navigation"
    );
    key(handle, "escape", cx)?;
    completed.push("quick-jump-retains-unavailable-favorites-and-omits-stale-recents");

    key(handle, "cmd-k", cx)?;
    wait(handle, entity, cx, "quick-jump reopened", |this| {
        this.dialog == Some(Dialog::QuickJump)
    })
    .await?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Escape did not close quick-jump"
    );
    completed.push("quick-jump-escape-closes-without-navigation");

    key(handle, "cmd-shift-n", cx)?;
    let source_window_id = handle.window_id();
    let (other_handle, other_entity) = cx
        .update(|cx| {
            cx.global::<crate::views::native::Windows>()
                .0
                .clone()
                .into_iter()
                .find_map(|(other_handle, weak)| {
                    (other_handle.window_id() != source_window_id)
                        .then(|| weak.upgrade().map(|entity| (other_handle, entity)))
                        .flatten()
                })
        })
        .context("quick-jump second window")?;
    wait(
        other_handle,
        &other_entity,
        cx,
        "quick-jump second window",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    key(other_handle, "cmd-k", cx)?;
    wait(
        other_handle,
        &other_entity,
        cx,
        "quick-jump cross-window dialog",
        |this| this.dialog == Some(Dialog::QuickJump) && this.quick_jump.visible.len() >= 2,
    )
    .await?;
    text(
        other_handle,
        &root.file_name().unwrap().to_string_lossy(),
        cx,
    )?;
    wait(
        other_handle,
        &other_entity,
        cx,
        "quick-jump cross-window filter",
        |this| this.quick_jump.visible.len() >= 2,
    )
    .await?;
    key(other_handle, "down", cx)?;
    ensure!(
        inspect(other_handle, &other_entity, cx, |this, _, _| {
            this.quick_jump.selected_entry().is_some_and(|entry| {
                matches!(
                    entry.target,
                    crate::views::quick_jump::QuickJumpTarget::Tab { window, .. }
                        if window.window_id() == handle.window_id()
                )
            })
        })?,
        "quick-jump down did not select the other window"
    );
    key(other_handle, "enter", cx)?;
    wait(
        other_handle,
        &other_entity,
        cx,
        "quick-jump cross-window activation",
        |this| this.dialog.is_none(),
    )
    .await?;
    completed.push("quick-jump-activates-exact-tab-in-another-window");

    key(handle, "cmd-k", cx)?;
    wait(handle, entity, cx, "quick-jump saved location", |this| {
        this.dialog == Some(Dialog::QuickJump) && !this.quick_jump.loading
    })
    .await?;
    text(handle, "saved-favorite", cx)?;
    wait(handle, entity, cx, "quick-jump folder filter", |this| {
        this.quick_jump.visible.len() == 1
            && this.quick_jump.selected_entry().is_some_and(|entry| {
                entry.location == aether_core::Location::Local(saved_favorite.clone())
            })
    })
    .await?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "quick-jump folder navigation", |this| {
        this.dialog.is_none() && this.local_directory().as_deref() == Some(saved_favorite.as_path())
    })
    .await?;
    completed.push("quick-jump-activates-a-saved-folder-through-existing-navigation");
    Ok(())
}
