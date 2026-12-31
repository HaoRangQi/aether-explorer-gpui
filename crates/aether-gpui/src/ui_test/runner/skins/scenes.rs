use super::*;

// 直接采样已选按钮：轮廓、激活格与空格共用真实着色链（含明暗主题）。
fn layout_contrast(handle: AnyWindowHandle, mirrored: bool, cx: &mut AsyncApp) -> Result<()> {
    use gpui_kit_material::color::Color;
    let center = settings_controls::bounds(handle, "dual-layout")?.center();
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let pixel = |x: f32, y: f32| {
            let scale = window.scale_factor();
            let x = ((f32::from(center.x) + x) * scale) as u32;
            let y = ((f32::from(center.y) + y) * scale) as u32;
            let [r, g, b, _] = image.get_pixel(x, y).0;
            Color::hex(u32::from_be_bytes([0, r, g, b]))
        };
        let x = if mirrored { -4. } else { 4. };
        let background = pixel(-x, -4.);
        let active = pixel(x, 4.);
        let stroke = pixel(0., -7.8);
        ensure!(stroke.contrast(background) >= 3. && active.contrast(background) >= 3.,
            "layout contrast at {center:?}: stroke={stroke:?}, active={active:?}, background={background:?}");
        Ok(())
    })?
}

async fn drawer(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "sidebar-devices", cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        plugin_rows::present(handle, "scene-drawer", cx)?
            && plugin_rows::present(handle, "volumes", cx)?,
        "Missing device drawer"
    );
    click(handle, "sidebar-tags", cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        plugin_rows::present(handle, "drawer-sidebar-tags", cx)?,
        "Missing tag drawer"
    );
    click(handle, "sidebar-tags", cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(
        !plugin_rows::present(handle, "scene-drawer", cx)?,
        "Drawer did not close"
    );
    Ok(())
}

