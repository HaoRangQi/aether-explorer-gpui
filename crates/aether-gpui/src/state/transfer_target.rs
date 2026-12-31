use aether_core::{ObjectIdentity, OperationResult, RequestKey, platform::ClipboardSnapshot};
use std::path::{Path, PathBuf};

mod impact;
pub(crate) use impact::TransferImpact;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TargetOrigin {
    Pane(usize),
    Recent,
    Favorite,
    Open,
    Explicit,
}

#[derive(Clone)]
pub(crate) struct TargetCandidate {
    pub path: PathBuf,
    pub origin: TargetOrigin,
    pub identity: Option<ObjectIdentity>,
    pub historical_identity_missing: bool,
}

impl TargetCandidate {
    pub fn new(path: PathBuf, origin: TargetOrigin) -> Self {
        Self {
            path,
            origin,
            identity: None,
            historical_identity_missing: false,
        }
    }
}

fn source_directory<'a>(mut paths: impl Iterator<Item = &'a Path>) -> Option<&'a Path> {
    let first = paths.next()?.parent()?;
    paths.all(|p| p.parent() == Some(first)).then_some(first)
}

// 从末级向上补到第一个不同的目录；不将显示用的字符串作为路径或身份。
pub(crate) fn directory_names(source: &Path, target: &Path) -> (String, String) {
    let shared = if source == target {
        0
    } else {
        source
            .components()
            .rev()
            .zip(target.components().rev())
            .take_while(|(a, b)| a == b)
            .count()
    };
    let name = |path: &Path| {
        let prefix = path.ancestors().nth(shared + 1);
        prefix
            .and_then(|p| path.strip_prefix(p).ok())
            .unwrap_or(path)
            .display()
            .to_string()
    };
    (name(source), name(target))
}

pub(crate) struct TargetReview {
    pub impact: TransferImpact,
    // 切策略前核对同一批目标，不能把只读统计用的 Skip 计划保存为待执行操作。
    pub destinations: Vec<Option<ObjectIdentity>>,
}

pub(crate) struct TransferDraft {
    pub tray_items: Vec<aether_core::file_trays::FileTrayItem>,
    pub source_directory: Option<PathBuf>,
    pub source_slot: Option<usize>,
    pub sources: Vec<(PathBuf, ObjectIdentity)>,
    pub moving: bool,
    pub candidates: Vec<TargetCandidate>,
    pub target: Option<TargetCandidate>,
    pub query: String,
    pub highlighted: usize,
    pub loading: bool,
    pub creating: bool,
    pub expanded: bool,
    pub conflicts_seen: bool,
    pub review: Option<TargetReview>,
}

#[derive(Default)]
pub(crate) struct TransferTargetState {
    pub session: u64,
    generation: u64,
    pub draft: Option<TransferDraft>,
}

impl TransferTargetState {
    pub fn begin(&mut self, sources: Vec<(PathBuf, ObjectIdentity)>, moving: bool) {
        self.close();
        self.draft = Some(TransferDraft {
            tray_items: Vec::new(),
            source_directory: source_directory(sources.iter().map(|(p, _)| p.as_path()))
                .map(Path::to_owned),
            source_slot: None,
            sources,
            moving,
            candidates: Vec::new(),
            target: None,
            query: String::new(),
            highlighted: 0,
            loading: true,
            creating: false,
            expanded: false,
            conflicts_seen: false,
            review: None,
        });
    }

    pub fn invalidate(&mut self) -> (u64, u64) {
        self.generation = self.generation.wrapping_add(1);
        (self.session, self.generation)
    }

    pub fn accepts(&self, ticket: (u64, u64)) -> bool {
        self.draft.is_some() && ticket == (self.session, self.generation)
    }

    pub fn close(&mut self) {
        self.session = self.session.wrapping_add(1);
        self.generation = self.generation.wrapping_add(1);
        self.draft = None;
    }
}

