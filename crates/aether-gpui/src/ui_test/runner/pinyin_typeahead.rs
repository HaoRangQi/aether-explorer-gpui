//! 使用真实文件区键盘派发验证拼音、可见顺序、选区与文本焦点。
use super::*;

async fn activate(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    if crate::ui_test::inactive_pinyin_direct_dispatch_enabled() {
        return Ok(());
    }
    handle.update(cx, |_, window, cx| {
        cx.activate(true);
        window.activate_window();
    })?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while !handle.update(cx, |_, window, _| window.is_window_active())? {
        ensure!(
            Instant::now() < deadline,
            "native pinyin test window did not activate"
        );
        polish::frames(handle, cx, 1).await?;
    }
    Ok(())
}

fn expect_selection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: &str,
    label: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    let (names, state) = inspect(handle, entity, cx, |this, window, _| {
        (
            this.selected()
                .into_iter()
                .map(|entry| entry.display_name)
                .collect::<Vec<_>>(),
            (
                this.typeahead.prefix().to_owned(),
                this.focus.is_focused(window),
                window.is_window_active(),
                this.path_editing,
                this.pointer.marquee.is_some(),
                this.tab().pane().projected.keys.len(),
            ),
        )
    })?;
    ensure!(
        names == [expected],
        "{label}: expected {expected:?}, selected {names:?}; (prefix, file_focus, active, path_editing, marquee, visible)={state:?}"
    );
    Ok(())
}