pub(in crate::ui_test::runner) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let external =
        PathBuf::from(std::env::var_os("AETHER_SKIN_FIXTURES").context("Missing scene skins")?);
    ensure!(
        external.join("original.json").is_file(),
        "Missing generated original.json; run scripts/check_plugin_ui.py --skin-directory plugins/skins"
    );
    std::fs::create_dir(scene_drafts(entity, cx)).context("Expected a fresh skin scene profile")?;
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    for name in ["会议资料", "插件开发", "参考文档", "发布目录"] {
        std::fs::create_dir(root.join(name))?;
    }
    for name in [
        "会议纪要.docx",
        "开发环境配置.json",
        "年度预算.xlsx",
        "交付清单.md",
        "产品设计规范.pdf",
        "图标资源.zip",
    ] {
        std::fs::write(root.join(name), "Sample")?;
        std::fs::write(root.join("参考文档").join(name), "Reference")?;
        std::fs::write(root.join("destination").join(name), "Output")?;
    }
    entity.update(cx, |this, cx| {
        this.load_active(cx);
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("showPreviewPanel", false.into(), cx);
    });
    settled(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| {
            let skins = SkinRegistry::from_settings(&this.settings);
            skins.current() == default_package()
                && skins.packages.len() == 4
                && aether_core::skin_plugins::BUNDLED_SKINS
                    .iter()
                    .all(|(id, _)| skins.is_bundled(id))
        }),
        "Bundled skins not ready on first launch"
    );
    completed.push("five-skins-on-first-launch");
    let id = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
    click(handle, id, cx)?;
    templates::exercise(handle, entity, &external, completed, cx).await?;
    collections::exercise(handle, entity, &external, completed, cx).await?;
    canvas::exercise(handle, entity, &external, completed, cx).await?;
    runtime_collections::exercise(handle, entity, &external, completed, cx).await?;
    surfaces::exercise(handle, entity, &external, completed, cx).await?;
    full_window::exercise(handle, entity, &external, completed, cx).await?;
    composition::exercise(handle, entity, &external, completed, cx).await?;
    tree::exercise(handle, entity, &external, completed, cx).await?;
    apply(handle, entity, "new.qingyu", cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.tab().mode()
        == ViewMode::Grid
        && this.tab().visible_browsers().len() == 1
        && this.selected().len() == 1)?);
    capture(handle, "qingyu", cx).await?;
    for name in ["apricot.txt", "参考文档"] {
        let id = list_columns::check_id(handle, entity, 0, Some(name), cx)?;
        click(handle, id, cx)?;
    }
    ensure!(
        entity.read_with(cx, |this, _| {
            let info = this.tab().pane().selection_info();
            info.indices.len() == 3 && info.folders == 1 && info.file_bytes == Some(30)
        }),
        "Mixed selection must count only the two files"
    );
    capture(handle, "qingyu-multi", cx).await?;
    click(handle, "panorama-clear", cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        this.tab().pane().selection.selected.is_empty()
    }));
    let id = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
    click(handle, id, cx)?;
    completed.push("panorama-mixed-selection-and-clear");
    let address = settings_controls::bounds(handle, "address-bar")?;
    click(handle, "skin-search", cx)?;
    text(handle, "alpha", cx)?;
    wait(handle, entity, cx, "panorama search", |this| {
        this.tab().pane().projected.indices.len() == 1
    })
    .await?;
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        !plugin_rows::present(handle, "directory-search", cx)?
            && settings_controls::bounds(handle, "address-bar")?.size.width == address.size.width
    );
    completed.push("panorama-grid-and-search");
    drawer(handle, cx).await?;

    apply(handle, entity, "new.yehang", cx).await?;
    wait(handle, entity, cx, "transfer browsers", |this| {
        this.tab().is_dual()
            && this
                .tab()
                .panes
                .iter()
                .all(|p| p.loading == LoadState::Ready)
    })
    .await?;
    let rail = settings_controls::bounds(handle, "canvas-transfer-navigation")?;
    let folders = settings_controls::bounds(handle, "sidebar-folders")?;
    let devices = settings_controls::bounds(handle, "sidebar-devices")?;
    ensure!(
        rail.size.width == px(70.)
            && devices.top() >= folders.bottom()
            && (devices.left() - folders.left()).abs() < px(1.),
        "Transfer navigation must remain a narrow vertical rail: {rail:?} {folders:?} {devices:?}"
    );
    drawer(handle, cx).await?;
    completed.push("scene-device-and-tag-drawers");
    ensure!(
        entity.read_with(cx, |this, _| this.selected().len() == 1),
        "Selection lost on transfer shell switch"
    );
    click(handle, "axis-copy", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog.is_none()),
        "Same-folder copy must be disabled"
    );
    dual_pane::right_click_header(handle, entity, "scene-header", 1, cx).await?;
    click(handle, ("scene-header", 1usize), cx)?;
    go(handle, entity, &root.join("destination"), cx).await?;
    click(handle, ("scene-header", 0usize), cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.selected().len() == 1),
        "Selection lost during navigation in the other pane"
    );
    ensure!(
        plugin_rows::present(handle, "active-side-A", cx)?
            && !plugin_rows::present(handle, "selection-copy", cx)?
            && plugin_rows::present(handle, "selection-tray", cx)?
    );
    capture(handle, "yehang", cx).await?;
    click(handle, "axis-move", cx)?;
    dual_pane::review(handle, entity, cx).await?;
    let source_name = root.file_name().unwrap().to_string_lossy();
    let route = format!("A 栏「{source_name}」 → B 栏「destination」");
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains(&route)),
        "axis direction: {route}"
    );
    key(handle, "escape", cx)?;
    ensure!(root.join("alpha.txt").exists() && !root.join("destination/alpha.txt").exists());
    click(handle, "axis-swap", cx)?;
    polish::frames(handle, cx, 4).await?;
    ensure!(plugin_rows::present(handle, "active-side-B", cx)?);
    ensure!(
        entity.read_with(cx, |this, _| this.tab().visible_browsers() == [1, 0]
            && this.tab().active_browser == 0)
    );
    click(handle, "axis-copy", cx)?;
    dual_pane::review(handle, entity, cx).await?;
    let swapped = format!("B 栏「{source_name}」 → A 栏「destination」");
    ensure!(
        operation_guide::labels(handle, cx)?
            .iter()
            .any(|s| s.contains(&swapped)),
        "swapped axis: {swapped}"
    );
    dual_pane::submit(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("destination/alpha.txt"))? == b"alpha fixture\n"
            && root.join("alpha.txt").exists()
    );
    completed.push("transfer-review-swap-and-copy");

    click(handle, ("side-tab-add", 1usize), cx)?;
    wait(handle, entity, cx, "new tab in pane B", |this| {
        this.tab().visible_browsers() == [1, 2]
            && this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    go(handle, entity, &root.join("参考文档"), cx).await?;
    click(handle, ("side-back", 2usize), cx)?;
    wait(handle, entity, cx, "side tab back", |this| {
        this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, ("side-forward", 2usize), cx)?;
    wait(handle, entity, cx, "side tab forward", |this| {
        this.local_directory() == Some(root.join("参考文档"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, "skin-search", cx)?;
    text(handle, "json", cx)?;
    wait(handle, entity, cx, "independent side query", |this| {
        this.tab().browser().query == "json" && this.tab().pane().projected.indices.len() == 1
    })
    .await?;
    click(handle, ("side-tab", 0usize), cx)?;
    polish::frames(handle, cx, 5).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().visible_browsers() == [1, 0]
            && this.local_directory().as_deref() == Some(root)
            && this.tab().browser().query.is_empty()),
        "Wrong folder or query on original tab"
    );
    capture(handle, "yehang-tabs", cx).await?;
    layout_contrast(handle, false, cx)?;
    click(handle, ("side-tab", 2usize), cx)?;
    polish::frames(handle, cx, 5).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().browser().query == "json"
            && this.local_directory() == Some(root.join("参考文档"))
            && this.tab().panes[1].location
                == aether_core::Location::Local(root.join("destination")))
    );
    click(handle, ("side-tab-close", 2usize), cx)?;
    polish::frames(handle, cx, 5).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().visible_browsers() == [1, 0]
            && this.tab().active_browser == 0
            && this.tab().panes.len() == 2
            && this.tab().browser().query.is_empty())
    );
    completed.push("independent-side-tabs-and-history");

    apply(handle, entity, "new.zhuxu", cx).await?;
    wait(handle, entity, cx, "workset browsers", |this| {
        this.tab().visible_browsers().len() == 3
            && this
                .tab()
                .panes
                .iter()
                .all(|p| p.loading == LoadState::Ready)
    })
    .await?;
    dual_pane::right_click_header(handle, entity, "scene-header", 1, cx).await?;
    click(handle, ("scene-header", 1usize), cx)?;
    go(handle, entity, &root.join("参考文档"), cx).await?;
    key(handle, "tab", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser == 2),
        "Tab did not activate output"
    );
    go(handle, entity, &root.join("destination"), cx).await?;
    let other = settings_controls::bounds(handle, ("scene-header", 0usize))?.center()
        + point(px(0.), px(90.));
    mouse_history::side_button(handle, NavigationDirection::Back, other, cx).await?;
    wait(handle, entity, cx, "active pane history only", |this| {
        this.tab().active_browser == 2 && this.local_directory().as_deref() == Some(root)
    })
    .await?;
    mouse_history::side_button(handle, NavigationDirection::Forward, other, cx).await?;
    wait(handle, entity, cx, "restore output", |this| {
        this.local_directory() == Some(root.join("destination"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, ("scene-header", 0usize), cx)?;
    capture(handle, "zhuxu", cx).await?;
    check_files(handle, entity, &["apricot.txt"], cx)?;
    click(handle, "selection-copy", cx)?;
    wait(handle, entity, cx, "workset transfer candidates", |this| {
        this.transfer_target
            .draft
            .as_ref()
            .is_some_and(|draft| !draft.loading && draft.target.is_none())
    })
    .await?;
    for (slot, name) in [(1, "参考「参考文档」"), (2, "交付「destination」")] {
        click(handle, ("transfer-candidate", slot - 1usize), cx)?;
        dual_pane::review(handle, entity, cx).await?;
        let route = format!("主目录「{source_name}」 → {name}");
        ensure!(
            operation_guide::labels(handle, cx)?
                .iter()
                .any(|s| s.contains(&route)),
            "workset direction: {route}"
        );
    }
    key(handle, "escape", cx)?;
    key(handle, "cmd-shift-a", cx)?;
    click(handle, ("scene-header", 2usize), cx)?;
    click(handle, "dual-layout", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().visible_browsers() == [2]));
    click(handle, "dual-layout", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(650.))))?;
    polish::frames(handle, cx, 8).await?;
    capture(handle, "zhuxu-compact", cx).await?;
    layout_contrast(handle, false, cx)?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, "skin-apply:new.zhuxu", cx)?;
    capture(handle, "scene-picker", cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    apply(handle, entity, "new.yehang", cx).await?;
    apply(handle, entity, "new.zhuxu", cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().active_browser == 2
            && this.tab().visible_browsers() == [0, 1, 2]
            && this.local_directory() == Some(root.join("destination"))
            && this.tab().panes[1].location
                == aether_core::Location::Local(root.join("参考文档")))
    );
    completed.push("workset-focus-history-and-restore");
    let old_width = settings_controls::bounds(handle, ("scene-header", 0usize))?
        .size
        .width;
    click(handle, "workset-manage", cx)?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "workset-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Project Atlas", cx)?;
    click(handle, "workset-width-50", cx)?;
    capture(handle, "workset-save", cx).await?;
    click(handle, "dialog-confirm", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog.is_none()
            && this.tab().workset_title() == "Project Atlas"
            && this.tab().layout.dividers().0[0] == 5000),
        "Could not save the named workset"
    );
    ensure!(
        settings_controls::bounds(handle, ("scene-header", 0usize))?
            .size
            .width
            < old_width
    );
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    polish::frames(handle, cx, 8).await?;
    capture(handle, "workset-named", cx).await?;
    completed.push("workset-named-save-and-width");
    external_layout(handle, entity, &external, cx).await?;
    completed.push("external-layout-update-and-fallback");
    appearance(handle, entity, cx).await?;
    completed.push("skin-manager-apply-restore-reinstall");
    completed.push("save-and-apply-appearance");
    Ok(())
}

