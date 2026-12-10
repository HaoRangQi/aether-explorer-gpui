//! Dock 和菜单栏复用的动作链，包括所有窗口关闭后的重新打开。
use super::*;
use crate::{app::NewWindow, views::native::GoDownloads};

async fn reopen(
    action: &dyn Action,
    cx: &mut AsyncApp,
) -> Result<(AnyWindowHandle, Entity<Explorer>)> {
    for (window, _) in tab_windows::windows(cx) {
        window.update(cx, |_, window, _| window.remove_window())?;
    }
    ensure!(
        cx.update(|cx| cx.windows().is_empty()),
        "fixture windows remained open"
    );
    // 原生主窗口在关闭消息处理后才清空；与用户关闭后再打开菜单的顺序一致。
    let closed = Instant::now() + Duration::from_secs(3);
    while cx.update(|cx| cx.active_window().is_some()) {
        ensure!(
            Instant::now() < closed,
            "native main window remained after all GPUI windows closed"
        );
        cx.background_executor()
            .timer(Duration::from_millis(16))
            .await;
    }
    cx.update(|cx| cx.dispatch_action(action));
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if let Some(window) = tab_windows::windows(cx).into_iter().next() {
            return Ok(window);
        }
        ensure!(
            Instant::now() < deadline,
            "menu action did not reopen a window"
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
    }
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for enabled in [false, true, false] {
        entity.update(cx, |this, cx| {
            this.set_setting("enablePermanentDelete", enabled.into(), cx)
        });
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 4).await?;
        // AppKit 校验会重新借用 App，必须在 GPUI update 边界外调用。
        let actual = aether_platform::menu::testing::application_menu_enabled(&crate::i18n::tr(
            "永久删除…",
        ))?;
        ensure!(
            actual == Some(enabled),
            "AppKit validation changed permanent-delete availability: expected {enabled}, got {actual:?}"
        );
    }
    completed
        .push("appkit-validation-keeps-permanent-delete-disabled-until-the-preference-is-enabled");
    let before = tab_windows::windows(cx).len();
    handle.update(cx, |_, window, cx| {
        window.dispatch_action(Box::new(NewWindow), cx)
    })?;
    wait(handle, entity, cx, "menu source window ready", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::frames(handle, cx, 8).await?;
    let windows = tab_windows::windows(cx);
    ensure!(
        windows.len() == before + 1,
        "New window action did not create exactly one window"
    );
    let (other, other_entity) = windows
        .into_iter()
        .find(|(window, _)| *window != handle)
        .context("menu-created window was not registered")?;
    other.update(cx, |_, window, cx| {
        window.dispatch_action(Box::new(GoDownloads), cx)
    })?;
    let downloads = inspect(other, &other_entity, cx, |this, _, _| {
        this.paths.home.join("Downloads")
    })?;
    wait(
        other,
        &other_entity,
        cx,
        "Go Downloads menu action",
        |this| this.tab().pane().location == aether_core::Location::Local(downloads.clone()),
    )
    .await?;
    completed.push("dock-shared-new-window-and-go-downloads-actions");

    for action in [&NewWindow as &dyn Action, &crate::app::NewTab] {
        let (window, explorer) = reopen(action, cx).await?;
        wait(
            window,
            &explorer,
            cx,
            "new window after all windows close",
            |this| !this.tabs.is_empty(),
        )
        .await?;
        ensure!(
            tab_windows::windows(cx).len() == 1,
            "new action created duplicate windows"
        );
    }
    completed.push("dock-new-window-and-new-tab-reopen-once-with-no-existing-window");

    let (window, explorer) = reopen(&GoDownloads, cx).await?;
    wait(
        window,
        &explorer,
        cx,
        "Downloads after all windows close",
        |this| this.tab().pane().location == aether_core::Location::Local(downloads.clone()),
    )
    .await?;
    let (window, explorer) = reopen(&crate::app::ShowQuickJump, cx).await?;
    wait(
        window,
        &explorer,
        cx,
        "Quick jump after all windows close",
        |this| this.dialog == Some(Dialog::QuickJump),
    )
    .await?;
    completed.push("dock-location-and-quick-jump-reopen-usable-windows");

    let (reopened, reopened_entity) = reopen(&crate::app::ShowSettings, cx).await?;
    wait(
        reopened,
        &reopened_entity,
        cx,
        "settings in reopened window",
        |this| this.page == Page::Settings,
    )
    .await?;
    completed.push("dock-settings-action-reopens-a-usable-window-after-all-windows-close");
    polish::capture(reopened, "dock-reopened-settings", cx)?;
    Ok(())
}
