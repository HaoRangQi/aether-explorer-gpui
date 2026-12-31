//! 只用工具栏、键盘和真实文件行验证窗格排列及操作归属。
use super::*;
use crate::state::pane_layout::PaneLayout;
use settings_controls::bounds;

async fn choose(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    i: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "pane-layout-trigger", cx)?;
    polish::frames(handle, cx, 3).await?;
    click(handle, ("pane-layout", i), cx)?;
    polish::frames(handle, cx, 3).await?;
    let layout = inspect(handle, entity, cx, |this, _, _| this.tab().layout.current())?;
    ensure!(layout == PaneLayout::ALL[i], "layout {i}: got {layout:?}");
    wait(handle, entity, cx, "visible pane data", |this| {
        this.tab()
            .visible_browsers()
            .iter()
            .all(|&b| this.tab().panes[this.tab().pane_for_browser(b)].loading == LoadState::Ready)
    })
    .await?;
    Ok(())
}

fn geometry(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    i: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let panes = inspect(handle, entity, cx, |this, _, _| {
        let bounds = this.pointer.panes.borrow();
        this.tab()
            .visible_browsers()
            .iter()
            .map(|&b| bounds[&this.tab().pane_for_browser(b)])
            .collect::<Vec<_>>()
    })?;
    ensure!(panes.len() == [1, 2, 2, 4, 3, 3, 3, 3, 3, 3, 4, 4][i]);
    for (n, pane) in panes.iter().enumerate() {
        ensure!(
            pane.size.width >= px(100.) && pane.size.height >= px(40.),
            "{i} unusable: {panes:?}"
        );
        for other in &panes[..n] {
            ensure!(
                pane.left() >= other.right()
                    || pane.top() >= other.bottom()
                    || pane.right() <= other.left()
                    || pane.bottom() <= other.top(),
                "{i} overlap: {panes:?}"
            );
        }
    }
    let right = |a: usize, b: usize| panes[a].right() <= panes[b].left();
    let below = |a: usize, b: usize| panes[a].bottom() <= panes[b].top();
    let ok = match i {
        0 => true,
        1 | 9 | 10 => (1..panes.len()).all(|n| right(n - 1, n)),
        2 | 8 | 11 => (1..panes.len()).all(|n| below(n - 1, n)),
        3 => right(0, 1) && right(2, 3) && below(0, 2) && below(1, 3),
        4 => right(0, 1) && below(1, 2) && panes[0].bottom() >= panes[2].bottom() - px(1.),
        5 => below(0, 1) && right(1, 2) && panes[2].top() <= panes[0].top() + px(1.),
        6 => below(0, 1) && right(1, 2) && panes[0].right() >= panes[2].right() - px(1.),
        7 => right(0, 1) && below(1, 2) && panes[2].left() <= panes[0].left() + px(1.),
        _ => false,
    };
    ensure!(ok, "{i} orientation: {panes:?}");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "initial directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    for i in (1..12).chain([0]) {
        choose(handle, entity, i, cx).await?;
        geometry(handle, entity, i, cx)?;
        if [3, 4, 10, 11].contains(&i) {
            polish::capture(handle, &format!("layout-{i}"), cx)?;
        }
    }
    completed.push(
        "all twelve layouts match the picker and have independent non-overlapping file areas",
    );
    click(handle, "pane-layout-trigger", cx)?;
    polish::frames(handle, cx, 3).await?;
    ensure!(!plugin_rows::present(handle, "layout-recent-worksets", cx)?);
    polish::capture(handle, "layout-picker", cx)?;
    key(handle, "escape", cx)?;
    ensure!(
        !plugin_rows::present(handle, "pane-layout-grid", cx)?,
        "Escape left the layout picker open"
    );
    click(handle, "pane-layout-trigger", cx)?;
    key(handle, "down", cx)?;
    polish::capture(handle, "layout-keyboard", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().layout.current()
            == PaneLayout::LeftMain),
        "keyboard picker selection"
    );
    choose(handle, entity, 3, cx).await?;
    for (stroke, expected) in [("shift-tab", 3), ("tab", 0), ("tab", 1), ("shift-tab", 0)] {
        key(handle, stroke, cx)?;
        ensure!(
            entity.read_with(cx, |this, _| this.tab().active_browser) == expected,
            "{stroke} did not focus pane {expected}"
        );
        let current = format!("当前 · {} 栏", ['A', 'B', 'C', 'D'][expected]);
        ensure!(
            operation_guide::labels(handle, cx)?
                .iter()
                .any(|s| s.starts_with(&current)),
            "active pane not identified: {current}"
        );
    }
    dual_pane::right_click_header(handle, entity, "dual-pane-header", 3, cx).await?;
    click(handle, ("dual-pane-header", 3usize), cx)?;
    go(handle, entity, &root.join("destination"), cx).await?;
    key(handle, "cmd-2", cx)?;
    click(handle, ("dual-pane-header", 2usize), cx)?;
    key(handle, "cmd-3", cx)?;
    click(handle, ("dual-pane-header", 0usize), cx)?;
    check_files(handle, entity, &["alpha.txt"], cx)?;
    polish::capture(handle, "layout-mixed", cx)?;
    completed.push(
        "Escape, keyboard choice, bidirectional traversal, fourth directory, Miller, grid and list",
    );
    for moving in [true, false] {
        click(
            handle,
            (if moving { "dual-move" } else { "dual-copy" }, 0usize),
            cx,
        )?;
        wait(handle, entity, cx, "other panes first", |this| {
            this.transfer_target
                .draft
                .as_ref()
                .is_some_and(|d| !d.loading)
        })
        .await?;
        ensure!(entity.read_with(cx, |this, _| {
            this.transfer_target.draft.as_ref().is_some_and(|d| {
                d.moving == moving
                    && d.target.is_none()
                    && d.candidates[0].origin
                        == crate::state::transfer_target::TargetOrigin::Pane(3)
                    && d.candidates[0].path == root.join("destination")
            })
        }));
        click(handle, ("transfer-candidate", 0usize), cx)?;
        dual_pane::review(handle, entity, cx).await?;
        let source = root.file_name().unwrap().to_string_lossy();
        let route = format!("A 栏「{source}」 → D 栏「destination」");
        ensure!(
            operation_guide::labels(handle, cx)?
                .iter()
                .any(|s| s.contains(&route)),
            "missing transfer direction: {route}"
        );
        polish::capture(handle, if moving { "move-a-d" } else { "copy-a-d" }, cx)?;
        ensure!(!root.join("destination/alpha.txt").exists());
        if moving {
            click(handle, "transfer-sources-toggle", cx)?;
            polish::frames(handle, cx, 3).await?;
            ensure!(entity.read_with(cx, |this, _| {
                this.transfer_target.draft.as_ref().unwrap().expanded
            }));
            polish::capture(handle, "transfer-full-paths", cx)?;
            for path in [root.join("alpha.txt"), root.join("destination")] {
                ensure!(
                    operation_guide::labels(handle, cx)?
                        .iter()
                        .any(|s| s.contains(&path.display().to_string())),
                    "expanded transfer path missing: {}",
                    path.display()
                );
            }
            key(handle, "escape", cx)?;
            ensure!(
                root.join("alpha.txt").is_file() && !root.join("destination/alpha.txt").exists()
            );
        } else {
            dual_pane::submit(handle, entity, cx).await?;
        }
    }
    ensure!(
        std::fs::read(root.join("alpha.txt"))?
            == std::fs::read(root.join("destination/alpha.txt"))?
    );
    completed.push(
        "pane D is an explicit destination, cancelled move is inert, confirmed copy reaches D",
    );
    // 栏间隙不接收拖放；松在标题上时必须投递给标题所在栏，而非拖动起点。
    click(handle, ("dual-pane-header", 1usize), cx)?;
    let source = file_windows::source_point(handle, entity, "beta.txt", cx)?;
    let c = bounds(handle, ("dual-pane-header", 2usize))?;
    let d = bounds(handle, ("dual-pane-header", 3usize))?;
    let gap = point((c.right() + d.left()) / 2., d.center().y);
    for to in [gap, d.center()] {
        settings_controls::drag_start(handle, source, to, cx)?;
        ensure!(
            cx.update(|cx| cx.has_active_drag()),
            "pane B did not start a file drag"
        );
        settings_controls::drag_release(handle, to, cx)?;
        direct_complete(handle, entity, cx).await?;
        if to == gap {
            ensure!(
                entity.read_with(cx, |this, _| this.tab().active_browser == 1)
                    && root.join("beta.txt").is_file()
                    && !root.join("destination/beta.txt").exists(),
                "dropping in the gutter changed files or focus"
            );
        }
    }
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser == 3)
            && !root.join("beta.txt").exists()
            && std::fs::read(root.join("destination/beta.txt"))? == b"beta fixture\n",
        "header drop did not move the source from B to D"
    );
    completed.push(
        "gutter drop is inert; dragging from B to the header of D moves only the source file",
    );
    click(handle, ("dual-pane-header", 3usize), cx)?;
    choose(handle, entity, 0, cx).await?;
    key(handle, "cmd-4", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser == 3
            && this.tab().visible_browsers().len() == 4
            && this.tab().mode() == ViewMode::Grid
            && this.local_directory().as_deref()
                == Some(root.join("destination").as_path()))
    );
    completed.push("collapse and restore preserve fourth browser and view");
    workspace(handle, entity, completed, cx).await?;
    let skins = PathBuf::from(std::env::var_os("AETHER_SKIN_FIXTURES").context("Missing skins")?);
    let bytes = std::fs::read(skins.join("finder-classic.json"))?;
    let package = aether_core::skin_plugins::SkinPackage::parse(&bytes)?;
    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.install(&bytes)?;
                r.select(&package.id)
            },
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    for (w, h) in [(1200., 800.), (900., 600.)] {
        toolbar_layout::resize_to(handle, w, h, cx).await?;
        ensure!(bounds(handle, "pane-layout-trigger")?.right() <= px(w));
        click(handle, "pane-layout-trigger", cx)?;
        polish::frames(handle, cx, 4).await?;
        ensure!(settings_position::present(
            handle,
            ("layout-recent", 0usize),
            cx
        )?);
        ensure!(!settings_position::present(
            handle,
            ("layout-recent", 1usize),
            cx
        )?);
        polish::capture(handle, &format!("finder-layout-{w}"), cx)?;
        click(handle, ("pane-layout", 11usize), cx)?;
        polish::frames(handle, cx, 4).await?;
        polish::capture(handle, &format!("finder-rows-{w}"), cx)?;
        geometry(handle, entity, 11, cx)?;
        choose(handle, entity, 3, cx).await?;
        geometry(handle, entity, 3, cx)?;
    }
    completed.push("Finder skin wide and compact picker, four rows and grid");
    recent_worksets(handle, entity, completed, cx).await?;
    Ok(())
}

