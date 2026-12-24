//! Which pull requests a sync has to fetch.

use std::collections::HashMap;

use rusqlite::params;

use crate::db::DbHandle;
use crate::github::AccountId;
use crate::sync::discovery::DiscoveredPr;
use crate::triage::query::CONCERNS_ACCOUNT;

use super::tracked::Listed;

/// How many of the pull requests an account only tracks a sync fetches at most,
/// and how many it refreshes, so that tracking a busy repository can't keep a
/// sync going for long. The next sync fetches the next ones.
const MAX_TRACKED: usize = 100;

/// What it takes to bring pull requests up to date.
#[derive(Debug, Default)]
pub(super) struct Plan<'a> {
    pub fetch: Vec<QueuedPr>,
    /// The ones that didn't change, for [`super::refresh`].
    pub refresh: Vec<&'a DiscoveredPr>,
}

#[derive(Debug)]
pub(super) struct QueuedPr {
    pub id: i64,
    pub repo_id: i64,
    pub owner: String,
    pub name: String,
    pub number: i64,
    /// Whether a search or listing returned it in this sync.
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

/// Plan for the pull requests that concern the account. The ones that changed
/// are fetched, and so are the open ones that the searches stopped returning.
pub(super) fn own<'a>(
    db: &DbHandle,
    account_id: AccountId,
    found: &'a [DiscoveredPr],
) -> rusqlite::Result<Plan<'a>> {
    plan(db, account_id, true, found)
}

/// Plan for the pull requests that the account only tracks. The ones that
/// weren't listed are left alone, because most of them are in a repository that
/// couldn't be. The rest are [`Listed::missing`].
pub(super) fn tracked<'a>(
    db: &DbHandle,
    account_id: AccountId,
    listed: &'a Listed,
) -> rusqlite::Result<Plan<'a>> {
    let mut plan = plan(db, account_id, false, &listed.pulls)?;
    plan.fetch
        .retain(|pr| pr.found || listed.missing.contains(&pr.id));
    plan.fetch.truncate(MAX_TRACKED);
    plan.refresh.truncate(MAX_TRACKED);
    Ok(plan)
}

/// The ones to fetch are in this order: first the ones that weren't found,
/// because they may be over, then the ones that changed last.
///
/// The ones that failed wait until after all the others, longest ago first. So
/// a few that always fail can't keep the sync from getting to the rest.
fn plan<'a>(
    db: &DbHandle,
    account_id: AccountId,
    concerns_account: bool,
    found: &'a [DiscoveredPr],
) -> rusqlite::Result<Plan<'a>> {
    let found: HashMap<i64, &DiscoveredPr> =
        found.iter().map(|pr| (pr.pull_request_id, pr)).collect();
    let conn = crate::db::lock_db(db)?;
    let mut stmt = conn.prepare(&format!(
        "SELECT pr.id, pr.repo_id, r.owner, r.name, pr.number,
                pr.state = 'open',
                COALESCE(rel.detail_updated_at < pr.updated_at, 1),
                rel.detail_failed_at
           FROM pull_request_viewer_relations rel
           JOIN pull_requests pr ON pr.id = rel.pull_request_id
           JOIN repos r ON r.id = pr.repo_id
          WHERE rel.account_id = ?1
            AND rel.gone_at IS NULL
            AND {CONCERNS_ACCOUNT} = ?2
          ORDER BY pr.updated_at DESC"
    ))?;
    let mut rows = stmt.query(params![account_id as i64, concerns_account])?;
    let mut plan = Plan::default();
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let found = found.get(&id).copied();
        let is_open: bool = row.get(5)?;
        let changed: bool = row.get(6)?;
        if changed || (is_open && found.is_none()) {
            plan.fetch.push(QueuedPr {
                id,
                repo_id: row.get(1)?,
                owner: row.get(2)?,
                name: row.get(3)?,
                number: row.get(4)?,
                found: found.is_some(),
                failed_at: row.get(7)?,
            });
        } else {
            plan.refresh.extend(found);
        }
    }
    plan.fetch.sort_by_key(|pr| (pr.failed_at, pr.found));
    Ok(plan)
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

        assert!(own(&db, 1, &[]).is_err());
    }
}
