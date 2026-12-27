use super::*;
use crate::theme;
use serde_json::Value;

// 独立于控件实现的用户合同；范围来自 core Settings，单位来自设置界面。
const SLIDERS: &[(&str, usize, f64, f64, f64, &str)] = &[
    ("transparency", 0, 0., 100., 1., "%"),
    ("wallpaperBlur", 0, 0., 100., 1., "%"),
    ("gridWidth", 0, 100., 400., 1., "px"),
    ("gridHeight", 0, 100., 400., 1., "px"),
    ("gridGap", 0, 4., 64., 1., "px"),
    ("columnWidth", 0, 200., 600., 1., "px"),
    ("columnHeight", 0, 40., 120., 1., "px"),
    ("mediaGridWidth", 0, 100., 800., 1., "px"),
    ("mediaGridHeight", 0, 100., 800., 1., "px"),
    ("listZoom", 0, 50., 200., 10., "%"),
    ("gridZoom", 0, 50., 200., 10., "%"),
    ("columnZoom", 0, 70., 200., 10., "%"),
    ("aiOpsHistoryRetentionDays", 4, 1., 90., 1., "天"),
];

pub(super) fn bounds(handle: AnyWindowHandle, id: impl Into<ElementId>) -> Result<Bounds<Pixels>> {
    let id = id.into();
    super::super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.clone())).copied())
        .with_context(|| format!("{id} has no rendered bounds"))
}

fn ax_tree(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Value> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("settings-controls requires GPUI_A11Y_ACTIVE=1")?;
    Ok(serde_json::from_str(&tree)?)
}

fn focused_slider(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Value> {
    let tree = ax_tree(handle, cx)?;
    let focus = tree["gpui_focus"]
        .as_str()
        .context("slider has no AX focus")?;
    let aria = &tree["nodes"][focus]["aria"];
    ensure!(
        aria["role"] == "Slider",
        "focused control is not a slider: {aria}"
    );
    Ok(aria.clone())
}

pub(super) fn no_text_inputs(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    let tree = ax_tree(handle, cx)?;
    let nodes = tree["nodes"].as_object().context("AX tree has no nodes")?;
    let inputs = nodes
        .values()
        .filter(|node| {
            matches!(
                node["aria"]["role"].as_str(),
                Some("TextInput" | "MultilineTextInput")
            )
        })
        .collect::<Vec<_>>();
    ensure!(
        inputs.len() == 1
            && inputs[0]["aria"]["role"] == "TextInput"
            && inputs[0]["aria"]["placeholder"] == crate::i18n::tr("搜索设置"),
        "ordinary settings page must mount only the settings search input: {inputs:?}"
    );
    Ok(())
}

pub(super) fn visible_value(
    handle: AnyWindowHandle,
    id: &str,
    cx: &mut AsyncApp,
) -> Result<String> {
    let tree = ax_tree(handle, cx)?;
    let node = tree["nodes"]
        .as_object()
        .context("AX tree has no nodes")?
        .values()
        .find(|node| node["element_id"] == format!("Name(\"{id}\")"))
        .with_context(|| format!("{id} has no accessible value label"))?;
    node["aria"]["label"]
        .as_str()
        .or_else(|| node["aria"]["value"].as_str())
        .map(str::to_owned)
        .with_context(|| format!("{id} exposes no value text"))
}

pub(super) async fn saved(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "settings control save", |this| {
        !this.settings_saving && !this.settings_dirty
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_none())?,
        "settings control left an error"
    );
    Ok(())
}

pub(super) fn focus_slider(
    handle: AnyWindowHandle,
    section: usize,
    setting: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = format!("settings-slider-{setting}");
    category_settings::reveal_setting(
        handle,
        section,
        format!("settings-slider-value-{setting}"),
        cx,
    )?;
    click(handle, id, cx)
}

pub(super) fn drag_start(
    handle: AnyWindowHandle,
    start: Point<Pixels>,
    target: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    polish::move_pointer(handle, start, cx)?;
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
    for step in 1..=6 {
        let position = start + (target - start) * (step as f32 / 6.);
        handle.update(cx, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    modifiers: Modifiers::default(),
                    pressed_button: Some(MouseButton::Left),
                }),
                cx,
            );
        })?;
        draw(handle, cx)?;
    }
    Ok(())
}

pub(super) fn drag_release(
    handle: AnyWindowHandle,
    target: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position: target,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}

