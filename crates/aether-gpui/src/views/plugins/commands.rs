use super::{
    contributions::{ContributionContext, ContributionEntry},
    runtime::PluginWorkbench,
    *,
};
use crate::{
    state::{Pane, selection_info::SelectionInfo},
    views::file_actions::FileActionTarget,
};
use aether_plugin_protocol::ContributionKind;
use std::rc::Rc;

// 只捕获菜单/工作台展示时的身份；用户点选并重新验证前，不构造文件令牌。
pub(in crate::views) struct FileCommand {
    entry: ContributionEntry,
    pub(in crate::views) label: String,
    revision: u64,
    profiles_revision: u64,
    pane_id: u64,
    generation: u64,
    selection: Rc<SelectionInfo>,
}

impl FileCommand {
    pub(in crate::views) fn key(&self) -> String {
        self.entry.qualified_id()
    }

    pub(in crate::views) fn is_current(&self, pane: &Pane, state: &PluginWorkbench) -> bool {
        self.revision == state.registry.revision
            && self.profiles_revision == state.profiles.revision
            && self.pane_id == pane.id
            && self.generation == pane.generation
            && Rc::ptr_eq(&self.selection, &pane.selection_info())
    }
}

impl PluginWorkbench {
    pub(super) fn commands(&self, pane: &Pane, context: &ContributionContext) -> Vec<FileCommand> {
        let mut entries = self.applicable_entries(context);
        if entries.is_empty() {
            return Vec::new();
        }
        if let Some(profile) = self.profiles.active_profile() {
            entries.sort_by_cached_key(|entry| {
                // commandOrder 只给命令排序，不能把旧方案中的同名预览提升为命令。
                if entry.reference.kind != ContributionKind::Command {
                    return usize::MAX;
                }
                let key = entry.qualified_id();
                profile
                    .command_order
                    .iter()
                    .position(|id| *id == key)
                    .unwrap_or(usize::MAX)
            });
        }
        let mut titles = std::collections::HashMap::new();
        for entry in &entries {
            *titles.entry(entry.title.clone()).or_insert(0usize) += 1;
        }
        let selection = pane.selection_info();
        entries
            .into_iter()
            .map(|entry| {
                let mut label = entry.title.clone();
                if titles[&entry.title] > 1 {
                    label.push_str(&format!(" · {}", entry.qualified_id()));
                }
                if entry.replaced {
                    label.push_str(&format!(
                        " · {} {}",
                        crate::i18n::text("由", "Provided by"),
                        entry.provider
                    ));
                }
                FileCommand {
                    entry,
                    label,
                    revision: self.registry.revision,
                    profiles_revision: self.profiles.revision,
                    pane_id: pane.id,
                    generation: pane.generation,
                    selection: selection.clone(),
                }
            })
            .collect()
    }

    pub(in crate::views) fn popup_commands(
        &self,
        pane: &Pane,
        target: FileActionTarget,
        press: u64,
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<[FileCommand]> {
        // Material 每帧重建菜单，按行号保留按下状态。冻结本次弹出的整组（包括空组），
        // 以免松手时执行刚补位的另一条命令。下一次右击不复用退出动画中的快照。
        window
            .use_keyed_state(("file-plugin-popup", press), cx, |_, _| {
                Rc::<[FileCommand]>::from(self.menu_commands(pane, target))
            })
            .read(cx)
            .clone()
    }

    pub(in crate::views) fn menu_commands(
        &self,
        pane: &Pane,
        target: FileActionTarget,
    ) -> Vec<FileCommand> {
        if target != FileActionTarget::Selection {
            return Vec::new();
        }
        let context = ContributionContext::for_pane(pane);
        if !context.can_run() {
            return Vec::new();
        }
        // 右键仅放前三条命令；预览和其余操作仍由工作台展示。
        let profile = self.profiles.active_profile();
        self.commands(pane, &context)
            .into_iter()
            .filter(|command| command.entry.reference.kind == ContributionKind::Command)
            .filter(|command| {
                !profile.is_some_and(|p| p.preferences.hidden_commands.contains(&command.key()))
            })
            .take(3)
            .collect()
    }
}

impl Explorer {
    pub(in crate::views) fn run_file_command(
        &mut self,
        command: &FileCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || self.page != crate::state::Page::Files {
            return;
        }
        if !command.is_current(self.tab().pane(), &self.plugin_workbench) {
            self.show_notice(
                self.t(
                    "选区、插件或工作台已变化，请重新选择命令。",
                    "Selection, plugins or workbench changed. Choose the command again.",
                ),
                cx,
            );
            return;
        }
        self.run_plugin_contribution(
            command.entry.reference.clone(),
            command.entry.title.clone(),
            window,
            cx,
        );
    }

