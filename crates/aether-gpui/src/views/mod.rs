pub(crate) mod ai_settings;
pub mod appearance;
pub(crate) mod archive;
pub mod chrome;
pub mod contextmenu;
pub mod dialogs;
mod dual_pane;
pub mod expressive;
pub mod extensions;
pub mod file_actions;
mod file_plan;
pub(crate) mod file_tasks;
pub(crate) mod file_trays;
pub mod files;
pub(crate) mod glass;
pub(crate) mod home;
pub mod interaction;
mod motion;
pub mod native;
pub(crate) mod native_handle;
pub mod network;
pub mod operations;
pub(crate) mod permanent_delete;
pub(crate) mod plugins;
pub mod preview;
pub mod providers;
pub(crate) mod quick_jump;
mod scrollbars;
pub mod settings;
mod share;
mod shortcut_rules;
pub mod shortcuts;
pub(crate) mod tabs;
pub(crate) mod tasks;
pub(crate) mod terminals;
pub(crate) mod transfer_target;

use crate::{
    app::*,
    state::{Page, ViewMode},
    views::{
        file_actions::FileAction,
        shortcuts::{CopySelectedPaths, DuplicateFiles},
    },
};
use aether_core::Location;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::{
    icons::{Icon, Symbol},
    prelude::*,
};
pub fn icon(name: &str) -> Icon {
    Icon::from(Symbol::named(name).unwrap_or_else(|| Symbol::named("description").unwrap()))
}
impl Render for Explorer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(feature = "ui-profiler", target_os = "macos"))]
        let _phase = crate::ui_test::phase_timing::Phase::begin("render");
        if self.first_render {
            self.first_render = false;
            crate::app::startup_trace("first frame rendered");
        }
        self.update_window_effects(window, cx);
        self.prepare_glass(window, cx);
        if self.page != Page::Settings {
            self.settings_search.quick_access = None;
            self.settings_search.visited_section = None;
        }
        if self.page != Page::Files || self.dialog.is_some() {
            self.dismiss_terminal_switcher(cx);
        }
        if (self.page != Page::Files || self.plugin_workbench.showing_directory_table())
            && self.task_panel_open
        {
            self.task_panel_open = false;
            self.task_panel_generation = self.task_panel_generation.wrapping_add(1);
        }
        if !self.show_preview || self.page != Page::Files {
            self.preview_sizes.clear();
        }
        window.set_rem_size(crate::theme::text_size(14.));
        let content = match self.page {
            Page::Home => self.render_home(window, cx),
            Page::Files => self.render_files(window, cx),
            Page::Settings => self.render_settings(window, cx),
            Page::History => self.render_history(window, cx),
            Page::Storage | Page::ExternalVolumes => self.render_storage(window, cx),
        };
        let root = div()
            .id("aether-workspace")
            .key_context("Explorer")
            .on_action(
                cx.listener(|this, _: &shortcuts::ShowPluginWorkbench, _, cx| {
                    if this.dialog.is_none() {
                        if this.plugin_workbench.commands_open {
                            this.plugin_workbench.commands_open = false;
                        } else {
                            this.show_plugin_commands(cx);
                        }
                        this.page = Page::Files;
                        cx.notify();
                    }
                }),
            )
            .track_focus(&self.workspace_focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(self.workspace_fill())
            .text_color(color(ColorRole::ON_SURFACE))
            .font_family(crate::theme::font_family(&self.settings))
            .text_size(crate::theme::text_size(14.))
            .font_weight(crate::theme::font_weight(FontWeight::NORMAL))
            .on_action(cx.listener(|this, _: &NewDefault, window, cx| this.new_default(window, cx)))
            .on_action(cx.listener(|this, _: &NewTab, window, cx| {
                window.activate_window();
                cx.activate(true);
                this.new_default_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NewWindow, _, cx| {
                if let Err(e) = crate::app::open_window(
                    this.services.clone(),
                    this.paths.clone(),
                    this.tab().pane().location.clone(),
                    cx,
                ) {
                    this.error = Some(crate::i18n::display_error(e));
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &MoveTabToNewWindow, window, cx| {
                if this.can_transfer_tabs() && this.tabs.len() > 1 {
                    this.move_tab_to_new_window(this.tab().id, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ShowTabWindowMenu, window, cx| {
                this.tab_menu(this.tab().id, window, cx)
            }))
            .on_action(cx.listener(|this, _: &NextTab, window, cx| this.cycle_tab(1, window, cx)))
            .on_action(
                cx.listener(|this, _: &PreviousTab, window, cx| this.cycle_tab(-1, window, cx)),
            )
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.request_quit(cx)))
            .on_action(cx.listener(|this, _: &Rename, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Rename, window, cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &CloseTab, window, cx| this.request_close_tab(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ReopenClosedTab, window, cx| {
                this.reopen_closed_tab(None, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Refresh, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.load_active(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Back, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.navigate_history(-1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Forward, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.navigate_history(1, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Parent, window, cx| {
                if !this.navigation_shortcuts_allowed(window, cx) {
                    return;
                }
                let parent = match &this.tab().pane().location {
                    Location::Snapshot(folder) => folder.parent().map(Location::Snapshot),
                    _ => this
                        .local_directory()
                        .and_then(|p| p.parent().map(|p| Location::Local(p.to_owned()))),
                };
                if let Some(parent) = parent {
                    this.navigate(parent, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FocusPath, window, cx| {
                if this.dialog.is_some() {
                    return;
                }
                if this.plugin_workbench.showing_directory_table() {
                    this.dismiss_plugin_results();
                }
                this.tab_mut().home = false;
                this.page = Page::Files;
                this.begin_path_edit(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                if this.dialog.is_some() {
                    return;
                }
                if this.page == Page::Settings {
                    this.form["settings-search"]
                        .focus_handle(cx)
                        .focus(window, cx);
                    return;
                }
                if this.page == Page::Files && this.plugin_workbench.showing_table() {
                    this.form["plugin-filter"]
                        .focus_handle(cx)
                        .focus(window, cx);
                    return;
                }
                this.typeahead.clear();
                this.tab_mut().home = false;
                this.page = Page::Files;
                this.search_input.focus_handle(cx).focus(window, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectAll, window, cx| {
                if !this.file_shortcuts_allowed(window) {
                    cx.propagate();
                    return;
                }
                this.run_file_action(FileAction::SelectAll, window, cx);
            }))
            .on_action(cx.listener(|this, _: &DeselectAll, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::DeselectAll, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &InvertSelection, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::InvertSelection, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &CopyFiles, window, cx| {
                if this.plugin_workbench.showing_table() && this.focus.is_focused(window) {
                    this.copy_plugin_rows(false, cx);
                    return;
                }
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Copy, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &CutFiles, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Cut, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &PasteFiles, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Paste, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &UndoFileOperation, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.undo_latest_file_operation(cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &DuplicateFiles, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Duplicate, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopySelectedPaths, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::CopyPaths, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TrashFiles, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::Trash, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSelection, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    if this.tab().pane().browsed().is_some() {
                        this.run_file_action_for(
                            FileAction::Open,
                            file_actions::FileActionTarget::Browse,
                            window,
                            cx,
                        );
                    } else {
                        this.run_file_action(FileAction::Open, window, cx);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &QuickLook, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::QuickLook, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ShowInfo, window, cx| {
                if !this.file_shortcuts_allowed(window) {
                    return;
                }
                this.set_preview_visible(!this.show_preview, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ListMode, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.set_view(ViewMode::List, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &GridMode, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.set_view(ViewMode::Grid, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ColumnMode, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.set_view(ViewMode::Columns, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &DualMode, window, cx| {
                if this.navigation_shortcuts_allowed(window, cx) {
                    this.toggle_dual(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleHidden, window, cx| {
                if !this.navigation_shortcuts_allowed(window, cx) {
                    return;
                }
                this.set_setting(
                    "showHiddenFiles",
                    (!this.settings.bool("showHiddenFiles")).into(),
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &ShowSettings, window, cx| {
                if this.dialog.is_some() {
                    return;
                }
                this.page = Page::Settings;
                window.activate_window();
                cx.activate(true);
                this.workspace_focus.focus(window, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ShowAI, window, cx| {
                if this.file_shortcuts_allowed(window) {
                    this.run_file_action(FileAction::AI, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ShowHelp, window, cx| {
                if this.dialog.is_some() {
                    return;
                }
                this.show_shortcut_settings(window, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowQuickJump, window, cx| {
                window.activate_window();
                cx.activate(true);
                this.show_quick_jump(window, cx);
            }))
            .on_action(cx.listener(|this, _: &Escape, window, cx| {
                if this.dismiss_terminal_switcher(cx) {
                    return;
                }
                this.typeahead.clear();
                if cx.global::<crate::views::native::Windows>().1.is_some() {
                    cx.defer(crate::views::tabs::cancel_drag);
                    return;
                }
                if this.cancel_file_resize(cx) {
                    return;
                }
                if this.dialog.is_some() {
                    this.close_dialog(window, cx);
                } else if this.plugin_workbench.result_open || this.plugin_workbench.commands_open {
                    this.plugin_workbench.result_open = false;
                    this.plugin_workbench.commands_open = false;
                    this.focus.focus(window, cx);
                    cx.notify();
                } else if this.path_editing {
                    this.path_editing = false;
                    this.workspace_focus.focus(window, cx);
                    cx.notify();
                } else if this.file_shortcuts_allowed(window) {
                    this.tab_mut().pane_mut().tree.focus = None;
                    this.tab_mut().pane_mut().selection.clear();
                    cx.notify();
                }
            }))
            .when_some(
                self.assets
                    .wallpaper
                    .clone()
                    .filter(|_| self.glass_decision().requested == glass::GlassBackend::Solid),
                |d, path| {
                    d.child(
                        img(path)
                            .absolute()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .opacity(
                                crate::theme::transparency::wallpaper_opacity(&self.settings)
                                    as f32,
                            ),
                    )
                },
            )
            .when(
                self.wallpaper_glass_mode() || self.assets.glass.needs_cleanup_frame(),
                |d| d.child(self.glass_decoration(cx)),
            )
            .child(self.tab_input_layer(cx))
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape"
                    && cx.global::<crate::views::native::Windows>().1.is_some()
                {
                    cx.defer(crate::views::tabs::cancel_drag);
                    cx.stop_propagation();
                }
            }))
            .child(self.render_tabs(window, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .px_3()
                    .pb_3()
                    .gap_3()
                    .when(self.settings.bool("verticalTabs"), |d| {
                        d.child(self.render_vertical_tabs(cx))
                    })
                    .when(self.sidebar_visible && self.page != Page::Settings, |d| {
                        d.child(self.render_sidebar(cx))
                    })
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .rounded(px(28.))
                            .when(
                                self.wallpaper_glass_mode() && self.page == Page::Files,
                                |d| d.child(self.glass_panel_probe()),
                            )
                            .when(
                                !self.wallpaper_glass_mode() || self.page != Page::Files,
                                |d| d.bg(self.panel_background()),
                            )
                            .when(
                                self.page == Page::Files
                                    && !self.plugin_workbench.showing_directory_table(),
                                |d| d.child(self.render_toolbar(window, cx)),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_h_0()
                                    .child(content)
                                    .children(self.render_notice(window, cx)),
                            )
                            .children(self.render_crash_notice(cx))
                            .when_some(self.error.clone(), |d, error| {
                                d.child(self.render_error(error, cx))
                            })
                            .when(self.page == Page::Files, |d| {
                                d.child(self.render_status(cx))
                            }),
                    ),
            )
            .when(self.dialog.is_some(), |d| {
                d.child(self.render_dialog(window, cx))
            });
        #[cfg(all(feature = "ui-profiler", target_os = "macos"))]
        let root = crate::ui_test::phase_timing::probe(root);
        root
    }
}
