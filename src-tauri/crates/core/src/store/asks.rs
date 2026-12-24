use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};

use super::{Store, StoreError, parse_ask};
use crate::model::{
    AccountId, ActivityItem, ActivityState, Ask, Mark, Marks, PullRequestKey, Row, Signals,
    Timestamp,
};

type AskKey = (AccountId, String, String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raised {
    pub pull_request: PullRequestKey,
    pub ask: Ask,
}

const INSERT_ASK: &str = "INSERT INTO asks
    (account_id, pull_request_id, \"key\", snapshot, noticed_at, seen_at, done_at, cleared_at)
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, NULL)";

const REVIVE_ASK: &str = "UPDATE asks SET cleared_at = NULL
    WHERE account_id = ?1 AND pull_request_id = ?2 AND \"key\" = ?3
      AND cleared_at IS NOT NULL";

const CLEAR_ASK: &str = "UPDATE asks SET cleared_at = ?4
    WHERE account_id = ?1 AND pull_request_id = ?2 AND \"key\" = ?3
      AND cleared_at IS NULL";

struct ExistingRow {
    account_id: AccountId,
    pull_request_id: String,
    ask_key: String,
    cleared: bool,
}

struct ActivityRow {
    account_id: AccountId,
    pull_request_id: String,
    owner: String,
    repo: String,
    number: i64,
    title: String,
    base_branch: String,
    snapshot: String,
    seen_at: Option<Timestamp>,
    done_at: Option<Timestamp>,
    cleared_at: Option<Timestamp>,
}

fn load_existing(conn: &Connection) -> Result<HashMap<AskKey, bool>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT account_id, pull_request_id, \"key\", cleared_at IS NOT NULL FROM asks")?;
    let rows = stmt.query_map([], |row| {
        Ok(ExistingRow {
            account_id: row.get(0)?,
            pull_request_id: row.get(1)?,
            ask_key: row.get(2)?,
            cleared: row.get(3)?,
        })
    })?;
    let mut existing = HashMap::new();
    for row in rows {
        let row = row?;
        existing.insert(
            (row.account_id, row.pull_request_id, row.ask_key),
            row.cleared,
        );
    }
    Ok(existing)
}

fn load_accounts(conn: &Connection) -> Result<HashSet<AccountId>, StoreError> {
    let mut stmt = conn.prepare("SELECT id FROM accounts")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    let mut accounts = HashSet::new();
    for row in rows {
        accounts.insert(row?);
    }
    Ok(accounts)
}

fn load_pull_requests(conn: &Connection) -> Result<HashSet<(AccountId, String)>, StoreError> {
    let mut stmt = conn.prepare("SELECT account_id, id FROM pull_requests")?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut pull_requests = HashSet::new();
    for row in rows {
        pull_requests.insert(row?);
    }
    Ok(pull_requests)
}

