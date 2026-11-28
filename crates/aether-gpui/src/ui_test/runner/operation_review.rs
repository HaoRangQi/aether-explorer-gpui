use super::*;
use aether_core::{ConflictStrategy, operations::FileOperation};

fn has_conflict_choices(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<bool> {
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("operation review requires GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    Ok(tree["nodes"]
        .as_object()
        .context("AX nodes")?
        .values()
        .any(|node| node["element_id"] == "Name(\"operation-conflict-choices\")"))
}

async fn prepare(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.conflict = ConflictStrategy::Abort;
            this.prepare(
                FileOperation::CreateFile {
                    parent: root.to_owned(),
                    name: name.into(),
                    contents: b"new fixture".to_vec(),
                },
                window,
                cx,
            );
        })
    })?;
    wait(handle, entity, cx, "operation reviewed", |this| {
        !this.dialog_busy
    })
    .await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "review fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    prepare(handle, entity, root, "first-file.pdf", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .operation_plan
            .is_some())?,
        "new file plan failed"
    );
    polish::capture(handle, "new-file-review", cx)?;
    ensure!(
        !has_conflict_choices(handle, cx)?,
        "nonexistent new file incorrectly shows name-conflict choices"
    );
    confirm(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("first-file.pdf"))? == b"new fixture",
        "create changed file bytes"
    );
    completed.push("new-file-review-hides-conflict-options-and-creates-file");

    prepare(handle, entity, root, "", cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_some())?,
        "invalid name was accepted"
    );
    ensure!(
        !has_conflict_choices(handle, cx)?,
        "validation error incorrectly shows conflict choices"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("invalid-name-error-does-not-imply-conflict");

    std::fs::write(root.join("existing.txt"), b"original fixture")?;
    prepare(handle, entity, root, "existing.txt", cx).await?;
    ensure!(
        has_conflict_choices(handle, cx)?,
        "real conflict has no resolution options"
    );
    polish::capture(handle, "actual-conflict-review", cx)?;
    click(handle, ("conflict", 1usize), cx)?;
    confirm(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("existing.txt"))? == b"original fixture",
        "Keep Both overwrote original"
    );
    ensure!(
        std::fs::read_dir(root)?
            .filter_map(|entry| entry.ok())
            .any(|entry| entry.file_name() != "existing.txt"
                && entry.file_name().to_string_lossy().starts_with("existing")
                && std::fs::read(entry.path()).ok().as_deref() == Some(b"new fixture")),
        "Keep Both did not create new file"
    );
    completed.push("actual-conflict-offers-keep-both-and-preserves-original");
    Ok(())
}
