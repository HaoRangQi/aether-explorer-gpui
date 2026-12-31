use crate::{
    app::{Dialog, Explorer},
    state::{LoadState, Page, ViewMode},
};
use aether_platform::AppPaths;
use anyhow::{Context as _, Result, ensure};
use gpui_kit::*;
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod active_tasks;
mod ai_settings;
mod ai_wave;
mod appearance_color_editor;
mod appearance_transparency;
mod category_settings;
mod chinese_elegance_v2;
mod closed_tabs;
mod diagnostics;
mod dialog_history;
mod directory_gestures;
mod directory_reconnect;
mod directory_responsiveness;
mod dual_pane;
mod duplicate_tab;
mod feedback_polish;
mod file_tag_marks;
mod file_trays;
mod file_windows;
mod finder_link;
mod finder_material;
mod finder_services;
mod folder_sizes;
mod folder_tools;
mod global_types;
mod grid_media;
mod grouped_grid;
mod history_delete;
mod home;
mod icon_plugins;
mod language_update;
mod liquid_glass_port;
pub(super) use liquid_glass_port::settle as settle_materials;
mod list_columns;
mod list_tree;
mod local_recipes;
mod localization;
mod material_plugins;
mod md3_settings;
mod mouse_history;
mod multi_pane;
mod native_experience;
mod native_menu_actions;
mod native_menus;
mod native_pickers;
mod native_share;
mod notices;
mod open_with;
mod operation_guide;
mod operation_review;
mod organize;
mod palette_visibility;
mod paste_undo;
mod path_suggestions;
mod permanent_delete;
mod permission_onboarding;
mod pinyin_typeahead;
mod plugin_archive;
mod plugin_composition;
mod plugin_directory;
mod plugin_discovery;
mod plugin_file_view;
mod plugin_metadata;
mod plugin_official;
mod plugin_platform;
mod plugin_recovery;
mod plugin_rename;
mod plugin_rows;
mod polish;
mod preview;
mod provider_models;
mod quick_jump;
mod quick_transfer;
mod remote_history;
mod review_fixes;
mod settings_controls;
mod settings_customization;
mod settings_density;
mod settings_maintenance;
mod settings_navigation_reorder;
mod settings_position;
mod settings_search;
mod shift_selection;
mod sidebar_plugins;
mod skin_studio;
mod skins;
mod smart_actions;
mod storage;
mod tab_keyboard;
mod tab_windows;
mod terminal_scripts;
mod terminal_switcher;
mod theme_bindings;
mod theme_layout;
mod theme_menus;
mod theme_sidebar;
mod toolbar_layout;
mod tooltips;
mod transfer_impact;
mod transfer_tracking;
mod ui_followups;
mod vertical_tabs;
mod wallpaper_panel;
mod wallpaper_toggle;
mod window_layout;
mod workspace_motion;
mod workspace_soak;
mod zoom;

struct Started;
impl Global for Started {}

pub fn fixture(paths: &AppPaths) -> Result<Option<PathBuf>> {
    ensure!(
        std::env::var_os("AETHER_GPUI_DATA_DIR").is_some(),
        "UI smoke requires an explicit isolated AETHER_GPUI_DATA_DIR"
    );
    // 重启用例沿用上次的隔离目录和已保存的工作集，不用新夹具覆盖启动路径。
    if std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("skin-scenes-reload") {
        return Ok(None);
    }
    let root = paths.data.join(format!(
        "interaction-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis()
    ));
    std::fs::create_dir_all(root.join("destination"))?;
    std::fs::create_dir(root.join("move-target"))?;
    std::fs::write(root.join("destination/child.txt"), "Miller focus fixture\n")?;
    if std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("list-tree") {
        std::fs::create_dir(root.join("destination/旧版"))?;
        std::fs::write(root.join("destination/旧版/合同.txt"), "v1")?;
        std::fs::write(root.join("destination/.hidden"), "hidden")?;
        std::fs::write(root.join("move-target/child.txt"), "second")?;
    }
    for (name, body) in [
        ("alpha.txt", "alpha fixture\n"),
        ("apricot.txt", "apricot fixture\n"),
        ("beta.txt", "beta fixture\n"),
    ] {
        std::fs::write(root.join(name), body)?;
    }
    Ok(Some(root))
}

