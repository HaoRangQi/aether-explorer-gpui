use super::{
    plugin_platform::{idle, press},
    *,
};
use crate::theme;
use aether_core::theme_plugins::ThemeRegistry;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use serde_json::Value;

const ID: &str = "official.chinese-colors";

async fn choose_palette(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &str,
    palette: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    let target = format!("theme-palette:{id}:{palette}");
    category_settings::reveal_setting(handle, 0, target.clone(), cx)?;
    click(handle, target, cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "theme catalog", |this| {
        !this.plugin_workbench.available_themes.is_empty()
    })
    .await?;
    let iris = theme::SEEDS
        .iter()
        .position(|(_, seed)| *seed == 0xCFB8F4)
        .context("missing iris base color")?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    draw(handle, cx)?;
    ensure!(
        theme_menus::bounds(handle, "settings-palette-library-toggle").is_err(),
        "uninstalled theme plugin still exposes More palettes"
    );
    completed.push("uninstalled-theme-has-no-more-palettes-or-install-prompt");
    click(handle, ("settings-section", 8usize), cx)?;
    let mut old = theme_menus::package();
    old.version = "0.1.0".into();
    old.contributes
        .palettes
        .retain(|p| p.surface_seed.is_none());
    entity.update(cx, |this, cx| {
        this.change_theme_plugins(|registry| registry.install(old, true), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            ThemeRegistry::from_settings(&this.settings).packages[0]
                .package
                .version
                == "0.1.0"
                && this
                    .plugin_workbench
                    .available_themes
                    .iter()
                    .any(|p| p.id == ID && p.version == "0.4.1")
        })?,
        "old installed theme was silently upgraded"
    );
    press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let registry = ThemeRegistry::from_settings(&this.settings);
        registry.packages.len() == 1
            && registry.packages[0].package.version == "0.4.1"
            && registry.packages[0].enabled
            && registry.active.is_none()
    })?);
    completed.push("old-official-theme-requires-explicit-bundled-version-install");
    completed.push("official-theme-installs-enabled-without-selecting-a-palette");
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    let package = theme_menus::package();
    for category in ["traditional", "contrast", "inspiration"] {
        ensure!(theme_menus::bounds(handle, format!("theme-category:{ID}:{category}")).is_ok());
    }
    for palette in &package.contributes.palettes {
        let card = theme_menus::bounds(handle, format!("theme-palette:{ID}:{}", palette.id))?;
        ensure!(
            (f32::from(card.size.width) - 180.).abs() < 1.,
            "palette {} stretched beyond the compact card width: {:?}",
            palette.id,
            card.size
        );
    }
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let buttons = window.find_all_by_role(Role::Button);
        for palette in &package.contributes.palettes {
            let id = ElementId::from(format!("theme-palette:{ID}:{}", palette.id));
            let button = buttons
                .iter()
                .find(|button| button.path().contains(&id))
                .with_context(|| format!("missing palette {}", palette.id))?;
            ensure!(
                button.disabled() == Some(true),
                "disabled theme exposed enabled palette {}",
                palette.id
            );
        }
        ensure!(package.contributes.palettes.len() == 30);
        Ok(())
    })??;
    click(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        ThemeRegistry::from_settings(&this.settings)
            .active
            .is_none()
    })?);
    polish::capture(handle, "theme-disabled-traditional-cards", cx)?;
    completed.push("installed-disabled-theme-shows-three-categories-and-30-disabled-preview-cards");
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-enable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("colorIcon", json!("#2468AC"), cx);
        this.set_setting("showHiddenFiles", json!(true), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    choose_palette(handle, entity, ID, "yanzhi", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == 0xC04851
                && this.settings.string("accentColor") == "#78D7C1"
                && this.settings.string("colorIcon").is_empty()
                && this.settings.bool("showHiddenFiles")
        })?,
        "theme selection did not clear old colors while preserving base accent and unrelated settings"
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
        click(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
        theme_menus::saved(handle, entity, cx).await?;
        polish::capture(handle, capture, cx)?;
        category_settings::reveal_setting(
            handle,
            0,
            format!("theme-palette:{ID}:yanzhi-dailan"),
            cx,
        )?;
        click(handle, format!("theme-palette:{ID}:yanzhi-dailan"), cx)?;
        theme_menus::saved(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                let registry = ThemeRegistry::from_settings(&this.settings);
                let palette = registry.active_palette().unwrap();
                palette.id == "yanzhi-dailan"
                    && theme::tokens()
                        == theme::preview_theme_tokens(palette, this.dark, &this.settings)
                    && theme::tokens().app
                        != theme::preview_tokens(this.seed, this.dark, &this.settings).app
            })?,
            "contrast card preview and applied workbench differ in {mode}"
        );
        polish::capture(handle, &format!("chinese-contrast-{mode}"), cx)?;
    }
    completed.push("theme-palette-applies-complete-colors-in-light-and-dark");
    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:zhuqing-ouhe"), cx)?;
    click(handle, format!("theme-palette:{ID}:zhuqing-ouhe"), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    let base_seed = theme::SEEDS
        .iter()
        .position(|(_, seed)| *seed == 0x789262)
        .unwrap();
    category_settings::reveal_setting(handle, 0, ("seed", base_seed), cx)?;
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let id = ElementId::from(("seed", base_seed));
        let buttons = window.find_all_by_role(Role::Button);
        let button = buttons
            .iter()
            .find(|button| button.path().contains(&id))
            .context("missing base seed button")?;
        ensure!(
            button.selected() != Some(true),
            "contrast theme incorrectly selects the single-color base seed"
        );
        Ok(())
    })??;
    completed.push("contrast-theme-does-not-select-the-different-single-color-base-palette");
    category_settings::reveal_setting(handle, 0, "save-palette", cx)?;
    click(handle, "save-palette", cx)?;
    click(handle, "preference-value", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "撞色快照", cx)?;
    click(handle, "dialog-confirm", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let snapshot = inspect(handle, entity, cx, |this, _, _| {
        (
            theme::tokens(),
            this.settings.values["customColorPalettes"][0].clone(),
            theme::scheme_for_settings(this.seed, this.dark, &this.settings),
        )
    })?;
    ensure!(
        snapshot.1["colors"]
            .as_object()
            .is_some_and(|colors| colors.len() == 15)
            && snapshot.1["surfaceSeed"] == "#D7A3B4"
    );
    category_settings::reveal_setting(handle, 0, ("seed", iris), cx)?;
    click(handle, ("seed", iris), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, ("apply-palette", 0usize), cx)?;
    click(handle, ("apply-palette", 0usize), cx)?;
    theme_menus::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            theme::tokens() == snapshot.0
                && theme::scheme_for_settings(this.seed, this.dark, &this.settings) == snapshot.2
                && this.settings.string("surfaceSeed") == "#D7A3B4"
                && ThemeRegistry::from_settings(&this.settings)
                    .active
                    .is_none()
                && this.services.store.load_settings().is_ok_and(|settings| {
                    settings.values["customColorPalettes"][0] == snapshot.1
                        && settings.string("surfaceSeed") == "#D7A3B4"
                })
        })?,
        "saved contrast palette lost its surface seed colors"
    );
    completed.push("saved-contrast-palette-retains-every-scheme-role-without-provider");
    entity.update(cx, |this, cx| {
        for key in [
            "colorSelectedFg",
            "colorSelectedBg",
            "colorHoverFg",
            "colorHoverBg",
            "colorPanelBg",
            "colorTextPrimary",
            "colorTextSecondary",
            "colorBorder",
            "colorDivider",
            "colorShadow",
            "colorActiveIconBg",
            "colorTagSelected",
            "colorSearchBg",
            "colorAppBg",
        ] {
            this.set_setting(key, Value::Null, cx);
        }
        this.set_setting("colorIcon", json!("#2468AC"), cx);
        this.set_setting("accentColor", json!("#78D7C1"), cx);
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    choose_palette(handle, entity, ID, "yanzhi-dailan", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed
        == crate::theme::DEFAULT_SEED)?);
    press(handle, format!("theme-enable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    choose_palette(handle, entity, ID, "dailan", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(!super::plugin_rows::present(
        handle,
        &format!("theme-uninstall:{ID}"),
        cx
    )?);
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        this.seed == crate::theme::DEFAULT_SEED
            && ThemeRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == ID && p.bundled && !p.enabled)
    })?);
    completed.push("official-theme-disable-restores-original-accent-and-retains-installation-without-uninstall");
    // 模拟提供方文件丢失，独立验证消费端清理；不把官方包移除伪装成用户卸载入口。
    entity.update(cx, |this, cx| {
        this.change_theme_plugins(|r| r.uninstall(ID), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    super::super::BOUNDS.with(|all| {
        all.borrow_mut()
            .remove(&(handle.window_id(), "settings-palette-library-toggle".into()));
    });
    entity.update(cx, |_, cx| cx.notify());
    draw(handle, cx)?;
    ensure!(
        theme_menus::bounds(handle, "settings-palette-library-toggle").is_err(),
        "removing last provider fixture left More palettes visible"
    );
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-install:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    choose_palette(handle, entity, ID, "yanzhi", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, ("seed", iris), cx)?;
    click(handle, ("seed", iris), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.seed == 0xCFB8F4
                && ThemeRegistry::from_settings(&this.settings)
                    .active
                    .is_none()
        })?,
        "manual accent selection left a hidden active theme"
    );
    completed.push("manual-base-palette-clears-theme-provider");
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, format!("theme-palette:{ID}:yanzhi"), cx)?;
    click(handle, format!("theme-palette:{ID}:yanzhi"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, ("settings-section", 8usize), cx)?;
    let mut local = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench
            .available_themes
            .iter()
            .find(|p| p.id == ID)
            .cloned()
            .unwrap()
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
            .any(|p| p.package.id == "example.my-theme" && !p.bundled && p.enabled)
    })?);
    choose_palette(handle, entity, "example.my-theme", "yanzhi-dailan", cx).await?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0xC04851)?);
    click(handle, ("settings-section", 0usize), cx)?;
    theme_menus::reveal_palette(handle, entity, 0, cx).await?;
    ensure!(theme_menus::bounds(handle, "theme-category:example.my-theme:traditional").is_ok());
    ensure!(theme_menus::bounds(handle, "theme-category:example.my-theme:contrast").is_ok());
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "theme-uninstall:example.my-theme", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0xCFB8F4)?);
    completed.push("independent-json-theme-installs-as-local-and-uses-the-same-lifecycle");
    press(handle, "plugin-category:official", cx)?;
    choose_palette(handle, entity, ID, "yanzhi-dailan", cx).await?;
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
                && registry.active_palette().is_some_and(|p| {
                    p.id == "yanzhi-dailan" && p.surface_seed.as_deref() == Some("#284877")
                })
                && this.settings.string("accentColor") == "#CFB8F4"
                && this.settings.string("colorIcon").is_empty()
                && this.settings.bool("showHiddenFiles")
                && this.settings.values["customColorPalettes"][0]["colors"]
                    .as_object()
                    .is_some_and(|colors| colors.len() == 15)
                && this.settings.values["customColorPalettes"][0]["surfaceSeed"] == "#D7A3B4"
        })?,
        "restart lost theme package, selection or base preferences"
    );
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, format!("theme-disable:{ID}"), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.seed == 0xCFB8F4)?);
    completed.push("independent-process-restores-theme-and-original-accent-on-disable");
    Ok(())
}
