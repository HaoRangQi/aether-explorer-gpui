//! 只把声明式动作映射到宿主的现有入口。执行时由宿主按当下的选区和权限再次判断。
use super::*;
use crate::{
    state::ViewMode,
    views::file_actions::{FileShortcuts, Shortcut},
};
use aether_core::skin_plugins::ui::{Action, ButtonStyle};

fn file_shortcut(action: Action, files: &FileShortcuts) -> Option<&Shortcut> {
    use Action::*;
    match action {
        Refresh => Some(&files.refresh),
        NewFolder => Some(&files.new_folder),
        Rename => Some(&files.rename),
        Info => Some(&files.info),
        SelectAll => Some(&files.select_all),
        DeselectAll => Some(&files.deselect_all),
        HiddenFiles => Some(&files.hidden),
        AddToTray => Some(&files.add_to_tray),
        _ => None,
    }
}

impl Explorer {
    pub(super) fn tree_button(
        &self,
        action: Action,
        style: ButtonStyle,
        square: bool,
        files: &FileShortcuts,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use Action::*;
        let tab = self.tab();
        let history = &tab.browser().navigation;
        let selected = match action {
            TabLayout => Some(self.vertical_tabs()),
            Sidebar => Some(self.sidebar_visible),
            Preview => Some(self.show_preview),
            DualPane => Some(tab.visible_browsers().len() > 1),
            List => Some(tab.mode() == ViewMode::List),
            Grid => Some(tab.mode() == ViewMode::Grid),
            Columns => Some(tab.mode() == ViewMode::Columns),
            HiddenFiles => Some(self.settings.bool("showHiddenFiles")),
            _ => None,
        };
        let file = file_shortcut(action, files);
        let (symbol, label, enabled) = match action {
            TabLayout => (
                if self.vertical_tabs() {
                    "view_agenda"
                } else {
                    "view_sidebar"
                },
                self.t("切换垂直标签", "Toggle vertical tabs"),
                true,
            ),
            Back => (
                "arrow_back",
                self.t("后退", "Back"),
                history.target(-1).is_some(),
            ),
            Forward => (
                "arrow_forward",
                self.t("前进", "Forward"),
                history.target(1).is_some(),
            ),
            NewTab => ("add_to_queue", self.t("新建标签", "New tab"), true),
            QuickJump => ("search", self.t("快速前往…", "Quick jump…"), true),
            Sidebar => (
                if self.sidebar_visible {
                    "left_panel_close"
                } else {
                    "left_panel_open"
                },
                self.t("侧边栏", "Sidebar"),
                true,
            ),
            Preview => ("right_panel_open", self.t("预览", "Preview"), true),
            DualPane => ("vertical_split", self.t("窗格布局", "Pane layout"), true),
            List => ("view_list", self.t("列表", "List"), true),
            Grid => ("grid_view", self.t("网格", "Grid"), true),
            Columns => ("view_column", self.t("分栏", "Columns"), true),
            Settings => ("tune", self.t("设置", "Settings"), true),
            _ => {
                let (_, label, symbol, enabled) = file.expect("file shortcut");
                (*symbol, label.clone(), *enabled)
            }
        };
        let id = format!("tree-{action:?}");
        let button: MaterialButton = match style {
            ButtonStyle::Icon if action == DualPane => MaterialButton::new(id.clone())
                .accessibility_label(label.clone())
                .min_w_0()
                .w(Self::toolbar_icon_width())
                .p_0()
                .variant(if selected == Some(true) {
                    ButtonVariant::Tonal
                } else {
                    ButtonVariant::Text
                })
                .child(self.layout_glyph()),
            ButtonStyle::Icon | ButtonStyle::Accent => {
                IconButton::new(id.clone(), icon(symbol), label.clone())
                    .variant(if style == ButtonStyle::Accent {
                        IconButtonVariant::Filled
                    } else if selected == Some(true) {
                        IconButtonVariant::Tonal
                    } else {
                        IconButtonVariant::Standard
                    })
                    .into()
            }
            _ => MaterialButton::new(id.clone())
                .variant(match style {
                    ButtonStyle::Filled => ButtonVariant::Filled,
                    ButtonStyle::Outlined => ButtonVariant::Outlined,
                    ButtonStyle::Tonal => ButtonVariant::Tonal,
                    _ => ButtonVariant::Text,
                })
                .icon(icon(symbol))
                .child(label.clone()),
        };
        let button = button
            .button_size(ButtonSize::ExtraSmall)
            .shape(if square {
                ButtonShape::Square
            } else {
                ButtonShape::Round
            })
            .toggle(selected.is_some())
            .selected(selected.unwrap_or(false))
            .disabled(!enabled || self.dialog.is_some())
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.dispatch_skin_action(action, event.is_keyboard(), window, cx);
            }));
        MaterialTooltip::plain(format!("{id}-tip"), label)
            .placement(gpui_kit::base::Placement::Bottom)
            .show_delay(std::time::Duration::from_millis(200))
            .trigger(match action {
                Settings => probe("settings", probe("tree-settings", probe(id, button))),
                Sidebar => probe("toggle-sidebar", probe(id, button)),
                TabLayout => probe("toggle-vertical-tabs", probe(id, button)),
                _ => probe(id, button),
            })
            .into_any_element()
    }

    pub(super) fn dispatch_skin_action(
        &mut self,
        action: Action,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use Action::*;
        if self.dialog.is_some() {
            return;
        }
        if action == Settings {
            self.page = Page::Settings;
            self.workspace_focus.focus(window, cx);
            cx.notify();
            return;
        }
        match action {
            TabLayout | Sidebar => {
                if action == TabLayout {
                    self.toggle_vertical_tabs(cx);
                } else {
                    self.sidebar_visible = !self.sidebar_visible;
                    cx.notify();
                }
                // 点击可能令按钮所在的布局消失。键盘激活仍保留按钮焦点。
                if !keyboard
                    && self.page == Page::Files
                    && !self.plugin_workbench.showing_directory_table()
                {
                    self.focus.focus(window, cx);
                }
                return;
            }
            NewTab => {
                self.new_default_tab(window, cx);
                return;
            }
            _ => {}
        }
        if self.page != Page::Files || self.plugin_workbench.showing_directory_table() {
            return;
        }
        self.more_menu = false;
        if let Some(shortcut) = file_shortcut(action, &self.file_shortcuts()) {
            if shortcut.3 {
                self.run_file_action(shortcut.0, window, cx);
            }
            return;
        }
        match action {
            Back => self.navigate_history(-1, window, cx),
            Forward => self.navigate_history(1, window, cx),
            NewTab => self.new_default_tab(window, cx),
            QuickJump => return self.show_quick_jump(window, cx),
            Preview => self.set_preview_visible(!self.show_preview, window, cx),
            DualPane => self.toggle_dual(cx),
            List => self.set_view(ViewMode::List, cx),
            Grid => self.set_view(ViewMode::Grid, cx),
            Columns => self.set_view(ViewMode::Columns, cx),
            _ => return,
        }
        if !keyboard {
            self.focus.focus(window, cx);
        }
    }
}
