//! 用真实导航、滚轮与离页返回验证窗口内设置位置，不直接写页面状态。
use super::*;

fn content_scroll(handle: AnyWindowHandle, section: usize) -> Result<ScrollHandle> {
    super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow().get(&(handle.window_id(), section)).cloned())
        .context("settings content scroll was not rendered")
}

pub(super) fn present(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<bool> {
    let id = id.into();
    super::super::BOUNDS.with(|all| all.borrow_mut().remove(&(handle.window_id(), id.clone())));
    handle.update(cx, |_, window, _| window.refresh())?;
    draw(handle, cx)?;
    Ok(super::super::BOUNDS.with(|all| all.borrow().contains_key(&(handle.window_id(), id))))
}

async fn wheel(
    handle: AnyWindowHandle,
    section: usize,
    delta: f32,
    cx: &mut AsyncApp,
) -> Result<Pixels> {
    let scroll = content_scroll(handle, section)?;
    zoom::scroll(
        handle,
        scroll.bounds().center(),
        ScrollDelta::Pixels(point(px(0.), px(delta))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 8).await?;
    Ok(content_scroll(handle, section)?.offset().y)
}

async fn reveal(
    handle: AnyWindowHandle,
    section: usize,
    id: impl Into<ElementId>,
    navigation: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = id.into();
    for _ in 0..30 {
        draw(handle, cx)?;
        let viewport = if navigation {
            theme_menus::bounds(handle, "settings-navigation")?
        } else {
            content_scroll(handle, section)?.bounds()
        };
        let target = theme_menus::bounds(handle, id.clone())?;
        if target.top() >= viewport.top() + px(8.) && target.bottom() <= viewport.bottom() - px(8.)
        {
            return Ok(());
        }
        let delta = (viewport.center().y - target.center().y).clamp(px(-500.), px(500.));
        zoom::scroll(
            handle,
            viewport.center(),
            ScrollDelta::Pixels(point(px(0.), delta)),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 3).await?;
    }
    anyhow::bail!("setting {id} did not become visible through wheel events")
}

async fn leave_and_return(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    keyboard: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings-back-to-files", cx)?;
    wait(handle, entity, cx, "left settings", |this| {
        this.page == Page::Files
    })
    .await?;
    polish::frames(handle, cx, 8).await?;
    if keyboard {
        key(handle, "cmd-,", cx)?;
    } else {
        click(handle, "settings", cx)?;
    }
    wait(handle, entity, cx, "returned to settings", |this| {
        this.page == Page::Settings
    })
    .await?;
    polish::frames(handle, cx, 18).await
}

fn same_offset(actual: Pixels, expected: Pixels, label: &str) -> Result<()> {
    ensure!(
        (actual - expected).abs() <= px(1.),
        "{label} lost position: expected {expected:?}, got {actual:?}"
    );
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1050.), px(650.))))?;
    key(handle, "cmd-,", cx)?;
    polish::frames(handle, cx, 12).await?;
    let settings_before = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.revision, this.settings.values.clone())
    })?;
    click(handle, "settings-expand-0", cx)?;
    category_settings::select_section(handle, entity, 7, cx).await?;
    click(handle, "guide-expand-all", cx)?;
    let guide_offset = wheel(handle, 7, -700., cx).await?;
    ensure!(
        guide_offset < px(-400.),
        "guide fixture did not reach a deep position"
    );
    let nav_y = theme_menus::bounds(handle, ("settings-section", 7usize))?.top();
    ensure!(
        present(handle, ("guide-content", 1usize), cx)?,
        "guide did not expand"
    );
    polish::capture(handle, "settings-position-before-files", cx)?;

    leave_and_return(handle, entity, true, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 7)?,
        "returning to settings changed the selected category"
    );
    same_offset(
        content_scroll(handle, 7)?.offset().y,
        guide_offset,
        "guide content after files",
    )?;
    same_offset(
        theme_menus::bounds(handle, ("settings-section", 7usize))?.top(),
        nav_y,
        "settings sidebar after files",
    )?;
    ensure!(
        present(handle, "settings-subitem-fontFamily", cx)?,
        "sidebar expansion was lost after files"
    );
    ensure!(
        present(handle, ("guide-content", 1usize), cx)?,
        "guide expansion was lost after files"
    );
    completed.push("files-to-settings-restores-category-content-sidebar-and-disclosures");

    category_settings::select_section(handle, entity, 1, cx).await?;
    let files_offset = wheel(handle, 1, -380., cx).await?;
    category_settings::select_section(handle, entity, 2, cx).await?;
    let features_offset = wheel(handle, 2, -620., cx).await?;
    ensure!(
        files_offset < px(-200.) && features_offset < px(-400.),
        "category fixtures did not scroll"
    );
    category_settings::select_section(handle, entity, 7, cx).await?;
    same_offset(
        content_scroll(handle, 7)?.offset().y,
        guide_offset,
        "guide category",
    )?;
    category_settings::select_section(handle, entity, 1, cx).await?;
    same_offset(
        content_scroll(handle, 1)?.offset().y,
        files_offset,
        "files category",
    )?;
    category_settings::select_section(handle, entity, 2, cx).await?;
    same_offset(
        content_scroll(handle, 2)?.offset().y,
        features_offset,
        "features category",
    )?;
    leave_and_return(handle, entity, false, cx).await?;
    same_offset(
        content_scroll(handle, 2)?.offset().y,
        features_offset,
        "toolbar settings entry",
    )?;
    completed
        .push("three-categories-keep-independent-wheel-positions-through-both-settings-entries");

    advanced_reveal(handle, entity, completed, cx).await?;
    reveal(handle, 0, "settings-advanced-colors-toggle", false, cx).await?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    let appearance_offset = wheel(handle, 0, -210., cx).await?;
    leave_and_return(handle, entity, false, cx).await?;
    ensure!(
        present(handle, "settings-advanced-colors", cx)?,
        "advanced disclosure was lost after files"
    );
    ensure!(
        theme_menus::bounds(handle, "settings-target-colorTextSecondary")?
            .size
            .height
            > px(150.),
        "the expanded color editor was lost after files"
    );
    same_offset(
        content_scroll(handle, 0)?.offset().y,
        appearance_offset,
        "appearance with advanced colors",
    )?;
    completed.push("appearance-disclosure-and-offset-survive-leaving-settings");

    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let (second, other) =
        cx.update(|cx| crate::app::create_window(services, paths, location, None, true, cx))?;
    wait(second, &other, cx, "second window ready", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(second, "cmd-,", cx)?;
    polish::frames(second, cx, 12).await?;
    ensure!(
        inspect(second, &other, cx, |this, _, _| this.settings_section == 0)?,
        "new window inherited a category"
    );
    ensure!(
        !present(second, "settings-advanced-colors", cx)?,
        "new window inherited advanced colors expansion"
    );
    category_settings::select_section(second, &other, 1, cx).await?;
    wheel(second, 1, -250., cx).await?;
    same_offset(
        content_scroll(handle, 0)?.offset().y,
        appearance_offset,
        "first window while second navigates",
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 0)?,
        "second window changed the first category"
    );
    cx.update(|cx| second.update(cx, |_, window, _| window.remove_window()))?;
    completed.push("settings-position-and-disclosures-are-window-local");
    ensure!(
        inspect(handle, entity, cx, |this, _, _| (
            this.settings.revision,
            this.settings.values.clone()
        ))? == settings_before,
        "navigating settings wrote persistent settings"
    );
    polish::capture(handle, "settings-position-after-return", cx)?;
    palettes(handle, entity, completed, cx).await?;
    Ok(())
}

