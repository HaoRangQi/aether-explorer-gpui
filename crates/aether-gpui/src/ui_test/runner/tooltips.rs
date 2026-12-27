use super::*;

fn tooltip_count(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<usize> {
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("tooltip regression requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    Ok(tree["nodes"]
        .as_object()
        .context("AX tree has no nodes")?
        .values()
        .filter(|node| node["aria"]["role"] == "Tooltip")
        .count())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "tooltip fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    toolbar_layout::show_all(handle, entity, cx).await?;
    for (id, capture) in [
        ("open-terminal", "terminal-tooltip"),
        ("tag-files", "disabled-tag-tooltip"),
        ("more-actions", "menu-tooltip"),
    ] {
        polish::move_pointer(handle, point(px(900.), px(20.)), cx)?;
        // Let the Material exit spring settle before testing the next trigger.
        polish::frames(handle, cx, 24).await?;
        ensure!(
            tooltip_count(handle, cx)? == 0,
            "tooltip stayed after leaving"
        );
        let bounds = super::super::BOUNDS
            .with(|all| {
                all.borrow()
                    .get(&(handle.window_id(), ElementId::from(id)))
                    .copied()
            })
            .context("tooltip trigger has no bounds")?;
        let started = Instant::now();
        polish::move_pointer(handle, bounds.center(), cx)?;
        cx.background_executor()
            .timer(Duration::from_millis(200))
            .await;
        draw(handle, cx)?;
        draw(handle, cx)?;
        ensure!(
            tooltip_count(handle, cx)? == 1,
            "{id} tooltip did not appear within 200 ms"
        );
        let after = super::super::BOUNDS.with(|all| {
            all.borrow()
                .get(&(handle.window_id(), ElementId::from(id)))
                .copied()
        });
        ensure!(after == Some(bounds), "tooltip changed button layout");
        eprintln!(
            "AETHER_TOOLTIP {id} visible_by_ms={}",
            started.elapsed().as_millis()
        );
        polish::capture(handle, capture, cx)?;
        completed.push(capture);
    }
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 24).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.more_menu)?,
        "tooltip blocked menu activation"
    );
    ensure!(
        tooltip_count(handle, cx)? == 0,
        "tooltip covered the opened menu"
    );
    completed.push("press-dismisses-tooltip-and-opens-menu");
    Ok(())
}
