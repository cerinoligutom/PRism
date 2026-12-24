use rusqlite::{Connection, OptionalExtension, params};

use super::{
    Store, StoreError, parse_bodies, parse_facts, parse_found, state_from_name, state_name, to_json,
};
use crate::model::{
    AccountId, Bodies, Fetched, Found, PullRequest, PullRequestKey, State, Timestamp,
};

const DAY: i64 = 86_400;
const DELETE_ARCHIVED_AFTER_DAYS: i64 = 60;
const DELETE_NEVER_ARCHIVED_AFTER_DAYS: i64 = 365;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub state: State,
    pub updated_at: Timestamp,
    pub is_archived: bool,
    pub has_facts: bool,
    pub found: Found,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub account_id: AccountId,
    pub pull_request: PullRequest,
    pub found: Found,
    pub archived_at: Option<Timestamp>,
    pub fetched_at: Timestamp,
}

struct RawStored {
    account_id: AccountId,
    archived_at: Option<Timestamp>,
    found: String,
    facts: Option<String>,
    fetched_at: Timestamp,
}

impl RawStored {
    fn into_stored(self) -> Option<Stored> {
        let facts = self.facts?;
        let pull_request = parse_facts(&facts)?;
        Some(Stored {
            account_id: self.account_id,
            pull_request,
            found: parse_found(&self.found),
            archived_at: self.archived_at,
            fetched_at: self.fetched_at,
        })
    }
}

