mod categories;
mod directory;
mod directory_sizes;
mod list_tree;
mod plugin_recovery;
mod theme_schedule;
mod window_geometry;

use crate::{
    i18n::Language,
    services::AppServices,
    state::{
        LoadState, Page, Tab, ViewMode,
        closed_tabs::ClosedTabs,
        projection::{self},
    },
    theme,
};
use aether_core::{CollectionId, EntryKey, FileEntry, Location, RequestKey, Settings};
use aether_platform::{AppPaths, workspace};
use gpui_kit::{
    base::input::{InputEvent, InputState, TextareaState},
    prelude::*,
    *,
};
use gpui_kit_material::icons::Assets;
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

actions!(
    aether,
    [
        NewDefault,
        NewTab,
        NewWindow,
        MoveTabToNewWindow,
        ShowTabWindowMenu,
        CloseTab,
        ReopenClosedTab,
        NextTab,
        PreviousTab,
        Quit,
        Refresh,
        Back,
        Forward,
        Parent,
        FocusPath,
        CompletePath,
        FocusSearch,
        SelectAll,
        DeselectAll,
        InvertSelection,
        CopyFiles,
        CutFiles,
        PasteFiles,
        UndoFileOperation,
        TrashFiles,
        OpenSelection,
        QuickLook,
        Rename,
        ShowInfo,
        ListMode,
        GridMode,
        ColumnMode,
        DualMode,
        FocusOtherPane,
        FocusPreviousPane,
        ToggleHidden,
        ShowSettings,
        ShowAI,
        ShowHelp,
        ShowQuickJump,
        Escape
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    NewFolder,
    NewFile,
    Rename,
    AI,
    Remote,
    Transfer,
    Provider,
    Tag,
    Compress,
    Extract,
    BackupImport,
    Extension,
    ExtensionRun,
    QuitConfirm,
    ResetPreferences(u64),
    DropChoice,
    OpenWith,
    TransferTarget,
    FileTrays,
    QuickJump,
    EjectVolume,
    DeleteHistory,
    PermanentDelete,
    PluginReview,
    RenameReview,
    Preference(crate::views::settings::PreferenceEdit),
    TabGroup,
    Workset,
}

pub struct Explorer {
    pub services: Arc<AppServices>,
    pub paths: AppPaths,
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub page: Page,
    pub(crate) home: crate::views::home::HomeState,
    pub language: Language,
    system_language: String,
    pub settings: Settings,
    pub(crate) appearance: crate::views::skin::Appearance,
    pub(crate) skin_trial: Option<crate::views::skin_trial::SkinTrial>,
    pub(crate) skin_ui: crate::views::skin_tree::state::State,
    pub(crate) file_icons: crate::views::appearance::file_icons::FileIconSet,
    pub settings_section: usize,
    pub(crate) settings_search: crate::views::settings::search::SettingsSearch,
    pub(crate) file_access: crate::views::settings::diagnostics::FileAccessState,
    pub(crate) diagnostics: crate::views::settings::diagnostics::Diagnostics,
    pub focus: FocusHandle,
    pub workspace_focus: FocusHandle,
    pub(crate) tray_focus: FocusHandle,
    pub path_input: Entity<InputState>,
    pub path_editing: bool,
    pub(crate) path_suggestions: crate::state::path_suggestions::Suggestions,
    pub(crate) address_ui: crate::views::chrome::AddressUi,
    pub search_input: Entity<InputState>,
    // 逐字输入设置前缀时，保留被替换的目录筛选。
    pub(crate) directory_query_before_prefix: Option<String>,
    pub quick_jump_input: Entity<InputState>,
    pub(crate) quick_jump: crate::views::quick_jump::QuickJumpState,
    pub form: HashMap<&'static str, Entity<InputState>>,
    pub subscriptions: Vec<Subscription>,
    // 等待广播的任务不能 detach：没有新消息时，已关闭窗口的接收端会一直挂在通道上。
    window_tasks: Vec<Task<()>>,
    geometry_save: Option<Task<()>>,
    settings_loaded: bool,
    pub dialog: Option<Dialog>,
    pub dialog_error: Option<String>,
    pub dialog_busy: bool,
    pub(crate) notice: crate::views::chrome::notice::NoticeState,
    pub error: Option<String>,
    pub(crate) undo_error: Option<(String, String)>,
    pub show_preview: bool,
    pub preview_text: Option<String>,
    pub(crate) preview_details: Option<crate::views::preview::PreviewDetails>,
    pub preview_generation: u64,
    pub(crate) preview_sizes: crate::state::directory_sizes::PreviewSizes,
    pub clipboard: Option<(Vec<PathBuf>, bool)>,
    pub(crate) share_pending: bool,
    pub sort_menu: bool,
    pub more_menu: bool,
    pub(crate) terminals: crate::views::terminals::TerminalSwitcher,
    pub(crate) task_panel_open: bool,
    pub(crate) task_panel_generation: u64,
    pub(crate) task_panel_scroll: ScrollHandle,
    pub(crate) task_panel_size: Option<Size<Pixels>>,
    pub(crate) task_panel_drag: Option<(Point<Pixels>, Size<Pixels>)>,
    pub open_with_menu: Option<crate::views::contextmenu::FileMenuOrigin>,
    pub quick_create_generation: u64,
    pub sidebar_visible: bool,
    pub sidebar: crate::views::chrome::sidebar::SidebarState,
    pub(crate) plugin_editor: crate::views::plugins::PluginEditor,
    pub(crate) plugin_workbench: crate::views::plugins::runtime::PluginWorkbench,
    pub(crate) archive_ui: crate::views::archive::ArchiveUi,
    pub dark: bool,
    pub(crate) theme_binding_slot: Option<bool>,
    pub seed: u32,
    pub list_scroll: UniformListScrollHandle,
    pub(crate) typeahead: crate::state::typeahead::Typeahead,
    pub assets: crate::views::appearance::VisualAssets,
    pub search_generation: u64,
    pub fonts: Vec<String>,
    pub(crate) font_scroll: ScrollHandle,
    pub open_with_applications: Vec<workspace::OpenWithApplication>,
    pub operation_plan: Option<aether_core::operations::OperationPlan>,
    pub operation_conflict: bool,
    pub pending_operation: Option<aether_core::operations::FileOperation>,
    pub(crate) operation_generation: u64,
    pub(crate) undo_pending: bool,
    pub(crate) transfer_target: crate::state::transfer_target::TransferTargetState,
    pub(crate) file_trays: crate::state::file_trays::FileTraysState,
    pub(crate) submitted_file_tasks:
        HashMap<String, crate::state::transfer_target::SubmittedFileTask>,
    pub conflict: aether_core::ConflictStrategy,
    pub volumes: Vec<aether_platform::volumes::VolumeInfo>,
    pub storage_loading: bool,
    pub(crate) storage_generation: u64,
    pub(crate) pending_volume_eject: Option<aether_platform::volumes::VolumeInfo>,
    pub(crate) force_volume_eject: bool,
    pub(crate) deletion_cancel: aether_core::CancelToken,
    pub native_preview: Option<aether_platform::preview::NativePreview>,
    pub preview_attachment: Option<NativeView>,
    pub quick_look_session: Option<aether_platform::preview::QuickLookSession>,
    pub native_clipboard:
        std::rc::Rc<std::cell::RefCell<aether_platform::clipboard::FileClipboard>>,
    pub clipboard_snapshot: Option<aether_core::platform::ClipboardSnapshot>,
    pub ai_instruction: Entity<TextareaState>,
    pub software_instruction: Entity<TextareaState>,
    pub dialog_selection: Vec<FileEntry>,
    pub dialog_location: Option<Location>,
    pub(crate) text_file_draft: Option<crate::views::dialogs::TextFileDraft>,
    pub history_records: Vec<aether_core::history::HistorySession>,
    pub history_query: aether_core::history::HistoryQuery,
    pub(crate) history_period: usize,
    pub history_loading: bool,
    pub history_expanded: Option<String>,
    pub history_total: usize,
    pub(crate) history_generation: u64,
    pub(crate) pending_history_delete: Option<aether_core::history::HistoryDeletion>,
    pub import_plan: Option<aether_core::import::ImportPlan>,
    pub seen_terminal: std::collections::HashSet<String>,
    pub(crate) shortcut_edit: Option<&'static str>,
    pub(crate) shortcut_error: Option<String>,
    pub import_warnings: Vec<String>,
    pub settings_saving: bool,
    pub settings_dirty: bool,
    pub first_render: bool,
    pub ai_plan: Option<aether_core::plans::FilePlan>,
    pub(crate) ai_settings: crate::views::ai_settings::AiSettingsUi,
    pub ai_providers: Vec<aether_core::ai::ProviderConfig>,
    pub provider_editing: Option<aether_core::ai::ProviderConfig>,
    pub provider_kind: aether_core::ai::ProviderKind,
    pub provider_clear_secret: bool,
    pub provider_key_visible: bool,
    pub(crate) provider_picker: crate::views::providers::ModelPicker,
    pub ai_cancel: aether_core::CancelToken,
    pub ai_generation: u64,
    pub(crate) remote_draft: crate::state::remotes::RemoteDraft,
    pub(crate) remote_editor: crate::views::dialogs::RemoteEditor,
    pub(crate) smb_connecting: bool,
    pub remote_connections: Vec<aether_core::remote::RemoteConnection>,
    pub(crate) connections_generation: u64,
    pub extension: crate::views::extensions::ExtensionEditor,
    pub pointer: crate::views::interaction::PointerState,
    pub quit_when_idle: bool,
    pub(crate) tab_ui: crate::views::tabs::TabUi,
}
impl Explorer {
    pub fn new(
        services: Arc<AppServices>,
        paths: AppPaths,
        location: Location,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new_with_settings(services, paths, location, None, window, cx)
    }
    fn new_with_settings(
        services: Arc<AppServices>,
        paths: AppPaths,
        location: Location,
        initial_settings: Option<Settings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let path_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(crate::i18n::tr("输入路径或目录关键词"))
        });
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(crate::i18n::tr("搜索当前目录")));
        let quick_jump_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(crate::i18n::tr("搜索已知目录和标签"))
        });
        let ai_instruction = cx.new(|cx| TextareaState::new(window, cx).rows(3).soft_wrap(true));
        let software_instruction =
            cx.new(|cx| TextareaState::new(window, cx).rows(3).soft_wrap(true));
        let mut form = HashMap::new();
        for name in [
            "name",
            "host",
            "port",
            "username",
            "password",
            "remote-key",
            "remote-name",
            "remote-search",
            "organize-prefix",
            "organize-rule",
            "organize-name",
            "smart-query",
            "remote-path",
            "provider-name",
            "provider-url",
            "provider-model-search",
            "provider-key",
            "tag",
            "extension-label",
            "extension-terminal",
            "extension-command",
            "extension-url",
            "transfer-target",
            "transfer-folder",
            "tray-name",
            "preference-value",
            "history-search",
            "history-from",
            "history-to",
            "plugin-filter",
            "plugin-filter-settings",
            "workbench-name",
            "appearance-name",
            "skin-draft-name",
            "font-search",
            "settings-search",
        ] {
            form.insert(
                name,
                cx.new(|cx| {
                    let mut input = InputState::new(window, cx)
                        .masked(name == "password" || name == "provider-key");
                    input.set_clean_on_escape(name == "settings-search");
                    input
                }),
            );
        }
        let mut subscriptions = vec![
            cx.subscribe_in(&path_input, window, |this, input, event, window, cx| {
                if !this.path_editing {
                    return;
                }
                match event {
                    InputEvent::Change => {
                        this.suggest_paths(input.read(cx).value().to_string(), window, cx)
                    }
                    InputEvent::PressEnter { .. } => this.submit_path(window, cx),
                    InputEvent::Blur => {
                        this.path_suggestions.cancel.cancel();
                        this.path_editing = false;
                        cx.notify();
                    }
                    _ => {}
                }
            }),
            cx.subscribe_in(&search_input, window, |this, input, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    if this.dialog.is_none()
                        && crate::state::quick_jump::settings_query(&value).is_some()
                    {
                        let original = this
                            .directory_query_before_prefix
                            .take()
                            .unwrap_or_else(|| this.tab().browser().query.clone());
                        input.update(cx, |state, cx| {
                            state.set_value(original.clone(), window, cx)
                        });
                        if this.tab().browser().query != original {
                            this.tab_mut().browser_mut().query = original;
                            this.schedule_search(cx);
                        }
                        this.show_quick_jump_with_query(value, window, cx);
                        return;
                    }
                    if !crate::state::quick_jump::partial_settings_prefix(&value) {
                        this.directory_query_before_prefix = None;
                    } else if this.directory_query_before_prefix.is_none() {
                        this.directory_query_before_prefix =
                            Some(this.tab().browser().query.clone());
                    }
                    this.tab_mut().browser_mut().query = value;
                    this.schedule_search(cx);
                } else if matches!(event, InputEvent::Blur) {
                    this.directory_query_before_prefix = None;
                    cx.notify();
                }
            }),
            cx.subscribe_in(
                &quick_jump_input,
                window,
                |this, input, event, window, cx| match event {
                    InputEvent::Change => {
                        this.quick_jump
                            .set_query(input.read(cx).value().to_string());
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        this.activate_quick_jump(window, cx);
                    }
                    _ => {}
                },
            ),
        ];
        subscriptions.push(cx.subscribe_in(
            &form["transfer-target"],
            window,
            |this, input, event, _, cx| match event {
                InputEvent::Change => {
                    this.transfer_target_query(input.read(cx).value().to_string(), cx)
                }
                InputEvent::PressEnter { .. } => this.transfer_target_enter(cx),
                _ => {}
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &form["preference-value"],
            window,
            |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && matches!(this.dialog, Some(Dialog::Preference(_)))
                {
                    this.submit_dialog(window, cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &form["transfer-folder"],
            window,
            |this, _, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.create_transfer_folder(cx);
                }
            },
        ));
        let mut this = Self {
            services,
            paths,
            tabs: vec![Tab::new(location)],
            active_tab: 0,
            page: Page::Files,
            home: Default::default(),
            language: Language::Chinese,
            system_language: String::new(),
            // 继承快照从首帧参与布局；bootstrap 仍共用主题与资产消费入口。
            settings: initial_settings.clone().unwrap_or_default(),
            skin_trial: None,
            skin_ui: Default::default(),
            appearance: crate::views::skin::Appearance::new(
                &initial_settings.clone().unwrap_or_default(),
            ),
            file_icons: Default::default(),
            settings_section: 0,
            settings_search: Default::default(),
            file_access: Default::default(),
            diagnostics: crate::views::settings::diagnostics::Diagnostics::first_window(cx),
            focus: cx.focus_handle(),
            workspace_focus: cx.focus_handle(),
            tray_focus: cx.focus_handle(),
            path_input,
            path_editing: false,
            path_suggestions: Default::default(),
            address_ui: Default::default(),
            search_input,
            directory_query_before_prefix: None,
            quick_jump_input,
            quick_jump: Default::default(),
            form,
            subscriptions,
            window_tasks: Vec::new(),
            geometry_save: None,
            settings_loaded: false,
            dialog: None,
            dialog_error: None,
            dialog_busy: false,
            notice: Default::default(),
            error: None,
            undo_error: None,
            show_preview: false,
            preview_text: None,
            preview_details: None,
            preview_generation: 0,
            preview_sizes: Default::default(),
            clipboard: None,
            share_pending: false,
            sort_menu: false,
            more_menu: false,
            terminals: Default::default(),
            task_panel_open: false,
            task_panel_generation: 0,
            task_panel_scroll: ScrollHandle::new(),
            task_panel_size: None,
            task_panel_drag: None,
            open_with_menu: None,
            quick_create_generation: 0,
            sidebar_visible: true,
            sidebar: Default::default(),
            plugin_editor: Default::default(),
            plugin_workbench: Default::default(),
            archive_ui: Default::default(),
            dark: theme::is_dark(window.appearance()),
            theme_binding_slot: None,
            seed: theme::DEFAULT_SEED,
            list_scroll: UniformListScrollHandle::new(),
            typeahead: Default::default(),
            assets: Default::default(),
            search_generation: 0,
            fonts: Vec::new(),
            font_scroll: ScrollHandle::new(),
            open_with_applications: Vec::new(),
            operation_plan: None,
            operation_conflict: false,
            pending_operation: None,
            operation_generation: 0,
            undo_pending: false,
            transfer_target: Default::default(),
            file_trays: Default::default(),
            submitted_file_tasks: HashMap::new(),
            conflict: aether_core::ConflictStrategy::Abort,
            volumes: Vec::new(),
            storage_loading: false,
            storage_generation: 0,
            pending_volume_eject: None,
            force_volume_eject: false,
            deletion_cancel: aether_core::CancelToken::new(),
            native_preview: None,
            preview_attachment: None,
            quick_look_session: None,
            native_clipboard: crate::services::clipboard(),
            clipboard_snapshot: None,
            ai_instruction,
            software_instruction,
            dialog_selection: Vec::new(),
            dialog_location: None,
            text_file_draft: None,
            history_records: Vec::new(),
            history_query: Default::default(),
            history_period: 0,
            history_loading: false,
            history_expanded: None,
            history_total: 0,
            history_generation: 0,
            pending_history_delete: None,
            import_plan: None,
            seen_terminal: Default::default(),
            shortcut_edit: None,
            shortcut_error: None,
            import_warnings: Vec::new(),
            settings_saving: false,
            settings_dirty: false,
            first_render: true,
            ai_plan: None,
            ai_settings: Default::default(),
            ai_providers: Vec::new(),
            provider_editing: None,
            provider_kind: aether_core::ai::ProviderKind::Ollama,
            provider_clear_secret: false,
            provider_key_visible: false,
            provider_picker: Default::default(),
            ai_cancel: aether_core::CancelToken::new(),
            ai_generation: 0,
            remote_draft: Default::default(),
            remote_editor: Default::default(),
            smb_connecting: false,
            remote_connections: Vec::new(),
            connections_generation: 0,
            extension: Default::default(),
            pointer: Default::default(),
            quit_when_idle: false,
            tab_ui: Default::default(),
        };
        this.subscriptions.push(cx.subscribe_in(
            &this.form["tray-name"],
            window,
            |this, _, event, window, cx| {
                if this.dialog == Some(Dialog::FileTrays)
                    && matches!(event, InputEvent::PressEnter { .. })
                {
                    this.save_file_tray_name(window, cx);
                }
            },
        ));
        this.subscriptions.push(cx.subscribe_in(
            &this.form["skin-draft-name"],
            window,
            |this, _, event, _, cx| {
                if this.skin_trial.is_some() && matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        let dialog_history_subscriptions = this.dialog_history_subscriptions(window, cx);
        this.subscriptions.extend(dialog_history_subscriptions);
        this.subscriptions.push(Self::shortcut_recorder(window, cx));
        let settings_search_subscription = this.settings_search_subscription(window, cx);
        this.subscriptions.push(settings_search_subscription);
        this.subscriptions.push(cx.subscribe_in(
            &this.form["plugin-filter-settings"],
            window,
            |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        this.subscriptions.push(cx.subscribe_in(
            &this.form["plugin-filter"],
            window,
            |this, input, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.plugin_workbench.filter = input.read(cx).value().to_string();
                    this.filter_plugin_results();
                    cx.notify();
                } else if matches!(event, InputEvent::PressEnter { .. }) {
                    this.reveal_plugin_result(window, cx);
                }
            },
        ));
        this.focus.focus(window, cx);
        this.subscriptions
            .push(cx.on_focus_out(&this.focus, window, |this, _, _, _| this.typeahead.clear()));
        this.subscriptions.push(cx.subscribe_in(
            &this.form["font-search"],
            window,
            |this, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.font_scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                }
            },
        ));
        this.subscriptions
            .push(cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.resume_file_access_check(cx);
                    this.refresh_scheduled_theme(cx);
                    if this.settings.bool("followSystemLanguage")
                        && let Some(locale) = Self::preferred_language()
                    {
                        this.refresh_system_language(locale, cx);
                    }
                }
            }));
        this.subscriptions
            .push(cx.observe_window_appearance(window, |this, _, cx| {
                if this.settings.string("mode") == "auto" {
                    this.apply_theme(cx);
                }
            }));
        this.subscriptions
            .push(cx.observe_window_visibility(window, |this, _, window, cx| {
                this.glass_visibility_changed(window, cx);
            }));
        this.subscriptions
            .push(cx.observe_window_display(window, |this, window, cx| {
                this.glass_visibility_changed(window, cx);
            }));
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        let window_id = window.window_handle().window_id();
        this.subscriptions.push(cx.on_release(move |this, _| {
            #[cfg(all(feature = "visual-test", target_os = "macos"))]
            crate::ui_test::release_window(window_id);
            this.window_tasks.clear();
            this.assets.glass.close();
            this.cancel_owned_plugin_tasks();
        }));
        this.observe_glass_system_policy(window, cx);
        this.observe_geometry(window, cx);
        this.listen(
            this.services.task_events.subscribe(),
            |this, cx| {
                this.consume_task_events(cx);
                this.consume_plugin_events(cx);
                cx.notify();
            },
            cx,
        );
        let inherited = initial_settings.is_some();
        this.bootstrap(initial_settings, cx);
        this.start_theme_schedule(cx);
        this.reload_code_plugins(cx);
        this.listen(
            this.services.plugin_events.subscribe(),
            |this, cx| {
                this.reload_code_plugins(cx);
            },
            cx,
        );
        this.listen(
            this.services.tray_events.subscribe(),
            |this, cx| {
                if this.dialog == Some(Dialog::FileTrays) {
                    this.refresh_file_trays(cx);
                }
            },
            cx,
        );
        this.bootstrap_providers(cx);
        this.bootstrap_connections(cx);
        this.refresh_sidebar_tags(cx);
        this.refresh_storage(cx);
        if inherited {
            this.load_active(cx);
        }
        this
    }
    fn listen(
        &mut self,
        mut receiver: tokio::sync::broadcast::Receiver<()>,
        refresh: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        self.window_tasks.push(cx.spawn(async move |this, cx| {
            // 广播只是失效通知。落后时同样要从 owner 读取最新快照。
            while !matches!(
                receiver.recv().await,
                Err(tokio::sync::broadcast::error::RecvError::Closed)
            ) {
                if this.update(cx, refresh).is_err() {
                    break;
                }
            }
        }));
    }

    pub fn t(&self, zh: &'static str, en: &'static str) -> String {
        crate::i18n::text(zh, en)
    }
    pub fn tab(&self) -> &Tab {
        &self.tabs[self.active_tab]
    }
    pub fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active_tab]
    }
    pub fn selected(&self) -> Vec<FileEntry> {
        self.tab().pane().selected_entries()
    }
    pub fn local_directory(&self) -> Option<PathBuf> {
        if let Location::Local(path) = &self.tab().pane().location {
            Some(path.clone())
        } else {
            None
        }
    }
    pub fn job<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, crate::i18n::UiError> + Send + 'static,
        done: impl FnOnce(&mut Self, Result<T, String>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let runtime = self.services.clone();
        let task = runtime.runtime.spawn_blocking(work);
        cx.spawn(async move |this, cx| {
            let result = task
                .await
                .map_err(|error| {
                    crate::i18n::UiError::from(aether_core::AppError::internal(error.to_string()))
                })
                .and_then(|result| result);
            let _ = this.update(cx, |this, cx| {
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                let job_started = std::time::Instant::now();
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                let job_name = std::any::type_name_of_val(&done);
                done(this, result.map_err(crate::i18n::display_error), cx);
                // 包含回调参数和捕获的析构，避免只计追加而遗漏旧投影释放。
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                crate::ui_test::responsiveness::foreground_job(job_name, job_started);
                cx.notify();
            });
        })
        .detach();
    }
    fn bootstrap(&self, initial_settings: Option<Settings>, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        let first_tab = self.tab().id;
        self.job(
            move || match initial_settings {
                Some(settings) => Ok(settings),
                None => store.load_settings().map_err(crate::i18n::UiError::from),
            },
            move |this, result, cx| {
                match result {
                    Ok(settings) => {
                        if let Err(error) = crate::views::shortcuts::apply_settings(&settings, cx) {
                            this.error = Some(crate::i18n::display_error(error));
                        }
                        this.settings = settings;
                        // 启动前的窗口外观事件可能已用临时默认值填过配色槽。
                        this.theme_binding_slot = None;
                        this.settings_loaded = true;
                        this.sync_directory_estimates(cx);
                        this.language = if this.settings.string("language") == "en" {
                            Language::English
                        } else {
                            Language::Chinese
                        };
                        this.show_preview = this.settings.bool("showPreviewPanel");
                        this.apply_theme(cx);
                        this.load_wallpaper(cx);
                        if cfg!(target_os = "macos")
                            && crate::ui_test::allow_permission_notice()
                            && !this.settings.bool("permissionOnboardingShown")
                        {
                            let _ = this
                                .settings
                                .set("permissionOnboardingShown", serde_json::Value::Bool(true));
                            this.settings_dirty = true;
                            this.flush_settings(cx);
                            this.show_notice_with_action(
                                this.t(
                                    "首次使用建议检查文件访问权限；可在设置的权限与诊断中查看并授权。",
                                    "On first use, check file access in Settings → Permissions & diagnostics and grant access when needed.",
                                ),
                                Some(crate::views::chrome::notice::NoticeAction::PermissionSettings),
                                cx,
                            );
                        }
                        if this.services.recovered_operations > 0 {
                            this.show_notice(
                                crate::i18n::tr("有 {count} 项中断的操作，请在历史记录中查看。")
                                    .replace(
                                        "{count}",
                                        &this.services.recovered_operations.to_string(),
                                    ),
                                cx,
                            );
                        }
                    }
                    Err(e) => this.error = Some(e),
                }
                // 等待本窗口的设置再开始首次扫描；已导航或从别窗拖入的标签不重复加载。
                if this.tab().id == first_tab && this.tab().pane().generation == 0 {
                    this.load_active(cx);
                }
            },
            cx,
        );
    }
    pub fn reload_settings(&mut self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.load_settings().map_err(crate::i18n::UiError::from),
            |this, result, cx| match result {
                Ok(settings) => {
                    if let Err(error) = crate::views::shortcuts::apply_settings(&settings, cx) {
                        this.error = Some(crate::i18n::display_error(error));
                    }
                    this.settings = settings;
                    this.theme_binding_slot = None;
                    this.sync_directory_estimates(cx);
                    this.language = if this.settings.string("language") == "en" {
                        Language::English
                    } else {
                        Language::Chinese
                    };
                    this.apply_theme(cx);
                }
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
    fn preferred_language() -> Option<String> {
        workspace::preferred_languages().ok()?.into_iter().next()
    }

    pub(crate) fn refresh_system_language(&mut self, locale: String, cx: &mut Context<Self>) {
        if self.settings.bool("followSystemLanguage") && self.system_language != locale {
            self.apply_language(locale, cx);
            cx.notify();
        }
    }

    fn apply_language(&mut self, locale: String, cx: &mut Context<Self>) {
        self.system_language = locale;
        self.language = crate::i18n::apply_settings(&self.settings, &self.system_language)
            .unwrap_or_else(|error| {
                self.error = Some(crate::i18n::display_error(error));
                crate::i18n::current_language()
            });
        crate::views::native::register_menus(self.settings.bool("enablePermanentDelete"), cx);
    }

    pub fn apply_theme(&mut self, cx: &mut Context<Self>) {
        let old_shell = self.shell();
        self.appearance = self.current_appearance();
        if old_shell != self.shell() {
            self.sidebar.drawer_open = false;
            self.pointer.marquee = None;
        }
        self.file_icons.refresh(&self.settings);
        self.prepare_theme_binding(cx);
        self.seed = theme::seed(&self.settings);
        self.apply_language(
            Self::preferred_language().unwrap_or_else(|| "en".into()),
            cx,
        );
        self.refresh_glass_material();
        let family = self.settings.string("fontFamily");
        let family = if family.is_empty() || family == "system" {
            ".AppleSystemUIFont"
        } else {
            family
        };
        let paint = self.appearance.paint_settings(&self.settings, self.dark);
        theme::apply(
            paint.as_ref().map_or(self.seed, |p| p.0),
            self.dark,
            Some(family.to_string().into()),
            paint.as_ref().map_or(&self.settings, |p| &p.1),
            cx,
        );
        cx.notify();
    }
    pub fn set_setting(&mut self, key: &str, value: Value, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        if key == "verticalTabs"
            && let Some(on) = value.as_bool()
        {
            if self.fixed_tabs() {
                return;
            }
            let mut registry =
                aether_core::skin_plugins::SkinRegistry::from_settings(&self.settings);
            if let Some(item) = registry
                .packages
                .iter_mut()
                .find(|item| Some(&item.package.id) == registry.active.as_ref())
            {
                item.vertical = Some(on);
                self.set_setting("skinPlugins", serde_json::json!(registry), cx);
                return;
            }
        }
        if let Err(error) = self.settings.set(key, value) {
            self.error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        if key == "skinPlugins" {
            self.skin_trial = None;
        }
        if let Err(error) = crate::views::skin::follow_theme(&mut self.settings, key) {
            self.error = Some(crate::i18n::display_error(error));
            cx.notify();
            return;
        }
        if self.page == Page::Settings {
            self.visit_settings_section(self.settings_section);
        }
        if self.theme_binding_slot.is_some()
            && (key.starts_with("color")
                || matches!(
                    key,
                    "accentColor" | "surfaceSeed" | "exactPaletteColors" | "themePlugins"
                ))
            && let Err(error) = self.remember_current_theme()
        {
            self.error = Some(crate::i18n::display_error(error));
        }
        if key == "themeBindings" {
            self.theme_binding_slot = None;
        }
        if key == "verticalTabs" {
            self.appearance.vertical = self.settings.bool(key);
        }
        if key == "showHiddenFiles" && self.fixed_tabs() {
            self.refresh_navigation_tree(cx);
        }
        match key {
            "mode" | "fontFamily" | "fontSize" | "fontWeight" | "accentColor" | "surfaceSeed"
            | "themePlugins" | "skinPlugins" | "iconPlugins" | "exactPaletteColors"
            | "themeBindings" | "themeLightTime" | "themeDarkTime" => self.apply_theme(cx),
            "enablePermanentDelete" => {
                crate::views::native::register_menus(self.settings.bool(key), cx)
            }
            key if key.starts_with("color") => self.apply_theme(cx),
            "language" | "languageOptions" | "followSystemLanguage" => self.apply_theme(cx),
            "materialPlugins" | "enableLiquidGlass" | "liquidGlassSource" | "enableMica"
            | "blurIntensity" => {
                self.refresh_glass_material();
            }
            "showPreviewPanel" => {
                self.show_preview = self.settings.bool(key);
                if !self.show_preview {
                    self.preview_attachment = None;
                    self.native_preview = None;
                    self.preview_generation += 1;
                }
            }
            "showHiddenFiles" if self.tab().browsers.len() > 1 => {
                for index in 0..self.tab().panes.len() {
                    self.load_pane(index, cx);
                }
            }
            "showHiddenFiles" => self.load_active(cx),
            "showFolderSizeInList" => self.sync_directory_estimates(cx),
            "wallpaperEnabled" | "wallpaperUrl" | "wallpaperBlur" => {
                // 重新打开壁纸时，恢复关闭时释放的折射服务。
                if key == "wallpaperEnabled" && self.settings.bool(key) {
                    self.refresh_glass_material();
                }
                self.load_wallpaper(cx);
            }
            "aiOpsHistoryRetentionDays" | "maxHistorySessions" => {
                let store = self.services.store.clone();
                let days = self.settings.number("aiOpsHistoryRetentionDays") as u32;
                let max = self.settings.number("maxHistorySessions") as usize;
                self.job(
                    move || {
                        store
                            .purge_history(days, max)
                            .map_err(crate::i18n::UiError::from)
                    },
                    |this, result, _| {
                        if let Err(e) = result {
                            this.error = Some(e)
                        }
                    },
                    cx,
                );
            }
            _ => {}
        }
        self.persist_settings(cx);
    }

    pub(crate) fn persist_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_dirty = true;
        self.flush_settings(cx);
        cx.notify();
    }

    pub(crate) fn apply_workbench_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
        if settings.revision < self.settings.revision {
            return;
        }
        let hidden_changed =
            settings.bool("showHiddenFiles") != self.settings.bool("showHiddenFiles");
        if settings.values.get("themeBindings") != self.settings.values.get("themeBindings") {
            self.theme_binding_slot = None;
        }
        self.settings = settings;
        self.sync_directory_estimates(cx);
        self.show_preview = self.settings.bool("showPreviewPanel");
        self.refresh_glass_material();
        self.apply_theme(cx);
        self.load_wallpaper(cx);
        if let Err(error) = crate::views::shortcuts::apply_settings(&self.settings, cx) {
            self.error = Some(crate::i18n::display_error(error));
        }
        if hidden_changed {
            for index in 0..self.tab().panes.len() {
                self.load_pane(index, cx);
            }
        }
        cx.notify();
    }
    fn flush_settings(&mut self, cx: &mut Context<Self>) {
        if self.settings_saving || !self.settings_dirty {
            return;
        }
        self.settings_saving = true;
        self.settings_dirty = false;
        let settings = self.settings.clone();
        let store = self.services.store.clone();
        let revision = settings.revision;
        self.job(
            move || {
                store
                    .save_settings(&settings, revision)
                    .map_err(crate::i18n::UiError::from)
            },
            |this, result, cx| {
                this.finish_settings_save(result, cx);
            },
            cx,
        );
    }
    pub(crate) fn finish_settings_save(
        &mut self,
        result: Result<Settings, String>,
        cx: &mut Context<Self>,
    ) {
        self.settings_saving = false;
        match result {
            Ok(saved) => {
                if let Err(error) = crate::views::shortcuts::apply_settings(&saved, cx) {
                    self.error = Some(crate::i18n::display_error(error));
                }
                self.settings.revision = saved.revision;
                self.broadcast_settings(saved, cx);
                self.flush_settings(cx);
            }
            Err(error) => self.error = Some(error),
        }
        self.settle_workbench_settings(cx);
    }
    fn visit_origin(&self) -> Option<PathBuf> {
        if self.page == Page::Files && self.tab().pane().loading == crate::state::LoadState::Ready {
            self.local_directory()
        } else {
            None
        }
    }

    pub fn navigate(&mut self, location: Location, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_plugin_results();
        if let Location::Remote { connection, .. } = &location
            && let Some(config) = self
                .remote_connections
                .iter()
                .find(|config| {
                    config.id == connection.0
                        && config.protocol == aether_core::remote::RemoteProtocol::Smb
                })
                .cloned()
        {
            self.reconnect_smb(config, window, cx);
            return;
        }
        let origin = self.visit_origin();
        self.tab_mut().navigate(location, false); // history is appended explicitly below
        let location = self.tab().pane().location.clone();
        self.tab_mut().browser_mut().record(location.clone());
        self.display_location(&location, origin, window, cx);
    }
    pub fn navigate_history(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let origin = self.visit_origin();
        let tab = self.tab_mut();
        let browser = tab.browser_mut();
        let Some(location) = browser.navigation.step(delta).cloned() else {
            return;
        };
        tab.navigate(location.clone(), false);
        self.dismiss_plugin_results();
        self.display_location(&location, origin, window, cx);
    }
    pub(crate) fn display_location(
        &mut self,
        location: &Location,
        origin: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.path_editing = false;
        self.page = Page::Files;
        self.preview_attachment = None;
        self.native_preview = None;
        self.preview_details = None;
        self.preview_generation += 1;
        self.preview_text = None;
        self.path_input.update(cx, |state, cx| {
            state.set_value(location_display(location), window, cx)
        });
        self.load_visit(origin, cx);
        cx.notify();
    }
    pub fn select_entry(
        &mut self,
        pane_index: usize,
        key: EntryKey,
        command: bool,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_file_pane(pane_index, window, cx);
        let pane = self.tab_mut().pane_mut();
        pane.tree.focus = None;
        pane.selection
            .click(key, &pane.projected.keys, command, shift);
        self.focus.focus(window, cx);
        self.load_preview(window, cx);
        cx.notify();
    }
    pub fn activate_entry(
        &mut self,
        pane_index: usize,
        entry: FileEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_file_pane(pane_index, window, cx);
        if entry.is_dir {
            if self.tab().mode() == ViewMode::Columns {
                let origin = self.visit_origin();
                let tab = self.tab_mut();
                tab.expand_column(pane_index, entry.key.0);
                self.load_visit(origin, cx);
            } else {
                self.navigate(entry.key.0, window, cx);
            }
        } else if matches!(entry.key.0, Location::Snapshot(_)) {
            self.show_preview = true;
            self.load_preview(window, cx);
            cx.notify();
        } else if entry.capabilities.open {
            let location = entry.key.0.clone();
            let path = entry.path;
            self.job(
                move || workspace::open(&path).map_err(crate::i18n::UiError::from),
                move |this, result, cx| match result {
                    Ok(()) => this.remember_recent(location, cx),
                    Err(error) => this.error = Some(error),
                },
                cx,
            );
        }
    }
    pub fn open_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(entry) = self.selected().into_iter().next() {
            self.activate_entry(self.tab().active_pane(), entry, window, cx);
        }
    }
    pub fn new_tab(&mut self, location: Location, window: &mut Window, cx: &mut Context<Self>) {
        self.insert_tab(Tab::new(location), window, cx);
        let pane = self.tab_mut().pane_mut();
        pane.visit_pending = matches!(pane.location, Location::Local(_))
            .then_some(crate::state::DirectoryVisit { origin: None });
    }
    pub(crate) fn insert_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_plugin_results();
        crate::state::tab_transfer::suspend(self.tab_mut());
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
        self.scroll_active_tab();
        self.page = Page::Files;
        self.search_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.load_active(cx);
    }
    pub fn close_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            self.close_dialog(window, cx);
            return;
        }
        self.path_editing = false;
        self.record_closed_tab(cx);
        if self.tabs.len() == 1 {
            window.remove_window();
        } else {
            self.tabs.remove(self.active_tab);
            self.active_tab = self.active_tab.min(self.tabs.len() - 1);
            self.activate_tab(self.active_tab, window, cx);
        }
    }

    /// The single history owner for user-initiated closes. Transfers and
    /// window teardown never reach this method.
    fn record_closed_tab(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        if cx.try_global::<ClosedTabs>().is_none() {
            cx.set_global(ClosedTabs::default());
        }
        cx.global_mut::<ClosedTabs>().record(&self.paths.data, tab);
    }
    pub fn set_view(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.tab_mut().set_mode(mode);
        self.pointer.marquee = None;
        cx.notify();
    }
    pub fn toggle_dual(&mut self, cx: &mut Context<Self>) {
        let shell = self.appearance.skin.layout.shell;
        for pane in self.tab_mut().toggle_layout(shell) {
            self.load_pane(pane, cx);
        }
        self.pointer.marquee = None;
        cx.notify();
    }
    pub fn show_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        self.remote_draft.invalidate();
        self.smb_connecting = false;
        self.assets.dialog_scroll.set_offset(Point::default());
        let selected = self.selected();
        let unavailable = match dialog {
            Dialog::Rename => {
                selected.len() != 1 || selected.iter().any(|e| !e.capabilities.rename)
            }
            Dialog::Compress => {
                selected.is_empty() || selected.iter().any(|e| !e.capabilities.copy)
            }
            _ => false,
        };
        if unavailable {
            return;
        }
        self.clipboard_snapshot = None;
        self.operation_generation = self.operation_generation.wrapping_add(1);
        self.dialog_selection = selected;
        self.dialog_location = Some(self.tab().pane().location.clone());
        self.text_file_draft = None;
        self.dialog = Some(dialog);
        if dialog == Dialog::Remote {
            self.reset_remote_form(window, cx);
            self.assets
                .remote_history_scroll
                .set_offset(Point::default());
            self.form["remote-search"].update(cx, |input, cx| input.set_value("", window, cx));
            if !self.remote_connections.is_empty() {
                self.remote_editor = crate::views::dialogs::RemoteEditor::List;
            }
        }
        if dialog == Dialog::AI {
            self.invalidate_ai();
            self.ai_settings.input_resize = None;
            self.ai_settings.scope = crate::views::ai_settings::Scope::Organize;
            self.form["smart-query"].update(cx, |input, cx| input.set_value("", window, cx));
            self.form["organize-rule"].update(cx, |input, cx| input.set_value("", window, cx));
            self.ai_settings.history = false;
        }
        if dialog == Dialog::Provider {
            self.provider_editing = None;
            self.form["provider-name"].update(cx, |input, cx| input.set_value("", window, cx));
            self.start_provider_draft(aether_core::ai::ProviderKind::Ollama, window, cx);
        }
        self.dialog_error = None;
        self.dialog_busy = false;
        self.archive_ui.manual = None;
        if dialog == Dialog::Compress {
            match self.services.plugins.archive_encoder() {
                Ok(encoder) => self.archive_ui.manual = Some(Arc::new(encoder)),
                Err(error) => self.dialog_error = Some(crate::i18n::app_error(&error)),
            }
        }
        let name = self.operation_default_name(dialog);
        self.form["name"].update(cx, |s, cx| s.set_value(name, window, cx));
        if dialog == Dialog::AI {
            self.open_organizer(cx);
        }
        cx.notify();
    }
    pub fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog == Some(Dialog::TabGroup) {
            self.cancel_tab_group_edit();
        }
        if self.dialog == Some(Dialog::Remote)
            && (self.smb_connecting || self.remote_draft.can_close())
        {
            self.remote_draft.invalidate();
            self.dialog_busy = false;
            self.smb_connecting = false;
        }
        if self.dialog == Some(Dialog::PermanentDelete) {
            self.deletion_cancel.cancel();
            self.dialog_busy = false;
        }
        if self.dialog == Some(Dialog::FileTrays) && !self.dialog_busy {
            self.file_trays.close();
        }
        if self.dialog == Some(Dialog::QuickJump) {
            self.quick_jump.close();
        }
        if self.dialog == Some(Dialog::Provider) && !self.dialog_busy {
            self.provider_picker.invalidate();
        }
        if self.dialog == Some(Dialog::TransferTarget) {
            self.transfer_target.close();
            self.operation_plan = None;
            self.pending_operation = None;
            self.dialog_busy = false;
        }
        if self.dialog_busy {
            if matches!(self.dialog, Some(Dialog::AI | Dialog::RenameReview)) {
                if self.ai_settings.committing {
                    return;
                }
                self.ai_cancel.cancel();
                self.ai_generation += 1;
                self.dialog_busy = false;
            } else {
                return;
            }
        }
        if matches!(self.dialog, Some(Dialog::AI | Dialog::RenameReview)) {
            self.invalidate_ai();
            self.release_organizer();
            self.ai_settings.input_resize = None;
        }
        if self.dialog == Some(Dialog::Remote) {
            self.reset_remote_form(window, cx);
        }
        self.dialog = None;
        self.plugin_workbench.review = None;
        self.archive_ui.manual = None;
        self.pending_volume_eject = None;
        self.pending_history_delete = None;
        self.text_file_draft = None;
        self.dialog_error = None;
        self.clipboard_snapshot = None;
        self.operation_plan = None;
        self.pending_operation = None;
        self.operation_generation = self.operation_generation.wrapping_add(1);
        if self.page == Page::Files {
            self.focus.focus(window, cx);
        } else {
            self.workspace_focus.focus(window, cx);
        }
        cx.notify();
    }
    pub fn input(&self, name: &'static str, cx: &App) -> String {
        if name == "instruction" {
            return self.active_instruction().read(cx).value().to_string();
        }
        self.form[name].read(cx).value().to_string()
    }
    fn clear_file_preview(&mut self) {
        self.preview_sizes.clear();
        self.preview_attachment = None;
        self.native_preview = None;
        self.preview_generation += 1;
        self.preview_text = None;
    }
    pub fn load_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_file_preview();
        if !self.show_preview {
            return;
        }
        let Some(entry) = self.tab().pane().single_selected().cloned() else {
            return;
        };
        if !entry.capabilities.preview {
            return;
        }
        let generation = self.preview_generation;
        let ext = entry
            .path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_lowercase();
        let native_kind = match ext.as_str() {
            "pdf" => Some(aether_platform::preview::PreviewKind::Pdf),
            "mp4" | "mov" | "m4v" | "mp3" | "m4a" | "wav" => {
                Some(aether_platform::preview::PreviewKind::Media)
            }
            "png" | "jpg" | "jpeg" | "gif" | "heic" | "webp" | "tiff" => {
                Some(aether_platform::preview::PreviewKind::QuickLook)
            }
            _ => None,
        };
        if let Some(kind) = native_kind.filter(|_| aether_platform::preview::supports_embedded()) {
            match aether_platform::preview::NativePreview::load(&entry.path, kind) {
                Ok(preview) => {
                    if let Some(pointer) = std::ptr::NonNull::new(preview.view_ptr()) {
                        // SAFETY: platform owns a fresh main-thread NSView. GPUI retains it;
                        // both handles remain in this window and are dropped on selection change.
                        match unsafe { NativeView::new(pointer, window, cx) } {
                            Ok(attachment) => {
                                self.preview_attachment = Some(attachment);
                                self.native_preview = Some(preview);
                            }
                            Err(error) => {
                                self.preview_text = Some(crate::i18n::display_error(error))
                            }
                        }
                    }
                }
                Err(error) => self.preview_text = Some(crate::i18n::display_error(error)),
            }
        }
        if [
            "txt", "md", "rs", "json", "toml", "csv", "log", "ts", "js", "css", "html", "yaml",
            "yml", "xml", "py", "jsx", "tsx", "jsonc", "sh", "swift", "c", "cpp", "h", "go",
            "java",
        ]
        .contains(&ext.as_str())
        {
            let path = entry.path;
            self.job(
                move || {
                    aether_core::fs::read_text_preview(&path, &aether_core::CancelToken::new())
                        .map_err(crate::i18n::UiError::from)
                },
                move |this, result, _| {
                    if this.preview_generation == generation {
                        this.preview_text = Some(match result {
                            Ok(preview) => {
                                if preview.truncated {
                                    format!(
                                        "{}\n\n{}",
                                        preview.text,
                                        this.t("… 预览已截断", "… Preview truncated")
                                    )
                                } else {
                                    preview.text
                                }
                            }
                            Err(error) => error,
                        });
                    }
                },
                cx,
            );
        }
    }
    pub(crate) fn scroll_focused_into_view(&self) {
        let pane = self.tab().pane();
        if self.tab().mode() == ViewMode::List {
            if let Some(row) = pane
                .tree
                .focus
                .as_ref()
                .or(pane.selection.focused.as_ref())
                .and_then(|key| pane.list_position(key))
            {
                pane.scroll.scroll_to_item(row, ScrollStrategy::Top);
            }
            return;
        }
        let Some(key) = &pane.selection.focused else {
            return;
        };
        let Some(index) = pane
            .projected
            .keys
            .iter()
            .position(|candidate| candidate == key)
        else {
            return;
        };
        if pane.uses_grouped_grid() {
            if let Some(position) = pane.grid_layout.as_ref().unwrap().positions.get(index) {
                pane.grouped_grid_scroll.scroll_to_reveal_item(position.row);
            }
            return;
        }
        let row = if self.tab().mode() == ViewMode::Grid {
            index / self.tab().pane().scroll_columns.max(1)
        } else {
            pane.projected.rows.iter().position(|row| matches!(row, projection::Row::Entry(entry) if &pane.entries[*entry].key == key)).unwrap_or(index)
        };
        pane.scroll.scroll_to_item(row, ScrollStrategy::Top);
    }
}
pub fn location_display(location: &Location) -> String {
    match location {
        Location::Snapshot(_) => location.display(),
        Location::Local(path) => path.to_string_lossy().into_owned(),
        Location::Remote { path, .. } => path.clone(),
        Location::Collection(collection) => match collection {
            CollectionId::Favorites => "收藏",
            CollectionId::Recent => "最近使用",
            CollectionId::Tag(_) => "标签",
        }
        .into(),
    }
}
pub fn run() -> anyhow::Result<()> {
    let paths = AppPaths::discover()?;
    // Windows 没有交互测试驱动。必须在打开数据库或独立恢复窗口之前拒绝请求。
    #[cfg(all(feature = "visual-test", windows))]
    if std::env::args_os().any(|arg| arg == "--ui-smoke") {
        crate::ui_test::runner::fixture(&paths)?;
    }
    if let Some(repair) = aether_core::Store::inspect_startup(&paths.database)? {
        return plugin_recovery::run(repair);
    }
    let diagnostics = crate::views::settings::diagnostics::Diagnostics::startup(&paths);
    let services = AppServices::new(&paths)?;
    let mut arguments = std::env::args_os().skip(1);
    let mut explicit = None;
    while let Some(argument) = arguments.next() {
        if argument == "--open" {
            explicit = arguments.next().map(PathBuf::from);
        } else if argument == "--capture"
            || argument == "--capture-page"
            || argument == "--capture-mode"
            || argument == "--ui-smoke"
        {
            let _ = arguments.next();
        } else if !argument.to_string_lossy().starts_with("--") {
            explicit = Some(PathBuf::from(argument));
        }
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    if argument_value("--ui-smoke").is_some() {
        explicit = crate::ui_test::runner::fixture(&paths)?.or(explicit);
    }
    let saved = startup_workset(&services.startup_settings, explicit.is_some());
    let start_home = explicit.is_none()
        && services.startup_settings.string("defaultHomePath") == "aether://home";
    let location = explicit.map(Location::Local).unwrap_or_else(|| {
        if start_home {
            return Location::Local(paths.home.clone());
        }
        services
            .startup_settings
            .local_path("defaultHomePath")
            .map(Location::Local)
            .unwrap_or(Location::Collection(CollectionId::Favorites))
    });
    startup_trace("runtime initialized");
    gpui_kit::application()
        .with_assets(Assets::new())
        .run(move |cx| {
            startup_trace("application callback entered");
            cx.set_global(diagnostics);
            cx.set_global(crate::services::SharedServices(services.clone()));
            gpui_kit::init(cx);
            gpui_kit_material::init(cx);
            theme::init(
                theme::DEFAULT_SEED,
                false,
                Some(".AppleSystemUIFont".into()),
                cx,
            );
            register_keymap(cx);
            crate::views::native::install(services.clone(), paths.clone(), cx);
            cx.on_action(|_: &Quit, cx| {
                if cx.windows().is_empty() {
                    crate::views::native::quit_after_cleanup(cx);
                }
            });
            let result = if let Some(saved) = saved {
                let settings = services.startup_settings.clone();
                let main = Location::Local(saved.panes[0].tabs[saved.panes[0].active].path.clone());
                create_window_with_settings(services, paths, main, None, true, Some(settings), cx)
                    .and_then(|(handle, entity)| {
                        handle.update(cx, |_, window, cx| {
                            entity.update(cx, |this, cx| {
                                this.tabs[0] = Tab::from_workset(&saved, this.shell());
                                this.resume_tab(window, cx);
                            });
                        })
                    })
            } else if start_home {
                open_home_window(services, paths, location, cx)
            } else {
                open_window(services, paths, location, cx)
            };
            if let Err(error) = result {
                eprintln!("{error}");
                cx.quit();
                return;
            }
            if !crate::ui_test::is_running_smoke() {
                cx.activate(true);
            }
        });
    Ok(())
}
fn startup_workset(
    settings: &Settings,
    explicit: bool,
) -> Option<aether_core::settings::worksets::Workset> {
    use aether_core::{
        settings::worksets,
        skin_plugins::{Shell, SkinRegistry},
    };
    if explicit
        || !settings.values.contains_key("savedWorksets")
        || SkinRegistry::from_settings(settings)
            .current()
            .contributes
            .skin
            .layout
            .shell
            != Shell::Workset
    {
        return None;
    }
    worksets::saved(settings).into_iter().next()
}

pub fn register_keymap(cx: &mut App) {
    crate::views::shortcuts::register(cx);
}
pub fn open_window(
    services: Arc<AppServices>,
    paths: AppPaths,
    location: Location,
    cx: &mut App,
) -> anyhow::Result<()> {
    create_window(services, paths, location, None, true, cx).map(|_| ())
}
pub(crate) fn open_home_window(
    services: Arc<AppServices>,
    paths: AppPaths,
    location: Location,
    cx: &mut App,
) -> anyhow::Result<()> {
    let (handle, entity) = create_window(services, paths, location, None, true, cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_home(window, cx))
    })?;
    Ok(())
}
pub(crate) fn open_default_window(
    services: Arc<AppServices>,
    paths: AppPaths,
    cx: &mut App,
) -> anyhow::Result<()> {
    let settings = services.store.load_settings()?;
    if settings.string("defaultHomePath") == "aether://home" {
        let location = Location::Local(paths.home.clone());
        open_home_window(services, paths, location, cx)
    } else {
        let location = settings
            .local_path("defaultHomePath")
            .map(Location::Local)
            .unwrap_or(Location::Collection(CollectionId::Favorites));
        open_window(services, paths, location, cx)
    }
}
pub(crate) fn create_window(
    services: Arc<AppServices>,
    paths: AppPaths,
    location: Location,
    placement: Option<Bounds<Pixels>>,
    show: bool,
    cx: &mut App,
) -> anyhow::Result<(AnyWindowHandle, Entity<Explorer>)> {
    create_window_with_settings(services, paths, location, placement, show, None, cx)
}
pub(crate) fn create_window_with_settings(
    services: Arc<AppServices>,
    paths: AppPaths,
    location: Location,
    placement: Option<Bounds<Pixels>>,
    show: bool,
    initial_settings: Option<Settings>,
    cx: &mut App,
) -> anyhow::Result<(AnyWindowHandle, Entity<Explorer>)> {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    if placement.is_some()
        && (crate::ui_test::is_running_smoke()
            || std::env::var("AETHER_GLASS_REGRESSION").as_deref() == Ok("tab-windows"))
        && crate::ui_test::FAIL_NEXT_TAB_WINDOW.with(|flag| flag.replace(false))
    {
        anyhow::bail!("Injected tab-window creation failure");
    }
    let placement = placement.or_else(|| {
        if show && cx.windows().is_empty() && window_geometry::enabled() {
            window_geometry::restore(&services.startup_settings, cx)
        } else {
            None
        }
    });
    let (handle, entity) = crate::ui_test::open_window(
        WindowOptions {
            // macOS headless mode only changes Dock policy; hidden smoke windows
            // also keep real desktop pointer/key events out of synthetic input.
            show: show && !crate::ui_test::is_running_smoke(),
            focus: show && !crate::ui_test::is_running_smoke(),
            window_bounds: Some(WindowBounds::Windowed(
                placement.unwrap_or_else(|| Bounds::centered(None, size(px(1200.), px(800.)), cx)),
            )),
            window_min_size: Some(size(px(900.), px(600.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Aether Explorer".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.), px(16.))),
            }),
            app_owns_titlebar_drag: true,
            #[cfg(target_os = "windows")]
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("com.aether.explorer.gpui".into()),
            ..Default::default()
        },
        cx,
        move |window, cx| {
            cx.new(|cx| match initial_settings {
                Some(settings) => Explorer::new_with_settings(
                    services,
                    paths,
                    location,
                    Some(settings),
                    window,
                    cx,
                ),
                None => Explorer::new(services, paths, location, window, cx),
            })
        },
    )?;
    startup_trace("native window created");
    crate::views::native::register_window(handle, &entity, cx);
    #[cfg(feature = "visual-test")]
    if let Some(path) = argument_value("--ui-smoke") {
        crate::ui_test::runner::install(handle, entity.clone(), path.into(), cx);
    }
    #[cfg(feature = "visual-test")]
    if let Some(path) = argument_value("--capture") {
        let entity = entity.clone();
        let capture_path = PathBuf::from(path);
        let page = argument_value("--capture-page");
        let mode = argument_value("--capture-mode");
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(900))
                .await;
            entity.update(cx, |this, cx| {
                if let Some(page) = page {
                    this.page = match page.as_str() {
                        "home" => Page::Home,
                        "settings" => Page::Settings,
                        "history" => Page::History,
                        "storage" => Page::Storage,
                        _ => Page::Files,
                    };
                }
                if let Some(mode) = mode {
                    if mode == "dual" {
                        this.toggle_dual(cx);
                    } else {
                        let mode = match mode.as_str() {
                            "grid" => ViewMode::Grid,
                            "columns" => ViewMode::Columns,
                            _ => ViewMode::List,
                        };
                        this.set_view(mode, cx);
                    }
                }
                cx.notify();
            });
            if let Err(error) = crate::ui_test::settle_capture(handle, &entity, cx).await {
                eprintln!("AETHER_CAPTURE_ERROR {error}");
                cx.update(crate::views::native::quit_after_cleanup);
                return;
            }
            let result = handle.update(cx, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.render_to_image()
            });
            match result {
                Ok(Ok(image)) => match image.save(&capture_path) {
                    Ok(()) => eprintln!("AETHER_CAPTURE {}", capture_path.display()),
                    Err(error) => eprintln!("AETHER_CAPTURE_ERROR {error}"),
                },
                Ok(Err(error)) | Err(error) => eprintln!("AETHER_CAPTURE_ERROR {error}"),
            }
            cx.update(crate::views::native::quit_after_cleanup);
        })
        .detach();
    }
    Ok((handle, entity))
}
pub fn startup_trace(message: &str) {
    if std::env::var_os("AETHER_GPUI_TRACE").is_some() {
        eprintln!("AETHER_STARTUP {message}");
    }
}
#[cfg(feature = "visual-test")]
fn argument_value(name: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == name {
            return args.next();
        }
    }
    None
}

