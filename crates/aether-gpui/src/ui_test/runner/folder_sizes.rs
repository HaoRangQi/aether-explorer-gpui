//! 真实窗口验证：保留扫描屏障以观察动画，放行后仍执行生产递归统计。
use super::*;
use aether_core::{CancelToken, fs::DirectorySize};
use std::sync::atomic::Ordering;

struct ScanHold;
impl ScanHold {
    fn new() -> Self {
        crate::ui_test::HOLD_PREVIEW_SIZE_SCAN.store(true, Ordering::Release);
        Self
    }
}
impl Drop for ScanHold {
    fn drop(&mut self) {
        crate::ui_test::HOLD_PREVIEW_SIZE_SCAN.store(false, Ordering::Release);
    }
}

async fn frame(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    // 沿用预览/动效场景的测试帧推进；图像仍从实际窗口 scene 读取。
    polish::frames(handle, cx, 1).await
}

async fn estimated_panes(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    count: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        // 由虚拟列表绘制可见行触发请求；无桌面帧循环时也要实际画出这些行。
        frame(handle, cx).await?;
        if inspect(handle, entity, cx, |this, _, _| {
            this.tab().panes.len() == count
                && this.tab().panes.iter().all(|pane| {
                    pane.loading == LoadState::Ready
                        && pane.entries.iter().any(|entry| {
                            entry.display_name == "a-size-sample"
                                && entry.size_is_approximate
                                && entry.size_bytes.is_some()
                        })
                })
        })? {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "missing visible size estimates in {count} panes"
        );
    }
}

fn capture(handle: AnyWindowHandle, root: &Path, name: &str, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, _| -> Result<()> {
        window
            .render_to_image()?
            .save(root.join(format!("{name}.png")))?;
        Ok(())
    })?
}

fn loader_pixels(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Vec<u8>> {
    let bounds = settings_controls::bounds(handle, "preview-size-mark")?;
    let viewport = settings_controls::bounds(handle, "preview-scroll")?;
    ensure!(
        viewport.contains(&bounds.center()),
        "folder loading mark is offscreen"
    );
    handle.update(cx, |_, window, _| -> Result<Vec<u8>> {
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        let mut pixels = Vec::new();
        for y in
            (f32::from(bounds.top()) * scale) as u32..(f32::from(bounds.bottom()) * scale) as u32
        {
            for x in (f32::from(bounds.left()) * scale) as u32
                ..(f32::from(bounds.right()) * scale) as u32
            {
                pixels.extend_from_slice(&image.get_pixel(x, y).0);
            }
        }
        Ok(pixels)
    })?
}

async fn total(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    bytes: u64,
    cx: &mut AsyncApp,
) -> Result<DirectorySize> {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        // 刷新交付后还需绘制新选区，才会发出该选区的详情请求。
        frame(handle, cx).await?;
        let result = inspect(handle, entity, cx, |this, _, _| {
            this.preview_sizes.result().cloned()
        })?;
        if let Some(Ok(size)) = &result
            && size.bytes == bytes
        {
            return Ok(size.clone());
        }
        ensure!(
            Instant::now() < deadline,
            "exact folder size did not reach {bytes}: {result:?}"
        );
    }
}

