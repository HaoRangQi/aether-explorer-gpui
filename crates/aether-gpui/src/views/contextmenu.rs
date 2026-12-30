//! The Material and native menu project the same action catalogue and groups.
mod open_with;
mod plugin_commands;
mod toolbar_overflow;
use crate::{
    app::Explorer,
    views::{
        chrome::sidebar::TAG_COLORS,
        file_actions::{FileAction, FileActionTarget},
        icon,
    },
};
use aether_core::settings::toolbar::ToolbarLayout;
use aether_platform::menu::MenuEntry;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileMenuOrigin {
    Context,
    Operations,
}

impl FileAction {
    fn shortcut(self, settings: &aether_core::Settings, os: OperatingSystem) -> Option<String> {
        let id = match self {
            Self::Open => "open",
            Self::Rename => "rename",
            Self::Copy => "copy",
            Self::Cut => "cut",
            Self::Paste => "paste",
            Self::Duplicate => "duplicate",
            Self::Info => "info",
            Self::QuickLook => "quickLook",
            Self::CopyPaths => "copyPaths",
            Self::Trash => "trash",
            Self::AI => "ai",
            Self::Refresh => "refresh",
            Self::SelectAll => "selectAll",
            Self::DeselectAll => "deselectAll",
            Self::InvertSelection => "invertSelection",
            Self::Hidden => "hidden",
            _ => return None,
        };
        let command = aether_core::settings::shortcuts::SHORTCUTS
            .iter()
            .find(|command| command.id == id)?;
        super::shortcuts::labels(command, settings, os).next()
    }
}
fn menu_groups(context: bool, target: FileActionTarget) -> Vec<&'static [FileAction]> {
    use FileAction::*;
    if target == FileActionTarget::Browse {
        return vec![&[Open, OpenInTab]];
    }
    let mut groups: Vec<&'static [FileAction]> = if context && target == FileActionTarget::Directory
    {
        vec![
            &[NewFolder, NewFile, Paste, PasteTextFile],
            &[OpenInTab, OpenInWindow, Terminal],
            &[Refresh, Hidden],
        ]
    } else {
        vec![
            &[Open, OpenWith, Rename, OpenInTab, OpenInWindow],
            &[Copy, Cut, CopyTo, MoveTo, Duplicate, AddToTray],
            &[
                Extract, Compress, Terminal, Info, CopyNames, CopyPaths, Favorite,
            ],
            &[Tag],
            &[QuickLook, Reveal, Share],
            &[Trash, PermanentDelete],
        ]
    };
    if !context {
        groups.insert(2, &[NewFolder, NewFile, Paste, PasteTextFile]);
        groups.push(&[Hash, Hidden, Refresh]);
    }
    groups.push(&[SelectAll, DeselectAll, InvertSelection]);
    groups
}

fn separator() -> MenuEntry {
    MenuEntry {
        id: 0,
        title: String::new(),
        enabled: false,
        icon_path: None,
        color_swatch: None,
        children: Vec::new(),
    }
}

pub(super) fn themed_menu(id: &'static str) -> MaterialMenu {
    let colors = crate::theme::menu_colors();
    MaterialMenu::new(id)
        .style(MenuStyle::Standard)
        .surface_color(colors.surface)
        .selected_colors(colors.selected, colors.on_selected)
        .density(MenuDensity::Desktop)
}

impl Explorer {
    pub fn build_operation_menu(&self, cx: &mut Context<Self>) -> MaterialMenu {
        self.build_file_menu(None, cx)
    }

    pub fn build_context_menu(&self, window: &mut Window, cx: &mut Context<Self>) -> MaterialMenu {
        self.build_file_menu(Some(window), cx)
    }

