use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentLocation {
    pub location: Location,
    pub opened_at_ms: Option<i64>,
}

impl Store {
    /// 保持现有最近访问顺序，同时提供首页需要的访问时间。
    pub fn recent_entries(&self) -> Result<Vec<RecentLocation>> {
        self.with_connection(|connection| {
            let mut query = connection.prepare(
                "SELECT location_json,opened_at_ms FROM collection_items
                 WHERE collection_kind='recent' ORDER BY position,location_key",
            )?;
            query
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?))
                })?
                .map(|row| {
                    let (location, opened_at_ms) = row?;
                    Ok(RecentLocation {
                        location: serde_json::from_str(&location)?,
                        opened_at_ms,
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
