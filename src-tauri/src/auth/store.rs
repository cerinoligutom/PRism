//! Account metadata store.
//!
//! Persists the non-secret half of an account (label, host, login, scopes,
//! expiry) to the `accounts` table in the SQLite cache. Tokens are never
//! stored here — they live in the OS keychain under `(SERVICE, account_id)`.
//!
//! The trait exists so tests can substitute an in-memory backing store
//! without touching SQLite.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, Transaction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use crate::github::auth::{AccountHandle, AccountId};

/// Non-secret account metadata. Tokens are never stored here — they live in
/// the OS keychain under `(SERVICE, account_id)`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub label: String,
    pub host: String,
    pub login: String,
    pub scopes: Vec<String>,
    /// RFC-3339 expiry of a personal access token added before ADR 0034, if it
    /// has one. `None` for a GitHub sign-in, which renews itself.
    pub expires_at: Option<String>,
    /// GitHub avatar URL for `login`, resolved at read time via
    /// `LEFT JOIN users ON users.login = accounts.login` (ADR 0013). The
    /// `users` cache is account-agnostic by design (keyed on `login` alone,
    /// with no `host` column), so the same handle on github.com and a GHE
    /// host would collide. v1 ships single-host (github.com) per ADR 0016 so
    /// the collision is theoretical; M5+ may add `host` to the cache once
    /// validated GHE support lands. Field is never written via `upsert`;
    /// `accounts` carries no `avatar_url` column.
    #[serde(default)]
    pub avatar_url: Option<String>,
}

impl Account {
    /// Build the per-account handle the GitHub HTTP layer expects.
    pub fn handle(&self) -> AccountHandle {
        AccountHandle {
            id: self.id,
            host: self.host.clone(),
            label: self.label.clone(),
        }
    }
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("account store I/O: {0}")]
    Io(String),
    #[error("no account with id {0}")]
    NotFound(AccountId),
}

pub trait AccountStore: Send + Sync {
    fn list(&self) -> Result<Vec<Account>, StoreError>;
    fn upsert(&self, account: Account) -> Result<(), StoreError>;
    fn remove(&self, id: AccountId) -> Result<(), StoreError>;
    fn next_id(&self) -> Result<AccountId, StoreError>;
}

/// SQLite-backed `AccountStore`. The connection is wrapped in a `Mutex`
/// because `rusqlite::Connection` is `!Sync`; the lock window is one
/// parameterised query per call.
pub struct SqlAccountStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqlAccountStore {
    pub fn new(conn: Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, StoreError> {
        self.conn
            .lock()
            .map_err(|e| StoreError::Io(format!("account store poisoned: {e}")))
    }
}

impl AccountStore for SqlAccountStore {
    fn list(&self) -> Result<Vec<Account>, StoreError> {
        let conn = self.lock()?;
        // `LEFT JOIN users` resolves the account's own avatar URL from the
        // shared cache populated by the sync worker (ADR 0013). The join is
        // on `login` alone (the `users` table has no `host` column), so a
        // shared handle across hosts would collide. See `Account::avatar_url`.
        let mut stmt = conn
            .prepare(
                "SELECT a.id, a.label, a.host, a.login, a.scopes, a.expires_at,
                        u.avatar_url
                     FROM accounts a
                     LEFT JOIN users u ON u.login = a.login
                     ORDER BY a.id",
            )
            .map_err(|e| StoreError::Io(e.to_string()))?;
        let rows = stmt
            .query_map([], row_to_account)
            .map_err(|e| StoreError::Io(e.to_string()))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| StoreError::Io(e.to_string()))
    }

    fn upsert(&self, account: Account) -> Result<(), StoreError> {
        let conn = self.lock()?;
        let scopes = encode_scopes(&account.scopes);
        conn.execute(
            "INSERT INTO accounts (id, label, host, login, scopes, created_at, expires_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, unixepoch(), ?6)
             ON CONFLICT(id) DO UPDATE SET
                 label      = excluded.label,
                 host       = excluded.host,
                 login      = excluded.login,
                 scopes     = excluded.scopes,
                 expires_at = excluded.expires_at",
            params![
                account.id as i64,
                account.label,
                account.host,
                account.login,
                scopes,
                account.expires_at,
            ],
        )
        .map(|_| ())
        .map_err(|e| StoreError::Io(e.to_string()))
    }

