use super::{FileEntry, Location};

/// 每个浏览会话独立维护历史。先查询目标，加载成功后再移动游标。
#[derive(Clone, Debug)]
pub struct Navigation {
    pub history: Vec<Location>,
    pub history_index: usize,
}

impl Navigation {
    pub fn new(location: Location) -> Self {
        Self {
            history: vec![location],
            history_index: 0,
        }
    }

    pub fn restore(&mut self, fallback: &Location) {
        if self.history.is_empty() {
            self.history.push(fallback.clone());
        }
        self.history_index = self.history_index.min(self.history.len() - 1);
    }

    pub fn target(&self, delta: isize) -> Option<&Location> {
        self.history
            .get(self.history_index.checked_add_signed(delta)?)
    }

    pub fn step(&mut self, delta: isize) -> Option<&Location> {
        let index = self.history_index.checked_add_signed(delta)?;
        let location = self.history.get(index)?;
        self.history_index = index;
        Some(location)
    }

    pub fn record(&mut self, location: Location) {
        if self.target(0) != Some(&location) {
            self.history.truncate(self.history_index.saturating_add(1));
            self.history.push(location);
            self.history_index = self.history.len() - 1;
        }
    }
}

/// 允许复用列表排序阶段已生成的小写键。
pub struct NameQuery(String);
impl NameQuery {
    pub fn new(query: &str) -> Self {
        Self(query.to_lowercase())
    }
    pub fn matches(&self, entry: &FileEntry, lowercase: Option<&str>) -> bool {
        self.0.is_empty()
            || match lowercase {
                Some(key) => key.contains(&self.0),
                None => entry.display_name.to_lowercase().contains(&self.0),
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_bounds_branching_and_recovery() {
        let [a, b, c] = ["a", "b", "c"].map(|name| Location::Local(name.into()));
        let mut nav = Navigation::new(a.clone());
        nav.record(b.clone());
        assert_eq!(nav.step(-1), Some(&a));
        assert_eq!(nav.step(-1), None);
        nav.record(a.clone());
        assert_eq!(nav.target(1), Some(&b));
        nav.record(c.clone());
        assert_eq!(nav.step(1), None);
        nav.history_index = usize::MAX;
        assert_eq!(nav.target(1), None);
        nav.restore(&a);
        assert_eq!(nav.target(0), Some(&c));
        nav.history.clear();
        nav.restore(&b);
        assert_eq!(nav.target(0), Some(&b));
    }

    #[test]
    fn cached_and_uncached_names_agree() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("资料 ÄA.txt");
        std::fs::write(&path, b"").unwrap();
        let entry = FileEntry::from_path(&path).unwrap();
        for (query, found) in [("", true), ("料 äa", true), ("pdf", false)] {
            let query = NameQuery::new(query);
            assert_eq!(query.matches(&entry, None), found);
            assert_eq!(
                query.matches(&entry, Some(&entry.display_name.to_lowercase())),
                found
            );
        }
    }
}
