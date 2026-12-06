use super::{
    plugin_platform::{idle, press},
    *,
};
use aether_core::theme_plugins::ThemeRegistry;

const ID: &str = "official.chinese-colors";

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme catalog", |this| {
        this.plugin_workbench.available_theme.is_some()
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let registry = ThemeRegistry::from_settings(&this.settings);
        registry.packages.len() == 1 && !registry.packages[0].enabled && registry.active.is_none()
    })?);
    completed.push("official-theme-installs-disabled-without-changing-appearance");
    press(handle, format!("theme-enable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("colorIcon", json!("#2468AC"), cx);
        this.set_setting("showHiddenFiles", json!(true), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == 0xC04851
                && this.settings.string("accentColor") == "#78D7C1"
                && this.settings.string("colorIcon") == "#2468AC"
                && this.settings.bool("showHiddenFiles")
        })?,
        "theme selection overwrote base accent or unrelated settings"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    for (mode, capture) in [
        ("light", "chinese-colors-light"),
        ("dark", "chinese-colors-dark"),
    ] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:yanzhi"), cx)?;
        polish::capture(handle, capture, cx)?;
    }
    completed.push("theme-palette-applies-in-light-and-dark-with-user-overrides");
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed
        == crate::theme::DEFAULT_SEED)?);
    press(handle, format!("theme-enable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-palette:{ID}:dailan"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-uninstall:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.seed == crate::theme::DEFAULT_SEED
            && ThemeRegistry::from_settings(&this.settings)
                .packages
                .is_empty()
    })?);
    completed.push("theme-disable-and-uninstall-restore-original-accent");
    press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-enable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 1, cx).await?;
    click(handle, ("legacy-palette", 1usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == 0x5EEAD4
                && ThemeRegistry::from_settings(&this.settings)
                    .active
                    .is_none()
        })?,
        "manual accent selection left a hidden active theme"
    );
    completed.push("manual-base-palette-clears-theme-provider");
    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:yanzhi"), cx)?;
    click(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    let mut local = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.available_theme.clone().unwrap()
    })?;
    local.id = "example.my-theme".into();
    local.name = "我的中国色".into();
    let path = inspect(handle, entity, cx, |this, _, _| {
        this.local_directory().unwrap()
    })?
    .join("my-theme.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&local)?)?;
    press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "local theme installed", |this| {
        ThemeRegistry::from_settings(&this.settings).packages.len() == 2
    })
    .await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        ThemeRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.package.id == "example.my-theme" && !p.bundled && !p.enabled)
    })?);
    press(handle, "theme-enable:example.my-theme", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, "theme-palette:example.my-theme:dailan", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0x425066)?);
    press(handle, "theme-uninstall:example.my-theme", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0x5EEAD4)?);
    completed.push("independent-json-theme-installs-as-local-and-uses-the-same-lifecycle");
    press(handle, "plugin-category:official", cx)?;
    press(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.form["workbench-name"]
                .update(cx, |input, cx| input.set_value("中国色工作台", window, cx));
        })
    })?;
    press(handle, "workbench-save", cx)?;
    idle(handle, entity, cx).await?;
    let profile = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.profiles.profiles[0].id.clone()
    })?;
    press(handle, "workbench-default", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.seed == crate::theme::DEFAULT_SEED
            && ThemeRegistry::from_settings(&this.settings)
                .active
                .is_none()
    })?);
    press(handle, format!("workbench-apply:{profile}"), cx)?;
    idle(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.seed == 0xC04851
            && ThemeRegistry::from_settings(&this.settings)
                .active
                .is_some()
    })?);
    completed.push("saved-workbench-composes-theme-provider-and-restores-after-built-in-default");
    completed.push("theme-provider-and-base-accent-persist-for-independent-restart");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "restored theme", |this| {
        this.seed == 0xC04851
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = ThemeRegistry::from_settings(&this.settings);
            registry.packages.len() == 1
                && registry.packages[0].enabled
                && registry.packages[0].bundled
                && registry.active_palette().is_some_and(|p| p.id == "yanzhi")
                && this.settings.string("accentColor") == "#5EEAD4"
                && this.settings.string("colorIcon") == "#2468AC"
                && this.settings.bool("showHiddenFiles")
        })?,
        "restart lost theme package, selection or base preferences"
    );
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0x5EEAD4)?);
    completed.push("independent-process-restores-theme-and-original-accent-on-disable");
    Ok(())
}
