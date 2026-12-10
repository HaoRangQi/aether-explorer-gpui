use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = aether_core::language_plugins::bundled_packages()
        .iter()
        .find(|package| package.id == "official.language-fr")
        .context("French bundle")?
        .clone();
    let expected = package.clone();
    let selected = inspect(handle, entity, cx, |this, _, _| {
        this.settings.string("language").to_owned()
    })?;
    entity.update(cx, |this, cx| {
        let mut previous = package.clone();
        previous.version = "1.0.0".into();
        previous.contributes.language.messages.remove("列表缩放");
        this.change_language_plugins(
            |settings| aether_core::language_plugins::install(settings, &previous, true),
            cx,
        );
    });
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    ensure!(
        plugin_rows::present(handle, "language-update:official.language-fr", cx)?,
        "installed language package has no bundled-update action"
    );
    plugin_platform::press(handle, "language-update:official.language-fr", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let options = aether_core::language_plugins::options(&this.settings);
            let installed = options
                .iter()
                .find(|entry| aether_core::language_plugins::plugin_id(entry) == expected.id)
                .unwrap();
            installed["version"] == expected.version
                && installed["messages"]["列表缩放"]
                    == expected.contributes.language.messages["列表缩放"]
                && installed["enabled"] == true
                && this.settings.string("language") == selected
        })?,
        "bundled update did not replace messages/version while preserving selected language"
    );
    ensure!(
        !plugin_rows::present(handle, "language-update:official.language-fr", cx)?,
        "up-to-date package still offers update"
    );
    polish::capture(handle, "language-bundled-update", cx)?;
    completed
        .push("installed-language-update-replaces-messages-and-version-without-changing-selection");
    Ok(())
}
