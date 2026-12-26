use super::{
    plugin_rows::present,
    polish::{capture, frames, system_reduce_motion},
    settings_controls::bounds,
    *,
};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "motion fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let _motion = system_reduce_motion(handle, false, cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    entity.update(cx, |this, cx| {
        this.set_setting("mode", json!("light"), cx);
        this.show_preview = false;
        cx.notify();
    });
    frames(handle, cx, 16).await?;
    // 首次运行的权限提示不能占用后续通知的首次挂载。
    entity.update(cx, |this, cx| this.dismiss_notice(cx));
    draw(handle, cx)?;
    preview(handle, entity, cx).await?;
    completed.push("preview-slides-once-fixed-viewport-and-immediate-keyboard-interruption");
    task_panel(handle, entity, false, cx).await?;
    completed.push("task-panel-enters-from-its-toolbar-anchor");
    notice(handle, entity, cx).await?;
    completed.push("notice-rises-once-replacement-keeps-dismiss-target");
    dual_and_reduced(handle, entity, completed, cx).await
}

async fn preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-i", cx)?;
    let start = bounds(handle, "preview-panel")?;
    let viewport = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    frames(handle, cx, 1).await?;
    let during = bounds(handle, "preview-panel")?;
    capture(handle, "preview-entering", cx)?;
    frames(handle, cx, 14).await?;
    let end = bounds(handle, "preview-panel")?;
    ensure!(
        start.left() > during.left()
            && during.left() > end.left()
            && start.size == end.size
            && end.size.width == px(336.),
        "preview frames: {start:?} -> {during:?} -> {end:?}"
    );
    ensure!(
        viewport
            == inspect(handle, entity, cx, |this, _, _| *this
                .pointer
                .viewport
                .borrow())?,
        "preview entrance reflowed the viewport"
    );
    capture(handle, "preview-open", cx)?;
    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        bounds(handle, "preview-panel")? == end,
        "selection replayed the drawer"
    );
    click(handle, "close-preview", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            !this.show_preview && this.focus.is_focused(window)
        })?,
        "closing preview did not return focus to the file area"
    );
    key(handle, "cmd-i", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.show_preview)?,
        "file shortcut did not reopen preview after closing it"
    );
    ensure!(
        bounds(handle, "preview-panel")?.left() > end.left(),
        "reopening skipped the entrance"
    );
    key(handle, "cmd-i", cx)?;
    ensure!(
        !entity.read_with(cx, |this, _| this.show_preview),
        "toggle blocked mid-entrance"
    );
    click(handle, "preview-toggle", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| this.show_preview
            && this.focus.is_focused(window))?,
        "toolbar preview toggle stole file focus"
    );
    let reduced = system_reduce_motion(handle, true, cx)?;
    ensure!(
        bounds(handle, "preview-panel")? == end,
        "reducing motion did not finish the entrance"
    );
    drop(reduced);
    handle.update(cx, |_, window, _| window.refresh())?;
    draw(handle, cx)?;
    ensure!(
        !cx.update(|cx| cx.reduce_motion()) && bounds(handle, "preview-panel")? == end,
        "restoring motion replayed the entrance"
    );
    key(handle, "cmd-i", cx)?;
    ensure!(
        !present(handle, "preview-panel", cx)?,
        "shortcut failed to close toolbar preview"
    );
    Ok(())
}

async fn task_panel(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    reduced: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "transfer-manager", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.task_panel_open),
        "tasks did not open"
    );
    let top = bounds(handle, "tasks-empty")?.top();
    frames(handle, cx, 14).await?;
    let settled = bounds(handle, "tasks-empty")?.top();
    ensure!(
        if reduced {
            top == settled
        } else {
            top < settled && settled - top <= px(7.)
        },
        "tasks (reduced={reduced}): {top:?} -> {settled:?}"
    );
    if !reduced {
        capture(handle, "tasks-open", cx)?;
    }
    key(handle, "escape", cx)?;
    ensure!(
        !entity.read_with(cx, |this, _| this.task_panel_open),
        "Escape did not close tasks"
    );
    Ok(())
}

