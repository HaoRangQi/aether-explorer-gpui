use super::*;
use crate::theme;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit_material::{color::ColorRole, theme as material};

fn bounds(handle: AnyWindowHandle, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
    let id = id.into();
    super::super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.clone())).copied())
        .with_context(|| format!("{id} has no rendered bounds"))
}

fn motion(handle: AnyWindowHandle) -> Result<(usize, f32, f32, bool)> {
    super::super::SETTINGS_MOTION
        .with(|all| all.borrow().get(&handle.window_id()).copied())
        .context("settings did not publish its rendered motion state")
}

fn scroll_to_top(handle: AnyWindowHandle, section: usize, cx: &mut AsyncApp) -> Result<()> {
    let scroll = super::super::SETTINGS_SCROLLS
        .with(|all| all.borrow().get(&(handle.window_id(), section)).cloned())
        .context("settings did not publish its scroll handle")?;
    scroll.set_offset(Point::default());
    draw(handle, cx)
}

async fn saved(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "settings save", |this| {
        !this.settings_saving && !this.settings_dirty
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_none())?,
        "settings operation left an error"
    );
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let system_motion = polish::system_reduce_motion(handle, false, cx)?;
    let result = run_settings(handle, entity, root, completed, cx).await;
    drop(system_motion);
    handle.update(cx, |_, window, _| window.refresh())?;
    result.and(draw(handle, cx))
}

async fn run_settings(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "settings fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let directory = root.join("工作资料");
    std::fs::create_dir_all(directory.join("参考资料"))?;
    for (name, body) in [
        ("研究笔记.md", "# 界面研究\n背景、层次与动效。\n"),
        ("预算表.csv", "项目,数量\n样例,3\n"),
        (
            "很长的文件名称用来检查主题预览是否正确省略.txt",
            "Preview fixture\n",
        ),
    ] {
        std::fs::write(directory.join(name), body)?;
    }
    std::fs::write(directory.join(".hidden-note"), "Hidden fixture\n")?;
    go(handle, entity, &directory, cx).await?;
    key(handle, "cmd-2", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("showMorePalettes", true.into(), cx)
    });
    saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    layouts(handle, entity, completed, cx).await?;
    theme_controls(handle, entity, completed, cx).await?;
    empty_preview(handle, entity, root, &directory, completed, cx).await?;
    page_motion(handle, entity, completed, cx).await?;
    file_preferences(handle, entity, completed, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.page == Page::Files
                && this.tab().mode() == ViewMode::Grid
                && this.local_directory().as_deref() == Some(directory.as_path())
        })?,
        "settings navigation changed the browsing directory or view"
    );
    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual pane after settings", |this| {
        this.tab().is_dual()
            && this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab()
                .panes
                .iter()
                .all(|pane| pane.location == aether_core::Location::Local(directory.clone()))
        })?,
        "the layout toggle lost the current directory"
    );
    completed.push("returning-from-settings-preserves-directory-view-and-dual-layout-toggle");
    Ok(())
}

async fn layouts(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (mode, index) in [("dark", 2usize), ("light", 1usize)] {
        click(handle, ("settings-section", 0usize), cx)?;
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
        saved(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .settings
                .string("mode")
                == mode)?,
            "display mode control did not save {mode}"
        );
        for (width, height) in [(1200., 800.), (900., 600.)] {
            handle.update(cx, |_, window, _| {
                window.resize(size(px(width), px(height)))
            })?;
            for (section, label, anchor) in [
                (0usize, "appearance", "settings-theme-preview"),
                (1usize, "files", "settings-card-browsing"),
            ] {
                click(handle, ("settings-section", section), cx)?;
                scroll_to_top(handle, section, cx)?;
                polish::frames(handle, cx, 50).await?;
                let nav = bounds(handle, "settings-navigation")?;
                let content = bounds(handle, anchor)?;
                let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
                ensure!(
                    content.left() >= nav.right()
                        && content.right() <= viewport.width + px(1.)
                        && content.size.width > px(200.)
                        && content.size.height > px(20.)
                        && content.top() >= px(0.)
                        && content.top() < viewport.height,
                    "{label} has invalid first-screen geometry at {width}: {content:?}"
                );
                let sample = motion(handle)?;
                ensure!(
                    sample.0 == section
                        && !sample.3
                        && sample.1.abs() < 0.1
                        && (sample.2 - 1.).abs() < 0.01,
                    "settled settings page has stale motion state: {sample:?}"
                );
                if section == 0 {
                    for index in 0..theme::SEEDS.len() {
                        let choice = bounds(handle, ("seed", index))?;
                        ensure!(
                            choice.size.width >= px(44.)
                                && choice.size.height >= px(44.)
                                && choice.left() >= nav.right()
                                && choice.right() <= viewport.width + px(1.),
                            "seed {index} lost its usable choice area at {width}: {choice:?}"
                        );
                    }
                }
                polish::capture(handle, &format!("md3-{mode}-{label}-{}", width as i32), cx)?;
            }
        }
    }
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    click(handle, ("settings-section", 0usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    let last = theme::SEEDS.len() - 1;
    category_settings::reveal_setting(handle, 0, ("seed", last), cx)?;
    click(handle, ("seed", last), cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed
            == theme::SEEDS[last].1)?,
        "the last seed choice is not reachable"
    );
    completed
        .push("appearance-and-files-fit-light-dark-wide-narrow-and-retain-all-23-seed-choices");
    Ok(())
}

