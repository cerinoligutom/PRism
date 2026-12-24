use std::collections::HashMap;

use rusqlite::{OptionalExtension, params};

use super::{Store, StoreError, to_json};
use crate::model::{AccountId, PastPullRequest, Timestamp};

/// Every pull request of yours that changed since `known_since` is stored, as
/// GitHub had it at `refreshed_at`. The oldest one it couldn't deliver changed
/// at `left_out_since`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    pub known_since: Timestamp,
    pub refreshed_at: Timestamp,
    pub left_out_since: Option<Timestamp>,
}

impl Store {
    pub fn history_reach(&self, account: AccountId) -> Result<Option<Reach>, StoreError> {
        let conn = self.lock();
        let reach = conn
            .query_row(
                "SELECT known_since, refreshed_at, left_out_since
                   FROM history_reach WHERE account_id = ?1",
                [account],
                |row| {
                    Ok(Reach {
                        known_since: row.get(0)?,
                        refreshed_at: row.get(1)?,
                        left_out_since: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(reach)
    }

    pub fn save_history_reach(&self, account: AccountId, reach: Reach) -> Result<(), StoreError> {
        let conn = self.lock();
        conn.execute(
            "INSERT INTO history_reach (account_id, known_since, refreshed_at, left_out_since)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (account_id) DO UPDATE SET
                known_since = excluded.known_since,
                refreshed_at = excluded.refreshed_at,
                left_out_since = excluded.left_out_since",
            params![
                account,
                reach.known_since,
                reach.refreshed_at,
                reach.left_out_since
            ],
        )?;
        Ok(())
    }

    /// When something last changed on GitHub in what the inbox has.
    pub fn last_updated(&self, account: AccountId) -> Result<Option<Timestamp>, StoreError> {
        let conn = self.lock();
        let at = conn.query_row(
            "SELECT MAX(updated_at) FROM pull_requests WHERE account_id = ?1",
            [account],
            |row| row.get(0),
        )?;
        Ok(at)
    }

    /// When the stored ones last changed, by id.
    pub fn history_versions(
        &self,
        account: AccountId,
    ) -> Result<HashMap<String, Timestamp>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare("SELECT id, updated_at FROM history WHERE account_id = ?1")?;
        let rows = stmt.query_map([account], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let mut versions = HashMap::new();
        for row in rows {
            let (id, updated_at): (String, Timestamp) = row?;
            versions.insert(id, updated_at);
        }
        Ok(versions)
    }

    /// Replaces the ones that are there already. All or none.
    pub fn save_history(
        &self,
        account: AccountId,
        past: &[PastPullRequest],
    ) -> Result<(), StoreError> {
        if past.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO history (account_id, id, updated_at, document)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (account_id, id) DO UPDATE SET
                    updated_at = excluded.updated_at,
                    document = excluded.document",
            )?;
            for item in past {
                let document = to_json(item)?;
                stmt.execute(params![account, &item.id, item.updated_at, document])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// What changed since then, of one account or of all, the lowest account
    /// id first.
    pub fn history(
        &self,
        account: Option<AccountId>,
        since: Timestamp,
    ) -> Result<Vec<PastPullRequest>, StoreError> {
        let documents: Vec<String> = {
            let conn = self.lock();
            match account {
                Some(account) => {
                    let mut stmt = conn.prepare(
                        "SELECT document FROM history
                          WHERE account_id = ?1 AND updated_at >= ?2
                          ORDER BY id",
                    )?;
                    let rows = stmt.query_map(params![account, since], |row| row.get(0))?;
                    rows.collect::<Result<_, _>>()?
                }
                None => {
                    let mut stmt = conn.prepare(
                        "SELECT document FROM history
                          WHERE updated_at >= ?1
                          ORDER BY account_id, id",
                    )?;
                    let rows = stmt.query_map([since], |row| row.get(0))?;
                    rows.collect::<Result<_, _>>()?
                }
            }
        };
        Ok(documents.into_iter().filter_map(parse_past).collect())
    }
}

fn parse_past(raw: String) -> Option<PastPullRequest> {
    match serde_json::from_str(&raw) {
        Ok(past) => Some(past),
        Err(err) => {
            tracing::warn!(error = %err, "a stored history document could not be read");
            None
        }
    }
}