pub fn install(handle: AnyWindowHandle, entity: Entity<Explorer>, output: PathBuf, cx: &mut App) {
    if cx.try_global::<Started>().is_some() {
        return;
    }
    cx.set_global(Started);
    let root = entity
        .read(cx)
        .local_directory()
        .expect("smoke local fixture");
    cx.spawn(async move |cx| {
        let started = Instant::now();
        let mut completed = Vec::new();
        let scenario = std::env::var("AETHER_UI_SCENARIO");
        let result = match scenario.as_deref() {
            Ok("theme-bindings") => theme_bindings::run(handle, &entity, &mut completed, cx).await,
            Ok("theme-bindings-reload") => theme_bindings::reload(handle, &entity, &mut completed, cx).await,
            Ok("chinese-elegance-v2") => chinese_elegance_v2::run(handle, &entity, &mut completed, cx).await,
            Ok("chinese-elegance-v2-reload") => chinese_elegance_v2::reload(handle, &entity, &mut completed, cx).await,
            Ok("pinyin-typeahead") => pinyin_typeahead::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("tab-keyboard") => tab_keyboard::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("tab-group-enter") => tab_keyboard::group_editor(handle, &entity, &root, &mut completed, cx).await,
            Ok("vertical-tabs") => vertical_tabs::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("language-update") => language_update::run(handle, &entity, &mut completed, cx).await,
            Ok("settings-position") => settings_position::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("settings-advanced-collapse") => settings_position::advanced_reveal(handle, &entity, &mut completed, cx).await,
            Ok("settings-position-palettes") => settings_position::palettes(handle, &entity, &mut completed, cx).await,
            Ok("feedback-polish") => feedback_polish::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("native-menu-actions") => native_menu_actions::run(handle, &entity, &mut completed, cx).await,
            Ok("settings-navigation-reorder") => settings_navigation_reorder::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("shift-selection") => shift_selection::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("transfer-tracking") => transfer_tracking::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("skin-scenes-reload") => skins::scenes::reload(handle,&entity,&mut completed,cx).await,
            Ok("skin-scenes") => skins::scenes::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("skin-inspector") => skins::inspector::run(handle, &entity, &mut completed, cx).await,
            Ok("skins") => skins::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("skins-reload") => skins::reload(handle,&entity,&mut completed,cx).await,
            Ok("icon-plugins") => icon_plugins::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("icon-plugins-reload") => icon_plugins::reload(handle, &entity, &mut completed, cx).await,
            Ok("icon-lan") => icon_plugins::lan::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("icon-lan-reload") => icon_plugins::lan::reload(handle, &entity, &mut completed, cx).await,
            Ok("file-tag-marks") => file_tag_marks::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("palette-visibility") => palette_visibility::run(handle, &entity, &mut completed, cx).await,
            Ok("palette-visibility-reload") => palette_visibility::reload(handle, &entity, &mut completed, cx).await,
            Ok("settings-maintenance") => settings_maintenance::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("toolbar-layout") => toolbar_layout::run(handle, &entity, &mut completed, cx).await,
            Ok("view-selection") => toolbar_layout::view_selection(handle, &entity, &mut completed, cx).await,
            Ok("toolbar-layout-reload") => toolbar_layout::reload(handle, &entity, &mut completed, cx).await,
            Ok("plugin-bulk") => plugin_rows::first_run(handle,&entity,&mut completed,cx).await,
            Ok("plugin-bulk-reload") => plugin_rows::reload(handle,&entity,&mut completed,cx).await,
            Ok("plugin-rows") => plugin_rows::run(handle,&entity,&mut completed,cx).await,
            Ok("plugin-rows-reload") => plugin_rows::reload(handle,&entity,&mut completed,cx).await,
            Ok("plugin-archive") => plugin_archive::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-rename") => plugin_rename::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-file-view") => plugin_file_view::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-directory") => plugin_directory::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-discovery") => plugin_discovery::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-archive-reload") => plugin_archive::reload(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-composition") => plugin_composition::run(handle,&entity,&root,false,&mut completed,cx).await,
            Ok("plugin-composition-reload") => plugin_composition::run(handle,&entity,&root,true,&mut completed,cx).await,
            Ok("plugin-platform-lifecycle") => plugin_platform::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-platform-reload") => plugin_platform::reload(handle,&entity,&mut completed,cx).await,
            Ok("plugin-metadata") => plugin_metadata::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-official") => plugin_official::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-ai-codec") => plugin_official::codec(handle,&entity,&mut completed,cx).await,
            Ok("plugin-recovery") => plugin_recovery::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("finder-link") => finder_link::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("finder-services") => finder_services::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-materials") => material_plugins::run(handle,&entity,&root,&mut completed,cx).await,
            Ok("plugin-materials-reload") => material_plugins::reload(handle,&entity,&mut completed,cx).await,
            Ok("surface-services") => material_plugins::services(handle,&entity,&root,&mut completed,cx).await,
            Ok("behavior-services") => material_plugins::behaviors(handle,&entity,&mut completed,cx).await,
            Ok("material-slots") => material_plugins::slots(handle, &entity, &root, false, &mut completed, cx).await,
            Ok("material-slots-reload") => material_plugins::slots(handle, &entity, &root, true, &mut completed, cx).await,
            Ok("sidebar-plugins") => sidebar_plugins::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("sidebar-plugins-reload") => sidebar_plugins::reload(handle, &entity, &mut completed, cx).await,
            Ok("operation-guide") => operation_guide::run(handle, &entity, &mut completed, cx).await,
            Ok("liquid-glass-port") => liquid_glass_port::run(handle, &entity, &mut completed, cx).await,
            Ok("appearance-transparency") => appearance_transparency::run(handle, &entity, &mut completed, cx).await,
            Ok("wallpaper-panel") => wallpaper_panel::run(handle, &entity, &mut completed, cx).await,
            Ok("materials-offscreen") if crate::ui_test::offscreen_materials() => {
                completed.push("hidden-window-simulated-frames-and-visibility");
                finder_material::run(handle, &entity, &mut completed, cx).await
            }
            Ok("finder-material") => finder_material::run(handle, &entity, &mut completed, cx).await,
            Ok("wallpaper-toggle") => wallpaper_toggle::run(handle, &entity, &mut completed, cx).await,
            Ok("wallpaper-toggle-reload") => wallpaper_toggle::reload(handle, &entity, &mut completed, cx).await,
            Ok("appearance-color-editor") => appearance_color_editor::run(handle, &entity, &mut completed, cx).await,
            Ok("active-tasks") => active_tasks::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("window-layout" | "window-layout-reload") => window_layout::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("history-delete") => history_delete::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("preview-selection") => folder_sizes::selection(handle, &entity, &root, &mut completed, cx).await,
            Ok("folder-size") => folder_sizes::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("diagnostics") => diagnostics::run(handle, &entity, &mut completed, cx).await,
            Ok("diagnostics-reload") => diagnostics::reload(handle, &entity, &mut completed, false, cx).await,
            Ok("diagnostics-seen") => diagnostics::reload(handle, &entity, &mut completed, true, cx).await,
            Ok("directory-gestures") => directory_gestures::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("review-fixes") => review_fixes::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("remote-smb") => review_fixes::smb(handle, &entity, &root, &mut completed, cx).await,
            Ok("remote-history") => remote_history::run(handle, &entity, &mut completed, cx).await,
            Ok("context-targets") => ui_followups::context_targets(handle, &entity, &root, &mut completed, cx).await,
            Ok("storage") => storage::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("storage-image") => storage::image::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("paste-undo") => paste_undo::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("permission-panes") => native_experience::permission_panes(handle, &entity, &root, &mut completed, cx).await,
            Ok("permission-onboarding") => {
                permission_onboarding::run(handle, &entity, &mut completed, cx).await
            }
            Ok("permission-onboarding-reload") => {
                permission_onboarding::reload(handle, &entity, &mut completed, cx).await
            }
            Ok("provider-models") => provider_models::run(handle, &entity, &mut completed, cx).await,
            Ok("ai-wave") => ai_wave::run(handle, &entity, &mut completed, cx).await,
            Ok("organize") => organize::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("smart-actions") => smart_actions::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("skin-studio") => skin_studio::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("local-recipes") => local_recipes::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("local-recipes-reload") => local_recipes::reload(handle, &entity, &root, &mut completed, cx).await,
            Ok("folder-tools") => folder_tools::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("provider-magpie") => provider_models::magpie(handle, &entity, &mut completed, cx).await,
            Ok("localization") => localization::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("localization-reload") => localization::reload(handle, &entity, &mut completed, cx).await,
            Ok("provider-priority") => localization::providers(handle, &entity, &mut completed, cx).await,
            Ok("ui-followups") => ui_followups::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("native-menus") => native_menus::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("native-experience") => native_experience::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("dialog-history") => dialog_history::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("permanent-delete") => permanent_delete::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("home") => home::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("grid-media") => grid_media::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("preview") => preview::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("list-columns") => list_columns::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("list-tree") => list_tree::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("list-columns-reload") => list_columns::reload(handle, &entity, &mut completed, cx).await,
            Ok("theme-sidebar") => theme_sidebar::run(handle, &entity, &mut completed, cx).await,
            Ok("theme-sidebar-reload") => theme_sidebar::reload(handle, &entity, &mut completed, cx).await,
            Ok("open-with") => open_with::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("open-with-icons") => open_with::icons(handle, &entity, &root, &mut completed, cx).await,
            Ok("open-with-placement") => open_with::placement(handle, &entity, &root, &mut completed, cx).await,
            Ok("category-settings") => category_settings::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("category-settings-reload") => category_settings::reload(handle, &entity, &mut completed, cx).await,
            Ok("global-types") => global_types::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("md3-settings") => md3_settings::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("settings-controls") => settings_controls::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("settings-search") => settings_search::run(handle, &entity, &mut completed, cx).await,
            Ok("settings-details-layout") => sidebar_plugins::settings_details(handle, &entity, &mut completed, cx).await,
            Ok("settings-customization") => settings_customization::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("settings-customization-reload") => settings_customization::reload(handle, &entity, &mut completed, cx).await,
            Ok("terminal-scripts") => terminal_scripts::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("terminal-scripts-reload") => terminal_scripts::reload(handle, &entity, &mut completed, cx).await,
            Ok("terminal-switcher") => terminal_switcher::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("terminal-switcher-reload") => terminal_switcher::reload(handle, &entity, &mut completed, cx).await,
            Ok("duplicate-tab") => duplicate_tab::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("ai-settings") => ai_settings::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("ai-settings-reload") => ai_settings::reload(handle, &entity, &mut completed, cx).await,
            Ok("settings-density") => settings_density::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("theme-coherence") => theme_menus::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("theme-coherence-layout") => theme_layout::run(handle, &entity, &mut completed, cx).await,
            Ok("directory-reconnect") => directory_reconnect::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("directory-responsiveness" | "directory-render") => directory_responsiveness::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("workspace-soak") => workspace_soak::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("workspace-motion") => workspace_motion::run(handle, &entity, &mut completed, cx).await,
            Ok("native-pickers") => native_pickers::run(handle, &entity, &mut completed, cx).await,
            Ok("native-share") => native_share::run(handle, &entity, &mut completed, cx).await,
            Ok("notices") => notices::run(handle, &entity, &mut completed, cx).await,
            Ok("polish") => polish::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("scrollbar-stability") => polish::stability(handle, &entity, &root, &mut completed, cx).await,
            Ok("path-suggestions") => path_suggestions::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("quick-jump") => quick_jump::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("tooltips") => tooltips::run(handle, &entity, &mut completed, cx).await,
            Ok("tab-windows") => tab_windows::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("new-tab-button") => tab_windows::new_tab_button::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("closed-tabs") => closed_tabs::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("dual-pane") => dual_pane::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("multi-pane") => multi_pane::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("mouse-history") => mouse_history::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("file-trays") => file_trays::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("file-windows") => file_windows::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("file-trays-reload") => file_trays::reload(handle, &entity, &mut completed, cx).await,
            Ok("window-landing") => tab_windows::window_landing::run(handle, &entity, &mut completed, cx).await,
            Ok("skin-chrome") => tab_windows::skin_chrome::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("single-tab-transfer" | "single-tab-native") => tab_windows::single_tab_transfer::run(handle, &entity, &mut completed, cx).await,
            Ok("zoom") => zoom::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("zoom-reload") => zoom::reload(handle, &entity, &mut completed, cx).await,
            Ok("operation-review") => operation_review::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("transfer-impact") => transfer_impact::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("quick-transfer") => quick_transfer::run(handle, &entity, &root, &mut completed, cx).await,
            Ok("quick-transfer-results") => quick_transfer::results(handle, &entity, &root, &mut completed, cx).await,
            Ok("quick-transfer-ownership") => quick_transfer::ownership(handle, &entity, &root, &mut completed, cx).await,
            Ok("close") => close_guard(handle, &entity, &mut completed, cx).await,
            Ok("quit" | "quit-after-task") => quit_guard(handle, &entity, scenario.as_deref() == Ok("quit-after-task"), &mut completed, cx).await,
            Ok("provider") => provider_selection(handle, &entity, &root, &mut completed, cx).await,
            Ok(name) if name.starts_with("plugin-") => Err(anyhow::anyhow!("Unexpected plugin test scenario: {name}")),
            _ => run(handle, &entity, &root, &mut completed, cx).await,
        };
        let error = result.err().map(|error| format!("{error:#}"));
        // 仅对已核对使用窗口内派发的场景报告未激活；不替原生窗口场景推断结果。
        let hidden_dispatch = scenario.as_deref().is_ok_and(|name| name.starts_with("plugin-") || matches!(name, "active-tasks" | "storage" | "storage-image" | "preview-selection" | "remote-history" | "remote-smb" | "permission-panes" | "permission-onboarding" | "permission-onboarding-reload" | "directory-reconnect" | "file-trays" | "file-trays-reload" | "list-tree" | "dual-pane" | "multi-pane" | "workspace-soak" | "skin-chrome" | "skin-studio" | "settings-search" | "local-recipes" | "local-recipes-reload" | "folder-tools" | "mouse-history" | "skin-scenes" | "skin-scenes-reload" | "skins" | "skins-reload" | "icon-lan" | "icon-lan-reload" | "terminal-switcher" | "terminal-switcher-reload"
            | "materials-offscreen" | "skin-inspector" | "transfer-impact" | "operation-review" | "quick-transfer" | "quick-transfer-results" | "quick-transfer-ownership" | "paste-undo" | "permanent-delete" | "list-columns" | "list-columns-reload"))
            && std::env::var("AETHER_UI_WINDOW_MODE").as_deref() == Ok("direct-dispatch")
            && crate::ui_test::pinned_display() && crate::ui_test::is_running_smoke();
        let input = match scenario.as_deref() {
            Ok("materials-offscreen") if hidden_dispatch => "Hidden GPUI window with simulated frame callbacks and visibility; no native presentation",
            _ if hidden_dispatch => "GPUI pointer and key dispatch in a hidden window on the built-in display",
            Ok("pinyin-typeahead") if crate::ui_test::inactive_pinyin_direct_dispatch_enabled() => "GPUI direct keystroke/pointer dispatch in an inactive window; native activation and IME candidate-window automation are not exercised",
            Ok("pinyin-typeahead") => "Production GPUI keystroke and pointer dispatch; TestInput preedit/commit protocol in the search input; no native IME candidate-window automation",
            Ok("chinese-elegance-v2" | "chinese-elegance-v2-reload") => "Production GPUI pointer and key dispatch in native windows; palette application, rendered swatches, saved appearance and independent-process reload",
            Ok("native-menu-actions") => "Production GPUI menu action dispatch into native windows; verifies new window, navigation and reopening Settings after all windows close; no Dock pointer automation",
            Ok("directory-responsiveness") => "Native macOS frame loop during directory navigation",
            Ok("directory-render") => "GPUI direct draws in a hidden window, no native frame timings",
            Ok("single-tab-native") => "AppKit postEvent mouse down/drag/up + production DragTracker/poll/native window hit-test; setup keys use GPUI dispatch",
            Ok("native-menus") => "AppKit postEvent for every ellipsis click + app-local Escape; GPUI file right-click; real NSMenu item target dispatch via test-support; live GPUI updates while tracking",
            Ok("native-share") => "GPUI selection setup; AppKit postEvent toolbar clicks; real NSMenu item target dispatch; external native Escape cancels all three NSSharingServicePicker popovers; completion comes from the production delegate",
            Ok("file-windows") => "Two native GPUI windows; dispatch_keystroke uses the macOS clipboard; dispatch_event drives application-local file dragging across windows; no OS dragging-session or hardware-pointer simulation",
            _ => "Window::dispatch_event(MouseDown/MouseUp) + dispatch_keystroke (native IME path)",
        };
        let native_window_activation = if hidden_dispatch || scenario.as_deref() == Ok("directory-render") {
            Some(false)
        } else if scenario.as_deref() == Ok("pinyin-typeahead") {
            Some(!crate::ui_test::inactive_pinyin_direct_dispatch_enabled())
        } else {
            None
        };
        let report = json!({"passed":error.is_none(), "elapsed_ms":started.elapsed().as_millis(), "fixture":root, "input":input, "nativeWindowActivationExercised":native_window_activation, "completed":completed, "error":error});
        if let Some(parent) = output.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(&output, serde_json::to_vec_pretty(&report).unwrap());
        let _ = handle.update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            if let Ok(image) = window.render_to_image() { let _ = image.save(output.with_extension("png")); }
        });
        eprintln!("AETHER_UI_SMOKE {} {}", if error.is_none() { "PASS" } else { "FAIL" }, output.display());
        if let Some(error) = error {
            eprintln!("AETHER_UI_SMOKE_ERROR {error}");
        } else if matches!(scenario.as_deref(), Ok("quit" | "quit-after-task")) {
            return;
        }
        cx.update(crate::views::native::quit_after_cleanup);
    }).detach();
}

