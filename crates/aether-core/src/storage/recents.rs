use super::*;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryPreference {
    Pinned,
    Ignored,
}

pub(super) fn move_directory_history(
    tx: &Transaction<'_>,
    source: &Location,
    destination: &Location,
) -> Result<()> {
    let from = source.stable_key();
    if matches!(destination, Location::Local(_)) {
        let to = destination.stable_key();
        tx.execute("UPDATE OR IGNORE directory_preferences SET location_key=?1, location_json=?2 WHERE location_key=?3",
            params![to, serde_json::to_string(destination)?, from])?;
        tx.execute(
            "UPDATE OR IGNORE directory_routes SET origin=?1 WHERE origin=?2",
            params![to, from],
        )?;
        tx.execute(
            "UPDATE OR IGNORE directory_routes SET destination=?1 WHERE destination=?2",
            params![to, from],
        )?;
    }
    tx.execute(
        "DELETE FROM directory_preferences WHERE location_key=?1",
        [&from],
    )?;
    tx.execute(
        "DELETE FROM directory_routes WHERE origin=?1 OR destination=?1",
        [&from],
    )?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentLocation {
    pub location: Location,
    pub opened_at_ms: Option<i64>,
    visit_points: u32,
    route_points: u32,
    route_opened: Option<i64>,
}

// 一次访问记 1000 分，每周减半；封顶避免长期不用的老目录一直占据首位。
fn score(points: u32, opened: Option<i64>, now: i64) -> f64 {
    let Some(opened) = opened else { return 0.0 };
    let age = now.saturating_sub(opened).max(0) as f64;
    f64::from(points) / 1000.0 * (-age / 604_800_000.0).exp2()
}

fn next_points(previous: f64) -> u32 {
    (1000 + (previous * 1000.0).round() as u32).min(16_000)
}

impl RecentLocation {
    pub fn route_score(&self, now: i64) -> f64 {
        score(self.route_points, self.route_opened, now)
    }

    pub fn visit_score(&self, now: i64) -> f64 {
        score(self.visit_points, self.opened_at_ms, now)
    }
}

impl Store {
    pub fn record_recent(&self, location: &Location) -> Result<()> {
        self.record_visit(location, None)
    }

    /// 只接受调用方提供的同栏来源，不用全局最近记录推断跳转。
    pub fn record_visit(&self, location: &Location, origin: Option<&Path>) -> Result<()> {
        ensure_real_location(location)?;
        self.with_transaction(|tx| {
            let key = location.stable_key();
            let now = now_ms();
            tx.execute("UPDATE collection_items SET position=position+1 WHERE collection_kind='recent'",[])?;
            let previous = tx.query_row(
                "SELECT visit_points,opened_at_ms FROM collection_items WHERE collection_kind='recent' AND location_key=?1",
                [&key], |row| Ok(score(row.get(0)?, row.get(1)?, now)),
            ).optional()?.unwrap_or_default();
            let points = next_points(previous);
            tx.execute(
                "INSERT INTO collection_items(collection_kind,collection_key,location_key,location_json,position,opened_at_ms,visit_points)
                 VALUES('recent','',?1,?2,0,?3,?4)
                 ON CONFLICT(collection_kind,collection_key,location_key) DO UPDATE SET
                 position=0, location_json=excluded.location_json, opened_at_ms=excluded.opened_at_ms, visit_points=excluded.visit_points",
                params![key, serde_json::to_string(location)?, now, points],
            )?;
            tx.execute(
                "DELETE FROM collection_items WHERE collection_kind='recent' AND location_key NOT IN
                 (SELECT location_key FROM collection_items WHERE collection_kind='recent' ORDER BY position,location_key LIMIT 500)",
                [],
            )?;
            if let (Some(origin), Location::Local(target)) = (origin, location)
                && origin != target
            {
                let from = Location::Local(origin.to_owned()).stable_key();
                let old = tx.query_row(
                    "SELECT points,opened_at_ms FROM directory_routes WHERE origin=?1 AND destination=?2",
                    params![from,key], |r| Ok(score(r.get(0)?,r.get(1)?,now)),
                ).optional()?.unwrap_or_default();
                // 两端必须仍在最近记录中，避免重建已清除的来源。
                tx.execute(
                    "INSERT OR REPLACE INTO directory_routes(origin,destination,points,opened_at_ms)
                     SELECT ?1,?2,?3,?4 WHERE EXISTS (SELECT 1 FROM collection_items
                     WHERE collection_kind='recent' AND collection_key='' AND location_key=?1)",
                    params![from,key,next_points(old),now],
                )?;
                tx.execute(
                    "DELETE FROM directory_routes WHERE origin=?1 AND destination NOT IN
                     (SELECT destination FROM directory_routes WHERE origin=?1 ORDER BY opened_at_ms DESC,rowid DESC LIMIT 8)",
                    [&from],
                )?;
            }
            Ok(())
        })
    }

    pub fn set_directory_preference(
        &self,
        path: &Path,
        preference: Option<DirectoryPreference>,
    ) -> Result<()> {
        let location = Location::Local(path.to_owned());
        ensure_real_location(&location)?;
        self.with_connection(|db| {
            if let Some(preference) = preference {
                db.execute(
                    "INSERT OR REPLACE INTO directory_preferences VALUES(?1,?2,?3)",
                    params![
                        location.stable_key(),
                        serde_json::to_string(&location)?,
                        preference == DirectoryPreference::Pinned
                    ],
                )?;
            } else {
                db.execute(
                    "DELETE FROM directory_preferences WHERE location_key=?1",
                    [location.stable_key()],
                )?;
            }
            Ok(())
        })
    }

    pub fn directory_preferences(&self) -> Result<BTreeMap<PathBuf, DirectoryPreference>> {
        self.with_connection(|db| {
            let mut stmt = db.prepare("SELECT location_json,pinned FROM directory_preferences")?;
            let mut result = BTreeMap::new();
            for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))? {
                let (json, pinned) = row?;
                if let Location::Local(path) = serde_json::from_str(&json)? {
                    result.insert(
                        path,
                        if pinned {
                            DirectoryPreference::Pinned
                        } else {
                            DirectoryPreference::Ignored
                        },
                    );
                }
            }
            Ok(result)
        })
    }

    /// 保持现有最近访问顺序，同时提供首页需要的访问时间。
    pub fn recent_entries(&self) -> Result<Vec<RecentLocation>> {
        self.recent_entries_from(None)
    }

    pub fn recent_entries_from(&self, origin: Option<&Path>) -> Result<Vec<RecentLocation>> {
        let from = origin.map(|path| Location::Local(path.to_owned()).stable_key());
        self.with_connection(|connection| {
            let mut query = connection.prepare(
                "SELECT c.location_json,c.opened_at_ms,c.visit_points,COALESCE(r.points,0),r.opened_at_ms
                 FROM collection_items c LEFT JOIN directory_routes r ON r.origin=?1 AND r.destination=c.location_key
                 WHERE c.collection_kind='recent' ORDER BY c.position,c.location_key",
            )?;
            query
                .query_map([from], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<i64>>(1)?,
                        row.get::<_, u32>(2)?, row.get(3)?, row.get(4)?,
                    ))
                })?
                .map(|row| {
                    let (location, opened_at_ms, visit_points, route_points, route_opened) = row?;
                    Ok(RecentLocation {
                        location: serde_json::from_str(&location)?,
                        opened_at_ms,
                        visit_points, route_points, route_opened,
                    })
                })
                .collect()
        })
    }

    /// 只移除最近使用记录，不读取或改动对应文件、收藏和标签。
    pub fn remove_recents(&self, locations: &[Location]) -> Result<usize> {
        for location in locations {
            ensure_real_location(location)?;
        }
        self.with_transaction(|transaction| {
            let mut query = transaction.prepare(
                "DELETE FROM collection_items WHERE collection_kind='recent' AND location_key=?1",
            )?;
            let mut removed = 0;
            for location in locations {
                removed += query.execute([location.stable_key()])?;
            }
            Ok(removed)
        })
    }
}
