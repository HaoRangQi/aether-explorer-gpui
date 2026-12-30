//! 目录工具仅使用本地文件服务；预检结果与当前选择绑定，绝不交给模型。
use super::{search::Query, *};
use aether_core::{
    EntryKey, Location,
    folder_tools::{self, Difference, Report},
    operations::OperationPlan,
    settings::smart_folders::{self, SmartFolder},
};
use std::{collections::BTreeSet, sync::Arc};
mod ui;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tool {
    #[default]
    Compare,
    Duplicates,
    Search,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Area {
    #[default]
    Current,
    Open,
    Home,
    Saved,
}

#[derive(Default)]
pub(super) struct Browser {
    tool: Tool,
    area: Area,
    folders: Vec<PathBuf>,
    target: usize,
    reverse: bool,
    saved: Option<SmartFolder>,
    report: Option<Arc<Report>>,
    selected: BTreeSet<usize>,
    plan: Option<OperationPlan>,
    offset: usize,
    detail: Option<usize>,
    removing: Option<SmartFolder>,
}
impl Browser {
    pub(super) fn clear_review(&mut self) {
        self.plan = None;
    }
    fn reset(&mut self) {
        self.report = None;
        self.selected.clear();
        self.clear_review();
        self.offset = 0;
        self.detail = None;
        self.removing = None;
    }
    fn roots(&self, home: &std::path::Path) -> Vec<PathBuf> {
        if self.tool == Tool::Compare {
            let Some(target) = self.folders.get(self.target) else {
                return vec![];
            };
            let mut pair = vec![self.folders[0].clone(), target.clone()];
            if self.reverse {
                pair.reverse();
            }
            return pair;
        }
        match self.area {
            Area::Current => self.folders.first().cloned().into_iter().collect(),
            Area::Open => self.folders.clone(),
            Area::Home => vec![home.to_owned()],
            Area::Saved => self
                .saved
                .as_ref()
                .map(|s| s.roots.clone())
                .unwrap_or_default(),
        }
    }
    fn replacements(&self) -> usize {
        self.report.as_ref().map_or(0, |r| {
            self.selected
                .iter()
                .filter(|&&i| r.rows()[i].kind == Difference::Changed)
                .count()
        })
    }
}

impl Explorer {
    pub(super) fn open_folder_tools(&mut self) {
        let mut folders = Vec::new();
        if let Some(root) = self.organize_root().filter(|_| !self.tab().home) {
            folders.push(root);
            for &browser in self.tab().visible_browsers() {
                let pane = &self.tab().panes[self.tab().pane_for_browser(browser)];
                if let Location::Local(path) = &pane.location
                    && !folders.contains(path)
                {
                    folders.push(path.clone());
                }
            }
        }
        self.ai_settings.folders = Browser {
            tool: if folders.len() > 1 {
                Tool::Compare
            } else {
                Tool::Search
            },
            target: 1,
            folders,
            ..Default::default()
        };
    }
    fn folder_settings(&self, cx: &App) -> SmartFolder {
        let browser = &self.ai_settings.folders;
        let hidden = browser
            .saved
            .as_ref()
            .filter(|_| browser.area == Area::Saved)
            .map_or(self.settings.bool("showHiddenFiles"), |s| s.hidden);
        SmartFolder {
            query: self.input("smart-query", cx).trim().into(),
            roots: browser.roots(&self.paths.home),
            hidden,
        }
    }
    fn reset_folder_results(&mut self, cx: &mut Context<Self>) {
        self.invalidate_ai();
        self.ai_settings.folders.reset();
        self.assets.dialog_scroll.set_offset(Point::default());
        cx.notify();
    }
    pub(super) fn folder_query_changed(&mut self, cx: &mut Context<Self>) {
        if self.ai_settings.folders.tool == Tool::Search {
            self.reset_folder_results(cx);
        }
    }
    fn save_smart_folder(&mut self, cx: &mut Context<Self>) {
        let search = self.folder_settings(cx);
        let mut folders = smart_folders::saved(&self.settings);
        if !search.valid() || folders.contains(&search) {
            return;
        }
        if folders.len() >= smart_folders::LIMIT {
            self.dialog_error = Some(self.t(
                "最多保存 16 个智能文件夹，请先移除一个。",
                "Remove a smart folder first (16 maximum).",
            ));
        } else {
            folders.insert(0, search);
            self.set_setting("smartFolders", serde_json::json!(folders), cx);
        }
        cx.notify();
    }
    fn remove_smart_folder(&mut self, row: &SmartFolder, cx: &mut Context<Self>) {
        if self.ai_settings.folders.removing.as_ref() == Some(row) {
            let mut saved = smart_folders::saved(&self.settings);
            saved.retain(|other| other != row);
            self.set_setting("smartFolders", serde_json::json!(saved), cx);
            self.ai_settings.folders.removing = None;
        } else {
            self.ai_settings.folders.removing = Some(row.clone());
        }
        cx.notify();
    }
    pub(super) fn can_submit_folders(&self, cx: &App) -> bool {
        let browser = &self.ai_settings.folders;
        let settings = self.folder_settings(cx);
        if settings.roots.is_empty() {
            return false;
        }
        if browser.tool == Tool::Search {
            return settings.valid()
                && Query::parse(&settings.query).is_some_and(|q| q != Query::default());
        }
        browser.report.is_none() || !browser.selected.is_empty()
    }
    pub(crate) fn folder_destructive(&self) -> bool {
        let browser = &self.ai_settings.folders;
        self.ai_settings.scope == Scope::Folders
            && browser.plan.is_some()
            && (browser.tool == Tool::Duplicates || browser.replacements() > 0)
    }
    pub(super) fn folder_submit_label(&self) -> String {
        let browser = &self.ai_settings.folders;
        if browser.report.is_none() || browser.tool == Tool::Search {
            return match browser.tool {
                Tool::Compare => self.t("比较目录", "Compare"),
                Tool::Duplicates => self.t("查找重复文件", "Find duplicates"),
                Tool::Search => self.t("搜索子目录", "Search subfolders"),
            };
        }
        let action = if browser.plan.is_none() {
            self.t("预检", "Review")
        } else if browser.tool == Tool::Duplicates {
            self.t("移到废纸篓", "Move to Trash")
        } else if browser.replacements() > 0 {
            self.t("确认复制与替换", "Copy and replace")
        } else {
            self.t("确认复制", "Confirm copy")
        };
        format!("{action} · {}", browser.selected.len())
    }
    pub(crate) fn submit_folders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_busy || !self.can_submit_folders(cx) {
            return;
        }
        if let Some(plan) = self.ai_settings.folders.plan.take() {
            if self.submit_recorded_plan(plan, None, None, cx) {
                self.close_dialog(window, cx);
            }
            return;
        }
        let state = &self.ai_settings.folders;
        let tool = state.tool;
        if let Some(report) = state.report.as_ref().filter(|_| tool != Tool::Search) {
            let report = report.clone();
            let selected = state.selected.clone();
            self.invalidate_ai();
            self.dialog_busy = true;
            let generation = self.ai_generation;
            let cancel = self.ai_cancel.clone();
            self.job(
                move || Ok(report.prepare(&selected, &cancel)?),
                move |this, result, cx| {
                    if this.ai_generation != generation || this.dialog != Some(Dialog::AI) {
                        return;
                    }
                    this.dialog_busy = false;
                    match result {
                        Ok(plan) => {
                            this.ai_settings.folders.plan = Some(plan);
                            this.ai_settings.folders.offset = 0;
                            this.ai_settings.folders.detail = None;
                            this.assets.dialog_scroll.set_offset(Point::default());
                        }
                        Err(error) => {
                            this.dialog_error = Some(format!(
                                "{} {error}",
                                this.t("预检未通过，请重新扫描。", "Review failed. Scan again.")
                            ));
                            this.ai_settings.folders.reset();
                        }
                    }
                    cx.notify();
                },
                cx,
            );
            return;
        }
        let SmartFolder {
            roots,
            query,
            hidden,
        } = self.folder_settings(cx);
        self.reset_folder_results(cx);
        let filter = Query::parse(&query).unwrap_or_default();
        let generation = self.ai_generation;
        let cancel = self.ai_cancel.clone();
        self.dialog_busy = true;
        self.job(
            move || {
                let today = chrono::Local::now().date_naive();
                Ok(match tool {
                    Tool::Compare => folder_tools::compare(&roots[0], &roots[1], hidden, &cancel)?,
                    Tool::Duplicates => folder_tools::duplicates(&roots, hidden, &cancel)?,
                    Tool::Search => folder_tools::search(&roots, hidden, &cancel, |entry| {
                        filter.matches(entry, today)
                    })?,
                })
            },
            move |this, result, cx| {
                if this.ai_generation != generation || this.dialog != Some(Dialog::AI) {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(report) => this.ai_settings.folders.report = Some(Arc::new(report)),
                    Err(error) => {
                        this.dialog_error = Some(format!(
                            "{} {error}",
                            this.t(
                                "扫描未完成，请检查目录后重试。",
                                "Scan interrupted. Check folders and try again."
                            )
                        ))
                    }
                }
                cx.notify();
            },
            cx,
        );
        cx.notify();
    }
    fn reveal_scan_item(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dir) = path.parent() else { return };
        let mut tab = crate::state::Tab::new(Location::Local(dir.to_owned()));
        let key = EntryKey(Location::Local(path));
        let pane = tab.pane_mut();
        pane.reveal_hidden = self.folder_settings(cx).hidden;
        pane.selection.click(key.clone(), &[], false, false);
        pane.pending_anchor = Some(crate::state::ScrollAnchor { key, offset: 0. });
        self.close_dialog(window, cx);
        self.insert_tab(tab, window, cx);
        self.focus.focus(window, cx);
    }
}
