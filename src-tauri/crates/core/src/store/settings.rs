use rusqlite::{OptionalExtension, params};

use super::{Store, StoreError, parse_found, to_json};
use crate::model::{AccountId, Repository, Settings};

impl Store {
    /// The defaults if there are none, or if they can't be read.
    pub fn settings(&self) -> Result<Settings, StoreError> {
        let conn = self.lock();
        let raw: Option<String> = conn
            .query_row("SELECT document FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(raw) = raw else {
            return Ok(Settings::default());
        };
        match serde_json::from_str::<Settings>(&raw) {
            Ok(settings) => Ok(settings.checked()),
            Err(err) => {
                tracing::warn!(error = %err, "the settings document could not be read; using defaults");
                Ok(Settings::default())
            }
        }
    }

    /// Stores and returns `settings.checked()`.
    pub fn save_settings(&self, settings: Settings) -> Result<Settings, StoreError> {
        let checked = settings.checked();
        let document = to_json(&checked)?;
        let conn = self.lock();
        conn.execute(
            "INSERT INTO settings (id, document) VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET document = excluded.document",
            [document],
        )?;
        Ok(checked)
    }

    /// What GitHub listed, and tracked ones GitHub didn't list, by owner and
    /// name.
    pub fn repositories(&self, account: AccountId) -> Result<Vec<Repository>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT owner, name, is_private, is_tracked FROM (
                SELECT r.owner AS owner, r.name AS name, r.is_private AS is_private,
                       EXISTS (
                           SELECT 1 FROM tracked_repositories t
                            WHERE t.account_id = r.account_id
                              AND t.owner = r.owner
                              AND t.name = r.name
                       ) AS is_tracked
                  FROM repositories r
                 WHERE r.account_id = ?1
                UNION ALL
                SELECT t.owner, t.name, 0, 1
                  FROM tracked_repositories t
                 WHERE t.account_id = ?1
                   AND NOT EXISTS (
                       SELECT 1 FROM repositories r
                        WHERE r.account_id = t.account_id
                          AND r.owner = t.owner
                          AND r.name = t.name
                   )
             )
             ORDER BY owner COLLATE NOCASE, name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([account], |row| {
            Ok(Repository {
                owner: row.get(0)?,
                name: row.get(1)?,
                is_private: row.get::<_, i64>(2)? != 0,
                is_tracked: row.get::<_, i64>(3)? != 0,
            })
        })?;
        let mut repositories = Vec::new();
        for row in rows {
            repositories.push(row?);
        }
        Ok(repositories)
    }

    /// Replaces the list. `is_tracked` in the argument is ignored.
    pub fn save_repositories(
        &self,
        account: AccountId,
        repositories: &[Repository],
    ) -> Result<(), StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM repositories WHERE account_id = ?1", [account])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO repositories (account_id, owner, name, is_private)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for repository in repositories {
                stmt.execute(params![
                    account,
                    &repository.owner,
                    &repository.name,
                    repository.is_private
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn track_repository(
        &self,
        account: AccountId,
        owner: &str,
        name: &str,
        tracked: bool,
    ) -> Result<(), StoreError> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        if tracked {
            tx.execute(
                "INSERT INTO tracked_repositories (account_id, owner, name)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT DO NOTHING",
                params![account, owner, name],
            )?;
            tx.commit()?;
            return Ok(());
        }
        tx.execute(
            "DELETE FROM tracked_repositories
              WHERE account_id = ?1 AND owner = ?2 AND name = ?3",
            params![account, owner, name],
        )?;
        let rows: Vec<(String, String)> = {
            let mut stmt = tx.prepare(
                "SELECT id, found FROM pull_requests
                  WHERE account_id = ?1 AND owner = ?2 AND repo = ?3",
            )?;
            let rows = stmt.query_map(params![account, owner, name], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?;
            let mut found = Vec::new();
            for row in rows {
                found.push(row?);
            }
            found
        };
        for (id, raw) in rows {
            let mut found = parse_found(&raw);
            if !found.tracked {
                continue;
            }
            if !found.involved && !found.team_review {
                tx.execute(
                    "DELETE FROM pull_requests WHERE account_id = ?1 AND id = ?2",
                    params![account, id],
                )?;
            } else {
                found.tracked = false;
                let document = to_json(&found)?;
                tx.execute(
                    "UPDATE pull_requests SET found = ?3 WHERE account_id = ?1 AND id = ?2",
                    params![account, id, document],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn tracked_repositories(
        &self,
        account: AccountId,
    ) -> Result<Vec<(String, String)>, StoreError> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT owner, name FROM tracked_repositories
              WHERE account_id = ?1
              ORDER BY owner COLLATE NOCASE, name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([account], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let mut tracked = Vec::new();
        for row in rows {
            tracked.push(row?);
        }
        Ok(tracked)
    }
}
