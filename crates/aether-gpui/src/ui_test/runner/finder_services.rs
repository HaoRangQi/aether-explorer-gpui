use super::{settings_controls::saved, *};

const ID: &str = "official.finder-services";

fn source_bundle(root: &Path) -> PathBuf {
    let source = root.join("finder-service-source/Aether Finder Services.service");
    let macos = source.join("Contents/MacOS");
    std::fs::create_dir_all(&macos).unwrap();
    std::fs::write(macos.join("aether-finder-service"), b"#!/bin/sh\nexit 0\n").unwrap();
    std::fs::write(
        source.join("Contents/Info.plist"),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\"><dict>\
         <key>CFBundleIdentifier</key><string>com.aether.explorer.gpui.finder-service</string>\
         <key>CFBundleExecutable</key><string>aether-finder-service</string>\
         </dict></plist>",
    )
    .unwrap();
    source
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let source = source_bundle(root);
    let destination = root.join("Services/Aether Finder Services.service");
    aether_platform::finder_services::set_test_paths(source, destination.clone());
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 9, cx).await?;
    let install = format!("finder-install:{ID}");
    category_settings::reveal_setting(handle, 9, install.clone(), cx)?;
    click(handle, install, cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::finder_plugins::FinderServiceRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == ID && p.enabled && !p.injected)
        })?,
        "installing the Finder service plugin did not enable it without injection"
    );
    completed.push("finder-service-plugin-installs-and-enables-without-injection");

    category_settings::reveal_setting(handle, 9, "finder-service-inject", cx)?;
    click(handle, "finder-service-inject", cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        destination.is_dir(),
        "injecting the Finder service did not install the service bundle"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::finder_plugins::FinderServiceRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == ID && p.enabled && p.injected)
        })?,
        "injecting the Finder service did not persist the injected state"
    );
    completed.push("finder-service-toggle-installs-and-persists-the-service-bundle");

    category_settings::reveal_setting(handle, 9, "finder-service-inject", cx)?;
    click(handle, "finder-service-inject", cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        !destination.exists(),
        "removing the Finder service did not remove the service bundle"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::finder_plugins::FinderServiceRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == ID && p.enabled && !p.injected)
        })?,
        "removing the Finder service did not clear the injected state"
    );
    completed.push("finder-service-toggle-removes-the-service-bundle");

    let disable = format!("finder-disable:{ID}");
    category_settings::reveal_setting(handle, 9, disable.clone(), cx)?;
    click(handle, disable, cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            aether_core::finder_plugins::FinderServiceRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == ID && !p.enabled && !p.injected)
        })?,
        "disabling the Finder service plugin did not clear both states"
    );
    completed.push("finder-service-plugin-disable-clears-injection");
    Ok(())
}
