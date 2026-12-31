use super::*;

pub(super) fn labels(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Vec<String>> {
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("labels require GPUI_A11Y_ACTIVE=1")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    Ok(tree["nodes"]
        .as_object()
        .context("AX nodes")?
        .values()
        .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
        .collect())
}

fn top(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    super::super::SETTINGS_SCROLLS.with(|all| {
        all.borrow()[&(handle.window_id(), 7)].set_offset(Point::default());
    });
    draw(handle, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 7, cx).await?;
    polish::frames(handle, cx, 30).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Settings
            && this.settings_section == 7)?,
        "guide category did not open"
    );
    completed.push("guide-is-accessible-as-an-independent-settings-category");
    for (language, mode, width, height) in [
        ("zh", "light", 1200., 800.),
        ("zh", "dark", 900., 600.),
        ("en", "light", 900., 600.),
        ("en", "dark", 1200., 800.),
    ] {
        entity.update(cx, |this, cx| {
            this.set_setting("language", json!(language), cx);
            this.set_setting("mode", json!(mode), cx);
        });
        wait(handle, entity, cx, "guide language/theme saved", |this| {
            !this.settings_dirty && !this.settings_saving
        })
        .await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        top(handle, cx)?;
        polish::frames(handle, cx, 30).await?;
        let revision = inspect(handle, entity, cx, |this, _, _| this.settings.revision)?;
        let initial = labels(handle, cx)?;
        ensure!(
            initial.iter().any(|label| label
                == if language == "zh" {
                    "⌘ + 单击目录"
                } else {
                    "⌘ + click a folder"
                }),
            "gesture instructions missing in {language}"
        );
        let guide = theme_menus::bounds(handle, "settings-operation-guide")?;
        let content = theme_menus::bounds(handle, ("guide-content", 0usize))?;
        let nav = theme_menus::bounds(handle, "settings-navigation")?;
        ensure!(
            guide.left() >= nav.right()
                && guide.right() <= px(width)
                && content.right() <= guide.right()
                && content.size.height > px(150.),
            "guide overflow or compressed text at {width}: {guide:?}/{content:?}"
        );
        polish::capture(
            handle,
            &format!("guide-{language}-{mode}-{}", width as i32),
            cx,
        )?;
        click(handle, "guide-expand-all", cx)?;
        polish::frames(handle, cx, 8).await?;
        let expanded = labels(handle, cx)?;
        for expected in if language == "zh" {
            [
                "文件暂存区",
                "SMB / NAS",
                "永久删除与撤销限制",
                "当前快捷键",
                "壁纸、玻璃与配色",
                "从文件窗口直达设置",
                "恢复误删的文件",
                "皮肤工作室",
            ]
        } else {
            [
                "File trays",
                "SMB / NAS",
                "Permanent deletion and undo limits",
                "Current shortcuts",
                "Wallpaper, glass and colors",
                "Jump to settings from Files",
                "Restore deleted files",
                "Skin studio",
            ]
        } {
            ensure!(
                expanded.iter().any(|label| label == expected),
                "guide lost {expected}"
            );
        }
        category_settings::reveal_setting(handle, 7, ("guide-topic", 13usize), cx)?;
        polish::capture(handle, &format!("guide-wallpaper-{language}-{mode}"), cx)?;
        category_settings::reveal_setting(handle, 7, ("guide-topic", 15usize), cx)?;
        polish::frames(handle, cx, 4).await?;
        let last = theme_menus::bounds(handle, ("guide-topic", 15usize))?;
        ensure!(
            last.top() >= px(0.) && last.bottom() <= px(height),
            "last topic unreachable by scrolling"
        );
        polish::capture(handle, &format!("guide-shortcuts-{language}-{mode}"), cx)?;
        top(handle, cx)?;
        click(handle, "guide-expand-all", cx)?;
        polish::frames(handle, cx, 4).await?;
        ensure!(
            !labels(handle, cx)?.iter().any(|label| label
                == if language == "zh" {
                    "⌘ + 单击目录"
                } else {
                    "⌘ + click a folder"
                }),
            "collapsed guide left content mounted"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this.settings.revision
                == revision)?,
            "guide expansion persisted settings"
        );
        click(handle, ("guide-topic", 0usize), cx)?;
        completed.push(match (language, mode) {
            ("zh", "light") => "guide-chinese-light-wide-content-expansion-scroll-and-collapse",
            ("zh", _) => "guide-chinese-dark-narrow-content-expansion-scroll-and-collapse",
            (_, "light") => "guide-english-light-narrow-content-expansion-scroll-and-collapse",
            _ => "guide-english-dark-wide-content-expansion-scroll-and-collapse",
        });
    }
    entity.update(cx, |this, cx| {
        this.set_setting("shortcutOverrides", json!({"newTab":["cmd-alt-y"]}), cx)
    });
    wait(
        handle,
        entity,
        cx,
        "guide shortcut override saved",
        |this| !this.settings_dirty && !this.settings_saving,
    )
    .await?;
    top(handle, cx)?;
    click(handle, "guide-expand-all", cx)?;
    let expected = handle.update(cx, |_, _, cx| {
        let os = cx.platform_info().os;
        format!(
            "New tab: {}",
            Keystroke::parse_with_os("cmd-alt-y", os)
                .unwrap()
                .display(os)
        )
    })?;
    ensure!(
        labels(handle, cx)?.iter().any(|label| label == &expected),
        "guide did not show actual customized shortcut {expected}"
    );
    top(handle, cx)?;
    click(handle, "guide-customize-shortcuts", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 2)?,
        "guide shortcut link missed existing settings"
    );
    completed.push("guide-shows-current-custom-bindings-and-opens-shortcut-settings");
    category_settings::select_section(handle, entity, 6, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings_section == 6)?,
        "About category moved"
    );
    completed.push("existing-settings-category-indices-retained");
    Ok(())
}
