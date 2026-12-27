use super::*;
use crate::state::path_suggestions::Source;
use aether_core::Location;

async fn menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<Vec<PathBuf>> {
    wait(handle, entity, cx, "address results", |this| {
        this.path_editing && !this.path_suggestions.loading
    })
    .await?;
    inspect(handle, entity, cx, |this, _, _| {
        this.path_suggestions
            .rows
            .iter()
            .map(|r| r.path.clone())
            .collect()
    })
}

async fn arrived(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    target: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    let result = wait(handle, entity, cx, "directory visit", |this| {
        !this.path_editing
            && this.local_directory().as_deref() == Some(target)
            && this.tab().pane().loading == LoadState::Ready
            && this.services.store.recents().is_ok_and(|locations| {
                locations.first() == Some(&Location::Local(target.to_owned()))
            })
    })
    .await;
    if let Err(error) = result {
        let actual = inspect(handle, entity, cx, |this, window, cx| {
            let menu = &this.path_suggestions;
            (
                this.local_directory(),
                this.path_editing,
                this.path_input.focus_handle(cx).is_focused(window),
                this.path_input.read(cx).value().to_string(),
                menu.loading,
                menu.pending.is_some(),
                menu.selected,
                menu.rows.iter().map(|r| r.path.clone()).collect::<Vec<_>>(),
            )
        })?;
        return Err(error.context(format!("expected {target:?}; (location,editing,focused,input,loading,pending,selected,rows)={actual:?}")));
    }
    Ok(())
}