pub(super) async fn palettes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    theme_menus::install_fixture(handle, entity, cx).await?;
    key(handle, "cmd-,", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    if !inspect(handle, entity, cx, |this, _, _| {
        this.settings.bool("showMorePalettes")
    })? {
        reveal(handle, 8, "showMorePalettes", false, cx).await?;
        click(handle, "showMorePalettes", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    let settings_before = inspect(handle, entity, cx, |this, _, _| {
        (this.settings.revision, this.settings.values.clone())
    })?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    reveal(handle, 0, "settings-palette-library-toggle", false, cx).await?;
    click(handle, "settings-palette-library-toggle", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        present(handle, theme_menus::palette_id(0), cx)?,
        "palette fixture did not expand"
    );
    let offset = wheel(handle, 0, -170., cx).await?;
    leave_and_return(handle, entity, false, cx).await?;
    ensure!(
        present(handle, theme_menus::palette_id(0), cx)?,
        "more palettes collapsed after leaving settings"
    );
    same_offset(
        content_scroll(handle, 0)?.offset().y,
        offset,
        "more palettes after files",
    )?;
    category_settings::select_section(handle, entity, 1, cx).await?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    ensure!(
        present(handle, theme_menus::palette_id(0), cx)?,
        "more palettes collapsed after changing category"
    );
    same_offset(
        content_scroll(handle, 0)?.offset().y,
        offset,
        "more palettes after category",
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| (
            this.settings.revision,
            this.settings.values.clone()
        ))? == settings_before,
        "palette disclosure navigation wrote persistent settings"
    );
    polish::capture(handle, "settings-position-palettes-after-return", cx)?;
    completed.push("more-palettes-disclosure-and-scroll-survive-files-and-category-navigation");
    Ok(())
}

pub(super) async fn advanced_reveal(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-,", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    if !present(handle, "settings-subitem-colorTextPrimary", cx)? {
        click(handle, "settings-expand-0", cx)?;
    }
    reveal(handle, 0, "settings-subitem-colorTextPrimary", true, cx).await?;
    click(handle, "settings-subitem-colorTextPrimary", cx)?;
    wait(handle, entity, cx, "advanced group jump settled", |this| {
        this.settings_search.pending.get().is_none()
    })
    .await?;
    ensure!(
        present(handle, "settings-advanced-colors", cx)?,
        "advanced group navigation did not open colors"
    );
    reveal(handle, 0, "settings-advanced-colors-toggle", false, cx).await?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        !present(handle, "settings-advanced-colors", cx)?,
        "group reveal reopened advanced colors after manual collapse"
    );

    click(handle, "settings-search", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "辅助文字", cx)?;
    polish::frames(handle, cx, 5).await?;
    click(handle, "settings-search-hit-colorTextSecondary", cx)?;
    wait(handle, entity, cx, "precise color jump settled", |this| {
        this.settings_search.pending.get().is_none()
    })
    .await?;
    let target = theme_menus::bounds(handle, "settings-target-colorTextSecondary")?;
    let viewport = content_scroll(handle, 0)?.bounds();
    ensure!(
        target.top() >= viewport.top()
            && target.top() < viewport.bottom()
            && target.size.height > px(150.),
        "precise search failed to reveal and scroll to the expanded color editor: {target:?}/{viewport:?}"
    );
    reveal(handle, 0, "settings-advanced-colors-toggle", false, cx).await?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        !present(handle, "settings-advanced-colors", cx)?,
        "precise reveal reopened advanced colors after manual collapse"
    );
    completed.push("group-and-precise-search-reveals-are-consumed-before-manual-collapse");
    Ok(())
}
