use super::*;

pub(super) async fn compact_date(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (table, id, widths, pane_bounds) = entity.read_with(cx, |this, _| {
        let pane = this.tab().pane();
        let key = pane
            .entries
            .iter()
            .find(|e| e.display_name == "destination")
            .unwrap()
            .key
            .0
            .stable_key();
        (
            this.tab().browsers[pane.browser_index].table_scroll.clone(),
            format!("list-date-{}-modified-{key}", pane.id),
            this.settings.values["listColumnWidths"].clone(),
            this.pointer
                .panes
                .borrow()
                .get(&this.tab().active_pane())
                .copied(),
        )
    });
    let view = table.bounds();
    // 文件行仅响应纵向滚轮，横滚必须命中底部轨道。
    let track = point(
        view.center().x,
        pane_bounds.context("missing file pane")?.bottom() - px(5.),
    );
    let short = settings_controls::bounds(handle, id.clone())?;
    ensure!(
        short.right() <= view.right() && short.size.width > px(50.),
        "date clipped at viewport: {short:?} vs {view:?}"
    );
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Pixels(point(px(-160.), px(0.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 4).await?;
    let full = settings_controls::bounds(handle, id)?;
    ensure!(
        table.offset().x < px(0.)
            && full.size.width > short.size.width + px(35.)
            && full.right() <= view.right(),
        "scroll must reveal the full timestamp: {short:?}, {full:?}, {view:?}"
    );
    capture(handle, "skin-mulan-time", cx).await?;
    zoom::scroll(
        handle,
        track,
        ScrollDelta::Pixels(point(px(160.), px(0.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        table.offset().x == px(0.)
            && entity.read_with(cx, |this, _| this.settings.values["listColumnWidths"]
                == widths)
    );
    Ok(())
}

pub(super) async fn layout(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let side = settings_controls::bounds(handle, "skin-sidebar")?;
    let index = inspect(handle, entity, cx, |this, _, _| this.active_tab)?;
    let tab = settings_controls::bounds(handle, ("tab", index))?;
    let inset = tab.left() >= side.left() + px(12.) && tab.right() <= side.right() - px(12.);
    let collapsed = !plugin_rows::present(handle, "directory-search", cx)?;
    let mut entries = true;
    for id in [
        "skin-search",
        "sidebar-folders",
        "sidebar-devices",
        "sidebar-tags",
        "sidebar-more",
    ] {
        entries &= plugin_rows::present(handle, id, cx)?;
    }
    ensure!(
        inset && collapsed && entries,
        "Mulan usability: tab inset={inset} ({tab:?}, {side:?}), search collapsed={collapsed}, navigation entries={entries}"
    );
    completed.push("mulan-tab-inset-collapsed-search-and-navigation-entries");
    Ok(())
}

pub(super) async fn search(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for width in [1200., 900.] {
        handle.update(cx, |_, window, _| window.resize(size(px(width), px(800.))))?;
        polish::frames(handle, cx, 6).await?;
        ensure!(!plugin_rows::present(handle, "directory-search", cx)?);
        let address = settings_controls::bounds(handle, "address-bar")?;
        click(handle, "skin-search", cx)?;
        polish::frames(handle, cx, 6).await?;
        ensure!(plugin_rows::present(handle, "directory-search", cx)?);
        ensure!(inspect(handle, entity, cx, |this, window, cx| this
            .search_input
            .focus_handle(cx)
            .is_focused(window))?);
        let expanded_address = settings_controls::bounds(handle, "address-bar")?;
        let field = settings_controls::bounds(handle, "directory-search")?;
        ensure!(if width < 1100. {
            field.top() >= expanded_address.bottom()
                && expanded_address.size.width == address.size.width
        } else {
            address.size.width > expanded_address.size.width + px(100.)
        });
        text(handle, "alpha", cx)?;
        wait(handle, entity, cx, "expanded search filters files", |this| {
            let pane = this.tab().pane();
            this.tab().browser().query == "alpha"
                && matches!(pane.projected.indices.as_slice(), [index] if pane.entries[*index].display_name == "alpha.txt")
        }).await?;
        capture(
            handle,
            if width < 1100. {
                "skin-search-compact"
            } else {
                "skin-search-expanded"
            },
            cx,
        )
        .await?;
        click(handle, "clear-search", cx)?;
        wait(
            handle,
            entity,
            cx,
            "clear keeps the open search usable",
            |this| {
                this.tab().browser().query.is_empty()
                    && this.tab().pane().projected.indices.len() > 1
            },
        )
        .await?;
        ensure!(plugin_rows::present(handle, "directory-search", cx)?);
        text(handle, "alpha", cx)?;
        click(handle, "skin-search", cx)?;
        wait(
            handle,
            entity,
            cx,
            "close search removes the filter",
            |this| {
                this.tab().browser().query.is_empty()
                    && this.tab().pane().projected.indices.len() > 1
            },
        )
        .await?;
        ensure!(!plugin_rows::present(handle, "directory-search", cx)?);
        ensure!(settings_controls::bounds(handle, "address-bar")?.size.width == address.size.width);
        key(handle, "cmd-f", cx)?;
        polish::frames(handle, cx, 6).await?;
        ensure!(plugin_rows::present(handle, "directory-search", cx)?);
        text(handle, "alpha", cx)?;
        key(handle, "escape", cx)?;
        wait(
            handle,
            entity,
            cx,
            "escape exits search without an invisible filter",
            |this| {
                this.tab().browser().query.is_empty()
                    && this.tab().pane().projected.indices.len() > 1
            },
        )
        .await?;
        ensure!(!plugin_rows::present(handle, "directory-search", cx)?);
        click(handle, "skin-search", cx)?;
        click(handle, "skin-search", cx)?;
        polish::frames(handle, cx, 6).await?;
        ensure!(
            !plugin_rows::present(handle, "directory-search", cx)?,
            "empty search must close on click"
        );
        click(handle, "skin-search", cx)?;
        click(handle, ("view", 0usize), cx)?;
        polish::frames(handle, cx, 6).await?;
        ensure!(
            !plugin_rows::present(handle, "directory-search", cx)?,
            "empty search must collapse on blur"
        );
    }
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 6).await?;
    completed.push("mulan-search-click-shortcut-clear-escape-blur-and-path-space");
    Ok(())
}

fn reveal(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let scroll = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_scroll_for_test()
    })?;
    let target = settings_controls::bounds(handle, id.to_owned())?;
    let offset = scroll.offset().y - (target.center().y - scroll.bounds().center().y);
    scroll.set_offset(point(px(0.), offset.min(px(0.))));
    draw(handle, cx)
}

pub(super) async fn navigation(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let tab = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    ensure!(
        plugin_rows::present(
            handle,
            &format!(
                "navigation-tree-open:{}",
                aether_core::Location::Local(root.to_owned()).stable_key()
            ),
            cx,
        )?,
        "navigation round trip requires the fixture root before opening panels"
    );
    click(handle, "sidebar-devices", cx)?;
    polish::frames(handle, cx, 6).await?;
    for id in ["computer", "volumes", "storage"] {
        ensure!(
            plugin_rows::present(handle, id, cx)?,
            "missing device action {id}"
        );
    }
    capture(handle, "skin-devices", cx).await?;
    click(handle, "volumes", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.page
        == Page::ExternalVolumes)?);
    click(handle, "storage", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.page == Page::Storage)?);
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 8).await?;
    let footer = settings_controls::bounds(handle, "settings")?;
    let devices = settings_controls::bounds(handle, "sidebar-devices")?;
    ensure!(devices.bottom() < footer.top() && footer.bottom() <= px(600.));
    capture(handle, "skin-devices-compact", cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 6).await?;

    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let tagged = aether_core::Location::Local(root.join("alpha.txt"));
    store.assign_tags(&tagged, &["tag-red".into(), "mulan-project".into()])?;
    entity.update(cx, |this, cx| this.refresh_sidebar_tags(cx));
    wait(handle, entity, cx, "tag projection ready", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    click(handle, "sidebar-tags", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(plugin_rows::present(handle, "tag-red", cx)?);
    click(handle, "tag-red", cx)?;
    wait(
        handle,
        entity,
        cx,
        "color tag opens real collection",
        |this| {
            this.tab().pane().location
                == aether_core::Location::Collection(aether_core::CollectionId::Tag(
                    aether_core::TagId("tag-red".into()),
                ))
                && this.tab().pane().loading == LoadState::Ready
                && this.tab().pane().projected.indices.len() == 1
        },
    )
    .await?;
    reveal(handle, entity, "tag-all", cx)?;
    click(handle, "tag-all", cx)?;
    wait(handle, entity, cx, "custom tag projection", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    capture(handle, "skin-tags", cx).await?;
    reveal(handle, entity, "custom-tag:mulan-project", cx)?;
    click(handle, "custom-tag:mulan-project", cx)?;
    wait(
        handle,
        entity,
        cx,
        "custom tag opens real collection",
        |this| {
            this.tab().pane().location
                == aether_core::Location::Collection(aether_core::CollectionId::Tag(
                    aether_core::TagId("mulan-project".into()),
                ))
                && this.tab().pane().loading == LoadState::Ready
        },
    )
    .await?;
    ensure!(store.tags_for(&tagged)? == ["mulan-project", "tag-red"]);

    for (section, entry) in [
        ("favorites", ElementId::from("sidebar-home")),
        ("types", ElementId::from("expand-family-documents")),
        ("locations", ElementId::from(("place", 7usize))),
        ("remote", ElementId::from("remote")),
    ] {
        super::super::super::BOUNDS.with(|all| {
            all.borrow_mut()
                .remove(&(handle.window_id(), entry.clone()))
        });
        click(handle, "sidebar-more", cx)?;
        polish::frames(handle, cx, 8).await?;
        if section == "favorites" {
            capture(handle, "skin-navigation-more", cx).await?;
        }
        click(handle, format!("sidebar-panel:{section}"), cx)?;
        polish::frames(handle, cx, 10).await?;
        ensure!(
            settings_controls::bounds(handle, entry.clone()).is_ok(),
            "navigation section {section} did not expose {entry}"
        );
    }
    click(handle, "remote", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
        == Some(Dialog::Remote))?);
    click(handle, "dialog-cancel", cx)?;
    click(handle, "sidebar-folders", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        plugin_rows::present(
            handle,
            &format!(
                "navigation-tree-open:{}",
                aether_core::Location::Local(root.to_owned()).stable_key()
            ),
            cx
        )?,
        "tag navigation discarded the previous directory tree root"
    );
    click(
        handle,
        format!(
            "navigation-tree-open:{}",
            aether_core::Location::Local(root.to_owned()).stable_key()
        ),
        cx,
    )?;
    wait(
        handle,
        entity,
        cx,
        "return from navigation panel to folders",
        |this| {
            this.page == Page::Files
                && this.local_directory().as_deref() == Some(root)
                && this.tab().pane().loading == LoadState::Ready
                && this.tab().id == tab
        },
    )
    .await?;
    completed.push("mulan-devices-tags-more-and-folders-use-shared-navigation");
    Ok(())
}
