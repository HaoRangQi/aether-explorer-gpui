use super::*;
use crate::theme;
use gpui_kit_material::{color::ColorRole, theme as material};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let root = inspect(handle, entity, cx, |this, _, _| this.local_directory())?
        .context("theme fixture is not local")?;
    polish::frames(handle, cx, 40).await?;
    polish::capture(handle, "sidebar-defaults", cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    for dark in [false, true] {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(if dark { 900. } else { 1200. }), px(800.)))
        })?;
        category_settings::reveal_setting(
            handle,
            0,
            ("appearance-mode", if dark { 2usize } else { 1 }),
            cx,
        )?;
        click(
            handle,
            ("appearance-mode", if dark { 2usize } else { 1 }),
            cx,
        )?;
        for seed in [
            0xFFFFFF, 0x000000, 0xC7EDCC, 0x789262, 0xCFB8F4, 0xFFB98C, 0x91CBF7,
        ] {
            let index = theme::SEEDS
                .iter()
                .position(|(_, value)| *value == seed)
                .context("missing theme choice")?;
            category_settings::reveal_setting(handle, 0, ("seed", index), cx)?;
            click(handle, ("seed", index), cx)?;
            polish::frames(handle, cx, 50).await?;
            let seed = theme::SEEDS[index].1;
            let expected = theme::palette(seed, dark);
            let (state, painted) = inspect(handle, entity, cx, |this, _, _| {
                (this.seed, material::scheme())
            })?;
            ensure!(
                state == seed && inspect(handle, entity, cx, |this, _, _| this.dark == dark)?,
                "seed click did not reach Explorer: {state:x}/{seed:x}"
            );
            ensure!(
                inspect(handle, entity, cx, |this, _, _| {
                    theme::parse_hex(this.settings.string("accentColor")) == Some(seed)
                })?,
                "accent picker retained the previous theme after selecting {seed:x}"
            );
            category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
            ensure!(
                settings_controls::visible_value(handle, "settings-color-value-accentColor", cx)?
                    == format!("#{seed:06X}"),
                "accent picker still displays the previous theme after selecting {seed:x}"
            );
            category_settings::reveal_setting(handle, 0, ("seed", index), cx)?;
            polish::capture(handle, &format!("theme-{seed:x}-{dark}"), cx)?;
            for role in [
                ColorRole::PRIMARY,
                ColorRole::SECONDARY_CONTAINER,
                ColorRole::TERTIARY_CONTAINER,
            ] {
                ensure!(
                    painted.get(role) == expected.get(role),
                    "paint mismatch seed={seed:x} dark={dark} {role:?}: {:?} expected {:?}",
                    painted.get(role),
                    expected.get(role)
                );
            }
            ensure!(
                inspect(handle, entity, cx, |_, _, cx| {
                    let tokens = theme::tokens();
                    let selected: Hsla = material::color(ColorRole::SECONDARY_CONTAINER).into();
                    tokens.selected_bg == material::color(ColorRole::SECONDARY_CONTAINER)
                        && tokens.selected_fg == material::color(ColorRole::ON_SECONDARY_CONTAINER)
                        && gpui_kit::component::Theme::global(cx).list_active == selected
                        && gpui_kit::component::Theme::global(cx).table_active == selected
                })?,
                "workbench and Component selection diverged from Material paint"
            );
            if matches!(seed, 0xFFFFFF | 0x000000 | 0xC7EDCC | 0x789262 | 0x91CBF7) {
                click(handle, "settings-back-to-files", cx)?;
                go(handle, entity, &root, cx).await?;
                key(handle, "escape", cx)?;
                key(handle, "down", cx)?;
                polish::frames(handle, cx, 20).await?;
                polish::capture(handle, &format!("files-{seed:x}-{dark}"), cx)?;
                click(handle, "settings", cx)?;
            }
        }
    }
    completed.push("seed-controls-update-material-paint-in-light-and-dark");
    completed.push("file-list-tabs-and-workbench-selection-share-the-painted-theme");

    for seed in [0xCFB8F4, 0xFFB98C, 0x789262] {
        let index = theme::SEEDS
            .iter()
            .position(|(_, value)| *value == seed)
            .context("missing rapid theme choice")?;
        category_settings::reveal_setting(handle, 0, ("seed", index), cx)?;
        click(handle, ("seed", index), cx)?;
    }
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0x789262
            && material::scheme() == theme::palette(0x789262, true))?,
        "rapid switching did not settle on the last theme"
    );
    completed.push("rapid-theme-switching-keeps-only-the-latest-target");

    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.set_setting("colorSelectedBg", "#234567".into(), cx);
            this.set_setting("colorAppBg", "#303336".into(), cx);
        })
    })?;
    let blue = theme::SEEDS
        .iter()
        .position(|(_, seed)| *seed == 0x91CBF7)
        .context("missing blue theme choice")?;
    category_settings::reveal_setting(handle, 0, ("seed", blue), cx)?;
    click(handle, ("seed", blue), cx)?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |_, _, _| {
            theme::tokens().selected_bg == material::color(ColorRole::SECONDARY_CONTAINER)
                && theme::tokens().app == material::color(ColorRole::SURFACE)
                && theme::tokens().app != rgb(0x303336)
                && material::color(ColorRole::PRIMARY)
                    == material::rgba(theme::palette(0x91cbf7, true).get(ColorRole::PRIMARY))
        })?,
        "theme selection did not clear previous custom colors"
    );
    completed.push("explicit-theme-selection-clears-previous-color-overrides");
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.set_setting("colorSelectedBg", serde_json::Value::Null, cx);
            this.set_setting("colorAppBg", serde_json::Value::Null, cx);
        })
    })?;

    wait(handle, entity, cx, "theme saved", |this| {
        !this.settings_saving && !this.settings_dirty
    })
    .await?;
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let mut saved = store.load_settings()?;
    saved.set("accentColor", "#C7EDCC".into())?;
    // 重启从主题绑定恢复配色，外部写入也须同步当前深色槽。
    saved.remember_theme_binding(true, Some("豆芽绿"))?;
    let saved = store.save_settings(&saved, saved.revision)?;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| this.reload_settings(cx))
    })?;
    wait(handle, entity, cx, "settings reloaded", |this| {
        this.settings.revision == saved.revision
    })
    .await?;
    polish::frames(handle, cx, 50).await?;
    let (seed, painted) = inspect(handle, entity, cx, |this, _, _| {
        (this.seed, material::scheme())
    })?;
    ensure!(
        seed == 0xC7EDCC
            && painted.get(ColorRole::PRIMARY)
                == theme::palette(0xC7EDCC, true).get(ColorRole::PRIMARY),
        "reloading theme settings retained stale seed {seed:x}"
    );
    completed.push("settings-reload-updates-seed-and-paint-together");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "persisted theme bootstrapped", |this| {
        this.tab().pane().loading == LoadState::Ready && this.settings.revision > 0
    })
    .await?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.seed == 0xC7EDCC
            && this.dark
            && material::scheme() == theme::palette(0xC7EDCC, true))?,
        "process restart lost the saved theme"
    );
    polish::capture(handle, "theme-after-process-restart", cx)?;
    completed.push("saved-theme-restores-on-process-restart");
    Ok(())
}
