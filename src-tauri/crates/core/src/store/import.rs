use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, params};

use super::{StoreError, to_json};
use crate::model::{AccountId, Settings, Timestamp};

const MINIMUM_VERSION: i64 = 20;
const V1_DEFAULT_SYNC_SECONDS: i64 = 300;
const LEGACY_BUSY_TIMEOUT: Duration = Duration::from_secs(5);

struct LegacyAccount {
    id: AccountId,
    login: String,
    label: String,
    scopes: Vec<String>,
    created_at: Timestamp,
}

pub(super) struct Imported {
    accounts: Vec<LegacyAccount>,
    tracked: Vec<(AccountId, String, String)>,
    settings: Settings,
    highest_account_id: AccountId,
}

/// Reads version 1's choices when its file exists. A problem with one part is
/// logged and that part is left empty or at its defaults, so an import can
/// never stop PRism starting.
pub(super) fn read_legacy(path: &Path) -> Option<Imported> {
    if !path.exists() {
        return None;
    }
    match read(path) {
        Ok(imported) => imported,
        Err(err) => {
            tracing::warn!(error = %err, "could not read version 1's database; starting empty");
            None
        }
    }
}

fn read(path: &Path) -> Result<Option<Imported>, StoreError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(LEGACY_BUSY_TIMEOUT)?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version < MINIMUM_VERSION {
        tracing::warn!(
            version,
            "version 1's database is too old to import; starting empty"
        );
        return Ok(None);
    }
    let (accounts, highest_account_id) = match read_accounts(&conn) {
        Ok(accounts) => accounts,
        Err(err) => {
            tracing::warn!(
                error = %err,
                "could not read version 1 accounts; importing without them"
            );
            (Vec::new(), 0)
        }
    };
    let tracked = match read_tracked(&conn) {
        Ok(tracked) => tracked,
        Err(err) => {
            tracing::warn!(
                error = %err,
                "could not read version 1 tracked repositories; importing without them"
            );
            Vec::new()
        }
    };
    let settings = match read_settings(&conn) {
        Ok(settings) => settings,
        Err(err) => {
            tracing::warn!(
                error = %err,
                "could not read version 1 settings; using defaults"
            );
            Settings::default()
        }
    };
    Ok(Some(Imported {
        accounts,
        tracked,
        settings,
        highest_account_id,
    }))
}

fn read_accounts(conn: &Connection) -> Result<(Vec<LegacyAccount>, AccountId), StoreError> {
    let highest_account_id: AccountId =
        conn.query_row("SELECT COALESCE(MAX(id), 0) FROM accounts", [], |row| {
            row.get(0)
        })?;
    let mut stmt = conn.prepare(
        "SELECT id, login, label, scopes, created_at
           FROM accounts
          WHERE host = 'github.com'
          ORDER BY id",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, AccountId>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Timestamp>(4)?,
        ))
    })?;
    let mut accounts = Vec::new();
    for row in rows {
        let (id, login, label, scopes, created_at) = row?;
        accounts.push(LegacyAccount {
            id,
            login,
            label,
            scopes: decode_scopes(&scopes),
            created_at,
        });
    }
    Ok((accounts, highest_account_id))
}

fn read_tracked(conn: &Connection) -> Result<Vec<(AccountId, String, String)>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT r.account_id, r.owner, r.name
           FROM repos r
           JOIN accounts a ON a.id = r.account_id
          WHERE a.host = 'github.com' AND r.is_tracked = 1
          ORDER BY r.account_id, r.owner, r.name",
    )?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    let mut tracked = Vec::new();
    for row in rows {
        tracked.push(row?);
    }
    Ok(tracked)
}

fn read_settings(conn: &Connection) -> Result<Settings, StoreError> {
    let (notifications, archive_days, check_updates, last_seen, sync_seconds): (
        i64,
        i64,
        i64,
        Option<String>,
        i64,
    ) = conn.query_row(
        "SELECT notifications_enabled, auto_archive_days, auto_update_enabled,
                last_seen_version, sync_interval_seconds
           FROM app_settings
          WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )?;
    let mut settings = Settings {
        notifications: notifications != 0,
        archive_after_days: archive_days,
        check_for_updates: check_updates != 0,
        last_seen_version: last_seen,
        ..Settings::default()
    };
    if sync_seconds != V1_DEFAULT_SYNC_SECONDS {
        settings.sync_seconds = sync_seconds;
    }
    Ok(settings.checked())
}

fn decode_scopes(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        Vec::new()
    } else {
        raw.split(',').map(str::to_string).collect()
    }
}

pub(super) fn write_legacy(conn: &Connection, data: &Imported) -> Result<(), StoreError> {
    {
        let mut stmt = conn.prepare(
            "INSERT INTO accounts
                (id, login, label, avatar_url, scopes, teams, teams_checked_at,
                 last_synced_at, created_at)
             VALUES (?1, ?2, ?3, NULL, ?4, '[]', NULL, NULL, ?5)",
        )?;
        for account in &data.accounts {
            let scopes = to_json(&account.scopes)?;
            stmt.execute(params![
                account.id,
                &account.login,
                &account.label,
                scopes,
                account.created_at
            ])?;
        }
    }
    {
        let imported: std::collections::HashSet<AccountId> =
            data.accounts.iter().map(|account| account.id).collect();
        let mut stmt = conn.prepare(
            "INSERT OR IGNORE INTO tracked_repositories (account_id, owner, name)
             VALUES (?1, ?2, ?3)",
        )?;
        for (account_id, owner, name) in &data.tracked {
            if imported.contains(account_id) {
                stmt.execute(params![account_id, owner, name])?;
            }
        }
    }
    let document = to_json(&data.settings)?;
    conn.execute(
        "INSERT INTO settings (id, document) VALUES (1, ?1)
         ON CONFLICT (id) DO UPDATE SET document = excluded.document",
        [document],
    )?;
    reserve_account_ids(conn, data.highest_account_id)?;
    Ok(())
}

/// Version 1's ids name keychain entries, so a new account must never get one
/// that version 1 used, even for an account on another host that isn't copied.
fn reserve_account_ids(conn: &Connection, highest: AccountId) -> Result<(), StoreError> {
    if highest <= 0 {
        return Ok(());
    }
    let updated = conn.execute(
        "UPDATE sqlite_sequence SET seq = MAX(seq, ?1) WHERE name = 'accounts'",
        [highest],
    )?;
    if updated == 0 {
        conn.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('accounts', ?1)",
            [highest],
        )?;
    }
    Ok(())
}