async fn assert_persisted(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    setting: &str,
    expected: f64,
    cx: &mut AsyncApp,
) -> Result<()> {
    saved(handle, entity, cx).await?;
    let (current, stored) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.settings.number(setting),
            this.services
                .store
                .load_settings()
                .map(|saved| saved.number(setting)),
        )
    })?;
    ensure!(
        current == expected && stored? == expected,
        "{setting} did not persist {expected}; current={current}"
    );
    Ok(())
}

async fn numeric_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let defaults = aether_core::Settings::default();
    for &(setting, section, min, max, step, unit) in SLIDERS {
        category_settings::select_section(handle, entity, section, cx).await?;
        polish::frames(handle, cx, 24).await?;
        focus_slider(handle, section, setting, cx)?;
        key(handle, "home", cx)?;
        assert_persisted(handle, entity, setting, min, cx).await?;
        let aria = focused_slider(handle, cx)?;
        ensure!(
            aria["min_numeric_value"] == min
                && aria["max_numeric_value"] == max
                && aria["numeric_value_step"] == step,
            "{setting} exposes the wrong range/step: {aria}"
        );
        key(handle, "left", cx)?;
        assert_persisted(handle, entity, setting, min, cx).await?;
        key(handle, "right", cx)?;
        assert_persisted(handle, entity, setting, min + step, cx).await?;
        let before = inspect(handle, entity, cx, |this, _, _| {
            this.services.store.load_settings()
        })??;
        let target_bounds = bounds(handle, format!("settings-slider-{setting}"))?;
        let target = point(target_bounds.right() + px(48.), target_bounds.center().y);
        drag_start(handle, target_bounds.center(), target, cx)?;
        // 在同一输入序列中读取并释放；异步让出会混入宿主原生指针事件。
        let draft = focused_slider(handle, cx)?;
        let rendered = bounds(handle, format!("settings-slider-{setting}"))?;
        ensure!(
            draft["numeric_value"] == max,
            "{setting} drag did not clamp to its upper bound: {draft}; start={target_bounds:?}; target={target:?}; rendered={rendered:?}"
        );
        let displayed = visible_value(handle, &format!("settings-slider-value-{setting}"), cx)?;
        ensure!(
            displayed.contains(&format!("{max:.0}")) && displayed.contains(unit),
            "{setting} value lost its number or unit: {displayed}"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.settings.number(setting) == min + step
                    && !this.settings_dirty
                    && !this.settings_saving
                    && this.services.store.load_settings().is_ok_and(|stored| {
                        stored.revision == before.revision && stored.values == before.values
                    })
            })?,
            "{setting} persisted or ran a setting side effect before release"
        );
        drag_release(handle, target, cx)?;
        assert_persisted(handle, entity, setting, max, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.settings.revision)?
                == before.revision + 1,
            "{setting} drag committed more than one Settings revision"
        );
        key(handle, "right", cx)?;
        key(handle, "end", cx)?;
        assert_persisted(handle, entity, setting, max, cx).await?;
        let reset = format!("settings-slider-reset-{setting}");
        category_settings::reveal_setting(handle, section, reset.clone(), cx)?;
        click(handle, reset, cx)?;
        assert_persisted(handle, entity, setting, defaults.number(setting), cx).await?;
        no_text_inputs(handle, cx)?;
    }
    completed.push("all-numeric-sliders-use-core-ranges-keyboard-steps-units-and-default-reset");
    completed
        .push("drag-updates-visible-draft-clamps-outside-track-and-saves-one-revision-on-release");
    Ok(())
}

pub(super) async fn choose_color(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    setting: &str,
    hue_percent: u16,
    cx: &mut AsyncApp,
) -> Result<String> {
    let toggle = format!("settings-color-{setting}");
    category_settings::reveal_setting(handle, 0, toggle.clone(), cx)?;
    click(handle, toggle, cx)?;
    polish::frames(handle, cx, 18).await?;
    for (channel, target) in [("hue", hue_percent), ("plane", 100)] {
        let id = format!("settings-color-{setting}-{channel}");
        category_settings::reveal_setting(handle, 0, id.clone(), cx)?;
        click(handle, id, cx)?;
        key(handle, "home", cx)?;
        if target == 100 && channel != "hue" {
            key(handle, "end", cx)?;
        } else {
            for _ in 0..target / 10 {
                key(handle, "pageup", cx)?;
            }
            for _ in 0..target % 10 {
                key(handle, "right", cx)?;
            }
        }
        saved(handle, entity, cx).await?;
    }
    let value = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string(setting).to_owned()
    })?;
    ensure!(
        theme::parse_hex(&value).is_some(),
        "color picker produced an invalid color: {value}"
    );
    category_settings::reveal_setting(handle, 0, format!("settings-color-{setting}"), cx)?;
    click(handle, format!("settings-color-{setting}"), cx)?;
    Ok(value)
}

