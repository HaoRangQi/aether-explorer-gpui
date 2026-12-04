use super::*;
use crate::theme;
use gpui_kit_material::{color::ColorRole, theme as material};

fn accent_value(tree: &serde_json::Value, label: &str) -> Result<String> {
    let nodes = tree["nodes"].as_object().context("AX tree has no nodes")?;
    let prefix = format!("{label} · ");
    let mut controls = nodes.values().filter(|node| {
        node["aria"]["role"] == "Button"
            && node["aria"]["label"]
                .as_str()
                .is_some_and(|name| name.starts_with(&prefix))
    });
    let control = controls
        .next()
        .context("accent color has no accessible control")?;
    ensure!(
        controls.next().is_none(),
        "accent color control is ambiguous"
    );
    let mut values = control["children"]
        .as_array()
        .context("accent color has no accessible children")?
        .iter()
        .filter_map(|id| id.as_str().and_then(|id| nodes.get(id)))
        .filter(|node| node["aria"]["role"] == "Label");
    let value = values
        .next()
        .context("accent color has no accessible value label")?;
    ensure!(
        values.next().is_none(),
        "accent color value label is ambiguous"
    );
    value["aria"]["label"]
        .as_str()
        .context("accent color exposes no value text")
        .map(str::to_owned)
}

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
        for index in [5usize, 1, 4, 3] {
            category_settings::reveal_setting(handle, 0, ("seed", index), cx)?;
            click(handle, ("seed", index), cx)?;
            polish::frames(handle, cx, 50).await?;
            let seed = theme::SEEDS[index].1;
            let expected = theme::palette(seed, dark);
            let (state, painted) = inspect(handle, entity, cx, |this, _, _| {
                (this.seed, material::scheme())
            })?;
            ensure!(
                state == seed,
                "seed click did not reach Explorer: {state:x}/{seed:x}"
            );
            ensure!(
                inspect(handle, entity, cx, |this, _, _| {
                    theme::parse_hex(this.settings.string("accentColor")) == Some(seed)
                })?,
                "accent picker retained the previous theme after selecting {seed:x}"
            );
            category_settings::reveal_setting(handle, 0, "settings-color-accentColor", cx)?;
            let accent_label = inspect(handle, entity, cx, |this, _, _| {
                this.t("自定义强调色", "Custom accent")
            })?;
            ensure!(
                accent_value(&settings_controls::ax_tree(handle, cx)?, &accent_label)?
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
            if index == 5 || index == 3 {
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

    for index in [1usize, 4, 5] {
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
    category_settings::reveal_setting(handle, 0, ("seed", 3usize), cx)?;
    click(handle, ("seed", 3usize), cx)?;
    polish::frames(handle, cx, 50).await?;
    ensure!(
        inspect(handle, entity, cx, |_, _, _| {
            theme::tokens().selected_bg == rgb(0x234567)
                && theme::tokens().app == rgb(0x303336)
                && material::color(ColorRole::SURFACE) == rgb(0x303336)
                && material::color(ColorRole::PRIMARY)
                    == material::rgba(theme::palette(0x91cbf7, true).get(ColorRole::PRIMARY))
        })?,
        "theme switch discarded explicit custom colors"
    );
    completed.push("explicit-color-overrides-survive-theme-switches");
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
    saved.set("accentColor", "#789262".into())?;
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
        seed == 0x789262
            && painted.get(ColorRole::PRIMARY)
                == theme::palette(0x789262, true).get(ColorRole::PRIMARY),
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
        inspect(handle, entity, cx, |this, _, _| this.seed == 0x789262
            && this.dark
            && material::scheme() == theme::palette(0x789262, true))?,
        "process restart lost the saved theme"
    );
    polish::capture(handle, "theme-after-process-restart", cx)?;
    completed.push("saved-theme-restores-on-process-restart");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[::core::prelude::v1::test]
    fn release_ax_reads_the_named_controls_actual_value_without_debug_provenance() {
        let tree = json!({"nodes": {
            "a": {"aria": {"role": "Button", "label": "Custom accent · #789262"}, "children": ["b"]},
            "b": {"aria": {"role": "Label", "label": "#789262"}},
            "c": {"aria": {"role": "Label", "label": "#ABCDEF"}}
        }});
        assert_eq!(accent_value(&tree, "Custom accent").unwrap(), "#789262");
    }

    #[::core::prelude::v1::test]
    fn named_accent_rejects_a_missing_or_ambiguous_real_value_label() {
        let mut tree = json!({"nodes": {
            "a": {"aria": {"role": "Button", "label": "Custom accent · #789262"}, "children": []},
            "b": {"aria": {"role": "Label", "label": "#789262"}},
            "c": {"aria": {"role": "Label", "label": "#ABCDEF"}}
        }});
        assert!(accent_value(&tree, "Custom accent").is_err());
        tree["nodes"]["a"]["children"] = json!(["b", "c"]);
        assert!(accent_value(&tree, "Custom accent").is_err());
    }
}
