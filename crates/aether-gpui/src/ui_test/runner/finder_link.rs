use super::*;
use aether_core::domain::Location;
use std::collections::BTreeSet;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let first = root.join("finder-link-one");
    let second = root.join("finder-link-two");
    std::fs::create_dir_all(&first)?;
    std::fs::create_dir_all(&second)?;
    let first = first.canonicalize()?;
    let second = second.canonicalize()?;
    let request =
        std::env::temp_dir().join(format!("aether-finder-link-{}.json", std::process::id()));
    std::fs::write(
        &request,
        serde_json::to_vec(&json!({"paths": [first.to_str().unwrap(), second.to_str().unwrap()]}))?,
    )?;
    let inbox = std::env::var_os("AETHER_FINDER_INBOX")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/aether-finder-inbox"));
    std::fs::create_dir_all(&inbox)?;
    let request_name = format!("ui-{}.json", std::process::id());
    std::fs::write(
        inbox.join(&request_name),
        serde_json::to_vec(&json!({"paths": [first.to_str().unwrap(), second.to_str().unwrap()]}))?,
    )?;
    let before = inspect(handle, entity, cx, |this, _, _| this.tabs.len())?;
    wait(handle, entity, cx, "Finder service link tabs", |this| {
        this.tabs.len() >= before + 2
    })
    .await?;
    let directories = inspect(handle, entity, cx, |this, _, _| {
        this.tabs
            .iter()
            .filter_map(|tab| match &tab.pane().location {
                Location::Local(path) => Some(path.clone()),
                _ => None,
            })
            .collect::<BTreeSet<_>>()
    })?;
    ensure!(
        directories.contains(&first),
        "Finder link omitted the first directory"
    );
    ensure!(
        directories.contains(&second),
        "Finder link omitted the second directory"
    );
    ensure!(
        !inbox.join(&request_name).exists(),
        "Finder link request was not consumed"
    );
    completed.push("finder-service-link-opens-one-tab-per-selected-directory");
    Ok(())
}