fn inspect<T>(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
    read: impl FnOnce(&Explorer, &Window, &App) -> T,
) -> Result<T> {
    handle.update(cx, |_, window, cx| read(entity.read(cx), window, cx))
}
pub(super) fn draw(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.draw(cx).clear(cx);
        // The headless runner has no platform frame loop. Deliver callbacks
        // queued with `Window::on_next_frame` so modal focus matches native UI.
        window.simulate_next_frame(cx);
    })
}
// 关闭最后一个标签会销毁窗口，派发后不能再绘制它。
fn dispatch_key(handle: AnyWindowHandle, key: &'static str, cx: &mut AsyncApp) -> Result<()> {
    let stroke = Keystroke::parse(key)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_keystroke(stroke, cx);
    })?;
    Ok(())
}
fn key(handle: AnyWindowHandle, key: &'static str, cx: &mut AsyncApp) -> Result<()> {
    let stroke = Keystroke::parse(key)?;
    handle.update(cx, |_, window, cx| {
        window.draw(cx).clear(cx);
        window.dispatch_keystroke(stroke, cx);
    })?;
    draw(handle, cx)
}
fn text(handle: AnyWindowHandle, value: &str, cx: &mut AsyncApp) -> Result<()> {
    let mut stroke = Keystroke::parse("a")?;
    stroke.key_char = Some(value.to_owned());
    handle.update(cx, |_, window, cx| {
        window.draw(cx).clear(cx);
        window.dispatch_keystroke(stroke, cx);
    })?;
    draw(handle, cx)
}
fn pointer(
    handle: AnyWindowHandle,
    position: Point<Pixels>,
    modifiers: Modifiers,
    clicks: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                modifiers,
                pressed_button: None,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers,
                click_count: clicks,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers,
                click_count: clicks,
            }),
            cx,
        );
    })?;
    draw(handle, cx)
}
pub(crate) fn click(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let id = id.into();
    let bounds = super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.clone())).copied())
        .with_context(|| format!("element {id} has no rendered bounds"))?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        bounds.top() >= px(0.) && bounds.bottom() <= viewport.height,
        "element {id} is outside viewport: {bounds:?}"
    );
    pointer(handle, bounds.center(), Modifiers::default(), 1, cx)
}
// 通过可见的复选框建立多选，不能用点行代替。
fn check_files(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    names: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-shift-a", cx)?;
    let pane = entity.read_with(cx, |this, _| this.tab().active_pane());
    for name in names {
        let id = list_columns::check_id(handle, entity, pane, Some(name), cx)?;
        click(handle, id, cx)?;
    }
    Ok(())
}
fn row(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    modifiers: Modifiers,
    clicks: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    draw(handle, cx)?;
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        let key = this
            .tab()
            .pane()
            .entries
            .iter()
            .find(|entry| entry.display_name == name)
            .map(|entry| entry.key.clone())?;
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, key))
            .copied()
    })?
    .with_context(|| format!("row {name} is not rendered"))?;
    pointer(handle, bounds.center(), modifiers, clicks, cx)
}
async fn wait(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
    label: &str,
    condition: impl Fn(&Explorer) -> bool,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if inspect(handle, entity, cx, |this, _, _| condition(this))? {
            draw(handle, cx)?;
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "timed out waiting for {label}; state={:?}",
            inspect(handle, entity, cx, |this, _, _| (
                this.error.clone(),
                this.dialog_error.clone(),
                this.tab().pane().loading.clone()
            ))?
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
    }
}
async fn go(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &path.to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "path navigation", |this| {
        this.local_directory().as_deref() == Some(path)
            && this.tab().pane().loading == LoadState::Ready
            && !this.tab().pane().projected.indices.is_empty()
    })
    .await
}
async fn confirm(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "operation plan", |this| {
        this.dialog == Some(Dialog::Transfer) && !this.dialog_busy && this.operation_plan.is_some()
    })
    .await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "operation completion", |this| {
        this.dialog.is_none()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await
}

