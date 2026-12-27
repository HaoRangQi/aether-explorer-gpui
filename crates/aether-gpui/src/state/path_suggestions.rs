use super::{
    directory_entries::DirectoryEntries, filename_match::typeahead_matches,
    quick_jump::move_selection, transfer_target::resolve_path,
};
use aether_core::{
    CancelToken, Location, Store,
    storage::{DirectoryPreference, now_ms},
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    Open,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Pinned,
    Related,
    Ignored,
    Frequent,
    Recent,
    Favorite,
    Folder,
}

#[derive(Debug)]
pub(crate) struct Suggestion {
    pub path: PathBuf,
    pub source: Source,
}

#[derive(Default)]
pub(crate) struct Suggestions {
    pub rows: Vec<Suggestion>,
    pub selected: Option<usize>,
    pub loading: bool,
    pub pending: Option<Pending>,
    pub actions: Option<usize>,
    pub text: String,
    pub keyword: bool,
    pub cancel: CancelToken,
}

impl Suggestions {
    pub fn row_name(&self, index: usize) -> String {
        let path = &self.rows[index].path;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy();
        if self
            .rows
            .iter()
            .any(|other| other.path != *path && other.path.file_name() == path.file_name())
            && let Some(parent) = path.parent().and_then(Path::file_name)
        {
            return format!("{name} · {}", parent.to_string_lossy());
        }
        name.into_owned()
    }

    pub fn begin(&mut self, keyword: bool) -> CancelToken {
        self.cancel.cancel();
        *self = Self {
            loading: true,
            keyword,
            ..Self::default()
        };
        self.cancel.clone()
    }

    pub fn step(&mut self, down: bool) {
        self.actions = None;
        let count = self.rows.len();
        if count > 0 {
            self.selected = Some(match self.selected {
                Some(row) => move_selection(row, count, if down { 1 } else { -1 }),
                None if down => 0,
                None => count - 1,
            });
        }
    }
}

pub(crate) struct Query {
    pub text: String,
    pub home: PathBuf,
    pub current: Option<PathBuf>,
    pub entries: Arc<DirectoryEntries>,
    pub show_hidden: bool,
    pub limit: usize,
}

impl Query {
    // 仅枚举显式输入的路径的一级子项；普通关键词不触发全盘搜索。
    fn completion(&self) -> Option<(PathBuf, String)> {
        let path = resolve_path(&self.text, &self.home)?;
        if self.text == "~" || self.text.ends_with(std::path::is_separator) {
            return Some((path, String::new()));
        }
        Some((
            path.parent()?.to_owned(),
            path.file_name()?.to_string_lossy().to_lowercase(),
        ))
    }