    fn remove(&self, id: AccountId) -> Result<(), StoreError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction()
            .map_err(|e| StoreError::Io(e.to_string()))?;
        hand_over_shared_prs(&tx, id as i64).map_err(|e| StoreError::Io(e.to_string()))?;
        // The `etags` table has no FK to `accounts` (issue #405), so the
        // accounts DELETE alone leaves the REST responses cached for this
        // account on disk. Keys are formatted `{account_id}:{method}:{rest}`
        // (see `github::etag::rest_key`), so a LIKE prefix scoped to `{id}:`
        // purges exactly the affected rows. Account IDs are numeric and `:` is
        // the fixed separator, so `1:%` matches `1:GET:...` without ever
        // matching `10:...` or other account-id prefixes.
        let id_prefix = format!("{}:", id as i64);
        tx.execute(
            "DELETE FROM etags WHERE key LIKE ?1 || '%'",
            params![id_prefix],
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;
        let affected = tx
            .execute("DELETE FROM accounts WHERE id = ?1", params![id as i64])
            .map_err(|e| StoreError::Io(e.to_string()))?;
        if affected == 0 {
            // No matching account; abandon the transaction so the etags
            // probe (which already ran above with the same id prefix) doesn't
            // accidentally clear unrelated rows on a typo'd id.
            tx.rollback().map_err(|e| StoreError::Io(e.to_string()))?;
            return Err(StoreError::NotFound(id));
        }
        tx.commit().map_err(|e| StoreError::Io(e.to_string()))?;
        Ok(())
    }

    fn next_id(&self) -> Result<AccountId, StoreError> {
        let conn = self.lock()?;
        let max_id: i64 = conn
            .query_row("SELECT IFNULL(MAX(id), 0) FROM accounts", [], |row| {
                row.get(0)
            })
            .map_err(|e| StoreError::Io(e.to_string()))?;
        Ok((max_id as AccountId) + 1)
    }
}

/// Deleting an account deletes its repos, and the PRs in them. Accounts can
/// share a repo, so give the PRs that concern another account to that account's
/// row for the repo (issue #487). It has none yet if it hasn't synced since the
/// two shared one, and the row can still have the name from before a rename.
fn hand_over_shared_prs(tx: &Transaction<'_>, account_id: i64) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO repos (account_id, github_id, owner, name, visibility)
         SELECT DISTINCT rel.account_id, own.github_id, own.owner, own.name, own.visibility
           FROM repos own
           JOIN pull_requests pr ON pr.repo_id = own.id
           JOIN pull_request_viewer_relations rel ON rel.pull_request_id = pr.id
          WHERE own.account_id = ?1
            AND rel.account_id <> ?1
         ON CONFLICT DO NOTHING",
        params![account_id],
    )?;
    tx.execute(
        "UPDATE OR IGNORE pull_requests
            SET repo_id = (
                SELECT other.id
                  FROM repos own, repos other, pull_request_viewer_relations rel
                 WHERE own.id = pull_requests.repo_id
                   AND rel.pull_request_id = pull_requests.id
                   AND other.account_id = rel.account_id
                   AND other.account_id <> own.account_id
                   AND (other.github_id = own.github_id
                        OR (other.owner = own.owner AND other.name = own.name))
                 ORDER BY other.github_id = own.github_id DESC
                 LIMIT 1
            )
          WHERE repo_id IN (SELECT id FROM repos WHERE account_id = ?1)",
        params![account_id],
    )?;
    Ok(())
}

fn row_to_account(row: &rusqlite::Row<'_>) -> rusqlite::Result<Account> {
    let id: i64 = row.get(0)?;
    let scopes: String = row.get(4)?;
    Ok(Account {
        id: id as AccountId,
        label: row.get(1)?,
        host: row.get(2)?,
        login: row.get(3)?,
        scopes: decode_scopes(&scopes),
        expires_at: row.get(5)?,
        avatar_url: row.get(6)?,
    })
}

/// Scopes are stored as a comma-joined string. GitHub scope names contain
/// colons (`read:org`) and word characters only — no commas — so CSV is a
/// safe, trivially round-trippable encoding for the `TEXT` column.
fn encode_scopes(scopes: &[String]) -> String {
    scopes.join(",")
}

fn decode_scopes(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        Vec::new()
    } else {
        raw.split(',').map(|s| s.to_string()).collect()
    }
}

