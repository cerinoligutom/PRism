//! SQLite: the copy of what GitHub said, and everything the person did in
//! PRism. This is the only module with SQL.

mod accounts;
mod asks;
mod history;
mod import;
mod pull_requests;
mod settings;

pub use accounts::{NewAccount, SyncTimes};
pub use asks::Raised;
pub use history::Reach;
pub use pull_requests::{Known, Stored};

use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use thiserror::Error;

use crate::model::{Ask, Bodies, Found, PullRequest, State};

/// The shape of the stored facts JSON documents. Raise it whenever their
/// shape changes: the documents are dropped and fetched again.
pub const FACTS_VERSION: i64 = 1;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

const HISTORY: &str = "
CREATE TABLE history (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    document TEXT NOT NULL,
    PRIMARY KEY (account_id, id)
) STRICT;

CREATE TABLE history_reach (
    account_id INTEGER PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    known_since INTEGER NOT NULL,
    refreshed_at INTEGER NOT NULL,
    left_out_since INTEGER
) STRICT;
";

const STEPS: &[&str] = &[SCHEMA, HISTORY];

const SCHEMA_VERSION: i64 = STEPS.len() as i64;

const SCHEMA: &str = "
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    login TEXT NOT NULL COLLATE NOCASE UNIQUE,
    label TEXT NOT NULL,
    avatar_url TEXT,
    scopes TEXT NOT NULL,
    teams TEXT NOT NULL,
    teams_checked_at INTEGER,
    last_synced_at INTEGER,
    created_at INTEGER NOT NULL
) STRICT;

CREATE TABLE settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    document TEXT NOT NULL
) STRICT;

CREATE TABLE tracked_repositories (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    owner TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL COLLATE NOCASE,
    PRIMARY KEY (account_id, owner, name)
) STRICT;

CREATE TABLE repositories (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    owner TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL COLLATE NOCASE,
    is_private INTEGER NOT NULL,
    PRIMARY KEY (account_id, owner, name)
) STRICT;

CREATE TABLE pull_requests (
    account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    owner TEXT NOT NULL COLLATE NOCASE,
    repo TEXT NOT NULL COLLATE NOCASE,
    number INTEGER NOT NULL,
    title TEXT NOT NULL,
    state TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    archived_at INTEGER,
    found TEXT NOT NULL,
    facts TEXT,
    fetched_at INTEGER NOT NULL,
    PRIMARY KEY (account_id, id)
) STRICT;