async fn appearance(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_core::{
        icon_plugins::{IconRegistry, bundled_packages},
        settings::appearance_presets::saved,
    };
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    plugin_platform::press(handle, "plugin-category:official", cx)?;
    category_settings::reveal_setting(handle, 8, "skin-restore-default", cx)?;
    capture(handle, "skin-manager", cx).await?;
    for (probe, active) in [
        ("skin-restore-default", default_package().id.as_str()),
        ("skin-use:new.mulan", "new.mulan"),
        ("skin-uninstall:new.mulan", default_package().id.as_str()),
        ("skin-reinstall:new.mulan", default_package().id.as_str()),
        ("skin-use:new.zhuxu", "new.zhuxu"),
    ] {
        plugin_platform::press(handle, probe, cx)?;
        settled(handle, entity, cx).await?;
        ensure!(
            current(handle, entity, cx)? == active,
            "Unexpected skin after {probe}"
        );
    }
    let icons = &bundled_packages()[0];
    entity.update(cx, |this, cx| {
        this.change_icon_plugins(
            |r| {
                r.install(icons.clone(), true)?;
                r.select(Some(&icons.id))
            },
            cx,
        );
        this.set_setting("mode", "dark".into(), cx);
    });
    settled(handle, entity, cx).await?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, "appearance-name", cx)?;
    click(handle, "appearance-name", cx)?;
    text(handle, "Atlas", cx)?;
    click(handle, "appearance-save", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| saved(&this.settings)
            .first()
            .is_some_and(|p| p.name == "Atlas")),
        "Preset not saved"
    );
    entity.update(cx, |this, cx| {
        this.change_icon_plugins(|r| r.select(None), cx);
        this.set_setting("mode", "light".into(), cx);
        this.change_skins(|r| r.select(&default_package().id), cx);
    });
    settled(handle, entity, cx).await?;
    category_settings::reveal_setting(handle, 0, ("appearance-apply", 0usize), cx)?;
    click(handle, ("appearance-apply", 0usize), cx)?;
    settled(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.dark
        && IconRegistry::from_settings(&this.settings).active.as_ref() == Some(&icons.id)));
    ensure!(current(handle, entity, cx)? == "new.zhuxu");
    category_settings::reveal_setting(handle, 0, "skin-apply:aether.default", cx)?;
    capture(handle, "appearance-preset", cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await
}

