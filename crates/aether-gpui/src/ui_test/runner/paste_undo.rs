use super::*;

async fn paste(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    source: &Path,
    target: &Path,
    cut: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(
        handle,
        entity,
        source.parent().context("source parent")?,
        cx,
    )
    .await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            let key = aether_core::EntryKey(aether_core::Location::Local(source.to_owned()));
            let selected = this.tab_mut().pane_mut().selection.selected_mut();
            selected.clear();
            selected.insert(key);
            this.focus.focus(window, cx);
        })
    })?;
    key(handle, if cut { "cmd-x" } else { "cmd-c" }, cx)?;
    go(handle, entity, target, cx).await?;
    key(handle, "cmd-v", cx)?;
    polish::frames(handle, cx, 16).await?;
    wait(handle, entity, cx, "paste preflight", |this| {
        !this.dialog_busy
    })
    .await
}

async fn settled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "file task settled", |this| {
        !crate::views::native::active_tasks(&this.services)
    })
    .await?;
    polish::frames(handle, cx, 8).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let source = root.join("alpha.txt");
    let target = root.join("destination");
    let output = target.join("alpha.txt");
    paste(handle, entity, &source, &target, false, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "ordinary paste still asks for confirmation"
    );
    settled(handle, entity, cx).await?;
    ensure!(std::fs::read(&output)? == std::fs::read(&source)?);
    completed.push("ordinary-paste-executes-without-confirmation");

    key(handle, "cmd-l", cx)?;
    text(handle, "text-undo-fixture", cx)?;
    key(handle, "cmd-z", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| !this
            .path_input
            .read(cx)
            .value()
            .contains("text-undo-fixture"))?,
        "Cmd+Z did not undo text editing"
    );
    ensure!(output.exists(), "text undo changed files");
    key(handle, "escape", cx)?;
    key(handle, "cmd-z", cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(
        !output.exists() && source.exists(),
        "Cmd+Z did not undo the copy"
    );
    completed.push("cmd-z-respects-text-focus-and-undoes-copy");

    paste(handle, entity, &source, &target, false, cx).await?;
    settled(handle, entity, cx).await?;
    std::fs::write(&source, "updated source\n")?;
    paste(handle, entity, &source, &target, false, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.operation_conflict)?,
        "missing collision choice"
    );
    polish::capture(handle, "paste-name-conflict", cx)?;
    let labels = operation_guide::labels(handle, cx)?;
    ensure!(labels.iter().any(|s| s == "已选 1 项 · 新增 0 · 同名 1"));
    ensure!(
        labels
            .iter()
            .any(|s| s.contains("替换") && s.contains("无法撤销"))
    );
    key(handle, "enter", cx)?;
    ensure!(
        std::fs::read_to_string(&output)? == "alpha fixture\n",
        "Enter silently resolved a collision"
    );
    click(handle, "dialog-cancel", cx)?;
    ensure!(std::fs::read_to_string(&output)? == "alpha fixture\n");
    completed.push("collision-shows-choices-and-cancel-or-enter-preserves-files");

    paste(handle, entity, &source, &target, false, cx).await?;
    click(handle, ("conflict", 2usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .dialog
        .is_none())?);
    ensure!(std::fs::read_to_string(&output)? == "alpha fixture\n");
    completed.push("skip-keeps-existing-content-without-second-confirmation");

    paste(handle, entity, &source, &target, false, cx).await?;
    click(handle, ("conflict", 1usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(std::fs::read_to_string(target.join("alpha copy.txt"))? == "updated source\n");
    ensure!(std::fs::read_to_string(&output)? == "alpha fixture\n");
    key(handle, "cmd-z", cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(!target.join("alpha copy.txt").exists() && output.exists());
    completed.push("keep-both-and-undo-only-affect-the-new-copy");

    paste(handle, entity, &source, &target, false, cx).await?;
    click(handle, ("conflict", 3usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(std::fs::read_to_string(&output)? == "updated source\n");
    paste(handle, entity, &source, &target, false, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.operation_conflict)?,
        "paste reused previous Replace policy"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("replace-is-explicit-and-never-reused-by-the-next-paste");

    paste(handle, entity, &source, &target, false, cx).await?;
    std::fs::rename(&output, target.join("original-held.txt"))?;
    std::fs::write(&output, "changed during choice\n")?;
    click(handle, ("conflict", 3usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&output)? == "changed during choice\n",
        "conflict choice overwrote a new object"
    );
    completed.push("conflict-choice-refuses-a-target-replaced-while-the-dialog-is-open");

    paste(handle, entity, &source, root, false, cx).await?;
    click(handle, ("conflict", 3usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.operation_conflict)?,
        "same-file replacement was enabled"
    );
    click(handle, ("conflict", 1usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(std::fs::read_to_string(root.join("alpha copy.txt"))? == "updated source\n");
    ensure!(source.exists());
    completed.push("same-folder-copy-keeps-original-and-offers-keep-both");

    let moved_source = root.join("beta.txt");
    paste(handle, entity, &moved_source, &target, true, cx).await?;
    settled(handle, entity, cx).await?;
    ensure!(!moved_source.exists() && target.join("beta.txt").exists());
    key(handle, "cmd-z", cx)?;
    polish::frames(handle, cx, 16).await?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&moved_source)? == "beta fixture\n"
            && !target.join("beta.txt").exists()
    );
    completed.push("cmd-z-restores-moved-file-to-its-source");
    Ok(())
}
