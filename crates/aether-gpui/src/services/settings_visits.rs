//! 仅记录主动进入的设置分类。离开设置再回来时更新排序，不让导航在指针下跳动。
use std::{fs, path::PathBuf};
use tokio::sync::watch;

const LIMIT: usize = 32;

pub(crate) struct SettingsVisits(watch::Sender<Vec<usize>>);

impl SettingsVisits {
    pub(super) fn load(cache: PathBuf) -> Self {
        let path = cache.join("settings-sections-v1.json");
        let visits = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice::<Vec<usize>>(&data).ok())
            .filter(|visits| visits.len() <= LIMIT)
            .unwrap_or_default();
        let (sender, mut changes) = watch::channel(visits);
        // 同一配置下的窗口共享记录，单个后台写入者合并快速跳转，不改变设置修订号。
        tokio::spawn(async move {
            while changes.changed().await.is_ok() {
                let visits = changes.borrow_and_update().clone();
                let path = path.clone();
                let result = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
                    let data = serde_json::to_vec(&visits)?;
                    fs::write(path, data)
                })
                .await;
                if !matches!(result, Ok(Ok(()))) {
                    eprintln!("Could not cache settings navigation history");
                }
            }
        });
        Self(sender)
    }

    pub(crate) fn record(&self, section: usize) {
        self.0.send_modify(|visits| {
            visits.insert(0, section);
            visits.truncate(LIMIT);
        });
    }

    pub(crate) fn frequent(&self, sections: impl Iterator<Item = usize>) -> Vec<usize> {
        let visits = self.0.borrow();
        let mut ranked = sections
            .filter_map(|index| {
                let count = visits.iter().filter(|&&visit| visit == index).count();
                let last = visits.iter().position(|&visit| visit == index)?;
                (count >= 2).then_some((std::cmp::Reverse(count), last, index))
            })
            .collect::<Vec<_>>();
        ranked.sort_unstable();
        ranked
            .into_iter()
            .take(4)
            .map(|(_, _, index)| index)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_defaults_repeated_visits_rank_by_count_then_recency_and_expire() {
        let (sender, _receiver) = watch::channel(Vec::new());
        let visits = SettingsVisits(sender);
        assert!(visits.frequent(0..10).is_empty());
        visits.record(1);
        assert!(visits.frequent(0..10).is_empty());
        for index in [2, 1, 3, 1, 4, 5, 2, 3, 4, 5, 9, 9] {
            visits.record(index);
        }
        assert_eq!(visits.frequent(0..9), [1, 5, 4, 3]);
        for _ in 0..LIMIT {
            visits.record(6);
        }
        assert_eq!(visits.frequent(0..10), [6]);
    }
}