async fn external_layout(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    const ID: &str = "external.mirror";
    let install = |name: &str, cx: &mut AsyncApp| -> Result<()> {
        let bytes = std::fs::read(external.join(format!("{name}.json")))?;
        entity.update(cx, |this, cx| {
            this.install_skin_bytes(&bytes, (name != "mirror").then_some(ID), cx)
        });
        Ok(())
    };
    let mirrored = || -> Result<bool> {
        let main = settings_controls::bounds(handle, ("scene-header", 0usize))?;
        let reference = settings_controls::bounds(handle, ("scene-header", 1usize))?;
        Ok(main.left() > reference.left())
    };
    let before = entity.read_with(cx, |this, _| {
        this.tab().snapshot(this.tab().workset_title())
    });
    install("mirror", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == "new.zhuxu");
    apply(handle, entity, ID, cx).await?;
    ensure!(mirrored()?, "Expected main pane on the right");
    capture(handle, "workset-mirrored", cx).await?;
    layout_contrast(handle, true, cx)?;
    install("update", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        current(handle, entity, cx)? == ID && !mirrored()?,
        "Active skin update did not reflow panes"
    );
    let upgraded = entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings));
    ensure!(upgraded.current().version == "1.1.0");
    install("qingyu", cx)?;
    ensure!(
        entity.update(cx, |this, cx| {
            let rejected = this
                .error
                .take()
                .is_some_and(|message| message.contains(ID))
                && SkinRegistry::from_settings(&this.settings) == upgraded;
            cx.notify();
            rejected
        }),
        "Mismatched ID changed the installed skin"
    );
    install("unsupported", cx)?;
    ensure!(
        entity.update(cx, |this, cx| {
            let rejected = this.error.take().is_some()
                && SkinRegistry::from_settings(&this.settings) == upgraded;
            cx.notify();
            rejected
        }),
        "Invalid update changed installed package"
    );
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    for action in ["disable", "enable"] {
        plugin_platform::press(handle, format!("skin-{action}:{ID}"), cx)?;
        settled(handle, entity, cx).await?;
        ensure!(current(handle, entity, cx)? == default_package().id);
    }
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    apply(handle, entity, ID, cx).await?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 8, cx).await?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    plugin_platform::press(handle, format!("skin-uninstall:{ID}"), cx)?;
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == default_package().id);
    ensure!(entity.read_with(cx, |this, _| {
        !SkinRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.package.id == ID)
    }));
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 12).await?;
    apply(handle, entity, "new.zhuxu", cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.tab().snapshot(this.tab().workset_title()) == before
    }));
    Ok(())
}

