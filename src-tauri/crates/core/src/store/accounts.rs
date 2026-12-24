use rusqlite::{Connection, OptionalExtension, params};

use super::{Store, StoreError, parse_list, to_json};
use crate::model::{Account, AccountId, Timestamp, Viewer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub login: String,
    pub label: String,
    pub avatar_url: Option<String>,
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncTimes {
    pub last_synced_at: Option<Timestamp>,
    pub teams_checked_at: Option<Timestamp>,
}

struct RawAccount {
    id: AccountId,
    login: String,
    label: String,
    avatar_url: Option<String>,
    scopes: String,
}

impl RawAccount {
    fn into_account(self) -> Result<Account, StoreError> {
        Ok(Account {
            id: self.id,
            login: self.login,
            label: self.label,
            avatar_url: self.avatar_url,
            scopes: parse_list(&self.scopes)?,
        })
    }
}

fn raw_account(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawAccount> {
    Ok(RawAccount {
        id: row.get(0)?,
        login: row.get(1)?,
        label: row.get(2)?,
        avatar_url: row.get(3)?,
        scopes: row.get(4)?,
    })
}

fn load_account(conn: &Connection, id: AccountId) -> Result<Option<Account>, StoreError> {
    let raw = conn
        .query_row(
            "SELECT id, login, label, avatar_url, scopes FROM accounts WHERE id = ?1",
            [id],
            raw_account,
        )
        .optional()?;
    raw.map(RawAccount::into_account).transpose()
}

impl Store {
    /// Every account, by id.
    pub fn accounts(&self) -> Result<Vec<Account>, StoreError> {
        let conn = self.lock();
        let mut stmt =
            conn.prepare("SELECT id, login, label, avatar_url, scopes FROM accounts ORDER BY id")?;
        let rows = stmt.query_map([], raw_account)?;
        let mut accounts = Vec::new();
        for row in rows {
            accounts.push(row?.into_account()?);
        }
        Ok(accounts)
    }

    pub fn account(&self, id: AccountId) -> Result<Option<Account>, StoreError> {
        let conn = self.lock();
        load_account(&conn, id)
    }

    pub fn account_by_login(&self, login: &str) -> Result<Option<Account>, StoreError> {
        let conn = self.lock();
        let raw = conn
            .query_row(
                "SELECT id, login, label, avatar_url, scopes FROM accounts WHERE login = ?1",
                [login],
                raw_account,
            )
            .optional()?;
        raw.map(RawAccount::into_account).transpose()
    }

    /// Adds an account. The login is unique without regard to case.
    pub fn add_account(&self, account: &NewAccount, now: Timestamp) -> Result<Account, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM accounts WHERE login = ?1)",
            [&account.login],
            |row| row.get(0),
        )?;
        if exists {
            return Err(StoreError::Duplicate);
        }
        let scopes = to_json(&account.scopes)?;
        tx.execute(
            "INSERT INTO accounts
                (login, label, avatar_url, scopes, teams, teams_checked_at, last_synced_at, created_at)
             VALUES (?1, ?2, ?3, ?4, '[]', NULL, NULL, ?5)",
            params![
                &account.login,
                &account.label,
                account.avatar_url.as_deref(),
                scopes,
                now
            ],
        )?;
        let id = tx.last_insert_rowid();
        let created = load_account(&tx, id)?.expect("the account was just inserted");
        tx.commit()?;
        Ok(created)
    }

    pub fn update_sign_in(
        &self,
        id: AccountId,
        avatar_url: Option<&str>,
        scopes: &[String],
    ) -> Result<Option<Account>, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let scopes = to_json(scopes)?;
        tx.execute(
            "UPDATE accounts SET avatar_url = ?2, scopes = ?3 WHERE id = ?1",
            params![id, avatar_url, scopes],
        )?;
        let account = load_account(&tx, id)?;
        tx.commit()?;
        Ok(account)
    }

    pub fn rename_account(
        &self,
        id: AccountId,
        label: &str,
    ) -> Result<Option<Account>, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE accounts SET label = ?2 WHERE id = ?1",
            params![id, label],
        )?;
        let account = load_account(&tx, id)?;
        tx.commit()?;
        Ok(account)
    }

    /// The login and picture GitHub has for this account now. Returns whether
    /// anything changed. Changes nothing, and returns false, if another
    /// account already has that login.
    pub fn save_viewer(
        &self,
        id: AccountId,
        login: &str,
        avatar_url: Option<&str>,
    ) -> Result<bool, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let current: Option<(String, String, Option<String>)> = tx
            .query_row(
                "SELECT login, label, avatar_url FROM accounts WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((old_login, old_label, old_avatar)) = current else {
            return Ok(false);
        };
        let taken: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM accounts WHERE login = ?1 AND id <> ?2)",
            params![login, id],
            |row| row.get(0),
        )?;
        if taken {
            return Ok(false);
        }
        let new_label = if old_label == old_login {
            login.to_string()
        } else {
            old_label.clone()
        };
        let changed =
            old_login != login || old_avatar.as_deref() != avatar_url || old_label != new_label;
        if !changed {
            return Ok(false);
        }
        tx.execute(
            "UPDATE accounts SET login = ?2, avatar_url = ?3, label = ?4 WHERE id = ?1",
            params![id, login, avatar_url, new_label],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Removes the account and everything that belongs to it.
    pub fn remove_account(&self, id: AccountId) -> Result<bool, StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let removed = tx.execute("DELETE FROM accounts WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(removed > 0)
    }

    /// Login and teams, for `derive`.
    pub fn viewer(&self, id: AccountId) -> Result<Option<Viewer>, StoreError> {
        let conn = self.lock();
        let raw: Option<(String, String)> = conn
            .query_row(
                "SELECT login, teams FROM accounts WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        match raw {
            Some((login, teams)) => Ok(Some(Viewer {
                login,
                teams: parse_list(&teams)?,
            })),
            None => Ok(None),
        }
    }

    pub fn save_teams(
        &self,
        id: AccountId,
        teams: &[String],
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let conn = self.lock();
        let teams = to_json(teams)?;
        conn.execute(
            "UPDATE accounts SET teams = ?2, teams_checked_at = ?3 WHERE id = ?1",
            params![id, teams, now],
        )?;
        Ok(())
    }

    pub fn sync_times(&self, id: AccountId) -> Result<SyncTimes, StoreError> {
        let conn = self.lock();
        let times: Option<(Option<Timestamp>, Option<Timestamp>)> = conn
            .query_row(
                "SELECT last_synced_at, teams_checked_at FROM accounts WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        Ok(match times {
            Some((last_synced_at, teams_checked_at)) => SyncTimes {
                last_synced_at,
                teams_checked_at,
            },
            None => SyncTimes {
                last_synced_at: None,
                teams_checked_at: None,
            },
        })
    }

    pub fn finish_sync(&self, id: AccountId, now: Timestamp) -> Result<(), StoreError> {
        let conn = self.lock();
        conn.execute(
            "UPDATE accounts SET last_synced_at = ?2 WHERE id = ?1",
            params![id, now],
        )?;
        Ok(())
    }
}