    pub(in crate::views) fn show_plugin_commands(&mut self, cx: &mut Context<Self>) {
        self.more_menu = false;
        self.open_with_menu = None;
        self.plugin_workbench.commands_open = true;
        self.plugin_workbench.history_open = true;
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{ContributionContext, ContributionKind, FileActionTarget, Pane, PluginWorkbench};
    #[cfg(feature = "visual-test")]
    use super::{FileCommand, Rc};
    use aether_core::{
        FileEntry, Location, Settings, plugins::PluginSource, workbench::WorkbenchProfile,
    };
    use aether_plugin_protocol::PluginManifest;
    #[cfg(feature = "visual-test")]
    use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};
    use std::sync::Arc;

    fn fixture() -> (PluginWorkbench, Pane, tempfile::TempDir) {
        let mut state = PluginWorkbench::default();
        state
            .command_catalog
            .insert("a".repeat(64), Default::default());
        let mut manifest = PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        for index in 0..4 {
            manifest.id = format!("test.provider-{index}");
            state
                .registry
                .install(manifest.clone(), "a".repeat(64), PluginSource::Local)
                .unwrap();
            state
                .registry
                .grant(&manifest.id, manifest.capabilities.clone())
                .unwrap();
            state.registry.set_enabled(&manifest.id, true).unwrap();
        }
        let profile = WorkbenchProfile::capture(
            "example.layout".into(),
            "Layout".into(),
            &Settings::default(),
            vec![
                "missing.test:gone".into(),
                "test.provider-3:preview-data".into(),
            ],
        )
        .unwrap();
        state.profiles.upsert(profile).unwrap();
        state.profiles.activate(Some("example.layout")).unwrap();
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sample.csv");
        std::fs::write(&path, "a,b").unwrap();
        let mut pane = Pane::new(1, Location::Local(temp.path().into()));
        let file = FileEntry::from_path(&path).unwrap();
        pane.selection.point(file.key.clone());
        Arc::make_mut(&mut pane.entries).extend([file]);
        (state, pane, temp)
    }

    #[::core::prelude::v1::test]
    fn file_menu_and_workbench_filter_all_selected_files_and_skip_unverified_commands() {
        use aether_plugin_protocol::selection::CommandRules;
        let (mut state, mut pane, temp) = fixture();
        let manifest = &state.registry.installed[0].manifest;
        let rules = CommandRules::parse(
            include_bytes!(
                "../../../../../examples/plugin-data-preview/assets/aether-selection.json"
            ),
            manifest,
        )
        .unwrap();
        state
            .command_catalog
            .insert("a".repeat(64), Arc::new(rules));
        let count = |s: &PluginWorkbench, pane: &Pane| {
            let entries = s.commands(pane, &ContributionContext::for_pane(pane));
            (
                entries.len(),
                s.menu_commands(pane, FileActionTarget::Selection).len(),
            )
        };
        assert_eq!(count(&state, &pane), (8, 3));
        state.command_catalog.clear();
        assert_eq!(count(&state, &pane), (4, 0));
        let rules = CommandRules::parse(
            include_bytes!(
                "../../../../../examples/plugin-data-preview/assets/aether-selection.json"
            ),
            manifest,
        )
        .unwrap();
        state
            .command_catalog
            .insert("a".repeat(64), Arc::new(rules));
        let path = temp.path().join("sample.txt");
        std::fs::write(&path, "a,b").unwrap();
        let other = FileEntry::from_path(&path).unwrap();
        pane.selection.point(other.key.clone());
        Arc::make_mut(&mut pane.entries).extend([other]);
        assert_eq!(count(&state, &pane), (0, 0));
        pane.selection
            .all(&[pane.entries[0].key.clone(), pane.entries[1].key.clone()]);
        assert_eq!(count(&state, &pane), (0, 0));
    }