fn select(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    input: &str,
    expected: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.typeahead.clear();
            this.focus.focus(window, cx);
        });
    })?;
    for character in input.chars() {
        let mut stroke = Keystroke::parse("a")?;
        stroke.key = character.to_string();
        stroke.key_char = Some(character.to_string());
        handle.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
    }
    draw(handle, cx)?;
    expect_selection(handle, entity, expected, input, cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    activate(handle, cx).await?;
    let fixture = root.join("pinyin");
    std::fs::create_dir(&fixture)?;
    for name in [
        "项目说明.md",
        "xm-notes.md",
        "重庆报告.md",
        "吕Report.md",
        "2026_项目Aether说明.md",
        "alpha.txt",
        "apricot.txt",
    ] {
        std::fs::write(fixture.join(name), "typeahead fixture\n")?;
    }
    for mode in ["cmd-1", "cmd-2", "cmd-3"] {
        go(handle, entity, &fixture, cx).await?;
        key(handle, mode, cx)?;
        select(handle, entity, "xm", "xm-notes.md", cx)?;
        select(handle, entity, "xiangmu", "项目说明.md", cx)?;
        select(handle, entity, "chongqing", "重庆报告.md", cx)?;
        select(handle, entity, "cqbg", "重庆报告.md", cx)?;
        select(handle, entity, "lvreport", "吕Report.md", cx)?;
        select(handle, entity, "2026xmaether", "2026_项目Aether说明.md", cx)?;
        select(handle, entity, "aether", "2026_项目Aether说明.md", cx)?;
        polish::capture(handle, &format!("pinyin-{mode}"), cx)?;
        completed.push(match mode {
            "cmd-1" => "list-original-pinyin-initials-polyphonic-and-mixed-word-prefixes",
            "cmd-2" => "grid-original-pinyin-initials-polyphonic-and-mixed-word-prefixes",
            _ => "miller-original-pinyin-initials-polyphonic-and-mixed-word-prefixes",
        });
    }

    key(handle, "cmd-1", cx)?;
    select(handle, entity, "a", "alpha.txt", cx)?;
    key(handle, "a", cx)?;
    expect_selection(handle, entity, "apricot.txt", "repeat cycles", cx)?;
    let timeout_started = Instant::now();
    while timeout_started.elapsed() <= crate::state::typeahead::INPUT_TIMEOUT {
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    key(handle, "a", cx)?;
    expect_selection(handle, entity, "alpha.txt", "expired prefix restarts", cx)?;
    completed.push("repeated-letter-cycle-and-one-second-timeout");

    // 不由测试清空缓冲：实际离开文件焦点再返回必须丢弃先前的 a。
    activate(handle, cx).await?;
    select(handle, entity, "a", "alpha.txt", cx)?;
    key(handle, "cmd-l", cx)?;
    let (path_editing, path_focused, prefix, window_active) =
        inspect(handle, entity, cx, |this, window, cx| {
            (
                this.path_editing,
                this.path_input.focus_handle(cx).is_focused(window),
                this.typeahead.prefix().to_owned(),
                window.is_window_active(),
            )
        })?;
    ensure!(
        path_editing && path_focused,
        "cmd-l did not transfer GPUI focus to the path input; state=(path_editing={path_editing}, path_focused={path_focused}, prefix={prefix:?}, active={window_active})"
    );
    ensure!(
        prefix.is_empty(),
        "entering path edit retained the file typeahead prefix {prefix:?}"
    );
    if !crate::ui_test::inactive_pinyin_direct_dispatch_enabled() {
        ensure!(
            inspect(handle, entity, cx, |_, window, _| window.is_window_active())?,
            "focus regression requires a native active window"
        );
    }
    wait(handle, entity, cx, "file-prefix blur callback", |this| {
        this.path_editing && this.typeahead.prefix().is_empty()
    })
    .await?;
    key(handle, "escape", cx)?;
    // Escape 按原合同回到工作区；实际点击文件区后恢复键入定位。
    polish::capture(handle, "focus-after-escape", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    polish::capture(handle, "focus-after-row", cx)?;
    expect_selection(handle, entity, "alpha.txt", "row after Escape", cx)?;
    key(handle, "c", cx)?;
    expect_selection(handle, entity, "重庆报告.md", "focus round trip", cx)?;
    completed.push("text-focus-round-trip-clears-the-file-buffer");

    select(handle, entity, "zzzz", "重庆报告.md", cx)?;
    key(handle, "escape", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .typeahead
            .prefix()
            .is_empty())?,
        "Escape action left the unmatched prefix {:?}",
        inspect(handle, entity, cx, |this, _, _| this
            .typeahead
            .prefix()
            .to_owned())?
    );
    key(handle, "x", cx)?;
    key(handle, "m", cx)?;
    expect_selection(
        handle,
        entity,
        "xm-notes.md",
        "Escape resets unmatched query",
        cx,
    )?;
    key(handle, "down", cx)?;
    key(handle, "c", cx)?;
    expect_selection(
        handle,
        entity,
        "重庆报告.md",
        "navigation resets prefix",
        cx,
    )?;
    completed.push("unmatched-query-keeps-selection-and-escape-navigation-reset-the-prefix");

    key(handle, "cmd-t", cx)?;
    go(handle, entity, &fixture, cx).await?;
    select(handle, entity, "x", "xm-notes.md", cx)?;
    key(handle, "ctrl-shift-tab", cx)?;
    key(handle, "c", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected()[0]
            .display_name
            == "重庆报告.md")?,
        "tab activation kept the previous tab's prefix"
    );
    key(handle, "ctrl-tab", cx)?;
    key(handle, "c", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected()[0]
            .display_name
            == "重庆报告.md")?,
        "returning to a tab restored an old prefix"
    );
    key(handle, "cmd-w", cx)?;
    wait(
        handle,
        entity,
        cx,
        "original tab after buffer check",
        |this| this.tabs.len() == 1 && this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    completed.push("tab-activation-and-return-start-a-fresh-query");

    key(handle, "cmd-f", cx)?;
    text(handle, ".md", cx)?;
    wait(handle, entity, cx, "filtered typeahead", |this| {
        this.tab().pane().projected.keys.len() == 5
    })
    .await?;
    click(handle, "list-heading-0-name", cx)?;
    wait(handle, entity, cx, "descending typeahead", |this| {
        this.tab().browser().descending
    })
    .await?;
    select(handle, entity, "xm", "xm-notes.md", cx)?;
    select(handle, entity, "cqbg", "重庆报告.md", cx)?;
    completed.push("matching-uses-filtered-descending-projection");
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "clear filter", |this| {
        this.tab().pane().projected.keys.len() == 7
    })
    .await?;
    select(handle, entity, "xm", "xm-notes.md", cx)?;
    key(handle, "cmd-l", cx)?;
    text(handle, "chongqing", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected()[0]
            .display_name
            == "xm-notes.md")?,
        "path input changed file selection"
    );
    key(handle, "escape", cx)?;
    completed.push("path-input-keeps-file-selection-and-does-not-typeahead");

    select(handle, entity, "xm", "xm-notes.md", cx)?;
    key(handle, "f2", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "新项目说明.md", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| {
            this.dialog == Some(Dialog::Rename)
                && this.form["name"].read(cx).value().as_ref() == "新项目说明.md"
                && this.selected()[0].display_name == "xm-notes.md"
        })?,
        "rename input was intercepted by file typeahead"
    );
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "renamed pinyin cache", |this| {
        this.dialog.is_none()
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|e| e.display_name == "新项目说明.md")
    })
    .await?;
    select(handle, entity, "xinxiangmu", "新项目说明.md", cx)?;
    completed.push("rename-input-isolated-and-refreshed-name-cache-selects-new-name");

    key(handle, "cmd-f", cx)?;
    handle.update(cx, |_, window, cx| {
        let input = entity.read(cx).search_input.clone();
        input.update(cx, |input, cx| input.set_value("", window, cx));
        let handler = ElementInputHandler::new(
            Bounds::new(point(px(0.), px(0.)), size(px(200.), px(32.))),
            input.clone(),
        );
        let mut ime = gpui_kit::test::TestInput::new(handler, window);
        ime.compose_text(None, "xiangmu", Some(7..7), cx);
        ensure!(
            ime.marked_text_range(cx).is_some(),
            "IME preedit was not marked"
        );
        ime.commit_text("项目", cx);
        ensure!(
            ime.marked_text_range(cx).is_none(),
            "IME commit left marked text"
        );
        ensure!(
            input.read(cx).value().as_ref() == "项目",
            "IME commit did not reach the search field"
        );
        ensure!(
            entity.read(cx).typeahead.prefix().is_empty(),
            "IME text leaked into file typeahead"
        );
        Ok::<_, anyhow::Error>(())
    })??;
    completed.push("ime-preedit-and-commit-use-the-existing-text-input-owner");
    appkit_composition(handle, entity, cx)?;
    wait(handle, entity, cx, "committed AppKit search", |this| {
        let pane = this.tab().pane();
        this.tab().browser().query == "项目"
            && pane.projected.indices.len() == 3
            && pane
                .projected
                .indices
                .iter()
                .all(|&i| pane.entries[i].display_name.contains("项目"))
    })
    .await?;
    polish::capture(handle, "appkit-search-commit", cx)?;
    completed.push("appkit-marked-range-anchors-in-directory-search-and-commits-chinese");
    key(handle, "escape", cx)?;
    click(handle, "clear-search", cx)?;
    wait(handle, entity, cx, "clear IME search", |this| {
        this.tab().pane().projected.keys.len() == 7
    })
    .await?;

    click(handle, "dual-layout", cx)?;
    wait(handle, entity, cx, "dual typeahead", |this| {
        this.tab().panes.len() == 2
            && this
                .tab()
                .panes
                .iter()
                .all(|pane| pane.loading == LoadState::Ready)
    })
    .await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    let left = inspect(handle, entity, cx, |this, _, _| {
        this.tab().panes[0].selection.selected.clone()
    })?;
    key(handle, "tab", cx)?;
    select(handle, entity, "cqbg", "重庆报告.md", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().panes[0]
            .selection
            .selected
            == left
            && this.tab().active_pane() == 1)?,
        "typeahead crossed panes"
    );
    go(handle, entity, &root.join("destination"), cx).await?;
    select(handle, entity, "child", "child.txt", cx)?;
    completed.push("dual-panes-and-directory-changes-use-their-own-name-keys");
    large_directory(handle, entity, root, completed, cx).await?;
    Ok(())
}

