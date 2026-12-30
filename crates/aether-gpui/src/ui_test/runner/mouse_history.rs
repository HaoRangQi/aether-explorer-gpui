use super::*;
use aether_core::{
    Location,
    skin_plugins::{SkinRegistry, default_package},
};

pub(super) async fn side_button(
    handle: AnyWindowHandle,
    direction: NavigationDirection,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    polish::move_pointer(handle, position, cx)?;
    let button = MouseButton::Navigate(direction);
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    // 按下与抬起跨帧，确认同一次侧键只导航一步。
    polish::frames(handle, cx, 4).await?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    polish::frames(handle, cx, 4).await
}

async fn at_path(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "mouse history path", |this| {
        this.local_directory().as_deref() == Some(path)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await
}

fn history(this: &Explorer) -> (Location, Vec<Location>, usize) {
    (
        this.tab().pane().location.clone(),
        this.tab().browser().navigation.history.clone(),
        this.tab().browser().navigation.history_index,
    )
}

async fn blocked(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = inspect(handle, entity, cx, |this, _, _| history(this))?;
    ensure!(!inspect(handle, entity, cx, |this, window, cx| {
        this.navigation_shortcuts_allowed(window, cx)
    })?);
    for direction in [NavigationDirection::Back, NavigationDirection::Forward] {
        side_button(handle, direction, position, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| history(this))? == before,
            "side button navigated through an editing or modal boundary"
        );
    }
    Ok(())
}

async fn input_boundaries(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    position: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-l", cx)?;
    blocked(handle, entity, position, cx).await?;
    key(handle, "escape", cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, "child", cx)?;
    wait(handle, entity, cx, "search before side button", |this| {
        this.tab().browser().query == "child"
    })
    .await?;
    blocked(handle, entity, position, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .tab()
        .browser()
        .query
        == "child")?);
    click(handle, "clear-search", cx)?;
    for boundary in 0..4 {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                match boundary {
                    0 => this.dialog = Some(Dialog::NewFolder),
                    1 => this.plugin_workbench.commands_open = true,
                    2 => this.plugin_workbench.result_open = true,
                    _ => this.page = Page::Settings,
                }
                this.workspace_focus.focus(window, cx);
                cx.notify();
            });
        })?;
        blocked(handle, entity, position, cx).await?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.dialog = None;
                this.plugin_workbench.commands_open = false;
                this.plugin_workbench.result_open = false;
                this.page = Page::Files;
                this.focus.focus(window, cx);
                cx.notify();
            });
        })?;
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
    std::fs::write(
        root.join("move-target/other.txt"),
        "mouse history fixture\n",
    )?;
    let mut registry = inspect(handle, entity, cx, |this, _, _| {
        SkinRegistry::from_settings(&this.settings)
    })?;
    registry.install(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../plugins/skins/mulan.json"
    )))?;
    for skin in [default_package().id.as_str(), "new.mulan"] {
        registry.select(skin)?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.set_setting("skinPlugins", serde_json::to_value(&registry).unwrap(), cx);
                this.new_tab(Location::Local(root.to_owned()), window, cx);
                this.focus.focus(window, cx);
                cx.notify();
            });
        })?;
        at_path(handle, entity, root, cx).await?;
        settings_controls::saved(handle, entity, cx).await?;
        let tabs = inspect(handle, entity, cx, |this, _, _| {
            this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>()
        })?;
        let destination = root.join("destination");
        let other = root.join("move-target");
        go(handle, entity, &destination, cx).await?;
        go(handle, entity, &other, cx).await?;
        let position = handle.update(cx, |_, window, _| {
            let viewport = window.viewport_size();
            point(viewport.width * 0.6, viewport.height * 0.6)
        })?;
        for (direction, path) in [
            (NavigationDirection::Back, destination.as_path()),
            (NavigationDirection::Back, root),
            (NavigationDirection::Back, root),
            (NavigationDirection::Forward, destination.as_path()),
            (NavigationDirection::Forward, other.as_path()),
            (NavigationDirection::Forward, other.as_path()),
        ] {
            side_button(handle, direction, position, cx).await?;
            at_path(handle, entity, path, cx).await?;
        }
        ensure!(inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .browser()
            .navigation
            .history
            .len()
            == 3)?);
        completed.push(if skin == "new.mulan" {
            "mulan-side-buttons-single-step-and-boundaries"
        } else {
            "classic-side-buttons-single-step-and-boundaries"
        });
        key(handle, "cmd-[", cx)?;
        at_path(handle, entity, &destination, cx).await?;
        side_button(handle, NavigationDirection::Forward, position, cx).await?;
        at_path(handle, entity, &other, cx).await?;
        side_button(handle, NavigationDirection::Back, position, cx).await?;
        at_path(handle, entity, &destination, cx).await?;
        go(handle, entity, root, cx).await?;
        side_button(handle, NavigationDirection::Forward, position, cx).await?;
        at_path(handle, entity, root, cx).await?;
        ensure!(inspect(handle, entity, cx, |this, _, _| {
            this.tab().browser().navigation.history
                == [root, &destination, root].map(|path| Location::Local(path.to_owned()))
                && this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>() == tabs
        })?);
        completed.push(if skin == "new.mulan" {
            "mulan-side-buttons-share-history-truncate-forward-keep-tabs"
        } else {
            "classic-side-buttons-share-history-truncate-forward-keep-tabs"
        });
        go(handle, entity, &destination, cx).await?;
        go(handle, entity, &other, cx).await?;
        side_button(handle, NavigationDirection::Back, position, cx).await?;
        at_path(handle, entity, &destination, cx).await?;
        input_boundaries(handle, entity, position, cx).await?;
        completed.push(if skin == "new.mulan" {
            "mulan-side-buttons-respect-input-modal-and-page-boundaries"
        } else {
            "classic-side-buttons-respect-input-modal-and-page-boundaries"
        });
        click(handle, "dual-layout", cx)?;
        wait(handle, entity, cx, "dual mouse history", |this| {
            this.tab().is_dual()
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|pane| pane.loading == LoadState::Ready)
        })
        .await?;
        let left = inspect(handle, entity, cx, |this, _, _| {
            (
                this.tab().panes[0].location.clone(),
                this.tab().browser_for(0).navigation.history.clone(),
            )
        })?;
        click(handle, ("dual-pane-header", 1usize), cx)?;
        go(handle, entity, &other, cx).await?;
        // 指针即使悬在左栏，侧键仍控制已激活的右栏。
        let inactive = settings_controls::bounds(handle, ("dual-pane-header", 0usize))?.center();
        side_button(handle, NavigationDirection::Back, inactive, cx).await?;
        at_path(handle, entity, &destination, cx).await?;
        side_button(handle, NavigationDirection::Forward, inactive, cx).await?;
        at_path(handle, entity, &other, cx).await?;
        ensure!(inspect(handle, entity, cx, |this, _, _| {
            this.tab().active_pane() == 1
                && this.tab().panes[0].location == left.0
                && this.tab().browser_for(0).navigation.history == left.1
                && this.tabs.iter().map(|tab| tab.id).collect::<Vec<_>>() == tabs
        })?);
        polish::capture(handle, &format!("mouse-history-{skin}"), cx)?;
        completed.push(if skin == "new.mulan" {
            "mulan-side-buttons-only-navigate-active-pane"
        } else {
            "classic-side-buttons-only-navigate-active-pane"
        });
    }
    Ok(())
}