fn pending_token(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<CancelToken> {
    inspect(handle, entity, cx, |this, _, _| {
        this.preview_sizes.cancel_for_test()
    })
}

// 只读预览验证，不动系统剪贴板和原生 Quick Look。
pub(super) async fn selection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let dir = root.with_extension("selection");
    std::fs::create_dir(&dir)?;
    for (name, size) in [("a", 17), ("b", 56)] {
        std::fs::create_dir(dir.join(name))?;
        std::fs::write(dir.join(name).join("contents"), vec![1; size])?;
    }
    std::fs::write(dir.join("test.txt"), "abcde")?;
    go(handle, entity, &dir, cx).await?;
    row(handle, entity, "test.txt", Modifiers::default(), 1, cx)?;
    click(handle, "toggle-sidebar", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, _| this
            .file_shortcuts_allowed(window))?,
        "sidebar switch swallowed the next file shortcut"
    );
    completed.push("sidebar-switch-keeps-file-shortcuts-available");
    if !entity.read_with(cx, |this, _| this.show_preview) {
        key(handle, "cmd-i", cx)?;
    }
    wait(handle, entity, cx, "single text preview", |this| {
        this.preview_text.as_deref() == Some("abcde")
    })
    .await?;
    completed.push("single-target-text-preview-uses-the-live-entry");
    let hold = ScanHold::new();
    check_files(handle, entity, &["a", "test.txt"], cx)?;
    frame(handle, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.preview_text.is_none()
        && this.preview_sizes.is_loading()));
    let old = pending_token(handle, entity, cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(!old.is_cancelled(), "redrawing restarted the same scan");
    check_files(handle, entity, &["b", "test.txt"], cx)?;
    frame(handle, cx).await?;
    ensure!(
        old.is_cancelled(),
        "changing a folder kept the previous scan"
    );
    drop(hold);
    let result = total(handle, entity, 61, cx).await?;
    ensure!(result.file_count == 2 && !result.is_approximate);
    polish::capture(handle, "mixed-preview", cx)?;
    completed.push("same-count-mixed-selection-cancels-old-scan-and-includes-file-and-folder");
    key(handle, "cmd-shift-a", cx)?;
    frame(handle, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.preview_sizes.result().is_none()
            && this.tab().pane().selection_info().indices.is_empty())
    );
    ensure!(!plugin_rows::present(handle, "inspector-copy-to", cx)?);
    completed.push("clearing-selection-removes-stale-preview-actions-and-totals");
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let folder = root.join("a-size-sample");
    std::fs::create_dir_all(folder.join("nested"))?;
    std::fs::create_dir(root.join("b-size-empty"))?;
    for index in 0..700 {
        std::fs::write(folder.join(format!("item-{index:04}")), [1; 1024])?;
    }
    std::fs::write(folder.join("nested/payload"), [1; 4096])?;
    std::fs::write(folder.join(".hidden"), [1; 17])?;
    let expected = 700 * 1024 + 4096 + 17;
    key(handle, "cmd-r", cx)?;
    estimated_panes(handle, entity, 1, cx).await?;
    wait(handle, entity, cx, "quick folder lower bound", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().entries.iter().any(|entry| {
                entry.path == folder
                    && entry.size_bytes.is_some_and(|bytes| bytes <= expected)
                    && entry.size_is_approximate
            })
    })
    .await?;
    let evidence = root.parent().unwrap().join("folder-size-evidence");
    std::fs::create_dir_all(&evidence)?;
    frame(handle, cx).await?;
    capture(handle, &evidence, "list-estimate", cx)?;
    completed.push("list-publishes-budgeted-folder-lower-bound");

    click(handle, "dual-layout", cx)?;
    estimated_panes(handle, entity, 2, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("showFolderSizeInList", false.into(), cx)
    });
    frame(handle, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .panes
            .iter()
            .all(|pane| {
                pane.estimates.is_none()
                    && pane
                        .entries
                        .iter()
                        .all(|entry| !entry.is_dir || entry.size_bytes.is_none())
            }))?,
        "disabling folder estimates left work or a stale size in a pane"
    );
    click(handle, "dual-layout", cx)?;
    completed.push("disabling-folder-estimates-clears-both-panes");

    let hold = ScanHold::new();
    row(handle, entity, "a-size-sample", Modifiers::default(), 1, cx)?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
    }
    wait(handle, entity, cx, "folder loading state", |this| {
        this.preview_sizes.is_loading()
    })
    .await?;
    frame(handle, cx).await?;
    let before = loader_pixels(handle, cx)?;
    capture(handle, &evidence, "loading-first", cx)?;
    for _ in 0..15 {
        frame(handle, cx).await?;
    }
    let after = loader_pixels(handle, cx)?;
    ensure!(
        before != after,
        "folder loading logo did not animate across rendered frames"
    );
    capture(handle, &evidence, "loading-second", cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("folder size requires GPUI_A11Y_ACTIVE=1")?;
    ensure!(
        tree.contains("正在精确计算文件夹大小") || tree.contains("Calculating exact folder size"),
        "loading logo is missing its accessible label"
    );
    completed.push("exact-scan-has-visible-animated-accessible-flower");

    let old = pending_token(handle, entity, cx)?;
    row(handle, entity, "b-size-empty", Modifiers::default(), 1, cx)?;
    ensure!(
        old.is_cancelled(),
        "selection change did not cancel previous exact scan"
    );
    drop(hold);
    let empty = total(handle, entity, 0, cx).await?;
    ensure!(
        empty.file_count == 0 && !empty.is_approximate,
        "empty folder was not an exact zero"
    );
    completed.push("selection-change-cancels-old-scan-and-empty-is-exact-zero");

    row(handle, entity, "a-size-sample", Modifiers::default(), 1, cx)?;
    let size = total(handle, entity, expected, cx).await?;
    ensure!(
        size.file_count == 702
            && size.directory_count == 1
            && !size.is_approximate
            && size.skipped_count == 0,
        "exact details omitted nested or hidden files"
    );
    click(handle, "preview-copy-size", cx)?;
    let copied = inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard.borrow_mut().read_text()
    })??
    .unwrap_or_default();
    ensure!(
        copied.contains(&expected.to_string()),
        "copy size did not preserve exact bytes: {copied}"
    );
    frame(handle, cx).await?;
    capture(handle, &evidence, "exact-complete", cx)?;
    completed.push("details-count-nested-hidden-files-allocation-and-copy-exact-bytes");

    check_files(handle, entity, &["a-size-sample", "alpha.txt"], cx)?;
    let alpha = std::fs::metadata(root.join("alpha.txt"))?.len();
    let multiple = total(handle, entity, expected + alpha, cx).await?;
    ensure!(
        multiple.file_count == 703,
        "multi selection omitted folder contents"
    );
    frame(handle, cx).await?;
    capture(handle, &evidence, "multi-selection", cx)?;
    completed.push("multiple-selection-includes-folder-contents");

    ensure!(
        inspect(handle, entity, cx, |this, window, _| this
            .file_shortcuts_allowed(window))?,
        "checking a file after copying metadata did not restore file shortcuts"
    );
    key(handle, "cmd-shift-a", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.selected().is_empty()),
        "Deselect All left a checked item"
    );
    row(handle, entity, "a-size-sample", Modifiers::default(), 1, cx)?;
    std::fs::write(folder.join("nested/payload"), [1; 8192])?;
    key(handle, "cmd-r", cx)?;
    total(handle, entity, expected + 4096, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .estimates
            .is_none())?,
        "refresh started a disabled quick scan"
    );
    entity.update(cx, |this, cx| {
        this.set_setting("showFolderSizeInList", true.into(), cx)
    });
    estimated_panes(handle, entity, 1, cx).await?;
    completed.push("refresh-keeps-exact-details-independent-and-reenabling-restores-estimates");
    completed.push("refresh-recalculates-changed-folder-details");

    let hold = ScanHold::new();
    row(handle, entity, "a-size-sample", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "second loading state", |this| {
        this.preview_sizes.is_loading()
    })
    .await?;
    let pending = pending_token(handle, entity, cx)?;
    click(handle, "close-preview", cx)?;
    ensure!(
        pending.is_cancelled(),
        "closing preview left exact scan running"
    );
    drop(hold);
    completed.push("closing-details-cancels-scan");
    // 关闭按钮移除了当前焦点，使用工具栏入口重新打开详情。
    click(handle, "preview-toggle", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.show_preview)?,
        "toolbar did not reopen details"
    );
    total(handle, entity, expected + 4096, cx).await?;
    frame(handle, cx).await?;
    capture(handle, &evidence, "final", cx)?;
    completed.push("reopening-details-starts-fresh-exact-scan");
    Ok(())
}