async fn recent_worksets(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (tab, count, skin) = entity.update(cx, |this, cx| {
        let saved = aether_core::settings::worksets::saved(&this.settings).remove(0);
        let mut rows = Vec::new();
        for name in ["选片与交付", "Workspace", &"长名称".repeat(20), "早期项目"] {
            let mut row = saved.clone();
            row.name = name.to_owned();
            rows.push(row);
        }
        this.set_setting("savedWorksets", json!(rows), cx);
        (this.tab().id, this.tabs.len(), this.appearance.id.clone())
    });
    settings_controls::saved(handle, entity, cx).await?;
    choose(handle, entity, 2, cx).await?;
    click(handle, "pane-layout-trigger", cx)?;
    polish::frames(handle, cx, 6).await?;
    let popup = bounds(handle, "pane-layout-grid")?;
    for i in 0usize..3 {
        let item = bounds(handle, ("layout-recent", i))?;
        ensure!(
            popup.contains(&item.center()) && item.right() <= px(900.) && item.bottom() <= px(600.)
        );
    }
    ensure!(!settings_position::present(
        handle,
        ("layout-recent", 3usize),
        cx
    )?);
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains(&"长名称".repeat(20)))
    );
    polish::capture(handle, "recent-worksets-compact", cx)?;
    key(handle, "shift-1", cx)?;
    key(handle, "4", cx)?;
    ensure!(
        plugin_rows::present(handle, "pane-layout-grid", cx)?
            && entity.read_with(cx, |this, _| this.tab().id == tab)
    );
    click(handle, ("layout-recent", 0usize), cx)?;
    wait(handle, entity, cx, "open from recent", |this| {
        this.tab().workset_title() == "选片与交付"
            && this.tab().layout.current() == PaneLayout::Grid
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.tabs.len() == count + 1
        && this.appearance.id == skin));
    click(handle, "pane-layout-trigger", cx)?;
    key(handle, "2", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| this.tabs.len()
            == count + 1
            && this.tab().id == tab
            && this.tab().layout.current() == PaneLayout::Stacked
            && this.file_shortcuts_allowed(window))?,
        "shortcut did not return to live workset"
    );
    click(handle, "pane-layout-trigger", cx)?;
    key(handle, "2", cx)?;
    polish::frames(handle, cx, 3).await?;
    ensure!(inspect(handle, entity, cx, |this, window, _| this
        .tab()
        .id
        == tab
        && this.file_shortcuts_allowed(window)
        && this.tabs.len() == count + 1
        && aether_core::settings::worksets::saved(&this.settings)[0]
            .name
            == "选片与交付")?);
    completed.push("recent worksets open across skins and switch back without replacing live tabs");
    Ok(())
}

