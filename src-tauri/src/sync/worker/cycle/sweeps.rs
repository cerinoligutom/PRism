//! What a sync does once everything is fetched: archive and delete.

use crate::db::{lock_db, DbHandle};
use crate::triage::query::{
    archive_retention_sweep, auto_archive_sweep, delete_unrelated, delete_untracked_relations,
    forget_gone,
};

/// Archive what ended long enough ago and delete what's no longer needed.
/// Returns how many pull requests were deleted. A failure is only logged,
/// because the next sync does the same again.
pub(super) fn run(db: &DbHandle) -> usize {
    sweep(db).unwrap_or_else(|err| {
        tracing::warn!(%err, "sync sweeps failed");
        0
    })
}

fn sweep(db: &DbHandle) -> rusqlite::Result<usize> {
    let mut conn = lock_db(db)?;
    let tx = conn.transaction()?;
    let days = tx.query_row(
        "SELECT auto_archive_days FROM app_settings WHERE id = 1",
        [],
        |row| row.get(0),
    )?;
    let archived = auto_archive_sweep(&tx, days)?;
    forget_gone(&tx)?;
    delete_untracked_relations(&tx)?;
    let deleted = archive_retention_sweep(&tx, days)? + delete_unrelated(&tx)?;
    tx.commit()?;
    tracing::info!(days, archived, deleted, "sync sweeps complete");
    Ok(deleted)
}