    #[::core::prelude::v1::test]
    fn hiding_is_menu_only_and_profile_preview_never_rewrites_the_global_choice() {
        let (mut state, pane, _temp) = fixture();
        let context = ContributionContext::for_pane(&pane);
        state
            .registry
            .prefer_preview("csv", Some("test.provider-0:data-table"))
            .unwrap();
        let global = state.registry.clone();
        let preferred = |state: &PluginWorkbench| {
            context
                .preferred_preview(&state.registry, &state.profiles)
                .map(|e| e.qualified_id())
        };
        assert_eq!(
            preferred(&state).as_deref(),
            Some("test.provider-0:data-table")
        );
        state.profiles.profiles[0]
            .preferences
            .hidden_commands
            .insert("test.provider-3:preview-data".into());
        let menu = state.menu_commands(&pane, FileActionTarget::Selection);
        assert_eq!(menu.len(), 3);
        assert_eq!(menu[0].key(), "test.provider-0:preview-data");
        assert_eq!(
            state.commands(&pane, &context)[0].key(),
            "test.provider-3:preview-data"
        );
        state.profiles.profiles[0]
            .preferences
            .previews
            .insert("csv".into(), None);
        assert!(preferred(&state).is_none());
        state.profiles.profiles[0]
            .preferences
            .previews
            .insert("csv".into(), Some("test.provider-1:data-table".into()));
        assert_eq!(
            preferred(&state).as_deref(),
            Some("test.provider-1:data-table")
        );
        state
            .registry
            .set_enabled("test.provider-1", false)
            .unwrap();
        assert!(preferred(&state).is_none());
        state.registry.set_enabled("test.provider-1", true).unwrap();
        assert_eq!(
            preferred(&state).as_deref(),
            Some("test.provider-1:data-table")
        );
        let copy = state
            .capture_workbench("Copy".into(), &Settings::default())
            .unwrap();
        assert_eq!(copy.preferences, state.profiles.profiles[0].preferences);
        state.profiles.activate(None).unwrap();
        assert_eq!(
            preferred(&state).as_deref(),
            Some("test.provider-0:data-table")
        );
        assert_eq!(global, state.registry);
    }

    #[::core::prelude::v1::test]
    fn editing_and_copying_order_keeps_orphans_and_appends_unlisted_commands() {
        let (mut state, pane, _temp) = fixture();
        let before = state.menu_commands(&pane, FileActionTarget::Selection);
        let saved = state.profiles.profiles[0].clone();
        let mut copy = state
            .capture_workbench("Second".into(), &Settings::default())
            .unwrap();
        assert_eq!(
            copy.command_order,
            [
                "missing.test:gone",
                "test.provider-3:preview-data",
                "test.provider-0:preview-data",
                "test.provider-1:preview-data",
                "test.provider-2:preview-data"
            ]
        );
        copy.command_order.swap(1, 3);
        let id = copy.id.clone();
        state.profiles.upsert(copy).unwrap();
        state.profiles.activate(Some(&id)).unwrap();
        state.profiles.revision += 1;
        assert!(!before[0].is_current(&pane, &state));
        let first =
            |s: &PluginWorkbench| s.menu_commands(&pane, FileActionTarget::Selection)[0].key();
        assert_eq!(first(&state), "test.provider-1:preview-data");
        state
            .registry
            .set_enabled("test.provider-1", false)
            .unwrap();
        let backup = state
            .capture_workbench("Backup".into(), &Settings::default())
            .unwrap();
        assert_eq!(backup.command_order[1], "test.provider-1:preview-data");
        assert_eq!(first(&state), "test.provider-0:preview-data");
        state.registry.set_enabled("test.provider-1", true).unwrap();
        assert_eq!(first(&state), "test.provider-1:preview-data");
        state.profiles.activate(Some(&saved.id)).unwrap();
        assert_eq!(first(&state), before[0].key());
        assert_eq!(state.profiles.profiles[0], saved);
    }