async fn theme_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for index in [1usize, 4, 3] {
        category_settings::reveal_setting(handle, 0, ("seed", index), cx)?;
        click(handle, ("seed", index), cx)?;
    }
    for index in [2usize, 1, 2] {
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
    }
    saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 50).await?;
    let seed = theme::SEEDS[3].1;
    let expected = theme::palette(seed, true);
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == seed
                && this.dark
                && theme::parse_hex(this.settings.string("accentColor")) == Some(seed)
                && [
                    ColorRole::PRIMARY,
                    ColorRole::SECONDARY_CONTAINER,
                    ColorRole::SURFACE,
                ]
                .iter()
                .all(|role| material::scheme().get(*role) == expected.get(*role))
        })?,
        "rapid choices did not converge on the last seed, saved color and painted palette"
    );
    completed.push("rapid-seed-and-mode-choices-settle-on-the-last-saved-painted-theme");

    let accent = settings_controls::choose_color(handle, entity, "accentColor", 46, cx).await?;
    click(handle, ("settings-section", 1usize), cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
    settings_controls::no_text_inputs(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| Some(this.seed)
            == theme::parse_hex(&accent)
            && this
                .services
                .store
                .load_settings()
                .is_ok_and(|saved| saved.string("accentColor") == accent))?,
        "color picker did not retain the saved accent across section navigation"
    );
    completed.push("custom-accent-picker-saves-and-survives-section-navigation-without-hex-input");

    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::frames(handle, cx, 50).await?;
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    polish::capture(handle, "md3-advanced-colors", cx)?;
    settings_controls::choose_color(handle, entity, "colorSelectedBg", 62, cx).await?;
    category_settings::reveal_setting(handle, 0, ("seed", 0usize), cx)?;
    click(handle, ("seed", 0usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorSelectedBg")
            .is_empty()
            && theme::tokens().selected_bg
                == material::color(ColorRole::SECONDARY_CONTAINER))?,
        "theme selection did not clear the old selection color"
    );
    settings_controls::choose_color(handle, entity, "colorSelectedBg", 62, cx).await?;
    palette_library(handle, entity, completed, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-reset-colorSelectedBg", cx)?;
    click(handle, "settings-color-reset-colorSelectedBg", cx)?;
    saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorSelectedBg")
            .is_empty()
            && theme::tokens().selected_bg
                == material::color(ColorRole::SECONDARY_CONTAINER))?,
        "Use theme did not clear the explicit selection override"
    );
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::frames(handle, cx, 50).await?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .remove(&(handle.window_id(), "settings-advanced-colors".into()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    ensure!(
        bounds(handle, "settings-advanced-colors").is_err(),
        "advanced colors stayed mounted after closing"
    );
    completed
        .push("theme-selection-clears-old-colors-and-later-customization-and-reset-remain-usable");
    Ok(())
}

async fn palette_library(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    theme_menus::install_fixture(handle, entity, cx).await?;
    let (original, seed, accent, selected) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.settings.values["customColorPalettes"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
            this.seed,
            this.settings.string("accentColor").to_owned(),
            this.settings.string("colorSelectedBg").to_owned(),
        )
    })?;
    let name = format!(
        "原生验收配色-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    category_settings::reveal_setting(handle, 0, "settings-palette-library-toggle", cx)?;
    click(handle, "settings-palette-library-toggle", cx)?;
    polish::frames(handle, cx, 50).await?;
    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &name, cx)?;
    click(handle, "dialog-cancel", cx)?;
    settings_controls::no_text_inputs(handle, cx)?;
    ensure!(
        inspect(
            handle,
            entity,
            cx,
            |this, _, _| this.settings.values["customColorPalettes"].as_array() == Some(&original)
        )?,
        "cancelling a palette name created a palette"
    );
    category_settings::reveal_setting(handle, 0, "settings-palette-library-toggle", cx)?;
    click(handle, "settings-palette-library-toggle", cx)?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .remove(&(handle.window_id(), theme_menus::palette_id(0).into()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    ensure!(
        bounds(handle, theme_menus::palette_id(0)).is_err(),
        "palette library stayed mounted after closing"
    );
    ensure!(
        bounds(handle, "save-palette").is_ok(),
        "saved palettes disappeared with the theme plugin library"
    );
    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| !this
            .input("preference-value", cx)
            .is_empty())?,
        "palette dialog has no suggested name"
    );
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &name, cx)?;
    click(handle, "preference-save", cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let palettes = &this.settings.values["customColorPalettes"];
            palettes.as_array().is_some_and(|palettes| {
                palettes.len() == original.len() + 1
                    && palettes[0]["name"] == name
                    && palettes[0]["accentColor"] == accent
                    && palettes[0]["colors"]["colorSelectedBg"] == selected
            }) && this
                .services
                .store
                .load_settings()
                .is_ok_and(|saved| saved.values["customColorPalettes"] == *palettes)
                && this.dialog.is_none()
        })?,
        "saving a named palette did not persist its seed and override or close its editor"
    );
    category_settings::reveal_setting(handle, 0, "settings-saved-palettes", cx)?;
    polish::frames(handle, cx, 50).await?;
    polish::capture(handle, "md3-saved-palette", cx)?;
    category_settings::reveal_setting(handle, 0, ("seed", 4usize), cx)?;
    click(handle, ("seed", 4usize), cx)?;
    let changed =
        settings_controls::choose_color(handle, entity, "colorSelectedBg", 28, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed != seed
            && changed != selected
            && this.settings.string("colorSelectedBg") == changed)?,
        "palette application fixture did not change both the seed and override"
    );
    category_settings::reveal_setting(handle, 0, ("apply-palette", 0usize), cx)?;
    click(handle, ("apply-palette", 0usize), cx)?;
    saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == seed
                && this.settings.string("accentColor") == accent
                && this.settings.string("colorSelectedBg") == selected
                && theme::tokens().selected_bg == rgb(theme::parse_hex(&selected).unwrap())
                && this.services.store.load_settings().is_ok_and(|saved| {
                    saved.string("accentColor") == accent
                        && saved.string("colorSelectedBg") == selected
                })
        })?,
        "applying the saved palette did not restore its seed and explicit selection color"
    );
    category_settings::reveal_setting(handle, 0, ("remove-palette", 0usize), cx)?;
    click(handle, ("remove-palette", 0usize), cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.values["customColorPalettes"].as_array() == Some(&original)
                && this.services.store.load_settings().is_ok_and(|saved| {
                    saved.values["customColorPalettes"].as_array() == Some(&original)
                })
        })?,
        "deleting the test palette did not restore the original saved collection"
    );
    completed.push(
        "palette-library-cancels-explicit-name-editor-and-saves-applies-deletes-seed-and-overrides",
    );
    Ok(())
}