/// One-shot import of the legacy `accounts.json` (the pre-#62 store) into the
/// SQL `accounts` table. If the file is absent, or the SQL table already has
/// rows, this is a no-op. On success the file is renamed to `accounts.json.bak`
/// so the import doesn't run again on subsequent startups.
///
/// Best-effort: anything that goes wrong is logged and swallowed so a corrupt
/// legacy file can't block startup.
pub fn import_legacy_json_if_present(
    store: &SqlAccountStore,
    data_dir: &Path,
) -> Result<(), StoreError> {
    let path = data_dir.join("accounts.json");
    if !path.exists() {
        return Ok(());
    }

    if !store.list()?.is_empty() {
        // Table is already populated — assume the swap has already happened.
        // Leave the legacy file alone so we can inspect it manually if needed.
        return Ok(());
    }

    let raw = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(err = %e, "legacy accounts.json: read failed; skipping import");
            return Ok(());
        }
    };
    if raw.trim().is_empty() {
        let _ = std::fs::rename(&path, path.with_extension("json.bak"));
        return Ok(());
    }
    let parsed: LegacyPersisted = match serde_json::from_str(&raw) {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!(err = %e, "legacy accounts.json: parse failed; skipping import");
            return Ok(());
        }
    };

    for account in &parsed.accounts {
        if let Err(e) = store.upsert(account.clone()) {
            tracing::warn!(
                account_id = account.id,
                err = %e,
                "legacy accounts.json: upsert failed; continuing"
            );
        }
    }

    if let Err(e) = std::fs::rename(&path, path.with_extension("json.bak")) {
        tracing::warn!(err = %e, "legacy accounts.json: rename to .bak failed");
    }
    Ok(())
}

/// Shape of the legacy JSON file. Matches the schema written by the
/// pre-#62 `JsonAccountStore`.
#[derive(Default, Deserialize)]
struct LegacyPersisted {
    #[serde(default)]
    accounts: Vec<Account>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrate;
    use tempfile::TempDir;

    fn fresh_store() -> SqlAccountStore {
        let mut conn = Connection::open_in_memory().expect("open in-memory db");
        migrate::run(&mut conn).expect("run migrations");
        SqlAccountStore::new(Arc::new(Mutex::new(conn)))
    }

    fn sample(id: AccountId, label: &str) -> Account {
        Account {
            id,
            label: label.into(),
            host: "github.com".into(),
            login: "ada".into(),
            scopes: vec!["repo".into(), "read:org".into()],
            expires_at: Some("2026-09-01T00:00:00Z".into()),
            avatar_url: None,
        }
    }

