//! 通过同一对话框执行编辑、收藏、跨目录复用和重启后删除。测试目录由 UI runner 创建。
use super::{
    polish::{capture, frames},
    *,
};
use aether_core::settings::recipes::saved;
use std::fs;

async fn open(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<()> {
    key(handle, "cmd-shift-r", cx)?;
    wait(handle, entity, cx, "initial local preview", |this| {
        !this.dialog_busy && this.dialog == Some(Dialog::AI)
    })
    .await?;
    click(handle, "organize-recipe", cx)?;
    frames(handle, cx, 5).await?;
    ensure!(entity.read_with(cx, |this, cx| !this.uses_ai_instruction()
        && this.ai_plan.is_none()
        && this.input("organize-rule", cx).is_empty()));
    Ok(())
}
fn edit(handle: AnyWindowHandle, field: &str, value: &str, cx: &mut AsyncApp) -> Result<()> {
    click(handle, field.to_owned(), cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)
}
async fn preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        !entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)),
        "Preview unexpectedly disabled"
    );
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "recipe preview", |this| {
        !this.dialog_busy && this.ai_plan.is_some()
    })
    .await?;
    frames(handle, cx, 6).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.ai_plan
            .as_ref()
            .is_some_and(|p| p.is_local() && !p.is_model() && p.plugin().is_none())
    }));
    Ok(())
}
pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let files = root.join("广州旅行");
    fs::create_dir_all(files.join("照片库"))?;
    for name in ["海岸.jpg", "海滩.png", "行程.pdf", "海景.txt", "日记.jpg"] {
        fs::write(files.join(name), "local")?;
    }
    go(handle, entity, &files, cx).await?;
    toolbar_layout::resize_to(handle, 1130., 780., cx).await?;
    open(handle, entity, cx).await?;
    capture(handle, "rule-empty", cx)?;
    click(handle, ("recipe-example", 0usize), cx)?;
    preview(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().unwrap().rows().len()
            == 4)
    );
    edit(handle, "organize-rule", "删除这些文件", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(
        entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)
            && this.ai_plan.is_none())
    );
    capture(handle, "rule-refused", cx)?;
    edit(
        handle,
        "organize-rule",
        "把名称包含「海」的图片移到「精修」",
        cx,
    )?;
    frames(handle, cx, 4).await?;
    capture(handle, "rule-filter", cx)?;
    click(handle, "recipe-save", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        saved(&this.settings).len() == 1
            && !this.settings.values["fileRecipes"]
                .to_string()
                .contains("广州")
    }));
    preview(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().unwrap().rows().len()
            == 3)
    );
    capture(handle, "rule-preview", cx)?;
    click(handle, "organize-details", cx)?;
    click(handle, ("organize-edit", 0usize), cx)?;
    edit(handle, "organize-name", "临时名称", cx)?;
    click(handle, "apply-edit", cx)?;
    wait(handle, entity, cx, "edited folder name", |this| {
        !this.dialog_busy
            && this
                .ai_plan
                .as_ref()
                .is_some_and(|p| p.preview()[0].contains("临时名称"))
    })
    .await?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        !files.join("临时名称").exists()
            && !files.join("精修").exists()
            && files.join("海岸.jpg").is_file()
    );
    completed.push("edit-and-cancel-without-writes-or-implicit-authorization");

    let other = root.join("青岛旅行");
    fs::create_dir(&other)?;
    for name in ["海风.jpg", "海报.pdf", "港口.png", "海岛.jpg"] {
        fs::write(other.join(name), "later")?;
    }
    go(handle, entity, &other, cx).await?;
    check_files(handle, entity, &["海风.jpg", "海报.pdf", "港口.png"], cx)?;
    open(handle, entity, cx).await?;
    click(handle, "recipe-library", cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "rule-library", cx)?;
    click(handle, ("recipe-load", 0usize), cx)?;
    frames(handle, cx, 4).await?;
    ensure!(
        entity.read_with(cx, |this, cx| this.ai_plan.is_none()
            && this.input("organize-rule", cx).contains("精修"))
            && !other.join("精修").exists()
    );
    preview(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().unwrap().rows().len()
            == 2)
    );
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "only matching selection moved",
        |this| this.dialog.is_none() && other.join("精修/海风.jpg").is_file(),
    )
    .await?;
    ensure!(
        ["海报.pdf", "港口.png", "海岛.jpg"]
            .iter()
            .all(|s| other.join(s).exists())
            && !other.join("临时名称").exists()
            && !files.join("精修").exists()
    );
    completed.push("saved-rule-rebound-to-new-selection-without-last-batch-edits");
    let batch = root.join("相册");
    fs::create_dir(&batch)?;
    for name in ["A.JPG", "B.JPG", "C.png"] {
        fs::write(batch.join(name), "photo")?;
    }
    go(handle, entity, &batch, cx).await?;
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    open(handle, entity, cx).await?;
    edit(handle, "organize-rule", "Rename *.jpg to Sea_01", cx)?;
    preview(handle, entity, cx).await?;
    capture(handle, "rule-number", cx)?;
    click(handle, "organize-details", cx)?;
    click(handle, ("organize-check", 1usize), cx)?;
    click(handle, ("organize-edit", 0usize), cx)?;
    frames(handle, cx, 5).await?;
    capture(handle, "rule-edit", cx)?;
    edit(handle, "organize-name", "Cover.JPG", cx)?;
    click(handle, "apply-edit", cx)?;
    wait(handle, entity, cx, "manual rename update", |this| {
        !this.dialog_busy
            && this
                .ai_plan
                .as_ref()
                .is_some_and(|p| p.preview()[0].contains("Cover.JPG"))
    })
    .await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "manual rename committed", |this| {
        this.dialog.is_none() && batch.join("Cover.JPG").is_file()
    })
    .await?;
    ensure!(
        batch.join("C.png").is_file()
            && batch.join("B.JPG").is_file()
            && !batch.join("A.JPG").exists()
    );
    completed.push("compact-english-numbering-review-exclude-and-edit");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(entity.read_with(cx, |this, _| saved(&this.settings).len() == 1));
    let batch = root.join("新照片");
    fs::create_dir(&batch)?;
    fs::write(batch.join("海鸥.jpg"), "birds")?;
    go(handle, entity, &batch, cx).await?;
    open(handle, entity, cx).await?;
    click(handle, "recipe-library", cx)?;
    click(handle, ("recipe-load", 0usize), cx)?;
    preview(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.ai_plan.as_ref().unwrap().preview()[1].contains("精修/海鸥.jpg")
    }));
    click(handle, "recipe-library", cx)?;
    click(handle, ("recipe-remove", 0usize), cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| saved(&this.settings).is_empty())
            && batch.join("海鸥.jpg").exists()
            && !batch.join("精修").exists()
    );
    completed.push("cold-start-local-rule-rebuilt-for-current-folder-and-removed");
    Ok(())
}
