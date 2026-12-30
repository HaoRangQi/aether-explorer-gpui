use super::*;
use crate::state::categories::{self, Kind};
use aether_core::{
    FileKind, Location,
    ai::{Numbering, SortPreview},
    plans::recipes::{Action, Candidate, Recipe},
};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Sort,
    Rename,
    Recipe,
    Describe,
}

#[derive(Clone)]
pub(super) struct Source {
    pub path: PathBuf,
    pub regular: bool,
    pub symbol: &'static str,
    pub kind_id: &'static str,
    pub identity: Option<aether_core::ObjectIdentity>,
    pub category: Option<String>,
}

impl Source {
    pub(super) fn candidate(&self, root: &std::path::Path) -> Option<Candidate> {
        if !self.regular || self.path.parent() != Some(root) {
            return None;
        }
        Some(Candidate {
            path: self.path.clone(),
            identity: self.identity.clone()?,
            kind: self.kind_id,
            category: self.category.clone(),
        })
    }
}

#[derive(Default)]
pub(super) struct Organizer {
    pub mode: Mode,
    pub display: overview::Display,
    pub from_search: bool,
    pub sources: Vec<Source>,
    pub skipped: Vec<PathBuf>,
    pub collapsed: HashSet<usize>,
    pub show_skipped: bool,
    pub detail: Option<usize>,
    pub editing: Option<usize>,
    pub trash_confirmed: bool,
    pub digits: u8,
    pub reviewed_recipe: Option<Recipe>,
    pub recipe_hit_count: Option<usize>,
    pub recipes_open: bool,
    pub consent: Option<aether_core::ai::ProviderConfig>,
}

impl Organizer {
    pub(super) fn grouping(&self) -> bool {
        self.mode == Mode::Sort
            || (self.mode == Mode::Recipe
                && self
                    .reviewed_recipe
                    .as_ref()
                    .is_some_and(|r| !matches!(r.action, Action::Number { .. })))
    }

    pub(super) fn clear_review(&mut self) {
        self.reviewed_recipe = None;
        self.recipes_open = false;
        self.display = overview::Display::After;
        self.skipped.clear();
        self.collapsed.clear();
        self.show_skipped = false;
        self.detail = None;
        self.editing = None;
        self.trash_confirmed = false;
    }
}

impl Explorer {
    pub(crate) fn open_organizer(&mut self, cx: &mut Context<Self>) {
        self.release_organizer();
        let selected = !self.dialog_selection.is_empty();
        let pane = self.tab().pane();
        if !selected && (self.organize_root().is_none() || self.tab().home) {
            return;
        }
        // 固定打开时的筛选和排序，防止预览期间文件列表刷新扩大发送范围。
        let sources = pane
            .projected
            .indices
            .iter()
            .filter_map(|i| pane.entries.get(*i))
            .filter(|e| {
                e.capabilities.rename && (!selected || pane.selection.targets().contains(&e.key))
            })
            .take(5001)
            .map(|entry| self.organize_source(entry))
            .collect();
        self.ai_settings.organizer.sources = sources;
        self.preview_local_rule(cx);
    }

    pub(super) fn organize_source(&self, entry: &aether_core::FileEntry) -> Source {
        let kind = categories::classify(entry);
        let label = &kind.info().label;
        Source {
            path: entry.path.clone(),
            symbol: label.icon,
            kind_id: label.id,
            identity: entry.identity.clone(),
            regular: entry.kind == FileKind::File && !entry.is_symlink,
            category: (!matches!(kind, Kind::Folders | Kind::Other)
                && !entry.display_name.starts_with('.'))
            .then(|| self.t(label.zh, label.en)),
        }
    }

    pub(crate) fn release_organizer(&mut self) {
        self.ai_settings.folders = Default::default();
        let digits = self.ai_settings.organizer.digits;
        self.ai_settings.search = search::Search::default();
        self.ai_settings.organizer = Organizer {
            digits: if digits == 0 { 3 } else { digits },
            ..Default::default()
        };
    }

    pub(crate) fn organize_root(&self) -> Option<PathBuf> {
        match &self.dialog_location {
            Some(Location::Local(path)) => Some(path.clone()),
            _ => None,
        }
    }

    pub(crate) fn uses_ai_instruction(&self) -> bool {
        match self.ai_settings.scope {
            Scope::Find | Scope::Folders => false,
            Scope::Software => self.ai_settings.quick.is_none() && !self.previewing_settings_undo(),
            Scope::Organize => self.ai_settings.organizer.mode == Mode::Describe,
        }
    }

    pub(crate) fn organize_provider(&self) -> Option<&aether_core::ai::ProviderConfig> {
        let active = self.settings.string("aiActiveProvider");
        self.ai_providers
            .iter()
            .find(|p| p.id == active && p.enabled)
    }