async fn workspace(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let cut = ("pane-divider", 2usize);
    let from = bounds(handle, cut)?.center();
    let to = from + point(px(92.), px(0.));
    settings_controls::drag_start(handle, from, to, cx)?;
    ensure!(
        (bounds(handle, cut)?.center().x - to.x).abs() < px(4.),
        "divider did not follow the pointer"
    );
    key(handle, "escape", cx)?;
    settings_controls::drag_release(handle, to, cx)?;
    ensure!(
        bounds(handle, cut)?.center() == from,
        "escape did not revert the drag"
    );
    settings_controls::drag_start(handle, from, to, cx)?;
    settings_controls::drag_release(handle, to, cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().layout.dividers().0[2] > 5500));
    pointer(
        handle,
        bounds(handle, cut)?.center(),
        Modifiers::default(),
        2,
        cx,
    )?;
    ensure!(
        bounds(handle, cut)?.center() == from,
        "double click did not equalize"
    );
    let top = bounds(handle, ("pane-divider", 0usize))?.center();
    let lower = top + point(px(0.), px(34.));
    settings_controls::drag_start(handle, top, lower, cx)?;
    settings_controls::drag_release(handle, lower, cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().layout.dividers().0[0] > 5300));
    click(handle, ("side-tab-add", 3usize), cx)?;
    polish::frames(handle, cx, 4).await?;
    let start = bounds(handle, ("side-tab", 4usize))?.center();
    let target = bounds(handle, ("dual-pane-header", 1usize))?.center();
    settings_controls::drag_start(handle, start, target, cx)?;
    settings_controls::drag_release(handle, target, cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().visible_browsers() == [0, 4, 2, 3]
            && this.tab().active_browser == 4),
        "pane tab transfer lost ownership"
    );
    key(handle, "cmd-4", cx)?;
    click(handle, ("side-tab", 1usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().active_browser == 1));
    key(handle, "cmd-4", cx)?;
    polish::frames(handle, cx, 4).await?;
    polish::capture(handle, "workspace-resized", cx)?;
    completed.push("resize, Escape, equalize, vertical drag, tab transfer from D to B and switching while focused");
    let expected = entity
        .read_with(cx, |this, _| this.tab().snapshot("Workspace".into()))
        .context("snapshot")?;
    click(handle, "pane-layout-trigger", cx)?;
    click(handle, "layout-worksets", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, "workset-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Workspace", cx)?;
    click(handle, "dialog-confirm", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| aether_core::settings::worksets::saved(
            &this.settings
        )
        .first()
            == Some(&expected)),
        "workspace did not persist"
    );
    choose(handle, entity, 0, cx).await?;
    click(handle, "pane-layout-trigger", cx)?;
    click(handle, "layout-worksets", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, ("workset-open", 0usize), cx)?;
    wait(handle, entity, cx, "restored workspace", |this| {
        this.tab().layout.current() == PaneLayout::Grid
            && this
                .tab()
                .panes
                .iter()
                .all(|p| p.loading == LoadState::Ready)
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.tabs.len() >= 2
        && this.tab().snapshot("Workspace".into()) == Some(expected)));
    completed.push("workspace reopened as a new tab with the same ratios, modes, tabs, folders and active pane");
    Ok(())
}