    fn build_file_menu(
        &self,
        mut context_window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) -> MaterialMenu {
        use FileAction::*;
        let context = context_window.is_some();
        let selected = !self.tab().pane().selection_info().indices.is_empty();
        let target = if context {
            self.pointer.context_target
        } else {
            FileActionTarget::Selection
        };
        let groups = menu_groups(context, target);
        let actions = self.file_actions_for(target);
        let mut menu = themed_menu("file-actions").width(256.).max_height(640.);
        let overflow = if context {
            Vec::new()
        } else if self.fixed_tabs() {
            use aether_core::settings::toolbar::ToolbarItem;
            ToolbarLayout::from_settings(&self.settings)
                .ordered()
                .into_iter()
                .filter(|item| {
                    !matches!(item, ToolbarItem::More | ToolbarItem::Preview)
                        && !(self.shell() == aether_core::skin_plugins::Shell::Sidebar
                            && matches!(item, ToolbarItem::FileTrays))
                })
                .collect()
        } else {
            ToolbarLayout::from_settings(&self.settings).overflow()
        };
        if !overflow.is_empty() {
            menu = menu
                .width(300.)
                .group(self.toolbar_overflow_group(&overflow, cx));
        }
        for group in groups {
            let mut section = MenuGroup::new();
            for action in group {
                if toolbar_overflow::contains_file_action(&overflow, *action) {
                    continue;
                }
                let Some((action, label, symbol, enabled)) = actions
                    .iter()
                    .find(|(candidate, _, _, _)| candidate == action)
                else {
                    continue;
                };
                // An irrelevant Extract entry should not displace the ordinary file actions.
                if context && *action == Extract && !enabled {
                    continue;
                }
                let action = *action;
                let mut item = MaterialMenuItem::new(if action == OpenWith {
                    self.t("打开方式", "Open with")
                } else {
                    label.clone()
                })
                .leading(crate::ui_test::probe(
                    ("file-menu-action", action as usize),
                    icon(symbol),
                ))
                .disabled(!enabled)
                .destructive(matches!(action, Trash | PermanentDelete))
                .selected(action == Hidden && self.settings.bool("showHiddenFiles"))
                .submenu(action == OpenWith)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if action == OpenWith {
                        this.open_with_submenu(
                            if context {
                                FileMenuOrigin::Context
                            } else {
                                FileMenuOrigin::Operations
                            },
                            cx,
                        );
                    } else {
                        this.run_file_action_for(action, target, window, cx);
                    }
                }));
                if let Some(shortcut) = action.shortcut(&self.settings, cx.platform_info().os) {
                    item = item.trailing_text(shortcut);
                }
                section = section.item(item);
            }
            if group.last() == Some(&Favorite) && selected {
                section = section.custom_row(self.render_context_tags(cx), 68.);
            }
            menu = menu.group(section);
            if group.first() == Some(&Open)
                && let Some(window) = context_window.take()
            {
                let pane = self.tab().pane();
                let commands = self.plugin_workbench.popup_commands(
                    pane,
                    target,
                    self.pointer.context_press,
                    window,
                    cx,
                );
                if let Some(first) = commands.first() {
                    let enabled = first.is_current(pane, &self.plugin_workbench);
                    menu = menu
                        .width(300.)
                        .group(plugin_commands::material(commands, enabled, cx));
                }
            }
        }
        if target == FileActionTarget::Browse {
            return menu;
        }
        if !context {
            let enabled = self.local_directory().is_some() && self.dialog.is_none();
            let mut imports = MenuGroup::new();
            for (folder, zh, en, symbol) in [
                (false, "导入文件…", "Import files…", "note_add"),
                (true, "导入文件夹…", "Import folder…", "create_new_folder"),
            ] {
                imports = imports.item(
                    MaterialMenuItem::new(self.t(zh, en))
                        .leading(icon(symbol))
                        .disabled(!enabled)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.more_menu = false;
                            this.open_with_menu = None;
                            this.import_into_current(folder, window, cx);
                        })),
                );
            }
            menu = menu.group(imports);
        }
        let extensions = self
            .extension_actions()
            .into_iter()
            .filter(|a| a.enabled && !a.pending_review)
            .collect::<Vec<_>>();
        if !extensions.is_empty() {
            let mut section = MenuGroup::new();
            for action in extensions {
                section = section.item(
                    MaterialMenuItem::new(action.label.clone())
                        .leading(icon("extension"))
                        .disabled(!self.extension_menu_enabled(&action))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.invoke_extension(action.clone(), window, cx)
                        })),
                );
            }
            menu = menu.group(section);
        }
        let mut assistant = MenuGroup::new();
        for action in [AI, History] {
            if toolbar_overflow::contains_file_action(&overflow, action) {
                continue;
            }
            let (_, label, symbol, enabled) = actions
                .iter()
                .find(|(candidate, _, _, _)| *candidate == action)
                .unwrap();
            let mut item = MaterialMenuItem::new(label.clone())
                .leading(icon(symbol))
                .disabled(!enabled)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.run_file_action_for(action, target, window, cx)
                }));
            if let Some(shortcut) = action.shortcut(&self.settings, cx.platform_info().os) {
                item = item.trailing_text(shortcut);
            }
            assistant = assistant.item(item);
        }
        menu.group(assistant)
    }
    pub fn native_context_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.pointer.context_target;
        let actions = self.file_actions_for(target);
        if target == FileActionTarget::Selection && self.file_action_enabled(FileAction::OpenWith) {
            self.open_with_submenu(FileMenuOrigin::Context, cx);
            self.open_with_menu = None;
        }
        let applications = open_with::entries(
            &self.open_with_applications,
            crate::i18n::current_language() == crate::i18n::Language::Chinese,
        );
        let extensions = self
            .extension_actions()
            .into_iter()
            .filter(|a| a.enabled && !a.pending_review)
            .collect::<Vec<_>>();
        let commands = self
            .plugin_workbench
            .menu_commands(self.tab().pane(), target);
        let mut entries = Vec::new();
        for group in menu_groups(true, target) {
            if !entries.is_empty() {
                entries.push(separator());
            }
            for action in group {
                let Some((_, title, _, enabled)) = actions
                    .iter()
                    .find(|(candidate, _, _, _)| candidate == action)
                else {
                    continue;
                };
                if *action == FileAction::Extract && !enabled {
                    continue;
                }
                entries.push(MenuEntry {
                    id: *action as i64,
                    title: if *action == FileAction::OpenWith {
                        self.t("打开方式", "Open with")
                    } else {
                        title.clone()
                    },
                    enabled: *enabled,
                    icon_path: None,
                    color_swatch: None,
                    children: if *action == FileAction::Tag {
                        self.native_color_tags()
                    } else if *action == FileAction::OpenWith {
                        applications.clone()
                    } else {
                        Vec::new()
                    },
                });
            }
            if group.first() == Some(&FileAction::Open) && !commands.is_empty() {
                entries.push(separator());
                entries.push(plugin_commands::native(&commands));
            }
        }
        if !extensions.is_empty() && target != FileActionTarget::Browse {
            entries.push(separator());
            entries.extend(extensions.iter().enumerate().map(|(i, action)| MenuEntry {
                id: 1000 + i as i64,
                title: action.label.clone(),
                enabled: self.extension_menu_enabled(action),
                icon_path: None,
                color_swatch: None,
                children: Vec::new(),
            }));
        }
        if target != FileActionTarget::Browse {
            entries.push(separator());
            for action in [FileAction::AI, FileAction::History] {
                let (_, title, _, enabled) = actions
                    .iter()
                    .find(|(candidate, _, _, _)| *candidate == action)
                    .unwrap();
                entries.push(MenuEntry {
                    id: action as i64,
                    title: title.clone(),
                    enabled: *enabled,
                    icon_path: None,
                    color_swatch: None,
                    children: Vec::new(),
                });
            }
        }
        let selection = match crate::views::native_handle::view(window) {
            Some(handle) => unsafe { aether_platform::menu::popup_for_view(handle, &entries) },
            _ => {
                self.error = Some("Native menu is unavailable".into());
                cx.notify();
                return;
            }
        };
        self.native_dialog_in(selection, window, cx, move |this, result, window, cx| {
            match result {
                Ok(Some(id)) => {
                    if let Some(index) = plugin_commands::command_index(id) {
                        if let Some(command) = commands.get(index) {
                            this.run_file_command(command, window, cx);
                        }
                    } else if id >= 3000 {
                        this.activate_open_with_entry(id, window, cx);
                    } else if let Some((action, _, _, true)) = actions
                        .into_iter()
                        .find(|(action, _, _, _)| *action as i64 == id)
                    {
                        this.run_file_action_for(action, target, window, cx);
                    } else if let Some(tag) = id
                        .checked_sub(2000)
                        .and_then(|index| TAG_COLORS.get(index as usize))
                    {
                        if this.file_action_enabled(FileAction::Tag) && !this.tags_updating() {
                            this.toggle_selected_tag(tag.id, cx);
                        }
                    } else if let Some(action) = id
                        .checked_sub(1000)
                        .and_then(|i| extensions.get(i as usize))
                        && this.extension_menu_enabled(action)
                    {
                        this.invoke_extension(action.clone(), window, cx);
                    }
                }
                Ok(None) => {}
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            }
            cx.notify();
        });
    }
    fn render_context_tags(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .px(px(12.))
            .py(px(6.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(11.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(icon("label").size(px(14.)))
                    .child(self.t("颜色标签", "Color tags")),
            )
            .child(div().flex().items_center().justify_between().children(
                TAG_COLORS.iter().enumerate().map(|(index, tag)| {
                    let checked = self.selected_tag_checked(tag.id);
                    let id = tag.id;
                    let label = self.t(tag.zh, tag.en);
                    let accessible = if checked {
                        format!(
                            "{} · {}",
                            label,
                            self.t("已选中，点击移除", "Selected, activate to remove")
                        )
                    } else {
                        format!("{} · {}", label, self.t("点击添加", "Activate to add"))
                    };
                    MaterialButton::new(("context-color-tag", index))
                        .variant(ButtonVariant::Text)
                        .button_size(ButtonSize::ExtraSmall)
                        .toggle(true)
                        .selected(checked)
                        .toggle_on_click(false)
                        .accessibility_label(accessible)
                        .disabled(self.tags_updating())
                        .w(px(30.))
                        .min_w(px(30.))
                        .h(px(32.))
                        .p_0()
                        .child(
                            div()
                                .size(px(22.))
                                .rounded_full()
                                .bg(rgb(tag.rgb))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(checked, |dot| {
                                    dot.child(icon("check").size(px(14.)).color(rgb(
                                        if matches!(id, "tag-yellow" | "tag-orange" | "tag-green") {
                                            0x141414
                                        } else {
                                            0xffffff
                                        },
                                    )))
                                }),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.file_action_enabled(FileAction::Tag) && !this.tags_updating() {
                                this.toggle_selected_tag(id, cx);
                            }
                        }))
                }),
            ))
            .into_any_element()
    }

    fn native_color_tags(&self) -> Vec<MenuEntry> {
        let mut tags = TAG_COLORS
            .iter()
            .enumerate()
            .map(|(index, tag)| MenuEntry {
                id: 2000 + index as i64,
                title: format!(
                    "{}{}",
                    self.t(tag.zh, tag.en),
                    if self.selected_tag_checked(tag.id) {
                        " ✓"
                    } else {
                        ""
                    }
                ),
                enabled: self.file_action_enabled(FileAction::Tag) && !self.tags_updating(),
                icon_path: None,
                color_swatch: Some(tag.rgb),
                children: Vec::new(),
            })
            .collect::<Vec<_>>();
        tags.push(separator());
        tags.push(MenuEntry {
            id: FileAction::Tag as i64,
            title: self.t("管理标签…", "Manage tags…"),
            enabled: self.file_action_enabled(FileAction::Tag),
            icon_path: None,
            color_swatch: None,
            children: Vec::new(),
        });
        tags
    }

    fn extension_menu_enabled(&self, action: &aether_platform::terminal::ExtensionAction) -> bool {
        if !action.enabled || action.pending_review || self.dialog.is_some() {
            return false;
        }
        match action.action_type.as_str() {
            "ai-history" => true,
            "ai-assistant" => self.file_action_enabled(FileAction::AI),
            "calculate-hash" => self.file_action_enabled(FileAction::Hash),
            _ => self.local_directory().is_some(),
        }
    }
}