impl Store {
    /// What was seen and done, by pull request id. Also for asks that were
    /// cleared, because `derive` needs those.
    pub fn marks(&self, account: AccountId) -> Result<HashMap<String, Marks>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT pull_request_id, \"key\", seen_at IS NOT NULL, done_at IS NOT NULL
               FROM asks
              WHERE account_id = ?1",
        )?;
        let rows = stmt.query_map([account], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, bool>(3)?,
            ))
        })?;
        let mut marks: HashMap<String, Marks> = HashMap::new();
        for row in rows {
            let (pull_request_id, ask_key, seen, done) = row?;
            marks.entry(pull_request_id).or_default().insert(
                ask_key,
                Mark {
                    seen: seen || done,
                    done,
                },
            );
        }
        Ok(marks)
    }

    /// Compares the asks in `rows` with the stored ones and returns those that
    /// are stored for the first time. `rows` is the whole inbox, so a stored
    /// ask that isn't in it is cleared. For an account in `as_seen`, new asks
    /// are stored as seen.
    pub fn record_asks(
        &self,
        rows: &[Row],
        as_seen: &HashSet<AccountId>,
        now: Timestamp,
    ) -> Result<Vec<Raised>, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let existing = load_existing(&tx)?;
        let accounts = load_accounts(&tx)?;
        let pull_requests = load_pull_requests(&tx)?;

        let mut seen: HashSet<AskKey> = HashSet::new();
        let mut current: Vec<(AskKey, &PullRequestKey, &Ask)> = Vec::new();
        for row in rows {
            for ask in &row.asks {
                let lookup = (row.key.account_id, row.key.id.clone(), ask.key.clone());
                if seen.insert(lookup.clone()) {
                    current.push((lookup, &row.key, ask));
                }
            }
        }

        let mut raised = Vec::new();
        for (lookup, key, ask) in current {
            if let Some(cleared) = existing.get(&lookup) {
                if *cleared {
                    tx.execute(REVIVE_ASK, params![lookup.0, &lookup.1, &lookup.2])?;
                }
                continue;
            }
            if !accounts.contains(&key.account_id)
                || !pull_requests.contains(&(key.account_id, key.id.clone()))
            {
                continue;
            }
            let snapshot = super::to_json(ask)?;
            let seen_at = as_seen.contains(&key.account_id).then_some(now);
            tx.execute(
                INSERT_ASK,
                params![lookup.0, &lookup.1, &lookup.2, snapshot, now, seen_at],
            )?;
            raised.push(Raised {
                pull_request: key.clone(),
                ask: ask.clone(),
            });
        }

        for (lookup, cleared) in &existing {
            if !*cleared && !seen.contains(lookup) {
                tx.execute(CLEAR_ASK, params![lookup.0, &lookup.1, &lookup.2, now])?;
            }
        }
        tx.commit()?;
        Ok(raised)
    }

    pub fn mark_seen(
        &self,
        key: &PullRequestKey,
        asks: &[String],
        now: Timestamp,
    ) -> Result<(), StoreError> {
        if asks.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE asks SET seen_at = COALESCE(seen_at, ?4)
                  WHERE account_id = ?1 AND pull_request_id = ?2 AND \"key\" = ?3",
            )?;
            for ask in asks {
                stmt.execute(params![key.account_id, &key.id, ask, now])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn mark_all_seen(
        &self,
        account_id: Option<AccountId>,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let conn = self.lock();
        conn.execute(
            "UPDATE asks SET seen_at = ?1
              WHERE seen_at IS NULL
                AND (?2 IS NULL OR pull_request_id IN (SELECT id FROM pull_requests WHERE account_id = ?2))",
            params![now, account_id],
        )?;
        Ok(())
    }

    pub fn mark_done(
        &self,
        key: &PullRequestKey,
        asks: &[String],
        now: Timestamp,
    ) -> Result<(), StoreError> {
        if asks.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE asks
                    SET seen_at = COALESCE(seen_at, ?4),
                        done_at = COALESCE(done_at, ?4)
                  WHERE account_id = ?1 AND pull_request_id = ?2 AND \"key\" = ?3",
            )?;
            for ask in asks {
                stmt.execute(params![key.account_id, &key.id, ask, now])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Undoes marking an ask as done. It stays seen.
    pub fn undo_done(&self, key: &PullRequestKey, asks: &[String]) -> Result<(), StoreError> {
        if asks.is_empty() {
            return Ok(());
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE asks SET done_at = NULL
                  WHERE account_id = ?1 AND pull_request_id = ?2 AND \"key\" = ?3
                    AND done_at IS NOT NULL",
            )?;
            for ask in asks {
                stmt.execute(params![key.account_id, &key.id, ask])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Newest first by when it happened, then by the newest row. `New`: neither
    /// seen nor over, and `signals.includes(kind)`. `Over`: done or cleared.
    /// Else `Seen`.
    pub fn activity(
        &self,
        signals: &Signals,
        limit: usize,
    ) -> Result<Vec<ActivityItem>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT a.account_id, a.pull_request_id, p.owner, p.repo, p.number, p.title,
                    COALESCE(json_extract(p.facts, '$.base_branch'), ''),
                    a.snapshot, a.seen_at, a.done_at, a.cleared_at
               FROM asks a
               JOIN pull_requests p
                 ON p.account_id = a.account_id AND p.id = a.pull_request_id
              ORDER BY json_extract(a.snapshot, '$.at') DESC, a.rowid DESC
              LIMIT ?1",
        )?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = stmt.query_map([limit], |row| {
            Ok(ActivityRow {
                account_id: row.get(0)?,
                pull_request_id: row.get(1)?,
                owner: row.get(2)?,
                repo: row.get(3)?,
                number: row.get(4)?,
                title: row.get(5)?,
                base_branch: row.get(6)?,
                snapshot: row.get(7)?,
                seen_at: row.get(8)?,
                done_at: row.get(9)?,
                cleared_at: row.get(10)?,
            })
        })?;
        let mut items = Vec::new();
        for row in rows {
            let row = row?;
            let Some(ask) = parse_ask(&row.snapshot) else {
                continue;
            };
            let over = row.done_at.is_some() || row.cleared_at.is_some();
            let state = if over {
                ActivityState::Over
            } else if row.seen_at.is_none() && signals.includes(ask.kind) {
                ActivityState::New
            } else {
                ActivityState::Seen
            };
            items.push(ActivityItem {
                pull_request: PullRequestKey {
                    account_id: row.account_id,
                    id: row.pull_request_id,
                },
                owner: row.owner,
                repo: row.repo,
                number: row.number,
                title: row.title,
                base_branch: row.base_branch,
                ask,
                state,
            });
        }
        Ok(items)
    }
}
