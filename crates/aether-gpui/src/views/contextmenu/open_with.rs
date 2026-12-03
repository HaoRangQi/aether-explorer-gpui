//! One application catalogue projects to both Material and AppKit menus.
use super::*;
use aether_platform_macos::workspace::{self, OpenWithApplication};

const APPLICATION_ID: i64 = 3000;

pub(super) fn entries(applications: &[OpenWithApplication], zh: bool) -> Vec<MenuEntry> {
    let mut entries = Vec::new();
    if let Some((index, app)) = applications
        .iter()
        .enumerate()
        .find(|(_, app)| app.is_default)
    {
        entries.push(MenuEntry {
            id: APPLICATION_ID + index as i64,
            title: format!("{} ({})", app.name, if zh { "默认" } else { "default" }),
            enabled: true,
            icon_path: Some(app.path.clone()),
            children: Vec::new(),
        });
        if applications.iter().any(|app| !app.is_default) {
            entries.push(separator());
        }
    }
    for (index, app) in applications
        .iter()
        .enumerate()
        .filter(|(_, app)| !app.is_default)
    {
        entries.push(MenuEntry {
            id: APPLICATION_ID + index as i64,
            title: app.name.clone(),
            enabled: true,
            icon_path: Some(app.path.clone()),
            children: Vec::new(),
        });
    }
    if entries.is_empty() {
        entries.push(MenuEntry {
            id: 0,
            title: if zh {
                "没有推荐的应用"
            } else {
                "No recommended applications"
            }
            .into(),
            enabled: false,
            icon_path: None,
            children: Vec::new(),
        });
    }
    entries.push(separator());
    entries.push(MenuEntry {
        id: FileAction::OpenWith as i64,
        title: if zh {
            "选择其他应用 / 设置默认…"
        } else {
            "Other app / Set default…"
        }
        .into(),
        enabled: true,
        icon_path: None,
        children: Vec::new(),
    });
    entries
}

impl Explorer {
    pub(in crate::views) fn load_open_with_applications(&mut self) -> aether_core::Result<()> {
        self.open_with_applications.clear();
        if let Some(entry) = self.selected().first() {
            let options = workspace::open_with_options(&entry.path)?;
            self.cache_application_icons(&options);
            self.open_with_applications = options;
        }
        Ok(())
    }

    pub(in crate::views) fn open_with_submenu(
        &mut self,
        origin: FileMenuOrigin,
        cx: &mut Context<Self>,
    ) {
        if !self.file_action_enabled(FileAction::OpenWith) || self.open_with_menu == Some(origin) {
            return;
        }
        match self.load_open_with_applications() {
            Ok(()) => {
                self.open_with_menu = Some(origin);
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        cx.notify();
    }

    pub(in crate::views) fn build_open_with_menu(&self, cx: &mut Context<Self>) -> MaterialMenu {
        let mut menu = MaterialMenu::new("open-with-menu")
            .style(MenuStyle::Standard)
            .selected_roles(
                ColorRole::SECONDARY_CONTAINER,
                ColorRole::ON_SECONDARY_CONTAINER,
            )
            .width(280.)
            .density(MenuDensity::Dense);
        let mut group = MenuGroup::new();
        let catalogue = entries(
            &self.open_with_applications,
            crate::i18n::current_language() == crate::i18n::Language::Chinese,
        );
        for entry in catalogue {
            if entry.title.is_empty() {
                menu = menu.group(group);
                group = MenuGroup::new();
                continue;
            }
            let id = entry.id;
            let application_index = id.checked_sub(APPLICATION_ID).map(|index| index as usize);
            let image = application_index
                .and_then(|index| {
                    self.open_with_applications
                        .get(index)
                        .map(|app| (index, app))
                })
                .and_then(|(index, app)| {
                    self.application_icon(&app.path, 20.).map(|image| {
                        crate::ui_test::probe(("open-with-app-icon", index), image)
                            .into_any_element()
                    })
                });
            let mark = image.unwrap_or_else(|| {
                icon(if id == FileAction::OpenWith as i64 {
                    "settings"
                } else {
                    "apps"
                })
                .into_any_element()
            });
            group = group.item(
                MaterialMenuItem::new(entry.title)
                    .leading(crate::ui_test::probe(
                        ("open-with-option", id as usize),
                        mark,
                    ))
                    .disabled(!entry.enabled)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_open_with_entry(id, window, cx);
                    })),
            );
        }
        menu.group(group)
    }

    pub(super) fn activate_open_with_entry(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.file_action_enabled(FileAction::OpenWith) {
            return;
        }
        self.open_with_menu = None;
        self.more_menu = false;
        if id == FileAction::OpenWith as i64 {
            self.run_file_action(FileAction::OpenWith, window, cx);
        } else if let Some(application) = id
            .checked_sub(APPLICATION_ID)
            .and_then(|index| self.open_with_applications.get(index as usize))
        {
            self.open_selected_with_application(application.path.clone(), cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app(name: &str, is_default: bool) -> OpenWithApplication {
        OpenWithApplication {
            name: name.into(),
            path: format!("/Applications/{name}.app").into(),
            bundle_id: None,
            is_default,
        }
    }
    #[::core::prelude::v1::test]
    fn default_is_sole_first_tier_and_ids_still_address_the_original_options() {
        let list = entries(
            &[app("Alpha", false), app("Preview", true), app("Zed", false)],
            true,
        );
        assert_eq!(
            list.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(),
            [
                "Preview (默认)",
                "",
                "Alpha",
                "Zed",
                "",
                "选择其他应用 / 设置默认…"
            ]
        );
        assert_eq!([list[0].id, list[2].id, list[3].id], [3001, 3000, 3002]);
    }
    #[::core::prelude::v1::test]
    fn missing_default_does_not_invent_a_default_tier() {
        let list = entries(&[app("Alpha", false), app("Zed", false)], false);
        assert_eq!(
            list.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(),
            ["Alpha", "Zed", "", "Other app / Set default…"]
        );
    }
    #[::core::prelude::v1::test]
    fn only_default_has_no_empty_middle_group() {
        let list = entries(&[app("Preview", true)], true);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].title, "Preview (默认)");
        assert!(list[1].title.is_empty());
    }
    #[::core::prelude::v1::test]
    fn empty_options_leave_an_explanation_and_management_available() {
        let list = entries(&[], true);
        assert!(!list[0].enabled);
        assert!(list[1].title.is_empty());
        assert_eq!(list[2].id, FileAction::OpenWith as i64);
        assert!(list[2].enabled);
    }
}
