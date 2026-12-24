//! Which pull requests a sync has to fetch.

use std::collections::HashSet;

use rusqlite::params;

use crate::db::DbHandle;
use crate::github::AccountId;
use crate::sync::discovery::DiscoveredPr;

#[derive(Debug)]
pub(super) struct QueuedPr {
    pub id: i64,
    pub repo_id: i64,
    pub owner: String,
    pub name: String,
    pub number: i64,
    /// Whether this sync's searches returned it.
    pub found: bool,
    /// When fetching it last failed, unless it has worked since.
    failed_at: Option<i64>,
}

impl QueuedPr {
    pub fn url(&self) -> String {
        format!(
            "https://github.com/{}/{}/pull/{}",
            self.owner, self.name, self.number
        )
    }
}

/// The account's pull requests that changed since they were last fetched, plus
/// the open ones that the searches stopped returning. Those come first, because
/// they may be over; the rest are in order of their last change.
///
/// The ones that failed wait until after all the others, longest ago first. So
/// a few that always fail can't keep the sync from getting to the rest.
pub(super) fn outdated(
    db: &DbHandle,
    account_id: AccountId,
    found: &[DiscoveredPr],
) -> rusqlite::Result<Vec<QueuedPr>> {
    let found: HashSet<i64> = found.iter().map(|pr| pr.pull_request_id).collect();
    let conn = crate::db::lock_db(db)?;
    let mut stmt = conn.prepare(
        "SELECT pr.id, pr.repo_id, r.owner, r.name, pr.number,
                pr.state = 'open',
                COALESCE(rel.detail_updated_at < pr.updated_at, 1),
                rel.detail_failed_at
           FROM pull_request_viewer_relations rel
           JOIN pull_requests pr ON pr.id = rel.pull_request_id
           JOIN repos r ON r.id = pr.repo_id
          WHERE rel.account_id = ?1
            AND rel.gone_at IS NULL
          ORDER BY pr.updated_at DESC",
    )?;
    let rows = stmt.query_map(params![account_id as i64], |row| {
        let id = row.get(0)?;
        let pr = QueuedPr {
            id,
            repo_id: row.get(1)?,
            owner: row.get(2)?,
            name: row.get(3)?,
            number: row.get(4)?,
            found: found.contains(&id),
            failed_at: row.get(7)?,
        };
        let is_open: bool = row.get(5)?;
        let changed: bool = row.get(6)?;
        Ok((changed || (is_open && !pr.found)).then_some(pr))
    })?;
    let mut queue: Vec<QueuedPr> = rows
        .filter_map(Result::transpose)
        .collect::<rusqlite::Result<_>>()?;
    queue.sort_by_key(|pr| (pr.failed_at, pr.found));
    Ok(queue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Poison the DB mutex by panicking inside a thread that holds the lock,
    /// then check that the cycle gets an error it can report instead of a panic
    /// (issue #238).
    #[test]
    fn a_poisoned_database_lock_is_an_error() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        let db: DbHandle = Arc::new(Mutex::new(conn));
        let poisoner = db.clone();
        let _ = std::thread::spawn(move || {
            let _guard = poisoner.lock().unwrap();
            panic!("poison the mutex");
        })
        .join();

        assert!(outdated(&db, 1, &[]).is_err());
    }
}
