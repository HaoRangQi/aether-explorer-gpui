//! 只把声明式动作映射到宿主的现有入口。执行时由宿主按当下的选区和权限再次判断。
use super::*;
use crate::{state::ViewMode, views::file_actions::FileShortcuts};
use aether_core::skin_plugins::ui::{Action, ButtonStyle};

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
            Sidebar => Some(self.sidebar_visible),
            Preview => Some(self.show_preview),
            DualPane => Some(tab.is_dual()),
            List => Some(tab.mode() == ViewMode::List),
            Grid => Some(tab.mode() == ViewMode::Grid),
            Columns => Some(tab.mode() == ViewMode::Columns),
            HiddenFiles => Some(self.settings.bool("showHiddenFiles")),
            _ => None,
        };
        let file = match action {
            Refresh => Some(&files.refresh),
            NewFolder => Some(&files.new_folder),
            Rename => Some(&files.rename),
            Info => Some(&files.info),
            SelectAll => Some(&files.select_all),
            DeselectAll => Some(&files.deselect_all),
            HiddenFiles => Some(&files.hidden),
            AddToTray => Some(&files.add_to_tray),
            _ => None,
        };
        let (symbol, label, enabled) = match action {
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
            DualPane => ("vertical_split", self.t("双栏", "Dual pane"), true),
            List => ("view_list", self.t("列表", "List"), true),
            Grid => ("grid_view", self.t("网格", "Grid"), true),
            Columns => ("view_column", self.t("分栏", "Columns"), true),
            _ => {
                let (_, label, symbol, enabled) = file.expect("file shortcut");
                (*symbol, label.clone(), *enabled)
            }
        };
        let id = format!("tree-{action:?}");
        let button: MaterialButton = match style {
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
        let file = file.map(|f| f.0);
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
                if this.dialog.is_some()
                    || this.page != Page::Files
                    || this.plugin_workbench.showing_directory_table()
                {
                    return;
                }
                this.more_menu = false;
                if let Some(command) = file {
                    this.run_file_action(command, window, cx);
                    return;
                }
                match action {
                    Back => this.navigate_history(-1, window, cx),
                    Forward => this.navigate_history(1, window, cx),
                    NewTab => this.new_default_tab(window, cx),
                    QuickJump => return this.show_quick_jump(window, cx),
                    Sidebar => {
                        this.sidebar_visible = !this.sidebar_visible;
                        cx.notify();
                    }
                    Preview => this.set_preview_visible(!this.show_preview, window, cx),
                    DualPane => this.toggle_dual(cx),
                    List => this.set_view(ViewMode::List, cx),
                    Grid => this.set_view(ViewMode::Grid, cx),
                    Columns => this.set_view(ViewMode::Columns, cx),
                    _ => unreachable!("handled file shortcut"),
                }
                if !event.is_keyboard() {
                    this.focus.focus(window, cx);
                }
            }));
        MaterialTooltip::plain(format!("{id}-tip"), label)
            .placement(gpui_kit::base::Placement::Bottom)
            .show_delay(std::time::Duration::from_millis(200))
            .trigger(probe(id, button))
            .into_any_element()
    }
}
