use super::{
    plugin_platform::{idle, press, result},
    *,
};

const PLUGIN: &str = "cleanroom.stream-recovery";

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "recovery fixtures", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    let package = std::env::var_os("AETHER_RECOVERY_PLUGIN_PACKAGE")
        .context("set AETHER_RECOVERY_PLUGIN_PACKAGE to the public SDK recovery component")?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![PathBuf::from(package)]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "recovery component installed", |this| {
        this.plugin_workbench
            .registry
            .installed
            .iter()
            .any(|package| package.manifest.id == PLUGIN)
    })
    .await?;
    idle(handle, entity, cx).await?;
    click(handle, "dismiss-notice", cx)?;
    press(handle, format!("code-enable:{PLUGIN}"), cx)?;
    idle(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    for (handler, marker) in [
        ("rows", "oversized-row-batch-recovers-to-129-native-rows"),
        (
            "cell",
            "oversized-cell-rejection-does-not-break-plugin-session",
        ),
        ("frame", "oversized-frame-recovers-with-contiguous-batches"),
        ("progress", "invalid-progress-recovers-with-valid-output"),
    ] {
        click(handle, "plugin-commands", cx)?;
        click(handle, format!("plugin-command:{PLUGIN}:{handler}"), cx)?;
        result(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.plugin_workbench.table.as_ref().is_some_and(|table| {
                    table.complete
                        && table.rows.len() == 129
                        && table.rows[128].cells == [format!("Recovered after {handler} rejection")]
                })
            })?,
            "corrected {handler} output did not reach the native table"
        );
        click(handle, "plugin-row:0", cx)?;
        key(handle, "end", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .plugin_workbench
                .selected_row)?
                == Some(128),
            "corrected output could not reach its last virtual row"
        );
        if handler == "frame" {
            polish::capture(handle, "plugin-recovered-frame", cx)?;
        }
        completed.push(marker);
        click(handle, "plugin-back", cx)?;
    }
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    press(handle, format!("code-disable:{PLUGIN}"), cx)?;
    idle(handle, entity, cx).await?;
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
        "recovery component uninstall did not reach the registry"
    );
    ensure!(std::fs::read_to_string(root.join("alpha.txt"))? == "alpha fixture\n");
    completed.push("recovery-component-uninstalls-with-selected-file-intact");
    Ok(())
}