async fn color_controls(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    let accent = choose_color(handle, entity, "accentColor", 46, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    polish::frames(handle, cx, 20).await?;
    let selected = choose_color(handle, entity, "colorSelectedBg", 62, cx).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-colorSelectedBg", cx)?;
    click(handle, "settings-color-colorSelectedBg", cx)?;
    polish::frames(handle, cx, 18).await?;
    category_settings::reveal_setting(handle, 0, "settings-color-colorSelectedBg-hue", cx)?;
    let track = bounds(handle, "settings-color-colorSelectedBg-hue")?;
    let target = point(track.right() - px(12.), track.center().y);
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.services.store.load_settings()
    })??;
    drag_start(handle, track.center(), target, cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(
                |saved| saved.values == before.values && saved.revision == before.revision
            ))?,
        "color drag persisted a draft before release"
    );
    drag_release(handle, target, cx)?;
    saved(handle, entity, cx).await?;
    let selected = inspect(handle, entity, cx, |this, _, _| {
        let value = this.settings.string("colorSelectedBg").to_owned();
        (
            value.clone(),
            value != selected && this.settings.string("accentColor") == accent,
        )
    })?;
    ensure!(
        selected.1 && theme::parse_hex(&selected.0).is_some(),
        "color drag changed the wrong preference or produced invalid hex"
    );
    category_settings::reveal_setting(handle, 0, "settings-color-colorSelectedBg", cx)?;
    click(handle, "settings-color-colorSelectedBg", cx)?;
    category_settings::reveal_setting(handle, 0, ("seed", 3usize), cx)?;
    click(handle, ("seed", 3usize), cx)?;
    saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("colorSelectedBg")
            .is_empty()
            && theme::tokens().selected_bg
                == gpui_kit_material::theme::color(
                    gpui_kit_material::color::ColorRole::SECONDARY_CONTAINER
                ))?,
        "seed selection did not replace the old color override"
    );
    let detail = choose_color(handle, entity, "colorSelectedBg", 43, cx).await?;
    ensure!(
        theme::tokens().selected_bg == rgb(theme::parse_hex(&detail).unwrap()),
        "detail edits after selecting a seed must override the theme"
    );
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
                == gpui_kit_material::theme::color(
                    gpui_kit_material::color::ColorRole::SECONDARY_CONTAINER
                ))?,
        "Use theme did not restore the inherited selection color"
    );
    no_text_inputs(handle, cx)?;
    category_settings::reveal_setting(handle, 0, "settings-advanced-colors-toggle", cx)?;
    click(handle, "settings-advanced-colors-toggle", cx)?;
    completed.push("color-picker-saves-on-release-seed-clears-old-overrides-and-later-edits-win");
    Ok(())
}

async fn retention_release(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let data = PathBuf::from(
        std::env::var_os("AETHER_GPUI_DATA_DIR")
            .context("retention test requires an isolated profile")?,
    );
    ensure!(
        root.starts_with(&data),
        "history test fixture escaped the isolated profile"
    );
    let fixture = root.join("retention-fixture.json");
    let timestamp =
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64 - 2 * 86_400_000;
    let fixture_id = format!("settings-controls-{timestamp}");
    std::fs::write(
        &fixture,
        serde_json::to_vec(
            &json!({"sessions":[{"id":fixture_id,"timestamp":timestamp,"title":"Slider retention fixture","status":"success"}]}),
        )?,
    )?;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let plan = aether_core::import::inspect_import(&store, &[fixture])?;
    let report = aether_core::import::commit_import(&store, plan.confirm())?;
    ensure!(
        report.history_sessions == 1,
        "retention fixture was not imported"
    );
    let history_id = format!("legacy:{fixture_id}");
    click(handle, ("settings-section", 4usize), cx)?;
    let id = "settings-slider-aiOpsHistoryRetentionDays";
    category_settings::reveal_setting(
        handle,
        4,
        "settings-slider-value-aiOpsHistoryRetentionDays",
        cx,
    )?;
    let target_bounds = bounds(handle, id)?;
    let target = point(target_bounds.left() - px(48.), target_bounds.center().y);
    drag_start(handle, target_bounds.center(), target, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        focused_slider(handle, cx)?["numeric_value"] == 1.,
        "retention draft did not reach one day"
    );
    ensure!(
        store.history_session(&history_id)?.is_some(),
        "dragging retention purged history before release"
    );
    ensure!(
        store.load_settings()?.number("aiOpsHistoryRetentionDays") == 7.,
        "retention draft escaped into persistent settings"
    );
    drag_release(handle, target, cx)?;
    assert_persisted(handle, entity, "aiOpsHistoryRetentionDays", 1., cx).await?;
    wait(
        handle,
        entity,
        cx,
        "retention cleanup after release",
        |_| {
            store
                .history_session(&history_id)
                .is_ok_and(|session| session.is_none())
        },
    )
    .await?;
    click(
        handle,
        "settings-slider-reset-aiOpsHistoryRetentionDays",
        cx,
    )?;
    assert_persisted(handle, entity, "aiOpsHistoryRetentionDays", 7., cx).await?;
    completed.push("isolated-history-survives-retention-drag-and-is-purged-only-after-release");
    Ok(())
}

