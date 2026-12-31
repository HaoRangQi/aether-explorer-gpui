//! 每次重新建立独立的三项样本，核对确认前的影响和确认后的文件内容。
use super::*;
use crate::state::transfer_target::{TargetCandidate, TargetOrigin};
use aether_core::ObjectIdentity;
use std::fs;

async fn checked(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "batch preflight", |this| {
        !this.dialog_busy
    })
    .await?;
    polish::frames(handle, cx, 4).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "batch fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    for (case, moving, policy, expected) in [
        ("cancel", false, 0, ""),
        (
            "skip-copy",
            false,
            2,
            "预计复制 2 项 · 跳过 1 项 · 保留源文件",
        ),
        ("skip-move", true, 2, "预计移动 2 项 · 跳过 1 项，留在原处"),
        ("both", false, 1, "预计复制 3 项 · 自动改名 1 项"),
        ("replace", true, 3, "预计移动 3 项 · 替换 1 项"),
        ("changed", false, 3, ""),
    ] {
        let from = root.join(case).join("原片");
        let to = root.join(case).join("交付");
        fs::create_dir_all(&from)?;
        fs::create_dir_all(&to)?;
        let mut sources = Vec::new();
        for name in ["a.jpg", "b.jpg", "c.jpg"] {
            let path = from.join(name);
            fs::write(&path, name)?;
            sources.push((path.clone(), ObjectIdentity::read(&path)?));
        }
        fs::write(to.join("c.jpg"), "old")?;
        fs::write(to.join("备注.txt"), "keep")?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.begin_transfer_target(sources, moving, Vec::new(), window, cx);
                this.choose_transfer_target(
                    TargetCandidate::new(to.clone(), TargetOrigin::Explicit),
                    cx,
                );
            })
        })?;
        checked(handle, entity, cx).await?;
        ensure!(entity.read_with(cx, |this, _| this.operation_plan.is_none()
            && this.operation_conflict));
        ensure!(
            operation_guide::labels(handle, cx)?
                .iter()
                .any(|s| s == "已选 3 项 · 新增 2 · 同名 1"),
            "missing batch counts"
        );
        if case == "changed" {
            fs::rename(to.join("c.jpg"), to.join("held"))?;
            fs::write(to.join("c.jpg"), "changed")?;
        }
        if policy != 0 {
            click(handle, ("target-conflict", policy as usize), cx)?;
            checked(handle, entity, cx).await?;
        }
        if expected.is_empty() {
            ensure!(entity.read_with(cx, |this, _| this.operation_plan.is_none()));
            key(handle, "escape", cx)?;
            ensure!(fs::read_dir(&from)?.count() == 3 && !to.join("a.jpg").exists());
            ensure!(
                fs::read_to_string(to.join("c.jpg"))?
                    == if case == "cancel" { "old" } else { "changed" }
            );
        } else {
            ensure!(
                operation_guide::labels(handle, cx)?
                    .iter()
                    .any(|s| s.contains(expected)),
                "missing impact: {expected}"
            );
            polish::capture(handle, case, cx)?;
            click(handle, "dialog-confirm", cx)?;
            direct_complete(handle, entity, cx).await?;
            for name in ["a.jpg", "b.jpg"] {
                ensure!(
                    fs::read_to_string(to.join(name))? == name
                        && from.join(name).exists() != moving
                );
            }
            ensure!(from.join("c.jpg").exists() == (case != "replace"));
            ensure!(
                fs::read_to_string(to.join("c.jpg"))?
                    == if case == "replace" { "c.jpg" } else { "old" }
            );
            if case == "both" {
                ensure!(
                    fs::read_dir(&to)?
                        .flatten()
                        .any(|e| fs::read(e.path()).is_ok_and(|v| v == b"c.jpg"))
                );
            }
        }
        ensure!(fs::read(to.join("备注.txt"))? == b"keep");
        completed.push(case);
    }
    Ok(())
}
