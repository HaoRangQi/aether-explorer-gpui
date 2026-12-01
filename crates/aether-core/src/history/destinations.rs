use crate::{
    ActionKind, ItemOutcome, Location, ObjectIdentity, OperationEffect, Result, Store, UndoState,
};
use rusqlite::params;
use std::{collections::HashSet, path::PathBuf};

const HISTORY_PAGE_SIZE: usize = 100;
const MAX_HISTORY_SESSIONS: usize = 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentTransferDestination {
    pub path: PathBuf,
    pub timestamp_ms: i64,
    pub identity: Option<ObjectIdentity>,
}

impl Store {
    /// Historical candidates only; callers validate directory availability and identity separately.
    pub fn recent_transfer_destinations(
        &self,
        limit: usize,
    ) -> Result<Vec<RecentTransferDestination>> {
        let limit = limit.min(32);
        if limit == 0 {
            return Ok(Vec::new());
        }
        self.with_connection(|connection| {
            let mut sessions = connection.prepare(
                "SELECT id,timestamp_ms FROM operation_sessions
                 WHERE source='manual' AND origin='Native'
                 ORDER BY timestamp_ms DESC,id LIMIT ?1 OFFSET ?2",
            )?;
            let mut effects = connection.prepare(
                "SELECT payload_json FROM operation_effects
                 WHERE session_id=?1 AND status='ok' AND undo_state!='succeeded'
                 ORDER BY ordinal",
            )?;
            let mut seen = HashSet::new();
            let mut destinations = Vec::with_capacity(limit);
            for offset in (0..MAX_HISTORY_SESSIONS).step_by(HISTORY_PAGE_SIZE) {
                let page = sessions
                    .query_map(params![HISTORY_PAGE_SIZE as i64, offset as i64], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                    })?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                for (id, timestamp_ms) in &page {
                    let rows = effects.query_map([id], |row| row.get::<_, String>(0))?;
                    for row in rows {
                        let effect: OperationEffect = serde_json::from_str(&row?)?;
                        if !matches!(effect.action, ActionKind::Copy | ActionKind::Move)
                            || !matches!(
                                effect.outcome,
                                ItemOutcome::Copied
                                    | ItemOutcome::Moved
                                    | ItemOutcome::CopiedCrossDevice
                            )
                            || effect.undo_state == UndoState::Succeeded
                        {
                            continue;
                        }
                        let Some(path) = effect
                            .actual_destination
                            .as_deref()
                            .and_then(|p| p.parent())
                        else {
                            continue;
                        };
                        let path = path.to_path_buf();
                        if seen.insert(Location::Local(path.clone()).stable_key()) {
                            destinations.push(RecentTransferDestination {
                                path,
                                timestamp_ms: *timestamp_ms,
                                identity: effect.destination_parent_identity,
                            });
                            if destinations.len() == limit {
                                return Ok(destinations);
                            }
                        }
                    }
                }
                if page.len() < HISTORY_PAGE_SIZE {
                    break;
                }
            }
            Ok(destinations)
        })
    }
}