async fn empty_preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    directory: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let empty = root.join("空目录");
    std::fs::create_dir(&empty)?;
    click(handle, "settings-back-to-files", cx)?;
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &empty.to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "empty directory navigation", |this| {
        this.local_directory().as_deref() == Some(empty.as_path())
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    scroll_to_top(handle, 0, cx)?;
    polish::frames(handle, cx, 50).await?;
    super::super::BOUNDS.with(|all| {
        let mut all = all.borrow_mut();
        for index in 0usize..3 {
            all.remove(&(handle.window_id(), ("settings-preview-file", index).into()));
        }
        all.remove(&(handle.window_id(), "settings-preview-empty".into()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    let preview = bounds(handle, "settings-theme-preview")?;
    let empty_state = bounds(handle, "settings-preview-empty")?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().pane().projected.indices.is_empty()
                && this.local_directory().as_deref() == Some(empty.as_path())
        })? && empty_state.left() >= preview.left()
            && empty_state.right() <= preview.right()
            && empty_state.top() >= preview.top()
            && empty_state.bottom() <= preview.bottom()
            && empty_state.size.height > px(20.)
            && (0usize..3).all(|index| bounds(handle, ("settings-preview-file", index)).is_err()),
        "empty directory preview retained stale file rows or lost its visible empty state"
    );
    polish::capture(handle, "md3-settings-empty-preview", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    go(handle, entity, directory, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    scroll_to_top(handle, 0, cx)?;
    polish::frames(handle, cx, 50).await?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .remove(&(handle.window_id(), "settings-preview-empty".into()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    ensure!(
        bounds(handle, ("settings-preview-file", 0usize)).is_ok()
            && bounds(handle, "settings-preview-empty").is_err(),
        "returning to a populated directory did not replace the preview empty state"
    );
    completed.push("theme-preview-follows-empty-and-populated-directories-without-stale-file-rows");
    Ok(())
}

async fn page_motion(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    click(handle, ("settings-section", 1usize), cx)?;
    let entering = motion(handle)?;
    ensure!(
        entering.0 == 1 && entering.3 && entering.1.abs() > 0.1 && entering.2 < 0.99,
        "settings destination did not expose an intermediate entrance: {entering:?}"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    let interrupted = motion(handle)?;
    ensure!(
        interrupted.0 == 0
            && interrupted.2 >= entering.2 - 0.03
            && interrupted.1.abs() <= entering.1.abs() + 0.5,
        "continuous navigation restarted the entrance: {entering:?} -> {interrupted:?}"
    );
    click(handle, ("settings-section", 1usize), cx)?;
    // 连续切换的采样完成后再截图，避免截图 I/O 消耗打断窗口。
    polish::capture(handle, "md3-settings-in-flight", cx)?;
    polish::frames(handle, cx, 50).await?;
    let settled = motion(handle)?;
    ensure!(
        settled.0 == 1 && !settled.3 && settled.1.abs() < 0.1 && (settled.2 - 1.).abs() < 0.01,
        "latest settings destination did not settle: {settled:?}"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 1
            && this.page == Page::Settings)?,
        "visual and application destinations diverged"
    );
    let reduced_policy = polish::system_reduce_motion(handle, true, cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    let reduced = motion(handle)?;
    ensure!(
        reduced.0 == 0 && reduced.1.abs() < 0.1 && (0. ..=1.).contains(&reduced.2),
        "Reduce Motion retained spatial movement or invalid opacity: {reduced:?}"
    );
    polish::frames(handle, cx, 50).await?;
    let reduced_settled = motion(handle)?;
    ensure!(
        !reduced_settled.3 && (reduced_settled.2 - 1.).abs() < 0.01,
        "reduced-motion effects did not finish: {reduced_settled:?}"
    );
    polish::capture(handle, "md3-settings-reduce-motion", cx)?;
    if let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") {
        std::fs::write(
            PathBuf::from(directory).join("md3-settings-motion.json"),
            serde_json::to_vec_pretty(
                &json!({"entering":entering,"interrupted":interrupted,"settled":settled,"reduced":reduced,"reduced_settled":reduced_settled}),
            )?,
        )?;
    }
    drop(reduced_policy);
    handle.update(cx, |_, window, _| window.refresh())?;
    draw(handle, cx)?;
    completed.push(
        "settings-navigation-exposes-intermediate-frames-retargets-and-respects-reduce-motion",
    );
    Ok(())
}

async fn file_preferences(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 1usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    category_settings::reveal_setting(handle, 1, "showHiddenFiles", cx)?;
    let original = inspect(handle, entity, cx, |this, _, _| {
        this.settings.bool("showHiddenFiles")
    })?;
    click(handle, "showHiddenFiles", cx)?;
    let (pointer_focus, switch_focused) = handle.update(cx, |_, window, cx| {
        window.render_frame(cx);
        (
            window.focused(cx),
            window
                .try_find("showHiddenFiles")
                .and_then(|control| control.focused()),
        )
    })?;
    ensure!(
        pointer_focus.is_some() && switch_focused == Some(true),
        "clicking the file switch did not focus its native control"
    );
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.bool("showHiddenFiles") != original
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|saved| saved.bool("showHiddenFiles") != original)
        })?,
        "file switch click did not persist"
    );
    let focus_retained = handle.update(cx, |_, window, cx| {
        window.render_frame(cx);
        window.focused(cx) == pointer_focus
            && window
                .try_find("showHiddenFiles")
                .and_then(|control| control.focused())
                == Some(true)
    })?;
    ensure!(focus_retained, "saving a file switch discarded its focus");
    // Switch 的键盘 click 在 KeyUp 触发，必须发送完整的按下与松开。
    handle.update(cx, |_, window, cx| window.press("space", cx))?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.bool("showHiddenFiles") == original
                && this
                    .services
                    .store
                    .load_settings()
                    .is_ok_and(|saved| saved.bool("showHiddenFiles") == original)
        })?,
        "focused switch did not respond to Space"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    click(handle, ("settings-section", 1usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .bool("showHiddenFiles")
            == original)?,
        "section navigation changed a saved file preference"
    );
    completed.push("file-preference-switch-supports-pointer-space-persistence-and-section-return");
    Ok(())
}