fn appkit_composition(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_platform::window_drag::{self as native, testing};
    let view = handle
        .update(cx, |_, window, cx| {
            let input = entity.read(cx).search_input.clone();
            input.update(cx, |input, cx| input.set_value("", window, cx));
            crate::views::native_handle::view(window)
        })?
        .context("missing native input view")?;
    // 两次消息之间只重绘同一窗口。AppKit 会同步回调焦点输入框，不能在 update 内发送。
    draw(handle, cx)?;
    unsafe { testing::mark_text(view, "xiangmu") }?;
    draw(handle, cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| {
            this.search_input.read(cx).value().as_ref() == "xiangmu"
                && this.typeahead.prefix().is_empty()
        }),
        "native preedit did not reach the focused search field"
    );
    let field = settings_controls::bounds(handle, "directory-search")?;
    let origin = unsafe { native::view_geometry(view) }?.content;
    let rect = unsafe { testing::commit_marked_text(view, "项目") }?;
    let anchor = point(
        px(rect.x - origin.x),
        px(rect.y - origin.y + rect.height * 0.5),
    );
    ensure!(
        rect.height > 0. && field.contains(&anchor),
        "native candidate anchor {anchor:?} outside {field:?}, rect={rect:?}"
    );
    draw(handle, cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| {
            this.search_input.read(cx).value().as_ref() == "项目"
                && this.typeahead.prefix().is_empty()
        }),
        "native commit leaked into filename selection"
    );
    Ok(())
}

