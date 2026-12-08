use super::*;
use aether_platform::menu::testing as menu;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn button(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    use aether_platform::window_drag::{self as native, testing::PointerPhase};
    draw(handle, cx)?;
    let bounds = super::super::BOUNDS
        .with(|all| {
            all.borrow()
                .get(&(handle.window_id(), ElementId::from("tab-window-menu")))
                .copied()
        })
        .context("native ellipsis button not rendered")?;
    handle.update(cx, |_, window, _| -> Result<()> {
        let view = crate::views::tabs::ns_view(window).unwrap();
        let origin = unsafe { native::view_geometry(view) }?.content;
        let point = native::ScreenPoint {
            x: origin.x + f32::from(bounds.center().x),
            y: origin.y + f32::from(bounds.center().y),
        };
        unsafe {
            native::testing::post_pointer(view, point, PointerPhase::Down)?;
            native::testing::post_pointer(view, point, PointerPhase::Up)?;
        }
        Ok(())
    })??;
    Ok(())
}

pub(super) async fn interact(
    handle: AnyWindowHandle,
    action: Option<i64>,
    cx: &mut AsyncApp,
    open: impl FnOnce(&mut AsyncApp) -> Result<()>,
) -> Result<Vec<(i64, bool)>> {
    handle.update(cx, |_, window, cx| {
        cx.activate(true);
        window.activate_window();
    })?;
    polish::frames(handle, cx, 12).await?;
    let done = Rc::new(Cell::new(None));
    let result = done.clone();
    let entries = Rc::new(RefCell::new(vec![]));
    let snapshot = entries.clone();
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(700))
            .await;
        // Runs while NSMenu tracks, after the production 250ms status poll.
        let live = handle.update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            menu::is_open()
        });
        *snapshot.borrow_mut() = menu::entries();
        let selected = menu::finish(action);
        if !live.as_ref().is_ok_and(|open| *open) || !selected {
            eprintln!(
                "native menu probe: live={live:?}, selected={selected}, action={action:?}, entries={:?}",
                snapshot.borrow()
            );
        }
        result.set(Some(live.is_ok_and(|open| open) && selected));
    })
    .detach();
    open(cx)?;
    for _ in 0..100 {
        if let Some(success) = done.get() {
            ensure!(
                success,
                "native menu was absent, blocked GPUI, or lost its action"
            );
            for _ in 0..100 {
                if !menu::is_open() {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(20))
                    .await;
            }
            for _ in 0..4 {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                // 合并动作可以在让出执行权时关闭源窗；每次等待后再检查。
                if handle.update(cx, |_, _, _| ()).is_err() {
                    break;
                }
                draw(handle, cx)?;
            }
            ensure!(!menu::is_open(), "native menu remained after dismissal");
            return Ok(entries.borrow().clone());
        }
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
    anyhow::bail!("native menu interaction timed out")
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "native menu fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        cx.activate(true);
        window.activate_window();
    })?;
    polish::frames(handle, cx, 30).await?;
    key(handle, "cmd-t", cx)?;
    go(handle, entity, root, cx).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>()
    })?;
    interact(handle, None, cx, |cx| button(handle, cx)).await?;
    let after = inspect(handle, entity, cx, |this, _, _| {
        this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>()
    })?;
    ensure!(
        after == before,
        "cancelling changed tabs: {before:?} -> {after:?}"
    );
    completed.push("AppKit-ellipsis-click-remains-live-past-status-poll-and-Escape-cancels");
    for attempt in 1..=3 {
        interact(handle, None, cx, |cx| button(handle, cx))
            .await
            .with_context(|| format!("ellipsis reopen {attempt}"))?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .tabs
                .iter()
                .map(|tab| tab.id)
                .collect::<Vec<_>>())?
                == before,
            "reopening/cancelling changed tabs"
        );
    }
    completed.push("ellipsis-menu-reopens-three-times");
    let moved = inspect(handle, entity, cx, |this, _, _| this.tab().id)?;
    interact(handle, Some(1), cx, |cx| button(handle, cx)).await?;
    let (other_handle, other) = cx
        .update(|cx| {
            cx.global::<crate::views::native::Windows>()
                .0
                .iter()
                .find(|(window, _)| window.window_id() != handle.window_id())
                .and_then(|(window, entity)| entity.upgrade().map(|entity| (*window, entity)))
        })
        .context("Move to new window did not create a destination")?;
    ensure!(
        inspect(other_handle, &other, cx, |this, _, _| this.tabs.len() == 1
            && this.tab().id == moved)?,
        "new window did not receive only the selected tab"
    );
    completed.push("native-menu-moves-selected-tab-to-new-window");
    let entries = interact(handle, None, cx, |cx| button(handle, cx)).await?;
    ensure!(
        entries.contains(&(1, false))
            && entries.contains(&(100, true))
            && entries.contains(&(1000, true)),
        "single-tab disabled state or destination submenus changed: {entries:?}"
    );
    completed.push("single-tab-menu-keeps-new-window-disabled-and-destination-submenus-enabled");
    key(other_handle, "cmd-t", cx)?;
    let selected = inspect(other_handle, &other, cx, |this, _, _| this.tab().id)?;
    interact(other_handle, Some(100), cx, |cx| button(other_handle, cx)).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tabs.len() == 2
            && this.tab().id == selected)?,
        "submenu did not transfer selected tab to original window"
    );
    ensure!(
        inspect(other_handle, &other, cx, |this, _, _| this.tabs.len() == 1
            && this.tab().id == moved)?,
        "single-tab submenu moved the whole window"
    );
    completed.push("destination-submenu-moves-one-tab-and-retains-siblings");
    go(handle, entity, root, cx).await?;
    interact(handle, None, cx, |cx| {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.native_context_menu(window, cx));
        })?;
        Ok(())
    })
    .await?;
    completed.push("native-file-menu-remains-live-and-cancels");
    click(handle, "settings", cx)?;
    plugin_platform::press(handle, "menu-install:official.system-context-menu", cx)?;
    wait(handle, entity, cx, "system menu preference", |this| {
        !this.settings_saving && !this.settings_dirty
    })
    .await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("useSystemContextMenu"))?,
        "installing the menu plugin changed the menu style"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-menu-system", cx)?;
    click(handle, "settings-menu-system", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, "menu-disable:official.system-context-menu", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("useSystemContextMenu"))?,
        "disabled menu plugin retained native routing"
    );
    plugin_platform::press(handle, "menu-enable:official.system-context-menu", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-menu-system", cx)?;
    click(handle, "settings-menu-system", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    go(handle, entity, root, cx).await?;
    entity.update(cx, |this, cx| {
        this.show_preview = false;
        cx.notify();
    });
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        let selected = this.selected().pop()?;
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, selected.key))
            .copied()
    })?
    .context("native menu fixture has no selected painted row")?;
    let entries = interact(
        handle,
        Some(crate::views::file_actions::FileAction::Info as i64),
        cx,
        |cx| {
            handle.update(cx, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position: bounds.center(),
                        button: MouseButton::Right,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position: bounds.center(),
                        button: MouseButton::Right,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
            })?;
            Ok(())
        },
    )
    .await?;
    use crate::views::file_actions::FileAction;
    let positions = [
        FileAction::Copy,
        FileAction::Cut,
        FileAction::CopyTo,
        FileAction::MoveTo,
        FileAction::Duplicate,
        FileAction::AddToTray,
        FileAction::SelectAll,
    ]
    .map(|action| entries.iter().position(|(id, _)| *id == action as i64));
    ensure!(
        positions.iter().all(Option::is_some) && positions.windows(2).all(|pair| pair[0] < pair[1]),
        "native menu lost the prioritized transfer order: {entries:?}"
    );
    wait(handle, entity, cx, "native file action dispatch", |this| {
        this.show_preview
            && this
                .selected()
                .iter()
                .any(|entry| entry.display_name == "alpha.txt")
    })
    .await?;
    completed.push("system-context-right-click-dispatches-original-file-action");
    polish::capture(handle, "native-menu-after-file-action", cx)?;
    interact(handle, Some(1000), cx, |cx| button(handle, cx)).await?;
    ensure!(
        inspect(other_handle, &other, cx, |this, _, _| this.tabs.len() == 3)?,
        "merge submenu did not transfer all source tabs"
    );
    ensure!(
        handle.update(cx, |_, _, _| ()).is_err(),
        "empty source window remained after merge"
    );
    completed.push("merge-submenu-transfers-all-tabs-and-closes-empty-owner");
    Ok(())
}