async fn reload_and_navigation(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    focus_slider(handle, 0, "gridWidth", cx)?;
    key(handle, "end", cx)?;
    assert_persisted(handle, entity, "gridWidth", 400., cx).await?;
    click(handle, ("settings-section", 1usize), cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-slider-value-gridWidth", cx)?;
    ensure!(
        visible_value(handle, "settings-slider-value-gridWidth", cx)?.contains("400"),
        "section navigation lost the slider value"
    );
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let mut external = store.load_settings()?;
    external.set("gridWidth", 177.into())?;
    external.set("fontFamily", "Helvetica".into())?;
    external.set("accentColor", "#789262".into())?;
    // 与设置页保存一致：重载时会从当前明暗模式绑定恢复配色。
    external.remember_theme_binding(inspect(handle, entity, cx, |this, _, _| this.dark)?, None)?;
    let external = store.save_settings(&external, external.revision)?;
    entity.update(cx, |this, cx| this.reload_settings(cx));
    wait(
        handle,
        entity,
        cx,
        "external preferences reloaded",
        |this| this.settings.revision == external.revision,
    )
    .await?;
    category_settings::reveal_setting(handle, 0, "settings-slider-value-gridWidth", cx)?;
    ensure!(
        visible_value(handle, "settings-slider-value-gridWidth", cx)?.contains("177"),
        "reload left a stale numeric draft"
    );
    category_settings::reveal_setting(handle, 0, "settings-font-current", cx)?;
    ensure!(
        visible_value(handle, "settings-font-current", cx)?.contains("Helvetica"),
        "font chooser lost the saved font after reload"
    );
    category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
    ensure!(
        !plugin_rows::present(handle, "settings-font-search", cx)?,
        "font search mounted before choosing a font"
    );
    click(handle, "settings-font-choose", cx)?;
    let first_font = inspect(handle, entity, cx, |this, _, _| this.fonts.first().cloned())?
        .context("font chooser has no installed fonts")?;
    category_settings::reveal_setting(handle, 0, "settings-font-search", cx)?;
    click(handle, "settings-font-search", cx)?;
    text(handle, "no-font-matches-123456789", cx)?;
    ensure!(
        plugin_rows::present(handle, "settings-font-empty", cx)?,
        "font search did not show an empty result"
    );
    key(handle, "cmd-a", cx)?;
    text(handle, &first_font.to_uppercase(), cx)?;
    ensure!(
        !plugin_rows::present(handle, "settings-font-empty", cx)?,
        "font search is not case insensitive"
    );
    category_settings::reveal_setting(handle, 0, ("settings-font-option", 0usize), cx)?;
    click(handle, ("settings-font-option", 0usize), cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        !plugin_rows::present(handle, "settings-font-search", cx)?,
        "font search did not collapse after selection"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(|saved| saved.string("fontFamily") == first_font))?,
        "font chooser did not save its selected installed font"
    );
    category_settings::reveal_setting(handle, 0, "settings-font-reset", cx)?;
    click(handle, "settings-font-reset", cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("fontFamily")
            == "system")?,
        "font reset did not restore the system font"
    );
    category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
    click(handle, "settings-font-choose", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.form["font-search"]
            .read(cx)
            .value()
            .is_empty())?,
        "reopened font search retained the old filter"
    );
    click(handle, "settings-font-choose", cx)?;
    completed
        .push("font-search-is-hidden-until-open-filters-by-name-and-collapses-after-selection");
    category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
    ensure!(
        visible_value(handle, "settings-color-value-accentColor", cx)? == "#789262",
        "reload left a stale visible color value"
    );
    click(handle, "settings-color-accentColor", cx)?;
    no_text_inputs(handle, cx)?;
    click(handle, "settings-color-accentColor", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0x789262)?,
        "reload left the color picker and theme out of sync"
    );
    completed.push("section-navigation-and-external-reload-refresh-slider-color-and-font-values");
    Ok(())
}