async fn large_directory(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dual-layout", cx)?;
    key(handle, "cmd-1", cx)?;
    if inspect(handle, entity, cx, |this, _, _| {
        this.tab().browser().descending
    })? {
        click(handle, "list-heading-0-name", cx)?;
        wait(handle, entity, cx, "ascending 10k fixture", |this| {
            !this.tab().browser().descending
        })
        .await?;
    }
    let directory = root.join("pinyin-10k");
    std::fs::create_dir(&directory)?;
    for index in 0..9_999 {
        std::fs::write(
            directory.join(format!("数据{index:05}_报告.md")),
            b"fixture\n",
        )?;
    }
    std::fs::write(directory.join("重庆报告.md"), b"fixture\n")?;
    go(handle, entity, &directory, cx).await?;
    wait(handle, entity, cx, "10k directory projection", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().projected.keys.len() == 10_000
    })
    .await?;
    let first = Instant::now();
    key(handle, "c", cx)?;
    let first_ms = first.elapsed().as_secs_f64() * 1_000.;
    let warm = Instant::now();
    key(handle, "q", cx)?;
    let warm_ms = warm.elapsed().as_secs_f64() * 1_000.;
    key(handle, "b", cx)?;
    key(handle, "g", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.selected()[0].display_name == "重庆报告.md"
                && this.tab().pane().scroll_offset().y < px(0.)
        })?,
        "10k typeahead did not select and scroll to its last row"
    );
    eprintln!("AETHER_TYPEAHEAD_10K first_key_ms={first_ms:.3} warm_key_ms={warm_ms:.3}");
    let output = std::env::args_os()
        .skip_while(|argument| argument != "--ui-smoke")
        .nth(1)
        .context("missing report path")?;
    std::fs::write(
        PathBuf::from(output).with_extension("measurements.json"),
        serde_json::to_vec_pretty(&json!({
            "count": 10_000,
            "first_key_ms": first_ms,
            "warm_key_ms": warm_ms,
            "timing": "GPUI key dispatch through selection, preview request and synchronous draw; prepared directory keys, no filesystem cache flush",
            "selected": "重庆报告.md",
            "scroll_y": inspect(handle, entity, cx, |this, _, _| f32::from(this.tab().pane().scroll_offset().y))?,
        }))?,
    )?;
    completed.push("ten-thousand-entries-first-and-warm-key-selection-and-scroll-measured");
    Ok(())
}
