use super::*;
use crate::state::layout::GridRow;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 8).await?;
    let (pane_id, headers, keys) = inspect(handle, entity, cx, |this, _, _| {
        let pane = this.tab().pane();
        let layout = pane.grid_layout.as_ref().unwrap();
        (
            pane.id,
            layout
                .rows
                .iter()
                .enumerate()
                .filter_map(|(index, row)| matches!(row, GridRow::Header(_)).then_some(index))
                .collect::<Vec<_>>(),
            pane.projected.keys.clone(),
        )
    })?;
    ensure!(
        headers.len() == 2 && keys.len() == 3,
        "grouped grid lost its directory sections"
    );
    for row in headers {
        let header = settings_controls::bounds(handle, format!("grid-group-{pane_id}-{row}"))?;
        ensure!(
            header.size.height >= px(28.) && header.size.height < px(60.),
            "directory header occupies a card-sized row: {header:?}"
        );
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().mode() == ViewMode::Grid
                && this.tab().pane().uses_grouped_grid()
                && keys.iter().all(|key| {
                    this.pointer
                        .rows
                        .borrow()
                        .contains_key(&(pane_id, key.clone()))
                })
        })?,
        "directory groups fell back to list view or hid their cards"
    );
    let first_card = inspect(handle, entity, cx, |this, _, _| {
        this.pointer.rows.borrow()[&(pane_id, keys[0].clone())].center()
    })?;
    pointer(handle, first_card, Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| {
            this.focus.is_focused(window)
                && this.tab().pane().selection.focused.as_ref() == Some(&keys[0])
        })?,
        "clicking the first grouped card did not focus the file pane"
    );
    key(handle, "home", cx)?;
    key(handle, "down", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().selection.focused.as_ref() == Some(&keys[1])
        })?,
        "down skipped the first card of the next directory group"
    );
    key(handle, "shift-right", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().selection.selected.len() == 2
                && this.tab().pane().selection.selected.contains(&keys[1])
                && this.tab().pane().selection.selected.contains(&keys[2])
        })?,
        "range selection included a header or skipped a grouped card"
    );
    let (start, end) = inspect(handle, entity, cx, |this, _, _| {
        let first = this.pointer.rows.borrow()[&(pane_id, keys[1].clone())];
        (
            point(first.left() - px(6.), first.top() + px(8.)),
            point(first.right() - px(8.), first.bottom() - px(8.)),
        )
    })?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: start,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .pointer
            .marquee
            .is_some())?,
        "dragging from the grouped grid gutter did not start a marquee"
    );
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: end,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: end,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.dialog.is_none()
                && this.tab().pane().selection.selected.len() == 1
                && this.tab().pane().selection.selected.contains(&keys[1])
        })?,
        "marquee hit coordinates did not account for directory headers"
    );
    polish::capture(handle, "types-global-grid-directory-groups", cx)?;
    key(handle, "end", cx)?;
    key(handle, "+", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.pointer
                .rows
                .borrow()
                .contains_key(&(pane_id, keys[2].clone()))
                && this.tab().pane().selection.focused.as_ref() == Some(&keys[2])
        })?,
        "grid zoom lost the focused entry behind a directory header"
    );
    key(handle, "-", cx)?;
    key(handle, "cmd-1", cx)?;
    completed
        .push("global-grid-keeps-short-directory-headers-card-navigation-marquee-and-zoom-anchor");
    Ok(())
}