CREATE TABLE bodies (
    account_id INTEGER NOT NULL,
    pull_request_id TEXT NOT NULL,
    document TEXT,
    PRIMARY KEY (account_id, pull_request_id),
    FOREIGN KEY (account_id, pull_request_id)
        REFERENCES pull_requests (account_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE asks (
    account_id INTEGER NOT NULL,
    pull_request_id TEXT NOT NULL,
    \"key\" TEXT NOT NULL,
    snapshot TEXT NOT NULL,
    noticed_at INTEGER NOT NULL,
    seen_at INTEGER,
    done_at INTEGER,
    cleared_at INTEGER,
    PRIMARY KEY (account_id, pull_request_id, \"key\"),
    FOREIGN KEY (account_id, pull_request_id)
        REFERENCES pull_requests (account_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE facts_version (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    version INTEGER NOT NULL
) STRICT;

CREATE INDEX idx_pull_requests_address
    ON pull_requests (owner, repo, number);

CREATE INDEX idx_pull_requests_state_archived
    ON pull_requests (state, archived_at);

CREATE INDEX idx_pull_requests_archived
    ON pull_requests (archived_at DESC)
    WHERE archived_at IS NOT NULL;

CREATE INDEX idx_asks_noticed
    ON asks (noticed_at DESC);
";

#[derive(Debug, Error)]
pub enum StoreError {
    /// The file was written by a newer PRism, which may know tables or columns
    /// this build doesn't. Nothing is migrated or read.
    #[error("the database was created by a newer version of PRism")]
    NewerVersion { found: i64, known: i64 },
    #[error("the account is already connected")]
    Duplicate,
    #[error("the database could not be opened or read: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("the file could not be read or written: {0}")]
    Io(#[from] std::io::Error),
    #[error("a stored document could not be read: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the database contains an unexpected value: {0}")]
    Corrupt(String),
}

/// The one connection, shared behind an `Arc` and locked for each call.
#[derive(Debug)]
pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Opens `prism-v2.sqlite` in `directory`, creating both if needed.
    pub fn open(directory: &Path) -> Result<Store, StoreError> {
        std::fs::create_dir_all(directory)?;
        let path = directory.join("prism-v2.sqlite");
        let exists = path.exists();
        let version = if exists {
            Some(read_user_version(&path)?)
        } else {
            None
        };
        if let Some(found) = version
            && found > SCHEMA_VERSION
        {
            return Err(StoreError::NewerVersion {
                found,
                known: SCHEMA_VERSION,
            });
        }
        // A file left behind before the first schema transaction committed has
        // user_version 0, so it still needs the version 1 import.
        let imported = if version.unwrap_or(0) == 0 {
            import::read_legacy(&directory.join("prism.sqlite"))
        } else {
            None
        };

        prepare_file(&path, exists)?;
        let mut conn = Connection::open(&path)?;
        configure(&conn)?;
        migrate(&mut conn, imported)?;
        apply_facts_version(&mut conn)?;
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    /// For tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn in_memory() -> Store {
        let mut conn = Connection::open_in_memory().expect("in-memory database opens");
        configure(&conn).expect("in-memory database is configured");
        migrate(&mut conn, None).expect("schema applies");
        apply_facts_version(&mut conn).expect("facts version is recorded");
        Store {
            conn: Mutex::new(conn),
        }
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Connection> {
        crate::lock(&self.conn)
    }
}

fn read_user_version(path: &Path) -> Result<i64, StoreError> {
    let read = |conn: &Connection| -> Result<i64, StoreError> {
        Ok(conn.pragma_query_value(None, "user_version", |row| row.get(0))?)
    };
    match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(conn) => {
            conn.busy_timeout(BUSY_TIMEOUT)?;
            read(&conn)
        }
        Err(_) => {
            let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            conn.busy_timeout(BUSY_TIMEOUT)?;
            read(&conn)
        }
    }
}

#[cfg(unix)]
fn prepare_file(path: &Path, exists: bool) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    if exists {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
    } else {
        std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path)
            .map(drop)
    }
}

#[cfg(not(unix))]
fn prepare_file(_path: &Path, _exists: bool) -> std::io::Result<()> {
    Ok(())
}

fn configure(conn: &Connection) -> Result<(), StoreError> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    Ok(())
}

fn migrate(conn: &mut Connection, imported: Option<import::Imported>) -> Result<(), StoreError> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > SCHEMA_VERSION {
        return Err(StoreError::NewerVersion {
            found: current,
            known: SCHEMA_VERSION,
        });
    }
    for (index, sql) in STEPS.iter().enumerate().skip(current as usize) {
        let mut tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        if index == 0 {
            tx.execute(
                "INSERT INTO facts_version (id, version) VALUES (1, ?1)",
                [FACTS_VERSION],
            )?;
            if let Some(data) = &imported {
                import_in_savepoint(&mut tx, data)?;
            }
        }
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

fn import_in_savepoint(
    tx: &mut rusqlite::Transaction<'_>,
    data: &import::Imported,
) -> Result<(), StoreError> {
    let mut sp = tx.savepoint()?;
    match import::write_legacy(&sp, data) {
        Ok(()) => {
            sp.commit()?;
            Ok(())
        }
        Err(err) => {
            sp.rollback()?;
            tracing::warn!(error = %err, "could not import version 1's database; starting empty");
            Ok(())
        }
    }
}

fn apply_facts_version(conn: &mut Connection) -> Result<(), StoreError> {
    let stored: Option<i64> = conn
        .query_row(
            "SELECT version FROM facts_version WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if stored == Some(FACTS_VERSION) {
        return Ok(());
    }
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE pull_requests SET facts = NULL WHERE facts IS NOT NULL",
        [],
    )?;
    tx.execute(
        "UPDATE bodies SET document = NULL WHERE document IS NOT NULL",
        [],
    )?;
    tx.execute("DELETE FROM history", [])?;
    tx.execute("DELETE FROM history_reach", [])?;
    tx.execute(
        "INSERT INTO facts_version (id, version) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET version = excluded.version",
        [FACTS_VERSION],
    )?;
    tx.commit()?;
    Ok(())
}

pub(super) fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, StoreError> {
    Ok(serde_json::to_string(value)?)
}

pub(super) fn parse_list(raw: &str) -> Result<Vec<String>, StoreError> {
    Ok(serde_json::from_str(raw)?)
}

pub(super) fn parse_facts(raw: &str) -> Option<PullRequest> {
    match serde_json::from_str(raw) {
        Ok(facts) => Some(facts),
        Err(err) => {
            tracing::warn!(error = %err, "a stored facts document could not be read");
            None
        }
    }
}

pub(super) fn parse_bodies(raw: &str) -> Option<Bodies> {
    match serde_json::from_str(raw) {
        Ok(bodies) => Some(bodies),
        Err(err) => {
            tracing::warn!(error = %err, "a stored bodies document could not be read");
            None
        }
    }
}

pub(super) fn parse_found(raw: &str) -> Found {
    match serde_json::from_str(raw) {
        Ok(found) => found,
        Err(err) => {
            tracing::warn!(error = %err, "a stored found document could not be read");
            Found::default()
        }
    }
}

pub(super) fn parse_ask(raw: &str) -> Option<Ask> {
    match serde_json::from_str(raw) {
        Ok(ask) => Some(ask),
        Err(err) => {
            tracing::warn!(error = %err, "a stored ask snapshot could not be read");
            None
        }
    }
}

pub(super) fn state_name(state: State) -> &'static str {
    match state {
        State::Open => "open",
        State::Merged => "merged",
        State::Closed => "closed",
    }
}

pub(super) fn state_from_name(name: &str) -> Result<State, StoreError> {
    match name {
        "open" => Ok(State::Open),
        "merged" => Ok(State::Merged),
        "closed" => Ok(State::Closed),
        other => Err(StoreError::Corrupt(format!(
            "unknown pull request state {other:?}"
        ))),
    }
}

#[cfg(test)]
mod tests;
