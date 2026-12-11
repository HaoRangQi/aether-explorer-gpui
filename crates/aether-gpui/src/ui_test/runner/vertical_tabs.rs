//! 垂直标签和分组通过原真实鼠标/键盘/原生菜单/窗口转移路径验收。
use super::*;
use crate::state::tab_groups::{self, GroupColor};

fn ids(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<Vec<u64>> {
    inspect(handle, entity, cx, |this, _, _| {
        this.tabs.iter().map(|tab| tab.id).collect()
    })
}

async fn tab_menu(handle: AnyWindowHandle, action: i64, cx: &mut AsyncApp) -> Result<()> {
    native_menus::interact(handle, Some(action), cx, |cx| {
        click(handle, "tab-window-menu", cx)
    })
    .await?;
    Ok(())
}

fn set_group_name(handle: AnyWindowHandle, value: &str, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "tab-group-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)
}

fn group_id(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<u64> {
    inspect(handle, entity, cx, |this, _, _| {
        tab_groups::group_id(this.tab())
    })?
    .context("active tab has no group")
}

fn drag(
    handle: AnyWindowHandle,
    source: impl Into<ElementId>,
    target: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let from = settings_controls::bounds(handle, source)?.center();
    let to = settings_controls::bounds(handle, target)?.center();
    tab_windows::drag_events(handle, from, to, true, cx)
}

async fn group_menu(
    handle: AnyWindowHandle,
    id: u64,
    action: i64,
    cx: &mut AsyncApp,
) -> Result<()> {
    native_menus::interact(handle, Some(action), cx, |cx| {
        draw(handle, cx)?;
        let position = settings_controls::bounds(handle, format!("tab-group-{id}"))?.center();
        handle.update(cx, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position,
                    button: MouseButton::Right,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
        })?;
        Ok(())
    })
    .await?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let original = inspect(handle, entity, cx, |this, _, _| {
        (this.tab().id, this.tab().pane().selection.selected.clone())
    })?;
    for _ in 0..2 {
        key(handle, "cmd-t", cx)?;
        go(handle, entity, root, cx).await?;
    }
    let original_ids = ids(handle, entity, cx)?;
    click(handle, "toggle-vertical-tabs", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let rail = settings_controls::bounds(handle, "vertical-tabs")?;
    ensure!(
        rail.size.width == px(180.),
        "vertical tab rail must use its 180dp default, got {rail:?}"
    );
    ensure!(
        ids(handle, entity, cx)? == original_ids,
        "layout switching changed tab identities"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs[0]
            .pane()
            .selection
            .selected
            .clone())?
            == original.1,
        "layout switching changed the existing file selection"
    );
    completed.push("horizontal-to-vertical-keeps-original-tabs-selection-and-file-browser");

    entity.update(cx, |this, cx| {
        this.set_setting("verticalTabsWidth", 136.into(), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        settings_controls::bounds(handle, "vertical-tabs")?
            .size
            .width
            == px(136.),
        "tab width setting did not change the live rail width"
    );
    entity.update(cx, |this, cx| {
        this.set_setting("verticalTabsWidth", 180.into(), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;

    click(handle, "vertical-new-group", cx)?;
    set_group_name(handle, "Cancelled group", cx)?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| tab_groups::groups(
            &this.tabs
        )
        .is_empty())?,
        "cancel created a group"
    );
    click(handle, "vertical-new-group", cx)?;
    set_group_name(handle, "   ", cx)?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::TabGroup)
            && this.dialog_error.is_some()
            && tab_groups::groups(&this.tabs).is_empty())?,
        "invalid group name changed state or closed the editor"
    );
    set_group_name(handle, "Work", cx)?;
    click(handle, "tab-group-color-2", cx)?;
    click(handle, "dialog-confirm", cx)?;
    let group = group_id(handle, entity, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .group
            .as_ref()
            .unwrap()
            .borrow()
            .color
            == GroupColor::Green)?,
        "group color was not saved"
    );
    completed.push("group-editor-cancel-is-inert-and-save-creates-named-color-group");

    click(handle, ("tab", 0usize), cx)?;
    tab_menu(handle, 2000, cx).await?;
    ensure!(
        group_id(handle, entity, cx)? == group,
        "native tab menu did not assign to group"
    );
    group_menu(handle, group, 1, cx).await?;
    set_group_name(handle, "Project folders", cx)?;
    click(handle, "tab-group-color-6", cx)?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let group = this.tab().group.as_ref().unwrap().borrow();
            group.name == "Project folders" && group.color == GroupColor::Purple
        })?,
        "rename/color edit did not update group metadata"
    );
    click(handle, format!("tab-group-{group}"), cx)?;
    let grouped = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .enumerate()
            .filter(|(_, tab)| tab_groups::group_id(tab) == Some(group))
            .map(|(index, _)| index)
            .collect::<Vec<_>>()
    })?;
    draw(handle, cx)?;
    for index in &grouped {
        let visible = inspect(handle, entity, cx, |this, _, _| {
            this.tab_ui
                .bounds
                .borrow()
                .iter()
                .any(|(id, _)| *id == this.tabs[*index].id)
        })?;
        ensure!(!visible, "collapsed group still exposes a tab hit target");
    }
    key(handle, "ctrl-tab", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().group.is_some())?,
        "keyboard did not reach group member"
    );
    ensure!(
        settings_controls::bounds(
            handle,
            (
                "tab",
                inspect(handle, entity, cx, |this, _, _| this.active_tab)?
            )
        )
        .is_ok(),
        "keyboard activation did not reveal collapsed member"
    );
    completed.push("native-group-menu-renames-colors-and-keyboard-reveals-collapsed-members");

    let ungrouped = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .position(|tab| tab.group.is_none())
            .unwrap()
    })?;
    click(handle, format!("tab-group-{group}"), cx)?;
    drag(handle, ("tab", ungrouped), format!("tab-group-{group}"), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .all(|tab| tab_groups::group_id(tab) == Some(group)))?,
        "drop on collapsed group did not assign the tab"
    );
    click(handle, format!("tab-group-{group}"), cx)?;
    drag(handle, ("tab", 0usize), "vertical-tabs-ungrouped-drop", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .any(|tab| tab.group.is_none()))?,
        "drop on ungrouped area did not remove group membership"
    );
    let group_members = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .filter(|tab| tab_groups::group_id(tab) == Some(group))
            .map(|tab| tab.id)
            .collect::<Vec<_>>()
    })?;
    drag(
        handle,
        format!("tab-group-{group}"),
        "vertical-tabs-ungrouped-drop",
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .rev()
            .take(2)
            .all(|tab| tab_groups::group_id(tab) == Some(group)))?,
        "whole group drop did not preserve membership and order"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .filter(|tab| tab_groups::group_id(tab) == Some(group))
            .map(|tab| tab.id)
            .collect::<Vec<_>>())?
            == group_members,
        "whole group reorder changed member identities"
    );
    completed.push("real-drag-joins-collapsed-group-removes-membership-and-reorders-whole-group");

    let before_cancel = ids(handle, entity, cx)?;
    let from = settings_controls::bounds(handle, ("tab", 0usize))?.center();
    let to = settings_controls::bounds(handle, format!("tab-group-{group}"))?.center();
    tab_windows::drag_events(handle, from, to, false, cx)?;
    key(handle, "escape", cx)?;
    ensure!(
        ids(handle, entity, cx)? == before_cancel,
        "cancelled drag changed tab ownership or order"
    );
    click(handle, ("tab", 0usize), cx)?;
    tab_menu(handle, 8, cx).await?;
    set_group_name(handle, "Reference", cx)?;
    click(handle, "dialog-confirm", cx)?;
    let reference = group_id(handle, entity, cx)?;
    let member = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .position(|tab| tab_groups::group_id(tab) == Some(group))
            .unwrap()
    })?;
    let member_id = inspect(handle, entity, cx, |this, _, _| this.tabs[member].id)?;
    drag(
        handle,
        ("tab", member),
        format!("tab-group-{reference}"),
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .find(|tab| tab.id == member_id)
            .is_some_and(|tab| tab_groups::group_id(tab) == Some(reference)))?,
        "drop between groups lost membership"
    );
    let member = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .position(|tab| tab.id == member_id)
            .unwrap()
    })?;
    click(handle, ("tab", member), cx)?;
    let index = inspect(handle, entity, cx, |this, _, _| {
        tab_groups::groups(&this.tabs)
            .iter()
            .position(|value| value.borrow().id == group)
            .unwrap()
    })?;
    tab_menu(handle, 2000 + index as i64, cx).await?;
    ensure!(
        group_id(handle, entity, cx)? == group,
        "move back through native menu used the wrong group"
    );
    group_menu(handle, reference, 3, cx).await?;
    completed
        .push("cancelled-drag-is-inert-and-cross-group-drag-and-native-move-preserve-identities");

    let member = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .position(|tab| tab_groups::group_id(tab) == Some(group))
            .unwrap()
    })?;
    click(handle, ("tab", member), cx)?;
    let closed_id = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    click(handle, ("close-tab", closed_id), cx)?;
    key(handle, "cmd-shift-t", cx)?;
    ensure!(
        group_id(handle, entity, cx)? == group
            && inspect(handle, entity, cx, |this, _, _| this.tab().id)? != closed_id,
        "closed tab did not restore group with a fresh identity"
    );
    group_menu(handle, group, 2, cx).await?;
    ensure!(
        group_id(handle, entity, cx)? == group && ids(handle, entity, cx)?.len() == 4,
        "new tab in group used the wrong membership"
    );
    let new_tab_page = inspect(handle, entity, cx, |this, _, _| {
        (this.page, this.tab().home)
    })?;
    ensure!(
        new_tab_page == (Page::Home, true),
        "in-group new tab ignored the default Home preference: {new_tab_page:?}"
    );
    // 视觉夹具只显示本次合成目录，不采集真实个人目录。
    go(handle, entity, root, cx).await?;
    completed.push("group-member-close-reopen-keeps-membership-and-in-group-new-tab-is-explicit");

    click(handle, "vertical-tabs-collapse", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        settings_controls::bounds(handle, "vertical-tabs")?
            .size
            .width
            == px(88.),
        "compact rail is not 88dp"
    );
    ensure!(
        settings_controls::bounds(
            handle,
            format!(
                "vertical-tab-title-{}",
                inspect(handle, entity, cx, |this, _, _| this.tabs[0].id)?
            )
        )?
        .size
        .width
            > px(0.),
        "compact rail hid the tab title instead of showing its first character"
    );
    polish::capture(handle, "vertical-tabs-compact", cx)?;
    click(handle, "vertical-tabs-collapse", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    for (dark, width, height, capture) in [
        (false, 1200., 800., "vertical-tabs-light"),
        (true, 900., 600., "vertical-tabs-dark-narrow"),
    ] {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.set_setting("mode", if dark { "dark" } else { "light" }.into(), cx);
                this.sidebar_visible = false;
            });
            window.resize(size(px(width), px(height)));
        })?;
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 30).await?;
        polish::capture(handle, capture, cx)?;
    }
    completed.push("adjustable-rail-width-and-compact-first-character-remain-readable");

    // 整组从原源窗口移动到新窗口，再从原菜单并回；不重建浏览会话。
    let expected = ids(handle, entity, cx)?;
    let members = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .filter(|tab| tab_groups::group_id(tab) == Some(group))
            .map(|tab| tab.id)
            .collect::<Vec<_>>()
    })?;
    group_menu(handle, group, 4, cx).await?;
    let (other, other_entity) = tab_windows::windows(cx)
        .into_iter()
        .find(|(window, _)| window.window_id() != handle.window_id())
        .context("group detach did not create a window")?;
    ensure!(
        ids(other, &other_entity, cx)? == members,
        "group detach did not move the original members"
    );
    ensure!(
        inspect(other, &other_entity, cx, |this, _, _| this
            .tabs
            .iter()
            .all(|tab| tab_groups::group_id(tab) == Some(group)))?,
        "group metadata was lost across windows"
    );
    native_menus::interact(other, Some(1000), cx, |cx| {
        click(other, "tab-window-menu", cx)
    })
    .await?;
    let mut restored = ids(handle, entity, cx)?;
    restored.sort_unstable();
    let mut expected = expected;
    expected.sort_unstable();
    ensure!(
        restored == expected,
        "merge did not preserve all tab identities"
    );
    completed
        .push("whole-group-detach-and-window-merge-preserve-tab-identities-and-group-metadata");

    group_menu(handle, group, 3, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tabs
            .iter()
            .all(|tab| tab.group.is_none()))?,
        "ungroup removed tabs or left membership"
    );
    click(handle, "toggle-vertical-tabs", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .settings
            .bool("verticalTabs"))?,
        "horizontal mode did not restore"
    );
    completed.push("ungroup-keeps-all-tabs-and-horizontal-layout-restores-without-file-effects");
    // 长列表也从实际设置入口切换，不将旧垂直滚动带到水平轴。
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, _| {
            for _ in 0..18 {
                this.tabs
                    .push(crate::state::Tab::new(aether_core::Location::Local(
                        root.to_owned(),
                    )));
            }
        });
    })?;
    click(handle, "toggle-vertical-tabs", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    zoom::scroll(
        handle,
        settings_controls::bounds(handle, "vertical-tabs")?.center(),
        ScrollDelta::Pixels(point(px(0.), px(-240.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab_ui
            .scroll
            .offset()
            .y
            < px(-80.))?,
        "long vertical tab list did not scroll: offset/max/viewport={:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.tab_ui.scroll.offset(),
            this.tab_ui.scroll.max_offset(),
            this.tab_ui.scroll.bounds(),
        ))?
    );
    key(handle, "cmd-,", cx)?;
    click(handle, "settings-search", cx)?;
    text(handle, "verticalTabs", cx)?;
    click(handle, "settings-search-hit-verticalTabs", cx)?;
    polish::frames(handle, cx, 15).await?;
    click(handle, "verticalTabs", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .settings
            .bool("verticalTabs")
            && this.tab_ui.scroll.offset().y == px(0.))?,
        "settings layout toggle retained the old vertical scroll axis"
    );
    completed.push("long-tab-list-scroll-and-settings-layout-toggle-use-one-geometry-owner");
    Ok(())
}