    #[::core::prelude::v1::test]
    fn a_preview_id_in_an_old_command_order_cannot_promote_the_preview() {
        use aether_core::workbench::{WorkbenchCommandStatus, command_diagnostics};

        let (mut state, pane, _temp) = fixture();
        let context = ContributionContext::for_pane(&pane);
        let order = |state: &PluginWorkbench| {
            state
                .commands(&pane, &context)
                .iter()
                .map(|entry| entry.key())
                .collect::<Vec<_>>()
        };
        let before = order(&state);
        let profile = &mut state.profiles.profiles[0];
        // 旧版允许保存任意合法标识；共用同一 handler 不意味着预览就是命令。
        profile
            .command_order
            .insert(0, "test.provider-2:data-table".into());
        profile.validate().unwrap();
        assert_eq!(
            command_diagnostics(&profile.command_order, &state.registry)[0].status,
            WorkbenchCommandStatus::MissingCommand
        );
        assert_eq!(order(&state), before);
    }

    #[::core::prelude::v1::test]
    fn file_menu_respects_profile_order_and_never_submits_a_preview_as_a_command() {
        let (mut state, mut pane, _temp) = fixture();
        let context = ContributionContext::for_pane(&pane);
        let all = state.commands(&pane, &context);
        assert_eq!(all.len(), 8);
        let menu = state.menu_commands(&pane, FileActionTarget::Selection);
        assert_eq!(menu.len(), 3);
        assert_eq!(menu[0].key(), "test.provider-3:preview-data");
        assert_eq!(menu[0].label, all[0].label);
        assert!(menu[0].label.contains("test.provider-3"));
        assert!(
            menu.iter()
                .all(|item| item.entry.reference.kind == ContributionKind::Command)
        );
        for target in [FileActionTarget::Directory, FileActionTarget::Browse] {
            assert!(state.menu_commands(&pane, target).is_empty());
        }
        state
            .registry
            .set_enabled("test.provider-3", false)
            .unwrap();
        assert_eq!(
            state.menu_commands(&pane, FileActionTarget::Selection)[0].key(),
            "test.provider-0:preview-data"
        );
        pane.selection.clear();
        assert!(
            state
                .menu_commands(&pane, FileActionTarget::Selection)
                .is_empty()
        );
        assert!(
            !state
                .commands(&pane, &ContributionContext::Empty)
                .is_empty()
        );
    }

    #[test]
    #[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR and AETHER_PLUGIN_HOST"]
    fn file_menu_runs_the_exact_official_command_after_a_registry_reload() {
        use aether_core::{AppErrorKind, OperationContext, Store};
        use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};
        use std::path::PathBuf;