#[cfg(test)]
mod grouping_tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn menu_shows_the_same_primary_binding_as_the_shortcut_guide() {
        let settings = aether_core::Settings::default();
        for (action, id) in [
            (FileAction::Hidden, "hidden"),
            (FileAction::InvertSelection, "invertSelection"),
        ] {
            let command = aether_core::settings::shortcuts::SHORTCUTS
                .iter()
                .find(|c| c.id == id)
                .unwrap();
            let os = OperatingSystem::Mac;
            let expected = Keystroke::parse_with_os(&command.keys(&settings)[0], os)
                .unwrap()
                .display(os)
                .to_string();
            assert_eq!(action.shortcut(&settings, os), Some(expected));
        }
    }

    #[::core::prelude::v1::test]
    fn menu_uses_overrides_and_never_advertises_unassigned_actions() {
        use FileAction::*;
        let mut settings = aether_core::Settings::default();
        let os = OperatingSystem::Mac;
        for action in [
            Open,
            Rename,
            Copy,
            Cut,
            Paste,
            Duplicate,
            Info,
            QuickLook,
            CopyPaths,
            Trash,
            AI,
            Refresh,
            SelectAll,
            DeselectAll,
            InvertSelection,
            Hidden,
        ] {
            assert!(action.shortcut(&settings, os).is_some(), "{action:?}");
        }
        settings
            .set(
                "shortcutOverrides",
                serde_json::json!({"copy": ["cmd-alt-y", "cmd-c"], "trash": []}),
            )
            .unwrap();
        assert_eq!(Copy.shortcut(&settings, os).as_deref(), Some("⌥⌘Y"));
        assert!(Trash.shortcut(&settings, os).is_none());
        assert!(PermanentDelete.shortcut(&settings, os).is_none());
    }

    #[::core::prelude::v1::test]
    fn copy_paths_follows_copy_names_once_in_both_menus() {
        for context in [true, false] {
            let groups = menu_groups(context, FileActionTarget::Selection);
            let group = groups
                .iter()
                .find(|group| group.contains(&FileAction::CopyNames))
                .unwrap();
            let names = group
                .iter()
                .position(|action| *action == FileAction::CopyNames)
                .unwrap();
            assert_eq!(group.get(names + 1), Some(&FileAction::CopyPaths));
            assert_eq!(
                groups
                    .iter()
                    .flat_map(|group| group.iter())
                    .filter(|action| **action == FileAction::CopyPaths)
                    .count(),
                1
            );
        }
    }

    #[::core::prelude::v1::test]
    fn list_tree_browse_menu_only_offers_navigation() {
        let actions = menu_groups(true, FileActionTarget::Browse)
            .into_iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(actions, [FileAction::Open, FileAction::OpenInTab]);
    }

    #[::core::prelude::v1::test]
    fn background_menu_uses_directory_actions_and_keeps_selection_commands() {
        let groups = menu_groups(true, FileActionTarget::Directory);
        let actions = groups.into_iter().flatten().copied().collect::<Vec<_>>();
        for action in [
            FileAction::NewFolder,
            FileAction::NewFile,
            FileAction::Paste,
            FileAction::PasteTextFile,
            FileAction::DeselectAll,
            FileAction::OpenInTab,
            FileAction::Terminal,
            FileAction::Refresh,
        ] {
            assert!(actions.contains(&action), "background menu lost {action:?}");
        }
        for action in [
            FileAction::Open,
            FileAction::OpenWith,
            FileAction::Rename,
            FileAction::Copy,
            FileAction::Cut,
            FileAction::Trash,
        ] {
            assert!(
                !actions.contains(&action),
                "background menu contains {action:?}"
            );
        }
    }
}
