use super::*;
use std::collections::BTreeSet;

pub(super) fn check(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane: usize,
    name: &str,
    modifiers: Modifiers,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let id = list_columns::check_id(handle, entity, pane, Some(name), cx)?;
    let bounds = settings_controls::bounds(handle, id)?;
    pointer(handle, bounds.center(), modifiers, 1, cx)
}

pub(super) fn expect(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    pane: usize,
    names: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    let actual = inspect(handle, entity, cx, |this, _, _| {
        let pane = &this.tab().panes[pane];
        pane.entries
            .iter()
            .filter(|entry| pane.selection.selected.contains(&entry.key))
            .map(|entry| entry.display_name.clone())
            .collect::<BTreeSet<_>>()
    })?;
    let expected = names.iter().map(|name| (*name).to_owned()).collect();
    ensure!(
        actual == expected,
        "expected {names:?}, selected {actual:?}"
    );
    Ok(())
}

fn ranges(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<()> {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let additive = Modifiers {
        platform: true,
        ..shift
    };
    let full = &["alpha.txt", "apricot.txt", "beta.txt"];
    check(handle, entity, 0, "alpha.txt", plain, cx)?;
    check(handle, entity, 0, "beta.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;
    check(handle, entity, 0, "apricot.txt", shift, cx)?;
    expect(handle, entity, 0, &["alpha.txt", "apricot.txt"], cx)?;
    check(handle, entity, 0, "alpha.txt", shift, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;

    key(handle, "escape", cx)?;
    check(handle, entity, 0, "beta.txt", plain, cx)?;
    check(handle, entity, 0, "alpha.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;
    check(handle, entity, 0, "apricot.txt", shift, cx)?;
    expect(handle, entity, 0, &["apricot.txt", "beta.txt"], cx)?;

    key(handle, "escape", cx)?;
    check(handle, entity, 0, "alpha.txt", shift, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;
    check(handle, entity, 0, "beta.txt", plain, cx)?;
    expect(handle, entity, 0, &["alpha.txt", "beta.txt"], cx)?;
    check(handle, entity, 0, "beta.txt", plain, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;
    check(handle, entity, 0, "alpha.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;

    key(handle, "escape", cx)?;
    check(handle, entity, 0, "destination", plain, cx)?;
    check(handle, entity, 0, "alpha.txt", plain, cx)?;
    check(handle, entity, 0, "beta.txt", additive, cx)?;
    expect(
        handle,
        entity,
        0,
        &["destination", "alpha.txt", "apricot.txt", "beta.txt"],
        cx,
    )?;
    check(handle, entity, 0, "beta.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "shift selection fixture", |this| {
        this.tab().pane().loading == LoadState::Ready && this.tab().pane().projected.keys.len() == 5
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let full = &["alpha.txt", "apricot.txt", "beta.txt"];
    for mode in ["cmd-1", "cmd-2", "cmd-3"] {
        go(handle, entity, root, cx).await?;
        key(handle, mode, cx)?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 8).await?;
        row(handle, entity, "alpha.txt", plain, 1, cx)?;
        expect(handle, entity, 0, &[], cx)?;
        let alpha = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
        let beta = list_columns::check_id(handle, entity, 0, Some("beta.txt"), cx)?;
        list_columns::checkbox_state(handle, &alpha, "False", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .tab()
                .pane()
                .selection
                .focused
                .as_ref()
                == this
                    .tab()
                    .pane()
                    .entries
                    .iter()
                    .find(|entry| entry.display_name == "alpha.txt")
                    .map(|entry| &entry.key))?,
            "single-click did not focus alpha.txt"
        );
        let bounds = settings_controls::bounds(handle, alpha.clone())?;
        ensure!(
            bounds.size == size(px(18.), px(18.)),
            "oversized checkbox: {bounds:?}"
        );
        let outside = point(bounds.right() + px(2.), bounds.center().y);
        pointer(handle, outside, plain, 1, cx)?;
        theme_menus::right_click(handle, outside, cx).await?;
        list_columns::checkbox_state(handle, &alpha, "False", cx)?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 4).await?;
        check(handle, entity, 0, "alpha.txt", plain, cx)?;
        expect(handle, entity, 0, &["alpha.txt"], cx)?;
        row(handle, entity, "beta.txt", plain, 1, cx)?;
        row(handle, entity, "beta.txt", shift, 1, cx)?;
        row(
            handle,
            entity,
            "beta.txt",
            Modifiers {
                platform: true,
                ..plain
            },
            1,
            cx,
        )?;
        expect(handle, entity, 0, &["alpha.txt"], cx)?;
        list_columns::checkbox_state(handle, &alpha, "True", cx)?;
        list_columns::checkbox_state(handle, &beta, "False", cx)?;
        check(handle, entity, 0, "beta.txt", plain, cx)?;
        expect(handle, entity, 0, &["alpha.txt", "beta.txt"], cx)?;
        key(handle, "escape", cx)?;
        ranges(handle, entity, cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.tab().panes.len() == 1 && this.local_directory().as_deref() == Some(root)
            })?,
            "checkbox range navigated a directory"
        );
        polish::move_pointer(handle, point(px(800.), px(20.)), cx)?;
        polish::capture(handle, &format!("shift-selection-{mode}"), cx)?;
        completed.push(match mode {
            "cmd-1" => "list-checkbox-shift-extends-contracts-reverses-and-preserves-plain-and-cmd-toggles",
            "cmd-2" => "grid-checkbox-shift-extends-contracts-reverses-and-preserves-plain-and-cmd-toggles",
            _ => "miller-checkbox-shift-extends-contracts-reverses-and-preserves-plain-and-cmd-toggles",
        });
    }

    key(handle, "cmd-1", cx)?;
    key(handle, "escape", cx)?;
    row(handle, entity, "alpha.txt", plain, 1, cx)?;
    check(handle, entity, 0, "beta.txt", shift, cx)?;
    expect(handle, entity, 0, &["beta.txt"], cx)?;
    row(handle, entity, "alpha.txt", plain, 1, cx)?;
    key(handle, "escape", cx)?;
    expect(handle, entity, 0, &[], cx)?;
    check(handle, entity, 0, "alpha.txt", plain, cx)?;
    row(handle, entity, "beta.txt", shift, 1, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;
    check(handle, entity, 0, "beta.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;
    key(handle, "shift-up", cx)?;
    expect(handle, entity, 0, &["alpha.txt", "apricot.txt"], cx)?;
    completed.push("only-checkbox-body-toggles-and-rows-do-not-move-range-anchor");

    key(handle, "escape", cx)?;
    check(handle, entity, 0, "destination", plain, cx)?;
    check(handle, entity, 0, "beta.txt", shift, cx)?;
    expect(
        handle,
        entity,
        0,
        &[
            "destination",
            "move-target",
            "alpha.txt",
            "apricot.txt",
            "beta.txt",
        ],
        cx,
    )?;
    let header = list_columns::check_id(handle, entity, 0, None, cx)?;
    click(handle, header.clone(), cx)?;
    expect(handle, entity, 0, &[], cx)?;
    click(handle, header, cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .selected()
        .len()
        == 5)?);
    completed.push("folder-file-range-and-header-select-all-remain-consistent");

    key(handle, "escape", cx)?;
    key(handle, "cmd-f", cx)?;
    text(handle, ".txt", cx)?;
    wait(handle, entity, cx, "filtered range", |this| {
        this.tab().browser().query == ".txt" && this.tab().pane().projected.keys.len() == 3
    })
    .await?;
    click(handle, "list-heading-0-name", cx)?;
    wait(handle, entity, cx, "descending range", |this| {
        this.tab().browser().descending
    })
    .await?;
    check(handle, entity, 0, "beta.txt", plain, cx)?;
    check(handle, entity, 0, "alpha.txt", shift, cx)?;
    expect(handle, entity, 0, full, cx)?;
    check(handle, entity, 0, "apricot.txt", shift, cx)?;
    expect(handle, entity, 0, &["apricot.txt", "beta.txt"], cx)?;
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "unfiltered range", |this| {
        this.tab().pane().projected.keys.len() == 5
    })
    .await?;
    completed.push("shift-range-uses-filtered-and-descending-visible-order");

    row(handle, entity, "alpha.txt", plain, 1, cx)?;
    key(handle, "escape", cx)?;
    expect(handle, entity, 0, &[], cx)?;
    check(handle, entity, 0, "alpha.txt", plain, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual pane shift range", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    check(handle, entity, 1, "alpha.txt", plain, cx)?;
    check(handle, entity, 1, "beta.txt", shift, cx)?;
    expect(handle, entity, 0, &["alpha.txt"], cx)?;
    expect(handle, entity, 1, full, cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .tab()
        .active_pane()
        == 1)?);
    polish::capture(handle, "shift-selection-dual-pane", cx)?;
    completed.push("checkbox-range-activates-only-its-own-pane-and-keeps-other-selection");
    Ok(())
}
