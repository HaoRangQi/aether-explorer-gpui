use super::{
    directory_entries::DirectoryEntries, filename_match::typeahead_matches,
    quick_jump::move_selection, transfer_target::resolve_path,
};
use aether_core::{CancelToken, Location, Store, storage::now_ms};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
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
    pub submit_pending: bool,
    pub keyword: bool,
    pub cancel: CancelToken,
}

impl Suggestions {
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
                0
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
                rank,
                score,
                Suggestion {
                    path: path.to_owned(),
                    source,
                },
            ));
        };
        let now = now_ms();
        for item in store.recent_entries()? {
            cancel.check()?;
            let score = item.visit_score(now);
            if let Location::Local(path) = &item.location {
                add(
                    path,
                    if score > 1.25 {
                        Source::Frequent
                    } else {
                        Source::Recent
                    },
                    score,
                );
            }
        }
        for location in store.favorites()? {
            if let Location::Local(path) = location {
                add(&path, Source::Favorite, 0.5);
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
        } else if self.current.is_some() {
            for entry in self.entries.iter().filter(|entry| entry.is_dir) {
                cancel.check()?;
                if let Location::Local(path) = &entry.key.0 {
                    add(path, Source::Folder, 0.0);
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
        for (_, _, item) in candidates {
            cancel.check()?;
            if seen.insert(item.path.clone()) && item.path.is_dir() {
                rows.push(item);
                if rows.len() == self.limit {
                    break;
                }
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        menu.submit_pending = true;
        let second = menu.begin(false);
        assert!(first.is_cancelled() && !second.is_cancelled());
        menu.step(true);
        assert!(menu.rows.is_empty() && menu.selected.is_none() && !menu.submit_pending);
    }
}
