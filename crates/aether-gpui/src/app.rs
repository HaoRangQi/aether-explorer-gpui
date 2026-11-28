use crate::{
    i18n::Language,
    services::AppServices,
    state::{
        LoadState, Page, Tab, ViewMode,
        projection::{self},
    },
    theme,
};
use aether_core::{CancelToken, CollectionId, EntryKey, FileEntry, Location, RequestKey, Settings};
use aether_platform_macos::{AppPaths, workspace};
use gpui_kit::{
    base::input::{InputEvent, InputState},
    prelude::*,
    *,
};
use gpui_kit_material::icons::Assets;
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Instant};

actions!(
    aether,
    [
        NewTab,
        NewWindow,
        CloseTab,
        Quit,
        Refresh,
        Back,
        Forward,
        Parent,
        FocusPath,
        FocusSearch,
        SelectAll,
        CopyFiles,
        CutFiles,
        PasteFiles,
        TrashFiles,
        OpenSelection,
        QuickLook,
        Rename,
        ShowInfo,
        ListMode,
        GridMode,
        ColumnMode,
        ToggleHidden,
        ShowSettings,
        ShowAI,
        ShowHelp,
        Escape
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    NewFolder,
    NewFile,
    Rename,
    Trash,
    AI,
    Remote,
    Help,
    Transfer,
    Provider,
    Tag,
    Compress,
    Extract,
    BackupImport,
    Extension,
    ExtensionRun,
    QuitConfirm,
    DropChoice,
    OpenWith,
}

pub struct Explorer {
    pub services: Arc<AppServices>,
    pub paths: AppPaths,
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub page: Page,
    pub language: Language,
    pub settings: Settings,
    pub settings_section: usize,
    pub focus: FocusHandle,
    pub workspace_focus: FocusHandle,
    pub path_input: Entity<InputState>,
    pub path_editing: bool,
    pub search_input: Entity<InputState>,
    pub form: HashMap<&'static str, Entity<InputState>>,
    pub subscriptions: Vec<Subscription>,
    pub dialog: Option<Dialog>,
    pub dialog_error: Option<String>,
    pub dialog_busy: bool,
    pub notice: Option<String>,
    pub error: Option<String>,
    pub show_preview: bool,
    pub preview_text: Option<String>,
    pub preview_generation: u64,
    pub clipboard: Option<(Vec<PathBuf>, bool)>,
    pub sort_menu: bool,
    pub more_menu: bool,
    pub import_menu: bool,
    pub quick_create_generation: u64,
    pub sidebar_visible: bool,
    pub sidebar: crate::views::chrome::sidebar::SidebarState,
    pub dark: bool,
    pub seed: u32,
    pub list_scroll: UniformListScrollHandle,
    pub typeahead: String,
    pub typeahead_at: Instant,
    pub setting_inputs: HashMap<String, Entity<InputState>>,
    pub setting_subscriptions: HashMap<String, Subscription>,
    pub assets: crate::views::appearance::VisualAssets,
    pub search_generation: u64,
    pub fonts: Vec<String>,
    pub open_with_applications: Vec<workspace::OpenWithApplication>,
    pub operation_plan: Option<aether_core::operations::OperationPlan>,
    pub operation_conflict: bool,
    pub pending_operation: Option<aether_core::operations::FileOperation>,
    pub conflict: aether_core::ConflictStrategy,
    pub volumes: Vec<aether_platform_macos::volumes::VolumeInfo>,
    pub storage_loading: bool,
    pub native_preview: Option<aether_platform_macos::preview::NativePreview>,
    pub preview_attachment: Option<NativeView>,
    pub quick_look_session: Option<aether_platform_macos::preview::QuickLookSession>,
    pub native_clipboard:
        std::rc::Rc<std::cell::RefCell<aether_platform_macos::clipboard::FileClipboard>>,
    pub clipboard_snapshot: Option<aether_core::platform::ClipboardSnapshot>,
    pub dialog_selection: Vec<FileEntry>,
    pub dialog_location: Option<Location>,
    pub history_records: Vec<aether_core::history::HistorySession>,
    pub history_query: aether_core::history::HistoryQuery,
    pub history_loading: bool,
    pub history_expanded: Option<String>,
    pub import_plan: Option<aether_core::import::ImportPlan>,
    pub seen_terminal: std::collections::HashSet<String>,
    pub import_warnings: Vec<String>,
    pub settings_saving: bool,
    pub settings_dirty: bool,
    pub first_render: bool,
    pub ai_plan: Option<aether_core::ai::AiPlan>,
    pub ai_providers: Vec<aether_core::ai::ProviderConfig>,
    pub provider_editing: Option<aether_core::ai::ProviderConfig>,
    pub provider_kind: aether_core::ai::ProviderKind,
    pub provider_clear_secret: bool,
    pub provider_models: Vec<String>,
    pub ai_cancel: aether_core::CancelToken,
    pub ai_generation: u64,
    pub remote_host_key: Option<aether_core::remote::HostKey>,
    pub remote_connections: Vec<aether_core::remote::RemoteConnection>,
    pub extension: crate::views::extensions::ExtensionEditor,
    pub pointer: crate::views::interaction::PointerState,
    pub quit_when_idle: bool,
}
impl Explorer {
    pub fn new(
        services: Arc<AppServices>,
        paths: AppPaths,
        location: Location,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let path_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("输入路径，按回车前往"));
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索当前目录"));
        let mut form = HashMap::new();
        for name in [
            "name",
            "instruction",
            "host",
            "port",
            "username",
            "password",
            "remote-name",
            "remote-path",
            "provider-name",
            "provider-url",
            "provider-model",
            "provider-key",
            "tag",
            "extension-label",
            "extension-terminal",
            "extension-command",
            "extension-url",
        ] {
            form.insert(
                name,
                cx.new(|cx| {
                    InputState::new(window, cx).masked(name == "password" || name == "provider-key")
                }),
            );
        }
        let subscriptions = vec![
            cx.subscribe_in(&path_input, window, |this, input, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let text = input.read(cx).value().to_string();
                    let path = if text == "~" {
                        this.paths.home.clone()
                    } else if let Some(rest) = text.strip_prefix("~/") {
                        this.paths.home.join(rest)
                    } else {
                        PathBuf::from(text)
                    };
                    if path.is_absolute() {
                        this.navigate(Location::Local(path), window, cx);
                        this.focus.focus(window, cx);
                    } else {
                        this.error = Some("请输入绝对路径，或以 ~/ 开头的路径".into());
                        cx.notify();
                    }
                } else if matches!(event, InputEvent::Blur) && this.path_editing {
                    this.path_editing = false;
                    cx.notify();
                }
            }),
            cx.subscribe_in(&search_input, window, |this, input, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.tab_mut().query = input.read(cx).value().to_string();
                    this.schedule_search(cx);
                }
            }),
        ];
        let mut this = Self {
            services,
            paths,
            tabs: vec![Tab::new(location)],
            active_tab: 0,
            page: Page::Files,
            language: Language::Chinese,
            settings: Settings::default(),
            settings_section: 0,
            focus: cx.focus_handle(),
            workspace_focus: cx.focus_handle(),
            path_input,
            path_editing: false,
            search_input,
            form,
            subscriptions,
            dialog: None,
            dialog_error: None,
            dialog_busy: false,
            notice: None,
            error: None,
            show_preview: false,
            preview_text: None,
            preview_generation: 0,
            clipboard: None,
            sort_menu: false,
            more_menu: false,
            import_menu: false,
            quick_create_generation: 0,
            sidebar_visible: true,
            sidebar: Default::default(),
            dark: theme::is_dark(window.appearance()),
            seed: theme::DEFAULT_SEED,
            list_scroll: UniformListScrollHandle::new(),
            typeahead: String::new(),
            typeahead_at: Instant::now(),
            setting_inputs: HashMap::new(),
            setting_subscriptions: HashMap::new(),
            assets: Default::default(),
            search_generation: 0,
            fonts: Vec::new(),
            open_with_applications: Vec::new(),
            operation_plan: None,
            operation_conflict: false,
            pending_operation: None,
            conflict: aether_core::ConflictStrategy::Abort,
            volumes: Vec::new(),
            storage_loading: false,
            native_preview: None,
            preview_attachment: None,
            quick_look_session: None,
            native_clipboard: crate::services::clipboard(),
            clipboard_snapshot: None,
            dialog_selection: Vec::new(),
            dialog_location: None,
            history_records: Vec::new(),
            history_query: Default::default(),
            history_loading: false,
            history_expanded: None,
            import_plan: None,
            seen_terminal: Default::default(),
            import_warnings: Vec::new(),
            settings_saving: false,
            settings_dirty: false,
            first_render: true,
            ai_plan: None,
            ai_providers: Vec::new(),
            provider_editing: None,
            provider_kind: aether_core::ai::ProviderKind::OpenAi,
            provider_clear_secret: false,
            provider_models: Vec::new(),
            ai_cancel: aether_core::CancelToken::new(),
            ai_generation: 0,
            remote_host_key: None,
            remote_connections: Vec::new(),
            extension: Default::default(),
            pointer: Default::default(),
            quit_when_idle: false,
        };
        this.focus.focus(window, cx);
        this.subscriptions
            .push(cx.observe_window_appearance(window, |this, _, cx| {
                if this.settings.string("mode") == "auto" {
                    this.apply_theme(cx);
                }
            }));
        let mut task_events = this.services.task_events.subscribe();
        cx.spawn(async move |this, cx| {
            while task_events.recv().await.is_ok() {
                if this
                    .update(cx, |this, cx| {
                        this.consume_task_events(cx);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        this.bootstrap(cx);
        this.bootstrap_providers(cx);
        this.bootstrap_connections(cx);
        this.refresh_sidebar_tags(cx);
        this.refresh_storage(cx);
        this.load_active(cx);
        this
    }
    pub fn consume_task_events(&mut self, cx: &mut Context<Self>) {
        let mut refresh = false;
        for task in self.services.tasks.snapshot() {
            if task.state.is_terminal() && self.seen_terminal.insert(task.id.clone()) {
                refresh = true;
                if let Some(result) = task.result {
                    if let Some(snapshot) = self.clipboard_snapshot.take() {
                        let moved = result
                            .effects
                            .iter()
                            .filter(|e| e.outcome == aether_core::ItemOutcome::Moved)
                            .filter_map(|e| e.source.clone())
                            .collect::<Vec<_>>();
                        if !moved.is_empty() {
                            let _ = self
                                .native_clipboard
                                .borrow_mut()
                                .consume_moved(&snapshot, &moved);
                        }
                    }
                    let completed = result
                        .effects
                        .iter()
                        .filter(|e| e.outcome.succeeded())
                        .count();
                    let failed = result
                        .effects
                        .iter()
                        .filter(|e| e.outcome == aether_core::ItemOutcome::Failed)
                        .count();
                    self.notice = Some(format!(
                        "操作结束：完成 {completed} 项，失败 {failed} 项。可在操作历史查看详情。"
                    ));
                    if !result.warnings.is_empty() {
                        self.error = Some(
                            result
                                .warnings
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join("；"),
                        );
                    }
                }
            }
        }
        if self.quit_when_idle
            && !crate::views::native::active_tasks(&self.services)
            && !self.settings_saving
        {
            crate::views::native::cancel_window_work(cx);
            cx.quit();
            return;
        }
        if refresh {
            self.load_active(cx);
            if self.page == Page::History {
                self.refresh_history(cx);
            }
        }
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
        work: impl FnOnce() -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, Result<T, String>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let runtime = self.services.clone();
        let task = runtime.runtime.spawn_blocking(work);
        cx.spawn(async move |this, cx| {
            let result = task.await.map_err(|e| e.to_string()).and_then(|x| x);
            let _ = this.update(cx, |this, cx| {
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }
    fn bootstrap(&self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.load_settings().map_err(|e| e.to_string()),
            |this, result, cx| match result {
                Ok(settings) => {
                    this.settings = settings;
                    this.language = if this.settings.string("language") == "en" {
                        Language::English
                    } else {
                        Language::Chinese
                    };
                    this.show_preview = this.settings.bool("showPreviewPanel");
                    this.seed = theme::parse_hex(this.settings.string("accentColor"))
                        .unwrap_or(theme::DEFAULT_SEED);
                    this.apply_theme(cx);
                    this.load_wallpaper(cx);
                    if this.services.recovered_operations > 0 {
                        this.notice = Some(format!(
                            "{} interrupted operations require review in History",
                            this.services.recovered_operations
                        ));
                    }
                }
                Err(e) => this.error = Some(e),
            },
            cx,
        );
    }
    pub fn reload_settings(&mut self, cx: &mut Context<Self>) {
        let store = self.services.store.clone();
        self.job(
            move || store.load_settings().map_err(|e| e.to_string()),
            |this, result, cx| match result {
                Ok(settings) => {
                    this.settings = settings;
                    this.setting_inputs.clear();
                    this.setting_subscriptions.clear();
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
    pub fn apply_theme(&mut self, cx: &mut Context<Self>) {
        self.language = crate::i18n::apply_settings(
            &self.settings,
            &workspace::preferred_languages()
                .ok()
                .and_then(|v| v.into_iter().next())
                .unwrap_or_else(|| "en".into()),
        )
        .unwrap_or_else(|error| {
            self.error = Some(error);
            crate::i18n::current_language()
        });
        crate::views::native::register_menus(cx);
        self.dark = match self.settings.string("mode") {
            "dark" => true,
            "light" => false,
            _ => aether_platform_macos::appearance::system_appearance()
                .map(|s| s.dark)
                .unwrap_or(self.dark),
        };
        self.assets.native_revision = None;
        let family = self.settings.string("fontFamily");
        let family = if family.is_empty() || family == "system" {
            ".AppleSystemUIFont"
        } else {
            family
        };
        theme::apply(
            self.seed,
            self.dark,
            Some(family.to_string().into()),
            &self.settings,
            cx,
        );
        cx.notify();
    }
    pub fn set_setting(&mut self, key: &str, value: Value, cx: &mut Context<Self>) {
        if let Err(error) = self.settings.set(key, value) {
            self.error = Some(error.to_string());
            cx.notify();
            return;
        }
        match key {
            "mode" | "fontFamily" => self.apply_theme(cx),
            key if key.starts_with("color") => self.apply_theme(cx),
            "accentColor" => {
                self.seed = gpui_kit_material::color::dynamic::SeedScheme::parse_hex(
                    self.settings.string("accentColor"),
                )
                .unwrap_or(theme::DEFAULT_SEED);
                self.apply_theme(cx);
            }
            "language" | "languageOptions" | "followSystemLanguage" => self.apply_theme(cx),
            "enableLiquidGlass" | "enableMica" | "transparency" | "blurIntensity" => {
                self.assets.native_revision = None;
            }
            "showPreviewPanel" => {
                self.show_preview = self.settings.bool(key);
                if !self.show_preview {
                    self.preview_attachment = None;
                    self.native_preview = None;
                    self.preview_generation += 1;
                }
            }
            "showHiddenFiles" => self.load_active(cx),
            "wallpaperUrl" | "wallpaperBlur" => self.load_wallpaper(cx),
            "aiOpsHistoryRetentionDays" | "maxHistorySessions" => {
                let store = self.services.store.clone();
                let days = self.settings.number("aiOpsHistoryRetentionDays") as u32;
                let max = self.settings.number("maxHistorySessions") as usize;
                self.job(
                    move || store.purge_history(days, max).map_err(|e| e.to_string()),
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
        self.settings_dirty = true;
        self.flush_settings(cx);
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
                    .map_err(|e| e.to_string())
            },
            |this, result, cx| {
                this.settings_saving = false;
                match result {
                    Ok(saved) => {
                        this.settings.revision = saved.revision;
                        this.flush_settings(cx);
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn navigate(&mut self, location: Location, window: &mut Window, cx: &mut Context<Self>) {
        self.path_editing = false;
        self.page = Page::Files;
        self.preview_attachment = None;
        self.native_preview = None;
        self.preview_generation += 1;
        self.preview_text = None;
        self.tab_mut().navigate(location, false); // history is appended explicitly below
        let location = self.tab().pane().location.clone();
        if matches!(location, Location::Local(_)) {
            self.remember_recent(location.clone(), cx);
        }
        let tab = self.tab_mut();
        if tab.history[tab.history_index] != location {
            tab.history.truncate(tab.history_index + 1);
            tab.history.push(location.clone());
            tab.history_index += 1;
        }
        self.path_input.update(cx, |state, cx| {
            state.set_value(location_display(&location), window, cx)
        });
        self.load_active(cx);
        cx.notify();
    }
    pub fn navigate_history(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let tab = self.tab_mut();
        let index = tab.history_index as isize + delta;
        if index < 0 || index >= tab.history.len() as isize {
            return;
        }
        tab.history_index = index as usize;
        let location = tab.history[tab.history_index].clone();
        tab.navigate(location.clone(), false);
        self.path_input.update(cx, |state, cx| {
            state.set_value(location_display(&location), window, cx)
        });
        self.load_active(cx);
    }
    pub fn load_active(&mut self, cx: &mut Context<Self>) {
        let index = self.tab().active_pane;
        self.load_pane(index, cx);
    }
    pub fn load_pane(&mut self, pane_index: usize, cx: &mut Context<Self>) {
        let tab = self.tab_mut();
        let tab_id = tab.id;
        let pane = &mut tab.panes[pane_index];
        let request = pane.begin(tab_id);
        let location = pane.location.clone();
        let cancel = pane.cancel.clone();
        pane.entries = Arc::new(Vec::new());
        pane.projected = Default::default();
        let hidden = self.settings.bool("showHiddenFiles");
        let store = self.services.store.clone();
        let remote_service = self.services.remote.clone();
        let semaphore = self.services.directory_slots.clone();
        let services = self.services.clone();
        if let Location::Local(path) = &location {
            self.ensure_watcher(pane_index, path.clone(), cx);
            self.load_local_stream(path.clone(), hidden, request, cancel, cx);
            return;
        }
        let task = services.runtime.spawn(async move {
            let _permit = semaphore.acquire_owned().await.map_err(|e| e.to_string())?;
            tokio::task::spawn_blocking(move || match location {
                Location::Local(path) => aether_core::fs::list_directory(&path, hidden, &cancel)
                    .map_err(|e| e.to_string()),
                Location::Collection(collection) => {
                    let locations = store
                        .list_collection(&collection)
                        .map_err(|e| e.to_string())?;
                    let mut entries = Vec::new();
                    for location in locations {
                        cancel.check().map_err(|e| e.to_string())?;
                        if let Location::Local(path) = location
                            && let Ok(entry) = FileEntry::from_path(&path)
                        {
                            entries.push(entry);
                        }
                    }
                    Ok(entries)
                }
                Location::Remote { connection, path } => {
                    let remote = remote_service;
                    let config = remote
                        .connections()
                        .map_err(|e| e.to_string())?
                        .into_iter()
                        .find(|c| c.id == connection.0)
                        .ok_or("连接配置不存在".to_string())?;
                    remote
                        .list(&config, &path, hidden, &cancel)
                        .map(|rows| {
                            rows.into_iter()
                                .map(|row| row.into_file_entry(&connection.0))
                                .collect()
                        })
                        .map_err(|e| e.to_string())
                }
            })
            .await
            .map_err(|e| e.to_string())?
        });
        cx.spawn(async move |this, cx| {
            let result = task.await.map_err(|e| e.to_string()).and_then(|x| x);
            let _ = this.update(cx, |this, cx| this.receive_directory(request, result, cx));
        })
        .detach();
        cx.notify();
    }
    fn ensure_watcher(&mut self, index: usize, path: PathBuf, cx: &mut Context<Self>) {
        if self.tab().panes[index].watching {
            return;
        }
        let tab_id = self.tab().id;
        let pane = &mut self.tab_mut().panes[index];
        pane.watching = true;
        let pane_id = pane.id;
        let cancel = pane.watcher_cancel.clone();
        let watcher = self.services.watcher.clone();
        let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
        let watched_path = path.clone();
        self.services.runtime.spawn_blocking(move || {
            let subscription = match watcher.subscribe(&path) {
                Ok(subscription) => subscription,
                Err(error) => {
                    let _ = sender.blocking_send(Some(error.to_string()));
                    return;
                }
            };
            while !cancel.is_cancelled() {
                match subscription
                    .receiver
                    .recv_timeout(std::time::Duration::from_millis(250))
                {
                    Ok(event) => {
                        let _ = sender.try_send(event.detail);
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(_) => break,
                }
            }
        });
        cx.spawn(async move |this, cx| {
            while let Some(error) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        let Some(tab_index) = this.tabs.iter().position(|tab| tab.id == tab_id)
                        else {
                            return false;
                        };
                        let Some(pane_index) = this.tabs[tab_index].panes.iter().position(|pane| {
                            pane.id == pane_id
                                && pane.location == Location::Local(watched_path.clone())
                        }) else {
                            return false;
                        };
                        if let Some(error) = error {
                            this.error = Some(error);
                            cx.notify();
                            return false;
                        }
                        if this.active_tab == tab_index {
                            this.load_pane(pane_index, cx);
                        }
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
            }
        })
        .detach();
    }
    pub fn activate_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        for pane in &mut self.tab_mut().panes {
            pane.cancel.cancel();
            pane.watcher_cancel.cancel();
            pane.watching = false;
        }
        self.preview_attachment = None;
        self.native_preview = None;
        self.active_tab = index;
        self.page = Page::Files;
        let query = self.tab().query.clone();
        self.search_input
            .update(cx, |state, cx| state.set_value(query, window, cx));
        for pane in &mut self.tab_mut().panes {
            pane.watcher_cancel = CancelToken::new();
        }
        self.load_active(cx);
        cx.notify();
    }
    fn load_local_stream(
        &self,
        path: PathBuf,
        hidden: bool,
        request: RequestKey,
        cancel: aether_core::CancelToken,
        cx: &mut Context<Self>,
    ) {
        let (sender, mut receiver) = tokio::sync::mpsc::channel(8);
        let semaphore = self.services.directory_slots.clone();
        self.services.runtime.spawn(async move {
            let Ok(_permit) = semaphore.acquire_owned().await else {
                return;
            };
            let _ = tokio::task::spawn_blocking(move || {
                aether_core::fs::scan_local_directory(&path, hidden, request, &cancel, |event| {
                    sender.blocking_send(event).is_ok()
                })
            })
            .await;
        });
        cx.spawn(async move |this, cx| {
            while let Some(event) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| this.receive_directory_event(event, cx))
                    .ok()
                    != Some(true)
                {
                    break;
                }
            }
        })
        .detach();
    }
    fn receive_directory_event(
        &mut self,
        event: aether_core::DirectoryEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        use aether_core::DirectoryEvent;
        let request = match &event {
            DirectoryEvent::Batch { request, .. }
            | DirectoryEvent::Finished { request, .. }
            | DirectoryEvent::Failed { request, .. } => *request,
        };
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(request)) else {
            return false;
        };
        let pane = tab
            .panes
            .iter_mut()
            .find(|pane| pane.id == request.pane_id)
            .unwrap();
        let mut project = false;
        match event {
            DirectoryEvent::Batch { entries, .. } => {
                let start = pane.entries.len();
                let query = tab.query.to_lowercase();
                Arc::make_mut(&mut pane.entries).extend(entries);
                for index in start..pane.entries.len() {
                    let entry = &pane.entries[index];
                    if entry.display_name.to_lowercase().contains(&query) {
                        pane.projected
                            .alternating_rows
                            .push(pane.projected.indices.len() % 2 == 1);
                        pane.projected.rows.push(projection::Row::Entry(index));
                        pane.projected.indices.push(index);
                        pane.projected.keys.push(entry.key.clone());
                    }
                }
            }
            DirectoryEvent::Finished { warnings, .. } => {
                pane.loading = if warnings.is_empty() {
                    LoadState::Ready
                } else {
                    LoadState::Partial(
                        warnings
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("；"),
                    )
                };
                project = true;
            }
            DirectoryEvent::Failed { error, .. } => {
                pane.loading = if pane.entries.is_empty() {
                    LoadState::Failed(error.to_string())
                } else {
                    LoadState::Partial(error.to_string())
                };
                project = true;
            }
        }
        if project {
            self.reproject_key(request, cx);
        }
        cx.notify();
        true
    }
    fn receive_directory(
        &mut self,
        request: RequestKey,
        result: Result<Vec<FileEntry>, String>,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.accepts(request)) else {
            return;
        };
        let pane = tab
            .panes
            .iter_mut()
            .find(|p| p.id == request.pane_id)
            .unwrap();
        match result {
            Ok(entries) => {
                pane.entries = Arc::new(entries);
                pane.loading = LoadState::Ready;
            }
            Err(error) => pane.loading = LoadState::Failed(error),
        }
        self.reproject_key(request, cx);
        cx.notify();
    }
    pub fn set_group(&mut self, group: projection::Group, cx: &mut Context<Self>) {
        self.tab_mut().group = group;
        self.sort_menu = false;
        if group != projection::Group::Application {
            self.reproject(cx);
            return;
        }
        let tab = self.tab();
        let pane = tab.pane();
        let request = RequestKey {
            tab_id: tab.id,
            pane_id: pane.id,
            generation: pane.generation,
        };
        let entries = pane.entries.clone();
        cx.spawn(async move |this, cx| {
            let mut names = std::collections::HashMap::new();
            for chunk in entries.chunks(24) {
                let chunk = chunk.to_vec();
                let batch = this
                    .update(cx, |this, _| {
                        if !this.tabs.iter().any(|t| {
                            t.accepts(request) && t.group == projection::Group::Application
                        }) {
                            return None;
                        }
                        Some(
                            chunk
                                .into_iter()
                                .filter(|entry| {
                                    !entry.is_dir && matches!(entry.key.0, Location::Local(_))
                                })
                                .map(|entry| {
                                    let name = aether_platform_macos::workspace::open_with_options(
                                        &entry.path,
                                    )
                                    .ok()
                                    .and_then(|options| {
                                        options.into_iter().find(|app| app.is_default)
                                    })
                                    .map(|app| app.name)
                                    .unwrap_or_else(|| "无默认应用".into());
                                    (entry.key, name)
                                })
                                .collect::<Vec<_>>(),
                        )
                    })
                    .ok()
                    .flatten();
                let Some(batch) = batch else {
                    return;
                };
                names.extend(batch);
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(8))
                    .await;
            }
            let _ = this.update(cx, |this, cx| {
                if let Some(tab) = this
                    .tabs
                    .iter_mut()
                    .find(|t| t.accepts(request) && t.group == projection::Group::Application)
                {
                    let pane = tab
                        .panes
                        .iter_mut()
                        .find(|p| p.id == request.pane_id)
                        .unwrap();
                    pane.projection_metadata.applications = names;
                    this.reproject_key(request, cx);
                }
            });
        })
        .detach();
    }
    pub fn cycle_sort(&mut self, sort: projection::Sort, cx: &mut Context<Self>) {
        let tab = self.tab_mut();
        if tab.sort == sort {
            if tab.descending {
                tab.sort = projection::Sort::Unsorted;
                tab.descending = false;
            } else {
                tab.descending = true;
            }
        } else {
            tab.sort = sort;
            tab.descending = false;
        }
        self.sort_menu = false;
        self.reproject(cx);
    }
    pub fn reproject(&mut self, cx: &mut Context<Self>) {
        let tab = self.tab();
        let pane = tab.pane();
        self.reproject_key(
            RequestKey {
                tab_id: tab.id,
                pane_id: pane.id,
                generation: pane.generation,
            },
            cx,
        );
    }
    fn reproject_key(&self, key: RequestKey, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.iter().find(|t| t.accepts(key)) else {
            return;
        };
        let pane = tab.panes.iter().find(|p| p.id == key.pane_id).unwrap();
        let entries = pane.entries.clone();
        let mut metadata = pane.projection_metadata.clone();
        let store = self.services.store.clone();
        let query = tab.query.clone();
        let sort = tab.sort;
        let group = tab.group;
        let descending = tab.descending;
        let query_copy = query.clone();
        self.job(
            move || {
                if group == projection::Group::Tags {
                    metadata.tags = store.tag_assignments().map_err(|e| e.to_string())?;
                }
                Ok(projection::project_entries_with_metadata(
                    &entries, &query, sort, descending, group, &metadata,
                ))
            },
            move |this, result, _| {
                let Some(tab) = this.tabs.iter_mut().find(|t| {
                    t.accepts(key)
                        && t.query == query_copy
                        && t.sort == sort
                        && t.group == group
                        && t.descending == descending
                }) else {
                    return;
                };
                if let Ok(projected) = result {
                    let pane = tab.panes.iter_mut().find(|p| p.id == key.pane_id).unwrap();
                    pane.selection.retain_visible(&projected.keys);
                    pane.projected = projected;
                }
            },
            cx,
        );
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
        self.tab_mut().active_pane = pane_index;
        let pane = self.tab_mut().pane_mut();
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
        if entry.is_dir {
            if self.tab().mode == ViewMode::Columns {
                let tab = self.tab_mut();
                tab.expand_column(pane_index, entry.key.0);
                self.load_active(cx);
            } else {
                self.navigate(entry.key.0, window, cx);
            }
        } else if entry.capabilities.open {
            let location = entry.key.0.clone();
            let path = entry.path;
            self.job(
                move || workspace::open(&path).map_err(|e| e.to_string()),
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
            self.activate_entry(self.tab().active_pane, entry, window, cx);
        }
    }
    pub fn new_tab(&mut self, location: Location, window: &mut Window, cx: &mut Context<Self>) {
        self.tabs.push(Tab::new(location));
        self.active_tab = self.tabs.len() - 1;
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
        if self.tabs.len() == 1 {
            window.remove_window();
        } else {
            self.tabs.remove(self.active_tab);
            self.active_tab = self.active_tab.min(self.tabs.len() - 1);
            cx.notify();
        }
    }
    pub fn set_view(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.tab_mut().mode = mode;
        if mode != ViewMode::Columns {
            self.tab_mut().panes.truncate(1);
            self.tab_mut().active_pane = 0;
        }
        cx.notify();
    }
    pub fn show_dialog(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.selected();
        let unavailable = match dialog {
            Dialog::Rename => {
                selected.len() != 1 || selected.iter().any(|e| !e.capabilities.rename)
            }
            Dialog::Trash => selected.is_empty() || selected.iter().any(|e| !e.capabilities.trash),
            Dialog::Compress => {
                selected.is_empty() || selected.iter().any(|e| !e.capabilities.copy)
            }
            _ => false,
        };
        if unavailable {
            return;
        }
        self.clipboard_snapshot = None;
        self.dialog_selection = selected;
        self.dialog_location = Some(self.tab().pane().location.clone());
        self.dialog = Some(dialog);
        if dialog == Dialog::AI {
            self.ai_plan = None;
            self.ai_cancel.cancel();
            self.ai_cancel = aether_core::CancelToken::new();
            self.ai_generation += 1;
        }
        if dialog == Dialog::Provider {
            self.provider_editing = None;
            self.provider_clear_secret = false;
            self.provider_models.clear();
            for key in [
                "provider-name",
                "provider-url",
                "provider-model",
                "provider-key",
            ] {
                self.form[key].update(cx, |input, cx| input.set_value("", window, cx));
            }
        }
        self.dialog_error = None;
        self.dialog_busy = false;
        if dialog == Dialog::Rename {
            if let Some(entry) = self.selected().first() {
                let name = entry.display_name.clone();
                self.form["name"].update(cx, |s, cx| s.set_value(name, window, cx));
            }
        } else {
            self.form["name"].update(cx, |s, cx| s.set_value("", window, cx));
        }
        let focus_field = match dialog {
            Dialog::NewFolder | Dialog::NewFile | Dialog::Rename | Dialog::Compress => Some("name"),
            Dialog::AI => Some("instruction"),
            Dialog::Tag => Some("tag"),
            Dialog::Remote => Some("remote-name"),
            Dialog::Provider => Some("provider-name"),
            _ => None,
        };
        if let Some(field) = focus_field {
            cx.on_next_frame(window, move |this, window, cx| {
                if this.dialog == Some(dialog) {
                    let handle = this.form[field].focus_handle(cx).clone();
                    window.defer(cx, move |window, cx| handle.focus(window, cx));
                }
            });
        }
        cx.notify();
    }
    pub fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy {
            if self.dialog == Some(Dialog::AI) {
                self.ai_cancel.cancel();
                self.ai_generation += 1;
                self.dialog_busy = false;
            } else {
                return;
            }
        }
        self.dialog = None;
        self.dialog_error = None;
        self.focus.focus(window, cx);
        cx.notify();
    }
    pub fn input(&self, name: &'static str, cx: &App) -> String {
        self.form[name].read(cx).value().to_string()
    }
    pub fn load_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.preview_attachment = None;
        self.native_preview = None;
        self.preview_generation += 1;
        self.preview_text = None;
        if !self.show_preview {
            return;
        }
        let selected = self.selected();
        if selected.len() != 1 {
            return;
        }
        let entry = selected[0].clone();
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
            "pdf" => Some(aether_platform_macos::preview::PreviewKind::Pdf),
            "mp4" | "mov" | "m4v" | "mp3" | "m4a" | "wav" => {
                Some(aether_platform_macos::preview::PreviewKind::Media)
            }
            "png" | "jpg" | "jpeg" | "gif" | "heic" | "webp" | "tiff" => {
                Some(aether_platform_macos::preview::PreviewKind::QuickLook)
            }
            _ => None,
        };
        if let Some(kind) = native_kind {
            match aether_platform_macos::preview::NativePreview::load(&entry.path, kind) {
                Ok(preview) => {
                    if let Some(pointer) = std::ptr::NonNull::new(preview.view_ptr()) {
                        // SAFETY: platform owns a fresh main-thread NSView. GPUI retains it;
                        // both handles remain in this window and are dropped on selection change.
                        match unsafe { NativeView::new(pointer, window, cx) } {
                            Ok(attachment) => {
                                self.preview_attachment = Some(attachment);
                                self.native_preview = Some(preview);
                            }
                            Err(error) => self.preview_text = Some(error.to_string()),
                        }
                    }
                }
                Err(error) => self.preview_text = Some(error.to_string()),
            }
        }
        if [
            "txt", "md", "rs", "json", "toml", "csv", "log", "ts", "js", "css", "html", "yaml",
            "yml", "xml",
        ]
        .contains(&ext.as_str())
        {
            let path = entry.path;
            self.job(
                move || {
                    aether_core::fs::read_text_preview(&path, &aether_core::CancelToken::new())
                        .map(|p| {
                            if p.truncated {
                                format!("{}\n\n… 预览已截断", p.text)
                            } else {
                                p.text
                            }
                        })
                        .map_err(|e| e.to_string())
                },
                move |this, result, _| {
                    if this.preview_generation == generation {
                        this.preview_text = Some(match result {
                            Ok(text) => text,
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
        let row = if self.tab().mode == ViewMode::Grid {
            index / self.assets.grid_columns.max(1)
        } else {
            pane.projected.rows.iter().position(|row| matches!(row, projection::Row::Entry(entry) if &pane.entries[*entry].key == key)).unwrap_or(index)
        };
        pane.scroll.scroll_to_item(row, ScrollStrategy::Top);
    }
}
pub fn location_display(location: &Location) -> String {
    match location {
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
    #[cfg(feature = "visual-test")]
    if argument_value("--ui-smoke").is_some() {
        explicit = Some(crate::ui_test::runner::fixture(&paths)?);
    }
    let location = explicit.map(Location::Local).unwrap_or_else(|| {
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
                    crate::views::native::cancel_window_work(cx);
                    cx.quit();
                }
            });
            if let Err(error) = open_window(services, paths, location, cx) {
                eprintln!("{error}");
                cx.quit();
            }
            if !crate::ui_test::is_running_smoke() {
                cx.activate(true);
            }
        });
    Ok(())
}
pub fn register_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-n", NewTab, Some("Explorer")),
        KeyBinding::new("cmd-shift-n", NewWindow, Some("Explorer")),
        KeyBinding::new("cmd-w", CloseTab, Some("Explorer")),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-r", Refresh, Some("Explorer")),
        KeyBinding::new("cmd-[", Back, Some("Explorer")),
        KeyBinding::new("cmd-]", Forward, Some("Explorer")),
        KeyBinding::new("cmd-up", Parent, Some("Explorer")),
        KeyBinding::new("cmd-l", FocusPath, Some("Explorer")),
        KeyBinding::new("cmd-f", FocusSearch, Some("Explorer")),
        KeyBinding::new("cmd-a", SelectAll, Some("FilePane")),
        KeyBinding::new("cmd-c", CopyFiles, Some("FilePane")),
        KeyBinding::new("cmd-x", CutFiles, Some("FilePane")),
        KeyBinding::new("cmd-v", PasteFiles, Some("FilePane")),
        KeyBinding::new("cmd-backspace", TrashFiles, Some("FilePane")),
        KeyBinding::new("backspace", TrashFiles, Some("FilePane")),
        KeyBinding::new("enter", OpenSelection, Some("FilePane")),
        KeyBinding::new("f2", Rename, Some("FilePane")),
        KeyBinding::new("space", QuickLook, Some("FilePane")),
        KeyBinding::new("cmd-i", ShowInfo, Some("Explorer")),
        KeyBinding::new("cmd-1", ListMode, Some("Explorer")),
        KeyBinding::new("cmd-2", GridMode, Some("Explorer")),
        KeyBinding::new("cmd-3", ColumnMode, Some("Explorer")),
        KeyBinding::new("cmd-shift-.", ToggleHidden, Some("Explorer")),
        KeyBinding::new("cmd-,", ShowSettings, Some("Explorer")),
        KeyBinding::new("cmd-shift-r", ShowAI, Some("FilePane")),
        KeyBinding::new("escape", Escape, Some("Explorer")),
        KeyBinding::new("shift-/", ShowHelp, Some("FilePane")),
    ]);
    crate::views::shortcuts::register(cx);
}
pub fn open_window(
    services: Arc<AppServices>,
    paths: AppPaths,
    location: Location,
    cx: &mut App,
) -> anyhow::Result<()> {
    let (handle, entity) = gpui_kit::open_window(
        WindowOptions {
            // macOS headless mode only changes Dock policy; hidden smoke windows
            // also keep real desktop pointer/key events out of synthetic input.
            show: !crate::ui_test::is_running_smoke(),
            focus: !crate::ui_test::is_running_smoke(),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.), px(800.)),
                cx,
            ))),
            window_min_size: Some(size(px(900.), px(600.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Aether Explorer".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.), px(16.))),
            }),
            app_id: Some("com.aether.explorer.gpui".into()),
            ..Default::default()
        },
        cx,
        move |window, cx| cx.new(|cx| Explorer::new(services, paths, location, window, cx)),
    )?;
    startup_trace("native window created");
    crate::views::native::register_window(handle, &entity, cx);
    #[cfg(feature = "visual-test")]
    if let Some(path) = argument_value("--ui-smoke") {
        crate::ui_test::runner::install(handle, entity.clone(), path.into(), cx);
    }
    #[cfg(feature = "visual-test")]
    if let Some(path) = argument_value("--capture") {
        let capture_path = PathBuf::from(path);
        let page = argument_value("--capture-page");
        let mode = argument_value("--capture-mode");
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(900))
                .await;
            let _ = entity.update(cx, |this, cx| {
                if let Some(page) = page {
                    this.page = match page.as_str() {
                        "settings" => Page::Settings,
                        "history" => Page::History,
                        "storage" => Page::Storage,
                        _ => Page::Files,
                    };
                }
                if let Some(mode) = mode {
                    this.tab_mut().mode = match mode.as_str() {
                        "grid" => ViewMode::Grid,
                        "columns" => ViewMode::Columns,
                        _ => ViewMode::List,
                    };
                }
                cx.notify();
            });
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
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
            let _ = cx.update(|cx| {
                crate::views::native::cancel_window_work(cx);
                cx.quit();
            });
        })
        .detach();
    }
    #[cfg(not(feature = "visual-test"))]
    let _ = (handle, entity);
    Ok(())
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
        for tab in &self.tabs {
            for pane in &tab.panes {
                pane.cancel.cancel();
                pane.watcher_cancel.cancel();
            }
        }
        self.ai_cancel.cancel();
        self.preview_attachment = None;
        self.native_preview = None;
    }
}