async fn direct_complete(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "direct operation completion", |this| {
        !this.dialog_busy
            && this.dialog.is_none()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await
}

async fn close_guard(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    key(handle, "cmd-shift-n", cx)?;
    let (second, second_entity) = cx
        .update(|cx| {
            cx.global::<crate::views::native::Windows>()
                .0
                .last()
                .cloned()
        })
        .context("second window was not registered")?;
    let services = inspect(handle, entity, cx, |this, _, _| this.services.clone())?;
    ensure!(services.tasks.register(
        "ui-close-guard",
        "UI close fixture",
        aether_core::CancelToken::new()
    ));
    key(second, "cmd-w", cx)?;
    let guarded = cx.update(|cx| {
        cx.windows().len() == 2
            && second_entity
                .update(cx, |this, _| this.dialog == Some(Dialog::QuitConfirm))
                .unwrap_or(false)
    });
    services.tasks.finish(
        "ui-close-guard",
        aether_core::OperationResult {
            operation_id: "ui-close-guard".into(),
            state: aether_core::TaskState::Cancelled,
            effects: Vec::new(),
            warnings: Vec::new(),
        },
    );
    ensure!(guarded, "Cmd-W bypassed the active-task window close guard");
    key(second, "escape", cx)?;
    dispatch_key(second, "cmd-w", cx)?;
    ensure!(
        cx.update(|cx| cx.windows() == [handle]),
        "closing the idle window did not leave only the original window"
    );
    completed.push("cmd-w-shares-native-active-task-close-guard");
    Ok(())
}

async fn quit_guard(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    with_task: bool,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_core::{CancelToken, OperationResult, TaskState};
    wait(handle, entity, cx, "idle file window", |this| {
        this.tab().pane().loading == LoadState::Ready
            && !this.settings_saving
            && !this.settings_dirty
    })
    .await?;
    let (services, watcher) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.tab().pane().watcher_cancel.clone(),
        )
    })?;
    ensure!(!watcher.is_cancelled());
    let cancel = CancelToken::new();
    let id = "ui-quit-task";
    if with_task {
        ensure!(
            services
                .tasks
                .register(id, "UI quit fixture", cancel.clone())
        );
        services.tasks.start(id)?;
    }
    key(handle, "cmd-q", cx)?;
    if with_task {
        ensure!(inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::QuitConfirm))?);
        ensure!(!cancel.is_cancelled());
        click(handle, "dialog-confirm", cx)?;
        ensure!(cancel.is_cancelled());
        entity.update(cx, |this, cx| this.consume_task_events(cx));
        ensure!(!watcher.is_cancelled(), "quit before worker cleanup");
        completed.push("cmd-q-waits-for-confirmation-and-worker-cleanup");
        services.tasks.finish(
            id,
            OperationResult {
                operation_id: id.into(),
                state: TaskState::Cancelled,
                effects: Vec::new(),
                warnings: Vec::new(),
            },
        );
        entity.update(cx, |this, cx| this.consume_task_events(cx));
    }
    ensure!(watcher.is_cancelled(), "quit skipped the requesting window");
    completed.push("cmd-q-cancels-requesting-window-watcher");
    Ok(())
}