    #[test]
    fn list_is_empty_on_fresh_db() {
        let store = fresh_store();
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn upsert_inserts_then_round_trips() {
        let store = fresh_store();
        store.upsert(sample(1, "Work")).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0], sample(1, "Work"));
    }

    #[test]
    fn upsert_updates_existing_account_in_place() {
        let store = fresh_store();
        store.upsert(sample(1, "Work")).unwrap();

        let mut renamed = sample(1, "Renamed");
        renamed.scopes = vec!["repo".into()];
        renamed.expires_at = None;
        store.upsert(renamed.clone()).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0], renamed);
    }

    #[test]
    fn list_returns_accounts_ordered_by_id() {
        let store = fresh_store();
        let mut second = sample(2, "B");
        second.login = "grace".into();
        store.upsert(second).unwrap();
        store.upsert(sample(1, "A")).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.iter().map(|a| a.id).collect::<Vec<_>>(), vec![1, 2]);
    }

    #[test]
    fn remove_deletes_only_the_matching_account() {
        let store = fresh_store();
        let mut second = sample(2, "B");
        second.login = "grace".into();
        store.upsert(sample(1, "A")).unwrap();
        store.upsert(second).unwrap();
        store.remove(1).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, 2);
    }

    #[test]
    fn remove_returns_not_found_for_unknown_id() {
        let store = fresh_store();
        let err = store.remove(99).expect_err("expected NotFound");
        assert!(matches!(err, StoreError::NotFound(99)));
    }

    /// Issue #405: `etags` has no FK to `accounts`, so the accounts DELETE
    /// alone leaves a removed account's cached REST + GraphQL entries on
    /// disk. `remove` runs a `LIKE '{id}:%'` prefix delete in the same
    /// transaction so both move together.
    #[test]
    fn remove_purges_etags_owned_by_the_account() {
        let store = fresh_store();
        let mut second = sample(2, "B");
        second.login = "grace".into();
        store.upsert(sample(1, "A")).unwrap();
        store.upsert(second).unwrap();

        // Seed etag rows under each account's id-prefixed key namespace, plus
        // one row owned by account 11 to confirm the LIKE pattern doesn't
        // overrun into id-prefixed neighbours (1: vs 11:).
        {
            let conn = store.conn.lock().unwrap();
            for key in ["1:gql:abc", "1:GET:/repos/o/r", "2:gql:def", "11:gql:xyz"] {
                conn.execute(
                    "INSERT INTO etags (key, etag, last_seen_at, body_sha256)
                         VALUES (?1, 'etag', 0, NULL)",
                    params![key],
                )
                .unwrap();
            }
        }

        store.remove(1).unwrap();

        let remaining_keys: Vec<String> = {
            let conn = store.conn.lock().unwrap();
            let mut stmt = conn.prepare("SELECT key FROM etags ORDER BY key").unwrap();
            stmt.query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(
            remaining_keys,
            vec!["11:gql:xyz".to_string(), "2:gql:def".to_string()],
            "only account 1's etag rows should be purged"
        );
    }

    /// The NotFound branch leaves the etags table untouched: a typo'd id
    /// must not silently clear unrelated entries the prefix happens not to
    /// match. The rollback inside `remove` enforces this.
    #[test]
    fn remove_unknown_id_leaves_etags_intact() {
        let store = fresh_store();
        store.upsert(sample(1, "A")).unwrap();
        {
            let conn = store.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO etags (key, etag, last_seen_at, body_sha256)
                     VALUES ('1:gql:abc', 'etag', 0, NULL)",
                [],
            )
            .unwrap();
        }

        let err = store.remove(99).expect_err("expected NotFound");
        assert!(matches!(err, StoreError::NotFound(99)));

        let count: i64 = {
            let conn = store.conn.lock().unwrap();
            conn.query_row("SELECT COUNT(*) FROM etags", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(count, 1, "etags untouched on NotFound");
    }

    #[test]
    fn next_id_increments_with_each_upsert() {
        let store = fresh_store();
        assert_eq!(store.next_id().unwrap(), 1);

        store.upsert(sample(1, "Work")).unwrap();
        assert_eq!(store.next_id().unwrap(), 2);
    }

    #[test]
    fn list_resolves_avatar_url_via_users_join_when_present() {
        // ADR 0013: the sync worker populates `users(login, avatar_url)` for
        // every login it sees. `list` resolves the account's own avatar via
        // `LEFT JOIN users` so the Settings panel can render the real image
        // instead of the palette swatch.
        let store = fresh_store();
        store.upsert(sample(1, "Work")).unwrap();
        {
            let conn = store.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO users (login, avatar_url, last_seen_at)
                     VALUES (?1, ?2, ?3)",
                params![
                    "ada",
                    "https://avatars.githubusercontent.com/u/1?v=4",
                    0_i64
                ],
            )
            .unwrap();
        }

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            listed[0].avatar_url.as_deref(),
            Some("https://avatars.githubusercontent.com/u/1?v=4")
        );
    }

    #[test]
    fn list_returns_none_avatar_when_users_row_is_absent() {
        // An account added in this app session but not yet observed by any
        // sync cycle has no `users` row. The LEFT JOIN must surface `None`
        // cleanly so the UI's palette fallback can render.
        let store = fresh_store();
        store.upsert(sample(1, "Work")).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].avatar_url.is_none());
    }

    #[test]
    fn scopes_round_trip_when_empty() {
        let store = fresh_store();
        let mut acc = sample(1, "Work");
        acc.scopes = Vec::new();
        store.upsert(acc.clone()).unwrap();

        assert_eq!(store.list().unwrap()[0].scopes, Vec::<String>::new());
    }

    #[test]
    fn legacy_import_populates_empty_db() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("accounts.json");
        std::fs::write(
            &path,
            r#"{
                "next_id": 3,
                "accounts": [
                    {"id": 1, "label": "Work", "host": "github.com",
                     "login": "ada", "scopes": ["repo"], "expires_at": null},
                    {"id": 2, "label": "OSS", "host": "github.com",
                     "login": "grace", "scopes": ["repo", "read:org"],
                     "expires_at": "2026-09-01T00:00:00Z"}
                ]
            }"#,
        )
        .unwrap();

        let store = fresh_store();
        import_legacy_json_if_present(&store, dir.path()).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].label, "Work");
        assert_eq!(
            listed[1].scopes,
            vec!["repo".to_string(), "read:org".into()]
        );

        // File should have been renamed.
        assert!(!path.exists());
        assert!(dir.path().join("accounts.json.bak").exists());
    }

    #[test]
    fn legacy_import_is_noop_when_db_already_has_rows() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("accounts.json");
        std::fs::write(
            &path,
            r#"{"next_id":1,"accounts":[
                {"id":1,"label":"Stale","host":"github.com",
                 "login":"x","scopes":[],"expires_at":null}
            ]}"#,
        )
        .unwrap();

        let store = fresh_store();
        store.upsert(sample(7, "Live")).unwrap();
        import_legacy_json_if_present(&store, dir.path()).unwrap();

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, 7);
        // Legacy file is left in place so we can inspect it.
        assert!(path.exists());
    }

    #[test]
    fn legacy_import_is_noop_when_file_missing() {
        let dir = TempDir::new().unwrap();
        let store = fresh_store();
        import_legacy_json_if_present(&store, dir.path()).unwrap();
        assert!(store.list().unwrap().is_empty());
    }
}