    pub(super) fn choose_rule(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.invalidate_ai();
        self.ai_settings.organizer.mode = mode;
        self.ai_settings.organizer.consent = None;
        self.assets.dialog_scroll.set_offset(Point::default());
        match mode {
            Mode::Sort => self.preview_local_rule(cx),
            Mode::Rename => self.form["organize-prefix"]
                .focus_handle(cx)
                .focus(window, cx),
            Mode::Recipe => {
                self.update_recipe_count(cx);
                self.form["organize-rule"]
                    .focus_handle(cx)
                    .focus(window, cx);
            }
            Mode::Describe => {
                self.bootstrap_providers(cx);
                self.ai_instruction.focus_handle(cx).focus(window, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn numbering_changed(&mut self, cx: &mut Context<Self>) {
        if self.ai_settings.scope == Scope::Organize
            && self.ai_settings.organizer.mode == Mode::Rename
        {
            self.invalidate_ai();
            cx.notify();
        }
    }

    pub(crate) fn organize_trash_count(&self) -> usize {
        self.ai_plan.as_ref().map_or(0, |plan| {
            plan.included_operations()
                .filter(|op| matches!(op, aether_core::ai::AiOperation::Trash { .. }))
                .count()
        })
    }

    pub(super) fn folder_shortcuts(&self) -> bool {
        let state = &self.ai_settings.organizer;
        self.ai_settings.scope == Scope::Organize
            && !state.from_search
            && state.mode != Mode::Describe
            && self.ai_plan.is_none()
            && !self.dialog_selection.is_empty()
            && self.dialog_selection.iter().all(|e| {
                e.is_dir
                    && e.capabilities.copy
                    && e.identity.is_some()
                    && matches!(e.key.0, aether_core::Location::Local(_))
            })
    }

    pub(crate) fn show_smart_submit(&self) -> bool {
        if self.ai_settings.scope == Scope::Folders {
            return true;
        }
        if self.folder_shortcuts() {
            return false;
        }
        let organizer = &self.ai_settings.organizer;
        if self.ai_settings.scope == Scope::Organize && organizer.recipes_open {
            return false;
        }
        if self.ai_settings.scope == Scope::Organize
            && organizer.from_search
            && organizer.sources.is_empty()
        {
            return false;
        }
        !self.ai_settings.history
            && (self.ai_settings.scope != Scope::Software
                || self.ai_settings.quick.is_some()
                || self.ai_settings.preview.is_some()
                || self.dialog_busy
                || self.organize_provider().is_some())
    }

    pub(crate) fn organize_submit_disabled(&self, cx: &App) -> bool {
        if self.dialog == Some(Dialog::RenameReview)
            && self.plugin_workbench.rename_review.is_none()
        {
            return true;
        }
        let state = &self.ai_settings.organizer;
        match self.ai_settings.scope {
            Scope::Software => {
                return self.ai_settings.history
                    || (self.ai_settings.quick.is_none()
                        && self.ai_settings.preview.is_none()
                        && (self.organize_provider().is_none()
                            || self.input("instruction", cx).trim().is_empty()));
            }
            Scope::Find => return !self.ai_settings.search.can_organize(),
            Scope::Folders => return !self.can_submit_folders(cx),
            Scope::Organize => (),
        }
        if state.mode == Mode::Recipe
            && (state.recipes_open
                || !self.recipe_scope_current()
                || (self.ai_plan.is_some() && state.reviewed_recipe != self.input_recipe(cx)))
        {
            return true;
        }
        if let Some(plan) = &self.ai_plan {
            return state.editing.is_some()
                || plan.included_operations().next().is_none()
                || (!state.trash_confirmed && self.organize_trash_count() > 0);
        }
        if state.sources.is_empty() || state.sources.len() > 5000 {
            return true;
        }
        match state.mode {
            Mode::Sort => {
                self.organize_root().is_none()
                    || !state
                        .sources
                        .iter()
                        .any(|s| s.regular && s.category.is_some())
            }
            Mode::Rename => {
                self.input("organize-prefix", cx).trim().is_empty()
                    || !state.sources.iter().any(|s| s.regular)
            }
            Mode::Recipe => {
                self.input_recipe(cx).is_none()
                    || !state
                        .sources
                        .iter()
                        .any(|s| s.regular && s.identity.is_some())
            }
            Mode::Describe => {
                let provider = self.organize_provider();
                provider.is_none()
                    || (self.dialog_selection.is_empty() && state.consent.as_ref() != provider)
                    || self.input("instruction", cx).trim().is_empty()
            }
        }
    }

    pub(crate) fn organize_submit_label(&self) -> String {
        use crate::i18n::tr;
        if self.ai_settings.scope == Scope::Folders {
            return self.folder_submit_label();
        }
        if self.ai_settings.scope == Scope::Find {
            return tr("整理查找结果");
        }
        if let Some(quick) = self.ai_settings.quick {
            return tr(if quick == software::Quick::Plugins {
                "安装与管理插件"
            } else {
                "应用更改"
            });
        }
        if let Some(plan) = &self.ai_plan
            && (plan.is_local() || plan.numbering().is_some())
        {
            let count = plan
                .included_operations()
                .filter(|op| {
                    matches!(
                        op,
                        aether_core::ai::AiOperation::Move { .. }
                            | aether_core::ai::AiOperation::Rename { .. }
                    )
                })
                .count();
            return tr(if self.ai_settings.organizer.grouping() {
                "移动 {count} 个文件"
            } else {
                "重命名 {count} 个文件"
            })
            .replace("{count}", &count.to_string());
        }
        if self.organize_trash_count() > 0 {
            return crate::i18n::tr("执行并移到废纸篓");
        }
        if self.previewing_settings_undo() {
            return tr("确认撤回");
        }
        if self.ai_has_plan() {
            return self.t("确认执行", "Confirm and run");
        }
        if self.uses_ai_instruction() {
            self.t("发送并生成计划", "Send and preview")
        } else {
            self.t("预览变更", "Preview changes")
        }
    }

    pub(crate) fn preview_local_rule(&mut self, cx: &mut Context<Self>) {
        let state = &self.ai_settings.organizer;
        if state.mode == Mode::Describe || self.organize_submit_disabled(cx) {
            return;
        }
        let root = self.organize_root();
        let sort = state.mode == Mode::Sort;
        let recipe = if state.mode == Mode::Recipe {
            let Some(rule) = self.input_recipe(cx) else {
                return;
            };
            Some(rule)
        } else {
            None
        };
        let mut candidates = Vec::new();
        let (mut categories, mut paths, mut skipped) = (Vec::new(), Vec::new(), Vec::new());
        for s in &state.sources {
            if recipe.is_some() {
                if let Some(file) = root.as_deref().and_then(|path| s.candidate(path)) {
                    candidates.push(file);
                } else {
                    skipped.push(s.path.clone());
                }
            } else if sort
                && s.regular
                && let Some(label) = &s.category
                && s.path.parent() == root.as_deref()
            {
                categories.push((s.path.clone(), label.clone()));
            } else if !sort && s.regular {
                paths.push(s.path.clone());
            } else {
                skipped.push(s.path.clone());
            }
        }
        let rule = Numbering {
            prefix: self.input("organize-prefix", cx).trim().to_owned(),
            digits: state.digits,
        };
        let title = if recipe.is_some() {
            self.t("本地规则", "Local rules")
        } else if sort {
            self.t("按类型整理", "Organize by type")
        } else {
            self.t("批量重命名", "Batch rename")
        };
        self.invalidate_ai();
        self.dialog_busy = true;
        let generation = self.ai_generation;
        self.job(
            move || {
                let plan = if let Some(recipe) = &recipe {
                    let Some(root) = root else {
                        return Err("请选择本地目录".into());
                    };
                    let preview = recipe.preview(
                        &root,
                        &candidates,
                        chrono::Local::now().date_naive(),
                        title,
                    )?;
                    skipped.extend(preview.skipped);
                    preview.plan
                } else if sort {
                    let Some(root) = root else {
                        return Err("请选择本地目录".into());
                    };
                    let preview = SortPreview::by_kind(&root, &categories, title)?;
                    skipped.extend(preview.skipped);
                    preview.plan
                } else {
                    rule.preview(&paths, title)?
                };
                Ok((plan, skipped, recipe))
            },
            move |this, result, cx| {
                if this.ai_generation != generation || this.dialog != Some(Dialog::AI) {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok((plan, skipped, recipe)) => {
                        if recipe.is_some()
                            && (!this.recipe_scope_current() || recipe != this.input_recipe(cx))
                        {
                            this.invalidate_ai();
                            cx.notify();
                            return;
                        }
                        this.ai_settings.organizer.reviewed_recipe = recipe;
                        this.ai_settings.organizer.skipped = skipped;
                        this.ai_plan = Some(plan);
                    }
                    Err(message) => this.dialog_error = Some(message),
                }
                cx.notify();
            },
            cx,
        );
    }

    pub(crate) fn apply_organize_edit(&mut self, cx: &mut Context<Self>) {
        if self.dialog_busy {
            return;
        }
        let Some(index) = self.ai_settings.organizer.editing else {
            return;
        };
        let name = self.input("organize-name", cx).trim().to_owned();
        self.revise_review(move |plan| plan.edited(index, name), cx);
    }

    pub(super) fn revise_review(
        &mut self,
        edit: impl FnOnce(&aether_core::ai::AiPlan) -> aether_core::Result<aether_core::ai::AiPlan>
        + Send
        + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_busy {
            return;
        }
        let Some(plan) = self.ai_plan.clone() else {
            return;
        };
        self.ai_settings.organizer.trash_confirmed = false;
        self.dialog_busy = true;
        self.dialog_error = None;
        self.ai_generation += 1;
        let generation = self.ai_generation;
        self.job(
            move || Ok(edit(&plan)?),
            move |this, result, cx| {
                if this.ai_generation != generation
                    || !matches!(this.dialog, Some(Dialog::AI | Dialog::RenameReview))
                {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(plan) => {
                        this.ai_plan = Some(plan);
                        this.ai_settings.organizer.detail = None;
                        this.ai_settings.organizer.collapsed.clear();
                        this.ai_settings.organizer.editing = None;
                    }
                    Err(message) => this.dialog_error = Some(message),
                }
                cx.notify();
            },
            cx,
        );
    }
}