pub(in crate::ui_test::runner) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_core::{Location, settings::worksets};
    wait(
        handle,
        entity,
        cx,
        "cold start of three directories",
        |this| {
            this.tab().visible_browsers().len() == 3
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|p| p.loading == LoadState::Ready)
        },
    )
    .await?;
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == "new.zhuxu");
    ensure!(
        entity.read_with(cx, |this, _| {
            let tab = this.tab();
            let Location::Local(root) = &tab.panes[0].location else {
                return false;
            };
            tab.workset_title() == "Project Atlas"
                && tab.workset_slot() == 2
                && tab.layout.dividers().0[0] == 5000
                && tab.panes[1].location == Location::Local(root.join("参考文档"))
                && tab.panes[2].location == Location::Local(root.join("destination"))
                && tab.browsers.iter().all(|b| {
                    b.browsing.query.is_empty() && b.browsing.navigation.history.len() == 1
                })
                && tab.panes.iter().all(|p| p.selection.selected.is_empty())
        }),
        "Workset did not round trip"
    );
    completed.push("workset-cold-start");
    let external =
        PathBuf::from(std::env::var_os("AETHER_SKIN_FIXTURES").context("Missing skin samples")?);
    let sample = aether_core::skin_plugins::SkinPackage::parse(&std::fs::read(
        external.join("composition.json"),
    )?)?;
    ensure!(
        entity.read_with(cx, |this, _| {
            this.skin_trial.is_none()
                && SkinRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .any(|item| item.enabled && item.package == sample)
        }),
        "External composition did not survive restart"
    );
    completed.push("external-composition-persists");
    let drafts = scene_drafts(entity, cx);
    let revised = aether_core::skin_plugins::SkinPackage::parse(&std::fs::read(
        drafts.join("tree-draft.json"),
    )?)?;
    ensure!(
        entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.enabled && item.package == revised)),
        "The revised tree did not survive restart"
    );
    completed.push("tree-package-persists");
    let items = aether_core::skin_plugins::SkinPackage::parse(&std::fs::read(
        drafts.join("items-draft.json"),
    )?)?;
    ensure!(entity.read_with(cx, |this, _| {
        SkinRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.enabled && item.package == items)
    }));
    completed.push("item-package-persists");
    let collections = aether_core::skin_plugins::SkinPackage::parse(&std::fs::read(
        drafts.join("collections-draft.json"),
    )?)?;
    ensure!(entity.read_with(cx, |this, _| {
        SkinRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|item| item.enabled && item.package == collections)
    }));
    completed.push("collection-package-persists");
    full_window::persisted(entity, &external, cx)?;
    completed.push("original-copy-and-three-structures-persist");
    click(handle, "workset-manage", cx)?;
    polish::frames(handle, cx, 10).await?;
    click(handle, ("workset-open", 0usize), cx)?;
    wait(
        handle,
        entity,
        cx,
        "open saved workset in new tab",
        |this| {
            this.tabs.len() == 2
                && this.active_tab == 1
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|p| p.loading == LoadState::Ready)
        },
    )
    .await?;
    click(handle, "workset-manage", cx)?;
    polish::frames(handle, cx, 10).await?;
    click(handle, ("workset-remove", 0usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| worksets::saved(&this.settings).len() == 1));
    polish::frames(handle, cx, 4).await?;
    click(handle, ("workset-remove", 0usize), cx)?;
    settled(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        worksets::saved(&this.settings).is_empty()
            && this.tabs.len() == 2
            && this
                .local_directory()
                .is_some_and(|p| p.join("alpha.txt").is_file())
    }));
    click(handle, "dialog-cancel", cx)?;
    wait(handle, entity, cx, "dismiss workset manager", |this| {
        this.dialog.is_none()
    })
    .await?;
    completed.push("workset-open-and-remove");
    polish::frames(handle, cx, 10).await?;
    use aether_core::settings::appearance_presets::saved;
    ensure!(entity.read_with(cx, |this, _| this.dark
        && saved(&this.settings).first().is_some_and(|p| {
            p.name == "Atlas"
                && p.skin == "new.zhuxu"
                && p.icons
                    == aether_core::icon_plugins::IconRegistry::from_settings(&this.settings).active
        })
        && SkinRegistry::from_settings(&this.settings).is_bundled("new.mulan")));
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, ("appearance-remove", 0usize), cx)?;
    click(handle, ("appearance-remove", 0usize), cx)?;
    settled(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| saved(&this.settings).is_empty() && this.dark));
    ensure!(current(handle, entity, cx)? == "new.zhuxu");
    completed.push("appearance-restart-and-remove");
    Ok(())
}