fn raw_stored(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawStored> {
    Ok(RawStored {
        account_id: row.get(0)?,
        archived_at: row.get(1)?,
        found: row.get(2)?,
        facts: row.get(3)?,
        fetched_at: row.get(4)?,
    })
}

struct RawKnown {
    id: String,
    owner: String,
    repo: String,
    number: i64,
    state: String,
    updated_at: Timestamp,
    archived_at: Option<Timestamp>,
    found: String,
    facts: Option<String>,
}

impl RawKnown {
    fn into_known(self) -> Result<Known, StoreError> {
        let has_facts = self
            .facts
            .as_deref()
            .is_some_and(|facts| parse_facts(facts).is_some());
        Ok(Known {
            id: self.id,
            owner: self.owner,
            repo: self.repo,
            number: self.number,
            state: state_from_name(&self.state)?,
            updated_at: self.updated_at,
            is_archived: self.archived_at.is_some(),
            has_facts,
            found: parse_found(&self.found),
        })
    }
}

fn raw_known(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawKnown> {
    Ok(RawKnown {
        id: row.get(0)?,
        owner: row.get(1)?,
        repo: row.get(2)?,
        number: row.get(3)?,
        state: row.get(4)?,
        updated_at: row.get(5)?,
        archived_at: row.get(6)?,
        found: row.get(7)?,
        facts: row.get(8)?,
    })
}

fn stored_rows(
    conn: &Connection,
    sql: &str,
    params: &[&dyn rusqlite::ToSql],
) -> Result<Vec<Stored>, StoreError> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(params, raw_stored)?;
    let mut stored = Vec::new();
    for row in rows {
        if let Some(item) = row?.into_stored() {
            stored.push(item);
        }
    }
    Ok(stored)
}

impl Store {
    /// What the sync compares with. Includes archived, merged and closed ones,
    /// and ones without facts.
    pub fn known(&self, account: AccountId) -> Result<Vec<Known>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, owner, repo, number, state, updated_at, archived_at, found, facts
               FROM pull_requests
              WHERE account_id = ?1
              ORDER BY id",
        )?;
        let rows = stmt.query_map([account], raw_known)?;
        let mut known = Vec::new();
        for row in rows {
            known.push(row?.into_known()?);
        }
        Ok(known)
    }

    /// A full fetch: facts and bodies. Keeps `found` and `archived_at`; a new
    /// row starts with `Found::default()`.
    pub fn save_fetched(
        &self,
        account: AccountId,
        fetched: &[Fetched],
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let found = to_json(&Found::default())?;
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut pull_requests = tx.prepare(
                "INSERT INTO pull_requests
                    (account_id, id, owner, repo, number, title, state, updated_at,
                     archived_at, found, facts, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?9, ?10, ?11)
                 ON CONFLICT (account_id, id) DO UPDATE SET
                    owner = excluded.owner,
                    repo = excluded.repo,
                    number = excluded.number,
                    title = excluded.title,
                    state = excluded.state,
                    updated_at = excluded.updated_at,
                    facts = excluded.facts,
                    fetched_at = excluded.fetched_at",
            )?;
            let mut bodies = tx.prepare(
                "INSERT INTO bodies (account_id, pull_request_id, document)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT (account_id, pull_request_id)
                 DO UPDATE SET document = excluded.document",
            )?;
            for fetched in fetched {
                let pull_request = &fetched.pull_request;
                let facts = to_json(pull_request)?;
                let document = to_json(&fetched.bodies)?;
                pull_requests.execute(params![
                    account,
                    &pull_request.id,
                    &pull_request.owner,
                    &pull_request.repo,
                    pull_request.number,
                    &pull_request.title,
                    state_name(pull_request.state),
                    pull_request.updated_at,
                    &found,
                    &facts,
                    now
                ])?;
                bodies.execute(params![account, &pull_request.id, document])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Facts that a check changed. Only updates rows that exist, and leaves
    /// `bodies` and `fetched_at` alone.
    pub fn save_facts(
        &self,
        account: AccountId,
        pull_requests: &[PullRequest],
    ) -> Result<(), StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE pull_requests
                    SET owner = ?3, repo = ?4, number = ?5, title = ?6,
                        state = ?7, updated_at = ?8, facts = ?9
                  WHERE account_id = ?1 AND id = ?2",
            )?;
            for pull_request in pull_requests {
                let facts = to_json(pull_request)?;
                stmt.execute(params![
                    account,
                    &pull_request.id,
                    &pull_request.owner,
                    &pull_request.repo,
                    pull_request.number,
                    &pull_request.title,
                    state_name(pull_request.state),
                    pull_request.updated_at,
                    facts
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn save_found(
        &self,
        account: AccountId,
        found: &[(String, Found)],
    ) -> Result<(), StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx
                .prepare("UPDATE pull_requests SET found = ?3 WHERE account_id = ?1 AND id = ?2")?;
            for (id, found) in found {
                let document = to_json(found)?;
                stmt.execute(params![account, id, document])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Removes the rows for `ids` and their bodies and asks.
    pub fn forget(&self, account: AccountId, ids: &[String]) -> Result<(), StoreError> {
        if ids.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt =
                tx.prepare("DELETE FROM pull_requests WHERE account_id = ?1 AND id = ?2")?;
            for id in ids {
                stmt.execute(params![account, id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Open and not archived, of all accounts, with facts.
    pub fn open_pull_requests(&self) -> Result<Vec<Stored>, StoreError> {
        let conn = self.lock();
        stored_rows(
            &conn,
            "SELECT account_id, archived_at, found, facts, fetched_at
               FROM pull_requests
              WHERE state = 'open' AND archived_at IS NULL AND facts IS NOT NULL
              ORDER BY account_id, id",
            &[],
        )
    }

    /// The archive, most recently archived first.
    pub fn archived_pull_requests(&self) -> Result<Vec<Stored>, StoreError> {
        let conn = self.lock();
        stored_rows(
            &conn,
            "SELECT account_id, archived_at, found, facts, fetched_at
               FROM pull_requests
              WHERE archived_at IS NOT NULL AND facts IS NOT NULL
              ORDER BY archived_at DESC, account_id, id",
            &[],
        )
    }

    /// One pull request with its bodies, whatever its state.
    pub fn pull_request(
        &self,
        key: &PullRequestKey,
    ) -> Result<Option<(Stored, Bodies)>, StoreError> {
        let conn = self.lock();
        let raw = conn
            .query_row(
                "SELECT account_id, archived_at, found, facts, fetched_at
                   FROM pull_requests
                  WHERE account_id = ?1 AND id = ?2",
                params![key.account_id, &key.id],
                raw_stored,
            )
            .optional()?;
        let Some(stored) = raw.and_then(RawStored::into_stored) else {
            return Ok(None);
        };
        let document: Option<Option<String>> = conn
            .query_row(
                "SELECT document FROM bodies WHERE account_id = ?1 AND pull_request_id = ?2",
                params![key.account_id, &key.id],
                |row| row.get(0),
            )
            .optional()?;
        let bodies = match document {
            Some(Some(document)) => parse_bodies(&document).unwrap_or_default(),
            _ => Bodies::default(),
        };
        Ok(Some((stored, bodies)))
    }

    /// By address, without regard to case. An open one first, then the lowest
    /// account id.
    pub fn find_pull_request(
        &self,
        owner: &str,
        repo: &str,
        number: i64,
    ) -> Result<Option<PullRequestKey>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT account_id, id, facts FROM pull_requests
              WHERE owner = ?1 AND repo = ?2 AND number = ?3 AND facts IS NOT NULL
              ORDER BY CASE WHEN state = 'open' THEN 0 ELSE 1 END, account_id, id",
        )?;
        let rows = stmt.query_map(params![owner, repo, number], |row| {
            Ok((
                row.get::<_, AccountId>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (account_id, id, facts) = row?;
            if parse_facts(&facts).is_some() {
                return Ok(Some(PullRequestKey { account_id, id }));
            }
        }
        Ok(None)
    }

    /// Archives the pull requests. An earlier archive time is kept.
    pub fn archive(&self, keys: &[PullRequestKey], now: Timestamp) -> Result<(), StoreError> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE pull_requests
                    SET archived_at = COALESCE(archived_at, ?3)
                  WHERE account_id = ?1 AND id = ?2",
            )?;
            for key in keys {
                stmt.execute(params![key.account_id, &key.id, now])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn unarchive(&self, keys: &[PullRequestKey]) -> Result<(), StoreError> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE pull_requests SET archived_at = NULL
                  WHERE account_id = ?1 AND id = ?2",
            )?;
            for key in keys {
                stmt.execute(params![key.account_id, &key.id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Archives merged and closed pull requests that weren't updated for
    /// `days` days, unless `days` is 0. Deletes merged and closed ones 60 days
    /// after they were archived, and those that never were after 365 days
    /// without an update. Never touches an open one.
    pub fn tidy(&self, days: i64, now: Timestamp) -> Result<bool, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let mut changed = 0;
        changed += tx.execute(
            "DELETE FROM pull_requests
              WHERE state IN ('merged', 'closed')
                AND archived_at IS NOT NULL
                AND archived_at <= ?1",
            [now - DELETE_ARCHIVED_AFTER_DAYS * DAY],
        )?;
        changed += tx.execute(
            "DELETE FROM pull_requests
              WHERE state IN ('merged', 'closed')
                AND archived_at IS NULL
                AND updated_at <= ?1",
            [now - DELETE_NEVER_ARCHIVED_AFTER_DAYS * DAY],
        )?;
        if days > 0 {
            changed += tx.execute(
                "UPDATE pull_requests
                    SET archived_at = ?1
                  WHERE state IN ('merged', 'closed')
                    AND archived_at IS NULL
                    AND updated_at <= ?2",
                params![now, now - days * DAY],
            )?;
        }
        tx.commit()?;
        Ok(changed > 0)
    }
}