async fn provider_selection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "provider fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let provider = aether_core::ai::ProviderConfig::new(
        "Unselected fixture",
        aether_core::ai::ProviderKind::OpenAi,
    );
    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    let mut settings = store.load_settings()?;
    settings.set("aiProviders", serde_json::to_value(vec![provider])?)?;
    settings.set("aiActiveProvider", json!(""))?;
    store.save_settings(&settings, settings.revision)?;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, _| this.settings = settings)
    })?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "organize-describe", cx)?;
    click(handle, "ai-instruction", cx)?;
    text(handle, "Rename this fixture", cx)?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .organize_submit_disabled(cx)
            && !this.dialog_busy
            && !this.ai_has_plan())?,
        "AI generation silently chose an unselected provider"
    );
    click(handle, "organize-setup", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.page == Page::Settings
        && this.settings_section == 4));
    completed.push("ai-requires-explicit-enabled-provider-before-generation");
    Ok(())
}

async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "initial directory", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().projected.indices.len() == 5
    })
    .await?;
    key(handle, "cmd-3", cx)?;
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "Miller child directory", |this| {
        this.tab().panes.len() == 2
            && this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().projected.keys.len() == 1
    })
    .await?;
    eprintln!("AETHER_UI_REGRESSION selecting child with parent selection retained");
    row(handle, entity, "child.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.tab().active_pane() == 1
                && this
                    .tab()
                    .panes
                    .iter()
                    .all(|pane| pane.selection.focused.is_some())
                && this.selected()[0].display_name == "child.txt"
        })?,
        "Miller child selection did not preserve its parent focus state"
    );
    key(handle, "up", cx)?;
    completed.push("miller-parent-child-focus-accessibility-regression");
    eprintln!("AETHER_UI_REGRESSION Miller parent/child focus PASS");
    key(handle, "cmd-1", cx)?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 1
            && this.selected()[0].display_name == "alpha.txt")?,
        "pointer selection failed"
    );
    row(
        handle,
        entity,
        "beta.txt",
        Modifiers {
            platform: true,
            ..Default::default()
        },
        1,
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len() == 2)?,
        "Command pointer multi-selection failed"
    );
    completed.push("pointer-selection-and-command-toggle");

    key(handle, "escape", cx)?;
    key(handle, "a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .selected()
            .first()
            .is_some_and(|entry| entry.display_name == "alpha.txt"))?,
        "typeahead did not select the first matching file"
    );
    key(handle, "a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .selected()
            .first()
            .is_some_and(|entry| entry.display_name == "apricot.txt"))?,
        "repeated typeahead did not cycle to the next matching file"
    );
    completed.push("repeated-typeahead-cycles-matching-files");

    key(handle, "cmd-f", cx)?;
    text(handle, "ap", cx)?;
    wait(handle, entity, cx, "debounced search", |this| {
        this.tab().pane().projected.indices.len() == 1
    })
    .await?;
    click(handle, "clear-search", cx)?;
    wait(
        handle,
        entity,
        cx,
        "clear button restores the file list",
        |this| {
            this.tab().browser().query.is_empty() && this.tab().pane().projected.indices.len() == 5
        },
    )
    .await?;
    completed.push("search-clear-button-restores-unfiltered-list");
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this
            .search_input
            .focus_handle(cx)
            .is_focused(window))?,
        "clear button disappeared with keyboard focus instead of returning it to search"
    );
    key(handle, "cmd-f", cx)?;
    text(handle, "ap", cx)?;
    wait(handle, entity, cx, "search after clear", |this| {
        this.tab().pane().projected.indices.len() == 1
    })
    .await?;
    key(handle, "cmd-a", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, window, cx| this
            .search_input
            .focus_handle(cx)
            .is_focused(window)
            && this.tab().pane().selection.selected.len() <= 2)?,
        "search input lost keyboard scope"
    );
    key(handle, "backspace", cx)?;
    wait(handle, entity, cx, "search clear", |this| {
        this.tab().pane().projected.indices.len() == 5
    })
    .await?;
    completed.push("search-debounce-and-text-editing-focus");

    go(handle, entity, root, cx).await?;
    row(handle, entity, "destination", Modifiers::default(), 2, cx)?;
    wait(handle, entity, cx, "double-click navigation", |this| {
        this.local_directory() == Some(root.join("destination"))
    })
    .await?;
    key(handle, "cmd-[", cx)?;
    wait(handle, entity, cx, "back navigation", |this| {
        this.local_directory().as_deref() == Some(root)
            && this.tab().pane().projected.indices.len() == 5
    })
    .await?;
    completed.push("path-input-double-click-and-history-navigation");

    key(handle, "escape", cx)?;
    click(handle, "more-actions", cx)?;
    theme_menus::activate_action(
        handle,
        crate::views::file_actions::FileAction::NewFolder,
        cx,
    )
    .await?;
    let focused_when_opened = inspect(handle, entity, cx, |this, window, cx| {
        this.form["name"]
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    })?;
    eprintln!("AETHER_UI_DIALOG name-focus immediately-after-open={focused_when_opened}");
    if !focused_when_opened {
        let deadline = Instant::now() + Duration::from_millis(500);
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            draw(handle, cx)?;
            if inspect(handle, entity, cx, |this, window, cx| {
                this.dialog == Some(Dialog::NewFolder)
                    && this.form["name"]
                        .read(cx)
                        .focus_handle(cx)
                        .is_focused(window)
            })? {
                eprintln!("AETHER_UI_DIALOG name-focus acquired after modal render");
                break;
            }
            ensure!(
                Instant::now() < deadline,
                "new-folder name field never received focus after render; initially focused={focused_when_opened}"
            );
        }
    }
    key(handle, "cmd-a", cx)?;
    text(handle, "created-by-ui", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.input("name", cx)
            == "created-by-ui")?,
        "dialog input did not accept typed text"
    );
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "new-folder direct completion", |this| {
        this.dialog.is_none() && root.join("created-by-ui").is_dir()
    })
    .await?;
    ensure!(
        root.join("created-by-ui").is_dir(),
        "folder was not created"
    );
    completed.push("create-folder-directly-after-name");

    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-c", cx)?;
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &root.join("destination").to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "copy destination", |this| {
        this.local_directory() == Some(root.join("destination"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-v", cx)?;
    direct_complete(handle, entity, cx).await?;
    ensure!(
        std::fs::read(root.join("destination/alpha.txt"))?
            == std::fs::read(root.join("alpha.txt"))?,
        "copy bytes differ"
    );
    completed.push("native-clipboard-copy-executes-directly");
    key(handle, "cmd-v", cx)?;
    wait(handle, entity, cx, "conflict plan", |this| {
        this.dialog == Some(Dialog::Transfer) && !this.dialog_busy
    })
    .await?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        std::fs::read(root.join("destination/alpha.txt"))? == b"alpha fixture\n",
        "cancel changed destination"
    );
    completed.push("conflict-cancel-preserves-destination");

    go(handle, entity, root, cx).await?;
    row(handle, entity, "beta.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-x", cx)?;
    key(handle, "cmd-l", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, &root.join("move-target").to_string_lossy(), cx)?;
    key(handle, "enter", cx)?;
    wait(handle, entity, cx, "move destination", |this| {
        this.local_directory() == Some(root.join("move-target"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    key(handle, "cmd-v", cx)?;
    direct_complete(handle, entity, cx).await?;
    ensure!(
        !root.join("beta.txt").exists() && root.join("move-target/beta.txt").is_file(),
        "move did not complete"
    );
    completed.push("native-clipboard-cut-move-executes-directly");
    click(handle, "history", cx)?;
    wait(handle, entity, cx, "history load", |this| {
        this.page == Page::History && !this.history_loading && !this.history_records.is_empty()
    })
    .await?;
    click(handle, ("undo", 0usize), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .tasks
            .snapshot()
            .iter()
            .any(|task| task.id.starts_with("undo:")))?,
        "history undo bypassed the shared task registry"
    );
    wait(handle, entity, cx, "undo move", |this| {
        root.join("beta.txt").exists()
            && !root.join("move-target/beta.txt").exists()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await?;
    completed.push("history-pointer-undo-restores-source");

    click(handle, "settings", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Settings)?,
        "settings navigation failed"
    );
    completed.push("settings-footer-pointer-navigation");
    go(handle, entity, root, cx).await?;
    key(handle, "cmd-2", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode()
            == ViewMode::Grid)?,
        "grid key failed"
    );
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-3", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.tab().mode()
            == ViewMode::Columns)?,
        "columns key failed"
    );
    row(handle, entity, "destination", Modifiers::default(), 1, cx)?;
    wait(handle, entity, cx, "Miller column", |this| {
        this.tab().panes.len() == 2
    })
    .await?;
    completed.push("grid-and-miller-column-pointer-navigation");
    key(handle, "cmd-1", cx)?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "organize-describe", cx)?;
    let inputs =
        aether_core::ai::ApprovedInputs::capture(&[root.join("alpha.txt")], &[root.to_owned()])?;
    let plan = aether_core::ai::parse_plan(
        r#"{"schemaVersion":1,"summary":"UI AI fixture rename","operations":[{"type":"rename","id":"rename","source":"input:0","new_name":"ai-renamed.txt"}]}"#,
        &inputs,
    )?;
    handle.update(cx, |_, _, cx| {
        entity.update(cx, |this, cx| {
            this.invalidate_ai();
            this.ai_plan = Some(plan);
            cx.notify();
        })
    })?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .tasks
            .snapshot()
            .iter()
            .any(|task| task.id.starts_with("ai:")))?,
        "AI confirmation bypassed the shared task registry"
    );
    wait(handle, entity, cx, "recorded AI completion", |this| {
        this.dialog.is_none()
            && root.join("ai-renamed.txt").exists()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await?;
    click(handle, "history", cx)?;
    wait(handle, entity, cx, "AI history", |this| {
        !this.history_loading
            && this
                .history_records
                .iter()
                .any(|record| record.source == "ai" && record.can_undo)
    })
    .await?;
    let ai_record = inspect(handle, entity, cx, |this, _, _| {
        this.history_records
            .iter()
            .position(|record| record.source == "ai")
    })?
    .context("AI history record is missing")?;
    click(handle, ("undo", ai_record), cx)?;
    wait(handle, entity, cx, "AI undo", |this| {
        root.join("alpha.txt").exists()
            && !root.join("ai-renamed.txt").exists()
            && this
                .services
                .tasks
                .snapshot()
                .iter()
                .all(|task| task.state.is_terminal())
    })
    .await?;
    completed.push("ai-confirmation-shared-task-recorded-history-and-undo");
    key(handle, "cmd-shift-n", cx)?;
    wait(handle, entity, cx, "new window", |_| true).await?;
    ensure!(
        cx.update(|cx| cx.windows().len()) == 2,
        "new window shortcut did not create a second window"
    );
    completed.push("new-window-keyboard-action");
    Ok(())
}
