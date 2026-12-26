use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentLocation {
    pub location: Location,
    pub opened_at_ms: Option<i64>,
    visit_points: u32,
}

// 一次访问记 1000 分，每周减半；封顶避免长期不用的老目录一直占据首位。
fn score(points: u32, opened: Option<i64>, now: i64) -> f64 {
    let Some(opened) = opened else { return 0.0 };
    let age = now.saturating_sub(opened).max(0) as f64;
    f64::from(points) / 1000.0 * (-age / 604_800_000.0).exp2()
}

impl RecentLocation {
    pub fn visit_score(&self, now: i64) -> f64 {
        score(self.visit_points, self.opened_at_ms, now)
    }
}

impl Store {
    pub fn record_recent(&self, location: &Location) -> Result<()> {
        ensure_real_location(location)?;
        self.with_transaction(|tx| {
            let key = location.stable_key();
            let now = now_ms();
            tx.execute("UPDATE collection_items SET position=position+1 WHERE collection_kind='recent'",[])?;
            let previous = tx.query_row(
                "SELECT visit_points,opened_at_ms FROM collection_items WHERE collection_kind='recent' AND location_key=?1",
                [&key], |row| Ok(score(row.get(0)?, row.get(1)?, now)),
            ).optional()?.unwrap_or_default();
            let points = (1000 + (previous * 1000.0).round() as u32).min(16_000);
            tx.execute(
                "INSERT OR REPLACE INTO collection_items(collection_kind,collection_key,location_key,location_json,position,opened_at_ms,visit_points)
                 VALUES('recent','',?1,?2,0,?3,?4)",
                params![key, serde_json::to_string(location)?, now, points],
            )?;
            tx.execute(
                "DELETE FROM collection_items WHERE collection_kind='recent' AND location_key NOT IN
                 (SELECT location_key FROM collection_items WHERE collection_kind='recent' ORDER BY position,location_key LIMIT 500)",
                [],
            )?;
            Ok(())
        })
    }

    /// 保持现有最近访问顺序，同时提供首页需要的访问时间。
    pub fn recent_entries(&self) -> Result<Vec<RecentLocation>> {
        self.with_connection(|connection| {
            let mut query = connection.prepare(
                "SELECT location_json,opened_at_ms,visit_points FROM collection_items
                 WHERE collection_kind='recent' ORDER BY position,location_key",
            )?;
            query
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<i64>>(1)?,
                        row.get::<_, u32>(2)?,
                    ))
                })?
                .map(|row| {
                    let (location, opened_at_ms, visit_points) = row?;
                    Ok(RecentLocation {
                        location: serde_json::from_str(&location)?,
                        opened_at_ms,
                        visit_points,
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