    pub fn run(&self, store: &Store, cancel: &CancelToken) -> aether_core::Result<Vec<Suggestion>> {
        cancel.check()?;
        if self.limit == 0 {
            return Ok(Vec::new());
        }
        let preferences = store.directory_preferences()?;
        let completion = self.completion();
        let needle = completion.as_ref().map_or_else(
            || self.text.trim().to_lowercase(),
            |(_, prefix)| prefix.clone(),
        );
        let mut candidates = Vec::new();
        let mut add = |path: &Path, source: Source, score: f64| {
            if Some(path) == self.current.as_deref() {
                return;
            }
            // 忽略项只通过显式路径找回，仍允许直接打开与恢复推荐。
            let (source, priority) = match preferences.get(path) {
                Some(DirectoryPreference::Ignored) if completion.is_none() => return,
                Some(DirectoryPreference::Ignored) => (Source::Ignored, 0),
                Some(DirectoryPreference::Pinned) => (Source::Pinned, 2),
                None => (source, u8::from(source == Source::Related)),
            };
            let name = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy();
            if !self.show_hidden && !needle.starts_with('.') && name.starts_with('.') {
                return;
            }
            let folded = name.to_lowercase();
            let rank = if let Some((parent, _)) = &completion {
                if path.parent() != Some(parent) || !folded.starts_with(&needle) {
                    return;
                }
                u8::from(!needle.is_empty() && folded != needle)
            } else if needle.is_empty() || folded == needle {
                0
            } else if folded.contains(&needle) || typeahead_matches(&name, &needle) {
                1
            } else if path.to_string_lossy().to_lowercase().contains(&needle) {
                2
            } else {
                return;
            };
            candidates.push((
                (rank, Reverse(priority)),
                score,
                Suggestion {
                    path: path.to_owned(),
                    source,
                },
            ));
        };
        let now = now_ms();
        for item in store.recent_entries_from(self.current.as_deref())? {
            cancel.check()?;
            let score = item.visit_score(now);
            let route = item.route_score(now);
            if let Location::Local(path) = &item.location {
                let (source, weight) = if route > 1.25 {
                    (Source::Related, route)
                } else if score > 1.25 {
                    (Source::Frequent, score)
                } else {
                    (Source::Recent, score)
                };
                add(path, source, weight);
            }
        }
        for location in store.favorites()? {
            cancel.check()?;
            if let Location::Local(path) = location {
                add(&path, Source::Favorite, 0.5);
            }
        }
        for (path, preference) in &preferences {
            cancel.check()?;
            if *preference == DirectoryPreference::Pinned || completion.is_some() {
                add(path, Source::Pinned, 0.0);
            }
        }
        if let Some((parent, _)) = &completion {
            cancel.check()?;
            if let Ok(entries) = std::fs::read_dir(parent) {
                for entry in entries.take(4096).flatten() {
                    cancel.check()?;
                    if entry
                        .file_type()
                        .is_ok_and(|kind| kind.is_dir() || kind.is_symlink())
                    {
                        add(&entry.path(), Source::Folder, 0.0);
                    }
                }
            }
        }
        // 同分保留最近记录的先后顺序，普通子目录按路径排列。
        candidates.sort_by(|(ra, sa, a), (rb, sb, b)| {
            ra.cmp(rb).then_with(|| sb.total_cmp(sa)).then_with(|| {
                if *sa == 0.0 {
                    a.path.cmp(&b.path)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
        });
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        for ((rank, _), _, item) in candidates {
            cancel.check()?;
            if seen.insert(item.path.clone()) && item.path.is_dir() {
                rows.push((rank, item));
                if rows.len() == self.limit {
                    break;
                }
            }
        }
        // 快照中的普通目录只能靠更准确的匹配胜出。已有足够精确结果时不遍历大目录。
        let cutoff = if rows.len() == self.limit {
            rows.last().unwrap().0
        } else {
            3
        };
        if completion.is_none()
            && cutoff > 0
            && let Some(current) = &self.current
        {
            let folded = needle.replace('ü', "v");
            let parent_match = current.to_string_lossy().to_lowercase().contains(&needle);
            let mut folders = Vec::new();
            for (index, entry) in self.entries.iter().enumerate() {
                cancel.check()?;
                if !entry.is_dir {
                    continue;
                }
                let Location::Local(path) = &entry.key.0 else {
                    continue;
                };
                if (!self.show_hidden
                    && !needle.starts_with('.')
                    && entry.display_name.starts_with('.'))
                    || path == current
                    || preferences.contains_key(path)
                {
                    continue;
                }
                let rank = if needle.is_empty() {
                    0
                } else if let Some(rank) = self.entries.name_key(index).suggestion_rank(&folded) {
                    rank
                } else if parent_match {
                    2
                } else {
                    continue;
                };
                if rank < cutoff {
                    folders.push(Reverse((rank, path)));
                }
            }
            // 借用路径并线性建堆；只拷贝进入菜单的路径。失效项由后一名补位。
            let mut folders = BinaryHeap::from(folders);
            while let Some(Reverse((rank, path))) = folders.pop() {
                cancel.check()?;
                let pos = rows.partition_point(|(r, _)| *r <= rank);
                if pos == self.limit {
                    break;
                }
                if !seen.contains(path) && path.is_dir() {
                    rows.insert(
                        pos,
                        (
                            rank,
                            Suggestion {
                                path: path.clone(),
                                source: Source::Folder,
                            },
                        ),
                    );
                    rows.truncate(self.limit);
                }
            }
        }
        Ok(rows.into_iter().map(|(_, item)| item).collect())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parent_qualifies_only_repeated_folder_names() {
        let menu = Suggestions {
            rows: ["A/设计稿", "B/设计稿", "C/项目素材"]
                .into_iter()
                .map(|path| Suggestion {
                    path: path.into(),
                    source: Source::Frequent,
                })
                .collect(),
            ..Default::default()
        };
        assert_eq!(menu.row_name(0), "设计稿 · A");
        assert_eq!(menu.row_name(1), "设计稿 · B");
        assert_eq!(menu.row_name(2), "项目素材");
    }
    use super::*;

    #[test]
    #[ignore = "large directory timing probe"]
    fn large_folder_query() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let store = Store::open_memory().unwrap();
        let mut input = query(home, "");
        let template = aether_core::FileEntry::from_path(home).unwrap();
        let entries = (0..100_000)
            .map(|i| {
                let mut entry = template.clone();
                entry.display_name = format!("Archive-{i:06}");
                entry.path = home.join(&entry.display_name);
                entry.key = aether_core::EntryKey(Location::Local(entry.path.clone()));
                if i < 6 {
                    std::fs::create_dir(&entry.path).unwrap();
                    store.record_recent(&entry.key.0).unwrap();
                }
                entry
            })
            .collect::<Vec<_>>();
        input.entries = Arc::new(DirectoryEntries::from(entries));
        for text in ["", "archive", "unmatched"] {
            input.text = text.to_owned();
            let mut times = Vec::new();
            for _ in 0..5 {
                let start = std::time::Instant::now();
                let rows = input.run(&store, &CancelToken::new()).unwrap();
                times.push(start.elapsed().as_micros());
                assert_eq!(rows.len(), if text == "unmatched" { 0 } else { 6 });
            }
            eprintln!("{text:?} micros {times:?}");
        }
    }

    fn query(home: &Path, text: &str) -> Query {
        Query {
            text: text.to_owned(),
            home: home.to_owned(),
            current: Some(home.to_owned()),
            entries: Arc::default(),
            show_hidden: false,
            limit: 6,
        }
    }

    #[test]
    fn home_completion_stays_in_parent_and_hides_files_and_dot_folders() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let store = Store::open_memory().unwrap();
        for name in ["Work", "Work/Workshop", ".hidden", "World"] {
            std::fs::create_dir(home.join(name)).unwrap();
        }
        std::fs::write(home.join("Word.txt"), "").unwrap();
        store
            .record_recent(&Location::Local(home.join("Work/Workshop")))
            .unwrap();
        store
            .record_recent(&Location::Local(home.join("World")))
            .unwrap();
        let run = |input| {
            query(home, input)
                .run(&store, &CancelToken::new())
                .unwrap()
                .into_iter()
                .map(|row| row.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(run("~/"), [home.join("World"), home.join("Work")]);
        assert_eq!(run("~/wo"), run("~"));
        assert_eq!(run("~/.h"), [home.join(".hidden")]);
        assert_eq!(run("~/Work/"), [home.join("Work/Workshop")]);
        assert!(run("~/missing/").is_empty());
    }

    #[test]
    fn exact_name_wins_then_frequency_then_recency_without_duplicates() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let store = Store::open_memory().unwrap();
        for name in ["设计", "设计甲", "设计乙", "设计丙"] {
            std::fs::create_dir(home.join(name)).unwrap();
        }
        for name in ["设计", "设计甲", "设计甲", "设计甲", "设计乙", "设计丙"] {
            store
                .record_recent(&Location::Local(home.join(name)))
                .unwrap();
        }
        store
            .set_favorite(&Location::Local(home.join("设计甲")), true)
            .unwrap();
        let mut search = query(home, "设计");
        let run = |q: &Query| {
            q.run(&store, &CancelToken::new())
                .unwrap()
                .into_iter()
                .map(|item| item.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            run(&search),
            ["设计", "设计甲", "设计丙", "设计乙"].map(|s| home.join(s))
        );
        search.text = "SheJi".into();
        search.limit = 2;
        assert_eq!(run(&search), [home.join("设计甲"), home.join("设计丙")]);
        search.current = Some(home.join("设计甲"));
        assert_eq!(run(&search), [home.join("设计丙"), home.join("设计乙")]);
    }

    #[test]
    fn exact_child_beats_pinned_prefix_and_ignored_stays_out_until_explicit() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let store = Store::open_memory().unwrap();
        let pinned = home.join("设计初稿");
        let exact = home.join("设计");
        for dir in [&pinned, &exact] {
            std::fs::create_dir(dir).unwrap();
        }
        store
            .set_directory_preference(&pinned, Some(DirectoryPreference::Pinned))
            .unwrap();
        let mut q = query(home, "设计");
        q.entries = Arc::new(DirectoryEntries::from(vec![
            aether_core::FileEntry::from_path(&exact).unwrap(),
        ]));
        q.limit = 1;
        let run = |q: &Query| q.run(&store, &CancelToken::new()).unwrap().remove(0);
        assert_eq!(run(&q).path, exact);
        store
            .set_directory_preference(&exact, Some(DirectoryPreference::Ignored))
            .unwrap();
        assert_eq!(run(&q).source, Source::Pinned);
        q.text = "~/设计".into();
        assert_eq!(run(&q).source, Source::Ignored);
        let cancelled = CancelToken::new();
        cancelled.cancel();
        assert!(q.run(&store, &cancelled).is_err());
        q.limit = 0;
        assert!(q.run(&store, &CancelToken::new()).unwrap().is_empty());
    }

    #[test]
    fn a_new_query_cancels_the_previous_selection_and_pending_return() {
        let mut menu = Suggestions::default();
        let first = menu.begin(true);
        menu.rows = ["one", "two"]
            .map(|path| Suggestion {
                path: path.into(),
                source: Source::Folder,
            })
            .into();
        menu.step(false);
        assert_eq!(menu.selected, Some(1));
        menu.step(true);
        assert_eq!(menu.selected, Some(0));
        menu.pending = Some(Pending::Open);
        let second = menu.begin(false);
        assert!(first.is_cancelled() && !second.is_cancelled());
        menu.step(true);
        assert!(menu.rows.is_empty() && menu.selected.is_none() && menu.pending.is_none());
    }
}