fn replace(handle: AnyWindowHandle, input: &str, cx: &mut AsyncApp) -> Result<()> {
    key(handle, "cmd-a", cx)?;
    text(handle, input, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "address fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let work = root.join("工作台");
    let frequent = root.join("品牌升级/设计稿");
    let recent = root.join("春季发布/设计稿");
    let favorite = root.join("项目素材");
    for path in [
        &frequent,
        &recent,
        &favorite,
        &work.join("合同"),
        &work.join("会议记录"),
    ] {
        std::fs::create_dir_all(path)?;
    }
    store.set_favorite(&Location::Local(favorite.clone()), true)?;
    store.record_recent(&Location::Local(root.join("alpha.txt")))?;
    store.record_recent(&Location::Local(root.join("离线目录")))?;
    for target in [&frequent, &recent, &frequent, &work] {
        key(handle, "cmd-l", cx)?;
        text(handle, &target.to_string_lossy(), cx)?;
        key(handle, "enter", cx)?;
        arrived(handle, entity, target, cx).await?;
    }
    completed.push("cmd-l-replaces-unicode-path-and-records-successful-visits");
    key(handle, "cmd-l", cx)?;
    text(handle, "sjg", cx)?;
    menu(handle, entity, cx).await?;
    click(handle, "window-drag-blank", cx)?;
    polish::frames(handle, cx, 2).await?;
    ensure!(inspect(handle, entity, cx, |this, window, cx| {
        !this.path_editing
            && !this.path_input.focus_handle(cx).is_focused(window)
            && this.local_directory().as_deref() == Some(work.as_path())
    })?);
    completed.push("title-bar-blank-cancels-address-edit-without-navigating");
    let current = theme_menus::bounds(handle, ("address-crumb", 4usize))?;
    let edit = theme_menus::bounds(handle, "edit-path")?;
    ensure!(
        current.right() <= edit.left(),
        "current folder clipped by edit button: {current:?} {edit:?}"
    );
    polish::capture(handle, "address-deep", cx)?;
    click(handle, "edit-path", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .path_input
            .read(cx)
            .selected_range()
            .is_empty())?,
        "single click unexpectedly selected text"
    );
    let center = settings_controls::bounds(handle, "edit-path")?.center();
    pointer(handle, center, Modifiers::default(), 2, cx)?;
    polish::frames(handle, cx, 2).await?;
    let (range, value) = inspect(handle, entity, cx, |this, _, cx| {
        let input = this.path_input.read(cx);
        (input.selected_range(), input.value().to_string())
    })?;
    ensure!(
        value == work.to_string_lossy() && range == (0..value.len()),
        "double click selection: {range:?}/{}",
        value.len()
    );
    key(handle, "backspace", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .path_input
            .read(cx)
            .value()
            .is_empty())?,
        "one backspace did not clear the address"
    );
    let rows = menu(handle, entity, cx).await?;
    ensure!(
        rows.starts_with(&[frequent.clone(), recent.clone(), favorite.clone()])
            && rows.iter().all(|path| path.is_dir() && *path != work),
        "default folder ranking: {rows:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.path_suggestions.rows
            [0]
        .source
            == Source::Frequent)?,
        "missing frequent source"
    );
    polish::capture(handle, "address-frequent", cx)?;
    completed.push("double-click-selects-full-address-and-backspace-shows-frequent-recent-favorite-and-children");
    text(handle, "sjg", cx)?;
    ensure!(
        menu(handle, entity, cx).await? == [frequent.clone(), recent.clone()],
        "initials did not match both folders"
    );
    key(handle, "down", cx)?;
    polish::capture(handle, "address-keyword", cx)?;
    key(handle, "enter", cx)?;
    arrived(handle, entity, &recent, cx).await?;
    key(handle, "cmd-l", cx)?;
    text(handle, &format!("{}/品", root.display()), cx)?;
    ensure!(
        menu(handle, entity, cx).await? == [root.join("品牌升级")],
        "absolute path completion"
    );
    click(handle, ("path-option", 0usize), cx)?;
    arrived(handle, entity, &root.join("品牌升级"), cx).await?;
    completed.push("pinyin-arrow-enter-and-click-absolute-path-completion");
    key(handle, "cmd-l", cx)?;
    text(handle, "无对应目录", cx)?;
    replace(handle, "春季发布", cx)?;
    let input = inspect(handle, entity, cx, |this, _, cx| {
        this.path_input.read(cx).value().to_string()
    })?;
    ensure!(input == "春季发布", "unexpected replacement: {input:?}");
    key(handle, "enter", cx)?;
    let submit = inspect(handle, entity, cx, |this, _, cx| {
        let menu = &this.path_suggestions;
        (
            this.path_editing,
            menu.pending.is_some(),
            menu.loading,
            menu.keyword,
            this.path_input.read(cx).value().to_string(),
        )
    })?;
    ensure!(!submit.0 || submit.1, "return not accepted: {submit:?}");
    arrived(handle, entity, &recent, cx).await?;
    completed.push("rapid-typing-return-applies-only-newest-query");
    for target in [&work, &recent, &work] {
        key(handle, "cmd-l", cx)?;
        text(handle, &target.to_string_lossy(), cx)?;
        key(handle, "enter", cx)?;
        arrived(handle, entity, target, cx).await?;
    }
    key(handle, "cmd-l", cx)?;
    let rows = menu(handle, entity, cx).await?;
    ensure!(
        rows.first() == Some(&recent)
            && inspect(handle, entity, cx, |this, _, _| this.path_suggestions.rows
                [0]
            .source
                == Source::Related)?,
        "missing repeated route: {rows:?}"
    );
    let index = rows
        .iter()
        .position(|p| p == &favorite)
        .context("missing favorite")?;
    click(handle, ("path-actions", index), cx)?;
    polish::frames(handle, cx, 2).await?;
    polish::capture(handle, "address-actions", cx)?;
    click(handle, ("path-pin", index), cx)?;
    ensure!(
        menu(handle, entity, cx)
            .await?
            .starts_with(&[favorite.clone(), recent.clone()]),
        "pinned item not first"
    );
    polish::capture(handle, "address-pinned", cx)?;
    click(handle, ("path-actions", 0usize), cx)?;
    click(handle, ("path-pin", 0usize), cx)?;
    ensure!(
        menu(handle, entity, cx).await?.first() == Some(&recent),
        "unpin did not restore order"
    );
    completed.push("repeated-same-pane-route-and-pin-unpin-without-navigation");
    click(handle, ("path-actions", 0usize), cx)?;
    click(handle, ("path-ignore", 0usize), cx)?;
    ensure!(
        !menu(handle, entity, cx).await?.contains(&recent),
        "ignored row remained"
    );
    replace(handle, "sjg", cx)?;
    ensure!(
        menu(handle, entity, cx).await? == [frequent.clone()],
        "ignored keyword"
    );
    replace(handle, &recent.to_string_lossy(), cx)?;
    ensure!(
        menu(handle, entity, cx).await? == [recent.clone()],
        "explicit path cannot restore ignored folder"
    );
    click(handle, ("path-actions", 0usize), cx)?;
    click(handle, ("path-ignore", 0usize), cx)?;
    menu(handle, entity, cx).await?;
    ensure!(
        store.directory_preferences()?.is_empty()
            && store.favorites()? == [Location::Local(favorite.clone())],
        "restore changed favorites or left preferences"
    );
    completed.push("ignore-hides-keyword-explicit-path-restores-and-preserves-favorites");
    replace(handle, &format!("{}/春", root.display()), cx)?;
    key(handle, "tab", cx)?;
    let children = menu(handle, entity, cx).await?;
    ensure!(
        children == [recent.clone()],
        "tab did not refresh children: {children:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this
            .local_directory()
            == Some(work.clone())
            && this.path_input.focus_handle(cx).is_focused(window)
            && this.path_input.read(cx).value().as_ref()
                == format!("{}/春季发布/", root.display()))?,
        "tab navigated or lost input focus"
    );
    key(handle, "tab", cx)?;
    menu(handle, entity, cx).await?;
    key(handle, "enter", cx)?;
    arrived(handle, entity, &recent, cx).await?;
    completed.push("immediate-tab-then-tab-completes-next-level-and-return-navigates");
    toolbar_layout::resize_to(handle, 740., 580., cx).await?;
    key(handle, "cmd-l", cx)?;
    text(handle, "工作", cx)?;
    ensure!(
        menu(handle, entity, cx).await? == [work.clone()],
        "narrow menu"
    );
    polish::frames(handle, cx, 3).await?;
    let address = theme_menus::bounds(handle, "address-bar")?;
    let option = theme_menus::bounds(handle, ("path-option", 0usize))?;
    ensure!(
        option.top() >= address.bottom() && option.top() <= address.bottom() + px(16.),
        "suggestions detached from narrow address field"
    );
    polish::capture(handle, "address-narrow", cx)?;
    replace(handle, "项目", cx)?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.path_editing
            && this.local_directory() == Some(recent.clone()))?,
        "escape did not dismiss the pending query"
    );
    let current = theme_menus::bounds(handle, ("address-crumb", 4usize))?;
    let edit = theme_menus::bounds(handle, "edit-path")?;
    ensure!(
        current.right() <= edit.left(),
        "narrow path clips current folder"
    );
    polish::capture(handle, "address-deep-narrow", cx)?;
    store.clear_recents()?;
    key(handle, "cmd-l", cx)?;
    let rows = menu(handle, entity, cx).await?;
    ensure!(
        rows == [favorite],
        "clearing history should retain only the favorite: {rows:?}"
    );
    replace(handle, "设计稿", cx)?;
    ensure!(
        menu(handle, entity, cx).await?.is_empty(),
        "old preference survived clearing"
    );
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.path_editing)?,
        "no-match enter navigated"
    );
    let missing = root.join("目录不存在");
    replace(handle, &missing.to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "missing absolute path", |this| {
        matches!(this.tab().pane().loading, LoadState::Failed(_))
    })
    .await?;
    ensure!(
        store.recents()?.is_empty(),
        "failed navigation recorded a preference"
    );
    completed.push("escape-clear-no-match-and-failed-path-do-not-restore-or-create-preferences");
    Ok(())
}