impl Drop for Explorer {
    fn drop(&mut self) {
        // Cancellation must happen before the services field drops its Tokio runtime.
        // A watcher worker waits on its token; relying on Pane field drop deadlocks shutdown.
        for tab in &mut self.tabs {
            for pane in &mut tab.panes {
                pane.estimates = None;
                pane.cancel.cancel();
                pane.watcher_cancel.cancel();
            }
        }
        self.ai_cancel.cancel();
        self.remote_draft.invalidate();
        self.preview_attachment = None;
        self.deletion_cancel.cancel();
        self.native_preview = None;
    }
}

#[cfg(test)]
mod startup_tests {
    use super::{Settings, startup_workset};
    #[test]
    fn saved_workset_only_on_implicit_workset_startup() {
        use aether_core::skin_plugins::SkinRegistry;
        use serde_json::json;
        let mut settings = Settings::default();
        let path = std::env::temp_dir();
        let row =
            |name: &str| json!({"name":name,"paths":[path,path,path],"active":1,"mainPercent":60});
        settings
            .set("savedWorksets", json!([row("new"), row("old")]))
            .unwrap();
        assert!(startup_workset(&settings, false).is_none());
        let mut skins = SkinRegistry::default();
        skins
            .install(include_bytes!("../../../plugins/skins/zhuxu.json"))
            .unwrap();
        skins.select("new.zhuxu").unwrap();
        settings.set("skinPlugins", json!(skins)).unwrap();
        assert!(startup_workset(&settings, true).is_none());
        assert_eq!(startup_workset(&settings, false).unwrap().name, "new");
        settings.set("savedWorksets", json!([])).unwrap();
        assert!(startup_workset(&settings, false).is_none());
    }
}
