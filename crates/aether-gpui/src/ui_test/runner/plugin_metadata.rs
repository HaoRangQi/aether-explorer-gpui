use super::{
    plugin_platform::{idle, press, result},
    *,
};

const PLUGIN: &str = "cleanroom.selection-metadata";

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "metadata fixtures", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    let package = std::env::var_os("AETHER_METADATA_PLUGIN_PACKAGE")
        .context("set AETHER_METADATA_PLUGIN_PACKAGE to the independent metadata probe")?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![PathBuf::from(package)]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "metadata package installed", |this| {
        this.plugin_workbench
            .registry
            .installed
            .iter()
            .any(|package| package.manifest.id == PLUGIN)
    })
    .await?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench
                .registry
                .installed
                .iter()
                .any(|package| {
                    package.manifest.id == PLUGIN
                        && !package.enabled
                        && package.manifest.capabilities.is_empty()
                        && package.granted.is_empty()
                })
        })?,
        "metadata plugin did not install disabled without permissions"
    );
    click(handle, "dismiss-notice", cx)?;
    polish::capture(handle, "plugin-metadata-disabled", cx)?;
    press(handle, format!("code-enable:{PLUGIN}"), cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench
                .registry
                .installed
                .iter()
                .any(|package| {
                    package.manifest.id == PLUGIN && package.enabled && package.granted.is_empty()
                })
        })?,
        "metadata plugin required or gained an unnecessary permission"
    );
    completed.push("metadata-plugin-installs-and-enables-without-file-read-grant");

    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "plugin-commands", cx)?;
    click(handle, format!("plugin-command:{PLUGIN}:metadata"), cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.table.as_ref().is_some_and(|table| {
                table.complete
                    && table.rows.len() == 1
                    && table.rows[0].cells == ["alpha.txt", "14"]
            })
        })?,
        "metadata result did not reach the native table"
    );
    polish::capture(handle, "plugin-metadata-result", cx)?;
    completed.push("public-sdk-metadata-component-returns-selected-name-and-size-in-real-app");
    click(handle, "plugin-back", cx)?;
    click(handle, "plugin-commands", cx)?;
    click(handle, format!("plugin-command:{PLUGIN}:probe-read"), cx)?;
    wait(handle, entity, cx, "denied metadata file read", |this| {
        this.plugin_workbench.task_error.is_some()
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench
                .task
                .as_ref()
                .and_then(|id| this.services.tasks.task(id))
                .and_then(|task| task.plugin_result)
                .and_then(|result| result.error)
                .is_some_and(|error| error.kind == aether_core::AppErrorKind::PermissionDenied)
        })?,
        "metadata plugin read was not denied by the real broker"
    );
    completed.push("metadata-token-does-not-authorize-file-content-read");
    click(handle, "plugin-back", cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    press(handle, format!("code-disable:{PLUGIN}"), cx)?;
    idle(handle, entity, cx).await?;
    polish::capture(handle, "plugin-metadata-stopped", cx)?;
    press(handle, format!("code-uninstall:{PLUGIN}"), cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench
                .registry
                .installed
                .iter()
                .all(|package| package.manifest.id != PLUGIN)
        })?,
        "metadata plugin uninstall did not reach the registry"
    );
    ensure!(std::fs::read_to_string(root.join("alpha.txt"))? == "alpha fixture\n");
    completed.push("metadata-plugin-stops-and-uninstalls-with-selected-file-intact");
    Ok(())
}