async fn explicit_text_editor(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 1usize), cx)?;
    category_settings::reveal_setting(handle, 1, "settings-edit-terminalArgs", cx)?;
    no_text_inputs(handle, cx)?;
    let original = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string("terminalArgs").to_owned()
    })?;
    click(handle, "settings-edit-terminalArgs", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "--settings-control-fixture", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("terminalArgs")
            == original)?,
        "editing a dialog saved its draft"
    );
    click(handle, "dialog-cancel", cx)?;
    no_text_inputs(handle, cx)?;
    click(handle, "settings-edit-terminalArgs", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .input("preference-value", cx)
            == original)?,
        "cancelled editor draft replaced the saved value"
    );
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "--settings-control-fixture", cx)?;
    click(handle, "preference-save", cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_settings()
            .is_ok_and(
                |settings| settings.string("terminalArgs") == "--settings-control-fixture"
            ))?,
        "explicit editor did not persist on Save"
    );
    no_text_inputs(handle, cx)?;
    completed.push("ordinary-settings-explicit-editor-keeps-cancel-save-contract");
    Ok(())
}

async fn captures(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (mode, index) in [("light", 1usize), ("dark", 2usize)] {
        category_settings::select_section(handle, entity, 0, cx).await?;
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
        saved(handle, entity, cx).await?;
        for (width, height) in [(1200., 800.), (900., 600.)] {
            handle.update(cx, |_, window, _| {
                window.resize(size(px(width), px(height)))
            })?;
            for (section, name, setting) in [
                (0usize, "dimensions", "gridWidth"),
                (0, "material", "transparency"),
                (4, "history", "aiOpsHistoryRetentionDays"),
            ] {
                category_settings::select_section(handle, entity, section, cx).await?;
                // 分类切换会改变内容坐标；先等待实际布局，再定位要验收的滑块本身。
                polish::frames(handle, cx, 20).await?;
                category_settings::reveal_setting(
                    handle,
                    section,
                    format!("settings-slider-{setting}"),
                    cx,
                )?;
                polish::frames(handle, cx, 20).await?;
                let target = bounds(handle, format!("settings-slider-{setting}"))?;
                let nav = bounds(handle, "settings-navigation")?;
                let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
                ensure!(
                    target.left() >= nav.right()
                        && target.right() <= viewport.width
                        && target.size.width >= px(160.)
                        && target.size.height >= px(44.)
                        && target.top() >= px(0.)
                        && target.bottom() <= viewport.height,
                    "{setting} is clipped or too small at {width}: {target:?}"
                );
                no_text_inputs(handle, cx)?;
                polish::capture(
                    handle,
                    &format!("settings-controls-{name}-{mode}-{width:.0}"),
                    cx,
                )?;
            }
            category_settings::select_section(handle, entity, 0, cx).await?;
            category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
            click(handle, "settings-color-accentColor", cx)?;
            category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
            polish::frames(handle, cx, 20).await?;
            no_text_inputs(handle, cx)?;
            polish::capture(
                handle,
                &format!("settings-controls-colors-{mode}-{width:.0}"),
                cx,
            )?;
            category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
            click(handle, "settings-color-accentColor", cx)?;
        }
    }
    completed.push(
        "native-light-dark-900-and-1200-captures-cover-dimensions-material-history-and-colors",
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
    wait(handle, entity, cx, "settings controls fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    material_plugins::install_fixture(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "mediaGridLinked", cx)?;
    if inspect(handle, entity, cx, |this, _, _| {
        this.settings.bool("mediaGridLinked")
    })? {
        click(handle, "mediaGridLinked", cx)?;
    }
    saved(handle, entity, cx).await?;
    for section in 0usize..7 {
        category_settings::select_section(handle, entity, section, cx).await?;
        no_text_inputs(handle, cx)?;
    }
    numeric_controls(handle, entity, completed, cx).await?;
    retention_release(handle, entity, root, completed, cx).await?;
    color_controls(handle, entity, completed, cx).await?;
    reload_and_navigation(handle, entity, completed, cx).await?;
    explicit_text_editor(handle, entity, completed, cx).await?;
    captures(handle, entity, completed, cx).await?;
    Ok(())
}