async fn notice(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| this.show_notice("已复制路径".into(), cx));
    draw(handle, cx)?;
    let first = bounds(handle, "notice-toast")?;
    frames(handle, cx, 14).await?;
    let last = bounds(handle, "notice-toast")?;
    ensure!(
        first.top() > last.top() && first.size == last.size,
        "notice: {first:?} -> {last:?}"
    );
    entity.update(cx, |this, cx| this.show_notice("已复制路径".into(), cx));
    draw(handle, cx)?;
    ensure!(
        bounds(handle, "notice-toast")? == last,
        "notice replacement replayed the entrance"
    );
    click(handle, "dismiss-notice", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.notice.current.is_none()),
        "replacement did not dismiss"
    );
    Ok(())
}

// 从合成后的画面读取表头上内边距，避开文字、边框和被遮挡的背景层。
fn header_colors(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<[[u8; 4]; 2]> {
    handle.update(cx, |_, window, _| {
        let frame = window.render_to_image()?;
        let scale = window.scale_factor();
        let sample = |index: usize| {
            let header = bounds(handle, ("dual-pane-header", index))?;
            let x = (f32::from(header.center().x) * scale) as u32;
            let y = (f32::from(header.top() + px(4.)) * scale) as u32;
            frame
                .get_pixel_checked(x, y)
                .map(|pixel| pixel.0)
                .context("pane header is offscreen")
        };
        Ok([sample(0)?, sample(1)?])
    })?
}

async fn dual_and_reduced(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    frames(handle, cx, 24).await?;
    click(handle, "dual-layout", cx)?;
    frames(handle, cx, 8).await?;
    let left = header_colors(handle, cx)?;
    ensure!(left[0] != left[1], "active pane has no emphasis: {left:?}");
    let right = [left[1], left[0]];
    click(handle, ("dual-pane-header", 1usize), cx)?;
    draw(handle, cx)?;
    let during = header_colors(handle, cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser) == 1
            && during != left
            && during != right,
        "focus must change before header colors settle: {left:?} -> {during:?}"
    );
    click(handle, ("dual-pane-header", 0usize), cx)?;
    frames(handle, cx, 14).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser) == 0
            && header_colors(handle, cx)? == left,
        "reversing focus lost the left pane"
    );
    capture(handle, "dual-dark-left", cx)?;
    completed.push("dual-focus-immediate-header-colors-interpolate-and-reverse");
    let _reduced = system_reduce_motion(handle, true, cx)?;
    click(handle, ("dual-pane-header", 1usize), cx)?;
    let reduced = header_colors(handle, cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser) == 1 && reduced == right,
        "expected immediate emphasis {right:?} with reduced motion, got {reduced:?}"
    );
    capture(handle, "dual-dark-right", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "dual-layout", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| !this.tab().is_dual()
            && this.focus.is_focused(window))?,
        "leaving dual layout did not return focus to files"
    );
    key(handle, "cmd-i", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.show_preview) && present(handle, "preview-panel", cx)?,
        "narrow preview did not mount"
    );
    entity.update(cx, |this, cx| this.show_notice("已复制路径".into(), cx));
    draw(handle, cx)?;
    let immediate = (
        bounds(handle, "preview-panel")?,
        bounds(handle, "notice-toast")?,
    );
    frames(handle, cx, 14).await?;
    ensure!(
        immediate
            == (
                bounds(handle, "preview-panel")?,
                bounds(handle, "notice-toast")?
            ),
        "reduced motion moved the drawer or toast"
    );
    capture(handle, "narrow-reduced", cx)?;
    task_panel(handle, entity, true, cx).await?;
    completed.push("narrow-dark-reduced-motion-settles-both-panels-notice-and-focus-immediately");
    Ok(())
}
