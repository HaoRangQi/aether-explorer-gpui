//! The Material and native menu project the same action catalogue and groups.
use crate::{
    app::Explorer,
    views::{chrome::sidebar::TAG_COLORS, file_actions::FileAction, icon},
};
use aether_platform_macos::menu::MenuEntry;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

impl FileAction {
    fn shortcut(self) -> Option<&'static str> {
        Some(match self {
            Self::Open => "↩",
            Self::Rename => "F2",
            Self::Copy => "⌘C",
            Self::Cut => "⌘X",
            Self::Paste => "⌘V",
            Self::Duplicate => "⌘D",
            Self::Info => "⌘I",
            Self::QuickLook => "Space",
            Self::CopyPaths => "⌘⇧C",
            Self::Trash => "⌘⌫",
            Self::AI => "⌘⇧R",
            Self::Refresh => "⌘R",
            _ => return None,
        })
    }
}
fn menu_groups(context: bool, selected: bool) -> Vec<&'static [FileAction]> {
    use FileAction::*;
    let mut groups: Vec<&'static [FileAction]> = if context && !selected {
        vec![
            &[NewFolder, NewFile, Paste],
            &[OpenInTab, OpenInWindow, Terminal],
            &[Refresh, Hidden],
        ]
    } else {
        vec![
            &[Open, OpenWith, Rename, OpenInTab, OpenInWindow],
            &[Copy, Cut, Duplicate],
            &[Extract, Compress, Terminal, Info, CopyNames, Favorite],
            &[Tag],
            &[QuickLook, Reveal, CopyPaths],
            &[Trash],
        ]
    };
    if !context {
        groups.insert(2, &[NewFolder, NewFile, Paste]);
        groups.push(&[Hash, Hidden, Refresh]);
    }
    groups
}

fn separator() -> MenuEntry {
    MenuEntry {
        id: 0,
        title: String::new(),
        enabled: false,
        children: Vec::new(),
    }
}

impl Explorer {
    pub fn build_operation_menu(&self, cx: &mut Context<Self>) -> MaterialMenu {
        self.build_file_menu(false, cx)
    }

    pub fn build_context_menu(&self, cx: &mut Context<Self>) -> MaterialMenu {
        self.build_file_menu(true, cx)
    }

    fn build_file_menu(&self, context: bool, cx: &mut Context<Self>) -> MaterialMenu {
        use FileAction::*;
        let selected = !self.selected().is_empty();
        let groups = menu_groups(context, selected);
        let actions = self.file_actions();
        let mut menu = MaterialMenu::new("file-actions")
            .width(256.)
            .density(MenuDensity::Dense)
            .max_height(640.);
        for group in groups {
            let mut section = MenuGroup::new();
            for action in group {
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
                let mark = icon(symbol);
                let mark = if action == Trash {
                    mark.color(color(ColorRole::ERROR))
                } else {
                    mark
                };
                let mut item = MaterialMenuItem::new(label.clone())
                    .leading(mark)
                    .disabled(!enabled)
                    .destructive(action == Trash)
                    .selected(action == Hidden && self.settings.bool("showHiddenFiles"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.run_file_action(action, window, cx)
                    }));
                if let Some(shortcut) = action.shortcut() {
                    item = item.trailing_text(shortcut);
                }
                section = section.item(item);
            }
            if group.last() == Some(&Favorite) && selected {
                section = section.custom_row(self.render_context_tags(cx), 68.);
            }
            menu = menu.group(section);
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
            let (_, label, symbol, enabled) = actions
                .iter()
                .find(|(candidate, _, _, _)| *candidate == action)
                .unwrap();
            let mut item =
                MaterialMenuItem::new(label.clone())
                    .leading(icon(symbol))
                    .disabled(!enabled)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.run_file_action(action, window, cx)
                    }));
            if let Some(shortcut) = action.shortcut() {
                item = item.trailing_text(shortcut);
            }
            assistant = assistant.item(item);
        }
        menu.group(assistant)
    }
    pub fn native_context_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let actions = self.file_actions();
        let extensions = self
            .extension_actions()
            .into_iter()
            .filter(|a| a.enabled && !a.pending_review)
            .collect::<Vec<_>>();
        let mut entries = Vec::new();
        for group in menu_groups(true, !self.selected().is_empty()) {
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
                    title: title.clone(),
                    enabled: *enabled,
                    children: if *action == FileAction::Tag {
                        self.native_color_tags()
                    } else {
                        Vec::new()
                    },
                });
            }
        }
        if !extensions.is_empty() {
            entries.push(separator());
            entries.extend(extensions.iter().enumerate().map(|(i, action)| MenuEntry {
                id: 1000 + i as i64,
                title: action.label.clone(),
                enabled: self.extension_menu_enabled(action),
                children: Vec::new(),
            }));
        }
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
                children: Vec::new(),
            });
        }
        let result = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
            Ok(RawWindowHandle::AppKit(handle)) => unsafe {
                aether_platform_macos::menu::popup_for_view(handle.ns_view.as_ptr(), &entries)
            },
            _ => {
                self.error = Some("Native menu is unavailable".into());
                cx.notify();
                return;
            }
        };
        match result {
            Ok(Some(id)) => {
                if let Some((action, _, _, true)) = actions
                    .into_iter()
                    .find(|(action, _, _, _)| *action as i64 == id)
                {
                    self.run_file_action(action, window, cx);
                } else if let Some(tag) = id
                    .checked_sub(2000)
                    .and_then(|index| TAG_COLORS.get(index as usize))
                {
                    if self.file_action_enabled(FileAction::Tag) && !self.tags_updating() {
                        self.toggle_selected_tag(tag.id, cx);
                    }
                } else if let Some(action) = id
                    .checked_sub(1000)
                    .and_then(|i| extensions.get(i as usize))
                    && self.extension_menu_enabled(action)
                {
                    self.invoke_extension(action.clone(), window, cx);
                }
            }
            Ok(None) => {}
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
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
                children: Vec::new(),
            })
            .collect::<Vec<_>>();
        tags.push(separator());
        tags.push(MenuEntry {
            id: FileAction::Tag as i64,
            title: self.t("管理标签…", "Manage tags…"),
            enabled: self.file_action_enabled(FileAction::Tag),
            children: Vec::new(),
        });
        tags
    }

    fn extension_menu_enabled(
        &self,
        action: &aether_platform_macos::terminal::ExtensionAction,
    ) -> bool {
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