impl TransferDraft {
    pub fn filtered(&self) -> Vec<usize> {
        let query = self.query.to_lowercase();
        self.candidates
            .iter()
            .enumerate()
            .filter(|(_, item)| item.path.to_string_lossy().to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }
}

pub(crate) fn resolve_path(query: &str, home: &Path) -> Option<PathBuf> {
    if query == "~" {
        return Some(home.to_owned());
    }
    if let Some(rest) = query.strip_prefix("~/") {
        return Some(home.join(rest));
    }
    let path = PathBuf::from(query);
    path.is_absolute().then_some(path)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FileTaskKind {
    #[default]
    Apply,
    Undo,
}

#[derive(Default)]
pub(crate) struct SubmittedFileTask {
    pub undo_session: Option<String>,
    pub clipboard: Option<ClipboardSnapshot>,
    pub created_target: Option<(u64, PathBuf)>,
}

#[derive(Clone)]
pub(crate) struct ResultReveal {
    pub key: RequestKey,
    pub result: OperationResult,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn direction_shows_the_shortest_distinct_folder_names() {
        for (source, target, left, right) in [
            ("/项目/原片", "/交付", "原片", "交付"),
            ("/影棚/甲/照片", "/影棚/乙/照片", "甲/照片", "乙/照片"),
            (
                "/甲/存档/照片",
                "/乙/存档/照片",
                "甲/存档/照片",
                "乙/存档/照片",
            ),
            ("/照片", "/项目/照片", "/照片", "项目/照片"),
            ("/照片", "/照片", "照片", "照片"),
            ("/", "/相册", "/", "相册"),
        ] {
            let names = directory_names(Path::new(source), Path::new(target));
            assert_eq!(names, (left.to_string(), right.to_string()));
        }
    }

    #[test]
    fn mixed_sources_do_not_inherit_the_first_folder() {
        let files = ["/原片/a.jpg", "/原片/b.jpg", "/参考/c.jpg"].map(Path::new);
        assert_eq!(
            source_directory(files[..2].iter().copied()),
            Some(Path::new("/原片"))
        );
        assert_eq!(source_directory(files.into_iter()), None);
        assert_eq!(source_directory(std::iter::empty()), None);
    }

    #[test]
    fn late_preflight_cannot_survive_edit_close_or_reopen() {
        let mut state = TransferTargetState::default();
        state.begin(Vec::new(), false);
        let first = state.invalidate();
        assert!(state.accepts(first));
        let second = state.invalidate();
        assert!(!state.accepts(first));
        assert!(state.accepts(second));
        state.close();
        assert!(!state.accepts(second));
        state.begin(Vec::new(), true);
        assert!(!state.accepts(second));
    }

    #[test]
    fn directory_names_filter_candidates_but_only_explicit_paths_resolve() {
        let home = Path::new("/Users/test");
        assert_eq!(resolve_path("~/合同", home), Some(home.join("合同")));
        assert_eq!(
            resolve_path("/Volumes/Disk", home),
            Some("/Volumes/Disk".into())
        );
        assert_eq!(resolve_path("合同", home), None);
        assert_eq!(resolve_path("$(touch nope)", home), None);
    }

    #[test]
    fn result_request_follows_refresh_but_not_navigation() {
        use crate::state::Tab;
        use aether_core::{Location, TaskState};
        let mut tab = Tab::new(Location::Local("/source".into()));
        let tab_id = tab.id;
        let key = tab.pane_mut().begin(tab_id);
        tab.pane_mut().result_reveal = Some(ResultReveal {
            key,
            result: OperationResult {
                operation_id: "result".into(),
                state: TaskState::Succeeded,
                effects: Vec::new(),
                warnings: Vec::new(),
            },
        });
        let refreshed = tab.pane_mut().begin(tab_id);
        assert_ne!(key.generation, refreshed.generation);
        assert_eq!(tab.pane().result_reveal.as_ref().unwrap().key, refreshed);
        tab.navigate(Location::Local("/elsewhere".into()), true);
        assert!(tab.pane().result_reveal.is_none());
        tab.navigate(Location::Local("/source".into()), true);
        assert!(tab.pane().result_reveal.is_none());
    }
}