        let root = tempfile::tempdir().unwrap();
        let db = root.path().join("profile.sqlite3");
        let open = || {
            PluginService::new(
                Arc::new(Store::open(&db).unwrap()),
                root.path().join("plugins"),
                std::env::var_os("AETHER_PLUGIN_HOST").unwrap().into(),
            )
        };
        let packages = PathBuf::from(std::env::var_os("AETHER_OFFICIAL_PLUGIN_DIR").unwrap());
        let bytes = std::fs::read(packages.join("selection-report.aether-plugin")).unwrap();
        let service = open();
        let plan = service
            .review_install_enabled(&bytes, PluginSource::Official)
            .unwrap();
        let mut state = PluginWorkbench {
            registry: service.install_reviewed(&plan).unwrap(),
            ..Default::default()
        };
        state.command_catalog = service.command_catalog(&state.registry).0;
        let path = root.path().join("alpha.txt");
        std::fs::write(&path, "hello").unwrap();
        let mut pane = Pane::new(1, Location::Local(root.path().into()));
        let file = FileEntry::from_path(&path).unwrap();
        pane.selection.point(file.key.clone());
        Arc::make_mut(&mut pane.entries).extend([file]);
        let before = state.menu_commands(&pane, FileActionTarget::Selection);
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].key(), "example.selection-report:selection-report");
        // 第二个连接在原菜单未收到通知时先停用，再重新启用同一插件。
        let other = open();
        for enabled in [false, true] {
            other
                .change(|registry| registry.set_enabled("example.selection-report", enabled))
                .unwrap();
        }
        let resolve = |command: &super::FileCommand| {
            let grant = FileGrant::from_entry(&pane.entries[0], &pane.location).unwrap();
            service
                .invocation_contribution(
                    &command.entry.reference,
                    vec![grant],
                    pane.id.to_string(),
                    1,
                )
                .unwrap()
        };
        let stale = resolve(&before[0]);
        assert_eq!(
            stale.require_revision(before[0].revision).unwrap_err().kind,
            AppErrorKind::SourceChanged
        );
        state.registry = service.store.load_code_plugins().unwrap();
        assert!(!before[0].is_current(&pane, &state));
        let fresh = state.menu_commands(&pane, FileActionTarget::Selection);
        let invocation = resolve(&fresh[0]);
        invocation.require_revision(fresh[0].revision).unwrap();
        assert!(!invocation.read_allowed);
        let table = service
            .run(invocation, &OperationContext::default())
            .unwrap();
        assert!(table.complete);
        assert_eq!(table.rows[0].cells, ["alpha.txt", "txt", "5", "1", "0"]);
        assert_eq!(table.rows[1].cells[3], "1");
    }

    #[cfg(feature = "visual-test")]
    #[gpui_kit::test]
    fn mounted_menu_cannot_rebind_the_pressed_row_on_redraw(cx: &mut TestAppContext) {
        struct Popup {
            state: PluginWorkbench,
            pane: Pane,
            press: u64,
            commands: Rc<[FileCommand]>,
        }
        impl Render for Popup {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.commands = self.state.popup_commands(
                    &self.pane,
                    FileActionTarget::Selection,
                    self.press,
                    window,
                    cx,
                );
                div()
            }
        }
        let (state, pane, _temp) = fixture();
        let (view, cx) = cx.add_window_view(|_, _| Popup {
            state,
            pane,
            press: 1,
            commands: Rc::from([]),
        });
        let frame = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| window.draw(cx).clear(cx));
            view.read_with(cx, |menu, _| {
                let first = &menu.commands[0];
                (first.key(), first.is_current(&menu.pane, &menu.state))
            })
        };
        assert_eq!(frame(cx), ("test.provider-3:preview-data".into(), true));
        view.update(cx, |menu, cx| {
            menu.state
                .registry
                .set_enabled("test.provider-3", false)
                .unwrap();
            menu.state.registry.revision += 1;
            cx.notify();
        });
        assert_eq!(frame(cx), ("test.provider-3:preview-data".into(), false));
        view.update(cx, |menu, cx| {
            menu.press += 1;
            cx.notify();
        });
        assert_eq!(frame(cx), ("test.provider-0:preview-data".into(), true));
        view.update(cx, |menu, cx| {
            menu.pane.selection.clear();
            cx.notify();
        });
        assert_eq!(frame(cx), ("test.provider-0:preview-data".into(), false));
    }

    #[::core::prelude::v1::test]
    fn a_menu_click_is_bound_to_the_original_selection_directory_and_registry() {
        let (mut state, mut pane, _temp) = fixture();
        let command = state
            .menu_commands(&pane, FileActionTarget::Selection)
            .remove(0);
        assert!(command.is_current(&pane, &state));
        state.registry.revision += 1;
        assert!(!command.is_current(&pane, &state));
        let command = state
            .menu_commands(&pane, FileActionTarget::Selection)
            .remove(0);
        pane.generation += 1;
        assert!(!command.is_current(&pane, &state));
        let command = state
            .menu_commands(&pane, FileActionTarget::Selection)
            .remove(0);
        pane.selection.clear();
        assert!(!command.is_current(&pane, &state));
        pane.selection.point(pane.entries[0].key.clone());
        let command = state
            .menu_commands(&pane, FileActionTarget::Selection)
            .remove(0);
        Arc::make_mut(&mut pane.entries)
            .get_mut(0)
            .unwrap()
            .identity = None;
        assert!(!command.is_current(&pane, &state));
        assert!(
            state
                .menu_commands(&pane, FileActionTarget::Selection)
                .is_empty()
        );
    }
}
