use super::{
    polish::{capture, frames},
    *,
};
use crate::views::{ai_settings::Scope, chrome::notice::NoticeAction};
use std::fs;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let files = root.join("Studio");
    fs::create_dir(&files)?;
    for name in [
        "Cover.jpg",
        "Garden.jpg",
        "Island.png",
        "Journal.txt",
        ".hidden.txt",
    ] {
        fs::write(files.join(name), "local file")?;
    }
    go(handle, entity, &files, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    frames(handle, cx, 6).await?;
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-find", cx)?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| this.ai_settings.scope == Scope::Find
            && this.organize_submit_disabled(cx))
    );
    click(handle, "smart-query", cx)?;
    text(handle, "图片 < 1 MB", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(entity.read_with(cx, |this, cx| !this.organize_submit_disabled(cx)));
    capture(handle, "find", cx)?;
    click(handle, ("find-filter", 2usize), cx)?;
    click(handle, "ai-scope-settings", cx)?;
    click(handle, "ai-scope-find", cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| !this.input("smart-query", cx).contains('<')
            && !this.organize_submit_disabled(cx))
    );
    click(handle, "smart-query", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Garden.jpg", cx)?;
    frames(handle, cx, 3).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "first search scope", |this| {
        !this.dialog_busy && this.ai_plan.is_some()
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.ai_file_sources()
        == [files.join("Garden.jpg")]));
    click(handle, "ai-scope-find", cx)?;
    click(handle, "smart-query", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Cover.jpg", cx)?;
    frames(handle, cx, 3).await?;
    click(handle, "ai-scope-files", cx)?;
    frames(handle, cx, 3).await?;
    ensure!(
        entity.read_with(cx, |this, cx| this.ai_file_sources().is_empty()
            && !this.ai_has_plan()
            && !this.show_smart_submit()
            && this.organize_submit_disabled(cx))
    );
    capture(handle, "find-changed", cx)?;
    completed.push("different-matches-with-the-same-count-require-explicit-transfer");
    click(handle, "ai-scope-find", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "find → organize", |this| {
        !this.dialog_busy && this.ai_plan.is_some()
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.ai_file_sources()
        == [files.join("Cover.jpg")]
        && this.dialog_selection.is_empty()));
    capture(handle, "find-organize", cx)?;
    let target = entity
        .read_with(cx, |this, _| {
            this.ai_plan.as_ref()?.rows().find_map(|(op, on)| match op {
                aether_core::operations::FileOperation::Move { target_dir, .. } if on => {
                    Some(target_dir.join("Cover.jpg"))
                }
                _ => None,
            })
        })
        .context("no matching destination")?;
    ensure!(!target.exists() && files.join("Cover.jpg").is_file());
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "move only the match and offer history",
        |this| {
            this.dialog.is_none()
                && target.is_file()
                && matches!(
                    this.notice.current.as_ref().and_then(|n| n.action.as_ref()),
                    Some(NoticeAction::History)
                )
        },
    )
    .await?;
    ensure!(
        files.join("Garden.jpg").is_file()
            && files.join("Island.png").is_file()
            && files.join("Journal.txt").is_file()
    );
    completed.push("local-find-chip-and-filename-only-match-moved-with-history-link");
    ensure!(
        entity.read_with(cx, |this, _| this.notice.current.as_ref().is_some_and(
            |n| n.message
                == format!(
                    "{} 1 · {} 1",
                    this.t("已移动", "Moved"),
                    this.t("新建文件夹", "New folder")
                )
        ))
    );
    frames(handle, cx, 6).await?;
    capture(handle, "receipt", cx)?;
    click(handle, "notice-action", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.page == Page::History));
    frames(handle, cx, 4).await?;
    capture(handle, "history", cx)?;
    click(handle, ("tab", 0usize), cx)?;
    wait(handle, entity, cx, "return to Studio", |this| {
        this.page == Page::Files && this.local_directory().as_deref() == Some(files.as_path())
    })
    .await?;
    frames(handle, cx, 4).await?;
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    frames(handle, cx, 6).await?;
    capture(handle, "software", cx)?;
    ensure!(entity.read_with(cx, |this, _| !this.show_smart_submit()));
    click(handle, "smart-dual", cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "layout", cx)?;
    ensure!(entity.read_with(cx, |this, _| !this.tab().is_dual()));
    click(handle, "dialog-cancel", cx)?;
    ensure!(entity.read_with(cx, |this, _| !this.tab().is_dual()));
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    click(handle, "smart-dual", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "dual layout", |this| {
        let tab = this.tab();
        tab.is_dual()
            && tab.active_browser == 0
            && tab.browsers[0].mode == ViewMode::List
            && tab.browsers[1].mode == ViewMode::Grid
            && tab.panes.iter().all(|p| {
                p.loading == LoadState::Ready
                    && p.location == aether_core::Location::Local(files.clone())
            })
    })
    .await?;
    capture(handle, "layout-applied", cx)?;
    completed.push("layout-preview-cancel-apply-preserves-directory-and-active-pane");
    let hidden = entity.read_with(cx, |this, _| this.settings.bool("showHiddenFiles"));
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    click(handle, "smart-hidden", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.settings.bool("showHiddenFiles")
            == hidden)
    );
    frames(handle, cx, 8).await?;
    capture(handle, "hidden", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "hidden file visibility saved", |this| {
        this.settings.bool("showHiddenFiles") != hidden
            && this
                .services
                .store
                .load_settings()
                .is_ok_and(|s| s.bool("showHiddenFiles") != hidden)
            && this.tab().panes.iter().all(|p| {
                p.projected
                    .indices
                    .iter()
                    .any(|&i| p.entries[i].display_name == ".hidden.txt")
                    != hidden
            })
    })
    .await?;
    completed.push("hidden-file-change-is-confirmed-persisted-and-effective-in-both-panes");
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    click(handle, "smart-plugins", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog == Some(Dialog::AI)
            && this.page != Page::Settings)
    );
    frames(handle, cx, 8).await?;
    capture(handle, "plugins", cx)?;
    click(handle, "dialog-confirm", cx)?;
    frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| this.dialog.is_none()
        && this.page == Page::Settings
        && this.settings_section == 8
        && this.ai_providers.is_empty()));
    capture(handle, "plugin-manager", cx)?;
    completed.push("plugin-management-opens-existing-review-surface-without-a-model");
    Ok(())
}
