//! Sync polling scheduler configuration.
//!
//! Default interval and clamping live here. Each account's loop waits for its
//! next cycle with [`SchedulerConfig::wait`], so a new interval applies to the
//! wait in progress without restarting the task.
//!
//! The current interval is persisted on the `app_settings` singleton so the
//! user's chosen cadence survives an app restart. Helpers below read/write
//! the column; the worker init in `lib.rs` reads on startup, the
//! `set_sync_interval` command writes on every change.
//!
//! `0` is a sentinel for Manual mode (issue #358): the per-account loop parks
//! until an explicit refresh nudge arrives or another interval is picked. It
//! mirrors `auto_archive_days = 0` as the "off" value and bypasses the
//! `[MIN, MAX]` clamp.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::{timeout, Instant};

use crate::db::{lock_db, DbHandle};

pub const DEFAULT_INTERVAL_SECS: u64 = 300;
pub const MIN_INTERVAL_SECS: u64 = 30;
pub const MAX_INTERVAL_SECS: u64 = 3600;

/// Manual-mode sentinel. Persisted as `sync_interval_seconds = 0` and parks
/// the per-account loop until an explicit refresh nudge fires.
pub const MANUAL_INTERVAL_SECS: u64 = 0;

/// Fraction of the rate budget that must remain before a cycle is allowed to
/// run. Mirrors PRD §8.2 / ADR 0004 ("under 20% of 5000/hr per account").
pub const RATE_BUDGET_GUARD_PCT: u8 = 20;

/// The poll interval, which tells every loop that's waiting when it changes. The
/// setter clamps positive values to `[MIN_INTERVAL_SECS, MAX_INTERVAL_SECS]`; `0`
/// passes through as the Manual sentinel.
#[derive(Debug)]
pub struct SchedulerConfig {
    interval_secs: watch::Sender<u64>,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self::new(DEFAULT_INTERVAL_SECS)
    }
}

impl SchedulerConfig {
    pub fn new(interval_secs: u64) -> Self {
        Self {
            interval_secs: watch::Sender::new(clamp_interval_secs(interval_secs)),
        }
    }

    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn interval(&self) -> Duration {
        Duration::from_secs(self.interval_secs())
    }

    pub fn interval_secs(&self) -> u64 {
        *self.interval_secs.borrow()
    }

    /// `true` when the scheduler is in Manual mode (interval == 0). The
    /// per-account loop parks instead of ticking in this state.
    pub fn is_manual(&self) -> bool {
        self.interval_secs() == MANUAL_INTERVAL_SECS
    }

    /// Replace the interval, for the waits in progress as well. Positive values
    /// clamp to the nearest bound; `0` passes through as Manual mode.
    pub fn set_interval(&self, secs: u64) {
        self.interval_secs.send_replace(clamp_interval_secs(secs));
    }

    /// Wait until the next cycle is due, which in Manual mode it never is. If the
    /// interval changes in the meantime, the new one counts from when the wait
    /// began. `show` gets the seconds that are left, at first and after every
    /// change.
    pub async fn wait(&self, show: impl Fn(Option<u64>)) {
        let began = Instant::now();
        let mut interval = self.interval_secs.subscribe();
        loop {
            let secs = *interval.borrow_and_update();
            if secs == MANUAL_INTERVAL_SECS {
                show(None);
                let _ = interval.changed().await;
                continue;
            }
            let left = secs.saturating_sub(began.elapsed().as_secs());
            show(Some(left));
            let change = timeout(Duration::from_secs(left), interval.changed());
            if change.await.is_err() {
                return;
            }
        }
    }
}

/// Clamp a poll interval into a runnable value. Positive inputs clamp to
/// `[MIN_INTERVAL_SECS, MAX_INTERVAL_SECS]`; `0` is the Manual sentinel and
/// passes through unchanged.
pub fn clamp_interval_secs(secs: u64) -> u64 {
    if secs == MANUAL_INTERVAL_SECS {
        return MANUAL_INTERVAL_SECS;
    }
    secs.clamp(MIN_INTERVAL_SECS, MAX_INTERVAL_SECS)
}

/// Read the persisted poll interval from `app_settings`. Returns `None` if
/// the column read fails (DB locked, migration mid-flight, transient I/O) or
/// the value is negative (legacy "missing" marker); the caller should fall
/// back to `DEFAULT_INTERVAL_SECS`. `0` returns `Some(0)` — the Manual
/// sentinel. Positive values are re-clamped to `[MIN_INTERVAL_SECS,
/// MAX_INTERVAL_SECS]` in case the persisted value predates a range bump.
pub fn read_persisted_interval(db: &DbHandle) -> Option<u64> {
    let conn = match lock_db(db) {
        Ok(conn) => conn,
        Err(err) => {
            tracing::error!(%err, "sync: read persisted interval - db lock failed");
            return None;
        }
    };
    match conn.query_row(
        "SELECT sync_interval_seconds FROM app_settings WHERE id = 1",
        [],
        |row| row.get::<_, i64>(0),
    ) {
        Ok(secs) if secs >= 0 => Some(clamp_interval_secs(secs as u64)),
        Ok(_) => None,
        Err(err) => {
            tracing::warn!(%err, "sync: read persisted interval - query failed");
            None
        }
    }
}

/// Write the (clamped) poll interval back to `app_settings`. Called from
/// the `set_sync_interval` Tauri command after the in-memory value has
/// been updated, so a write failure doesn't desync the runtime — the
/// runtime change still applies; only the persisted value is missed.
pub fn write_persisted_interval(db: &DbHandle, secs: u64) -> Result<(), rusqlite::Error> {
    let conn = lock_db(db)?;
    let clamped = clamp_interval_secs(secs) as i64;
    conn.execute(
        "UPDATE app_settings SET sync_interval_seconds = ?1, updated_at = strftime('%s', 'now') WHERE id = 1",
        [clamped],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use tokio::time::sleep;

    use super::*;

    #[test]
    fn default_interval_matches_constant() {
        let cfg = SchedulerConfig::default();
        assert_eq!(cfg.interval_secs(), DEFAULT_INTERVAL_SECS);
    }

    #[test]
    fn interval_below_minimum_clamps_up() {
        let cfg = SchedulerConfig::new(5);
        assert_eq!(cfg.interval_secs(), MIN_INTERVAL_SECS);
    }

    #[test]
    fn interval_above_maximum_clamps_down() {
        let cfg = SchedulerConfig::new(9_999);
        assert_eq!(cfg.interval_secs(), MAX_INTERVAL_SECS);
    }

    #[test]
    fn set_interval_replaces_clamped_value() {
        let cfg = SchedulerConfig::default();
        cfg.set_interval(45);
        assert_eq!(cfg.interval_secs(), 45);
        cfg.set_interval(10_000);
        assert_eq!(cfg.interval_secs(), MAX_INTERVAL_SECS);
    }

    #[test]
    fn manual_sentinel_passes_through_clamp() {
        assert_eq!(clamp_interval_secs(0), 0);
    }

    #[test]
    fn clamp_floors_below_minimum() {
        assert_eq!(clamp_interval_secs(1), MIN_INTERVAL_SECS);
        assert_eq!(
            clamp_interval_secs(MIN_INTERVAL_SECS - 1),
            MIN_INTERVAL_SECS
        );
    }

    #[test]
    fn clamp_ceilings_above_maximum() {
        assert_eq!(clamp_interval_secs(7_200), MAX_INTERVAL_SECS);
        assert_eq!(clamp_interval_secs(u64::MAX), MAX_INTERVAL_SECS);
    }

    #[test]
    fn clamp_passes_through_in_range_values() {
        assert_eq!(clamp_interval_secs(60), 60);
        assert_eq!(clamp_interval_secs(1_800), 1_800);
        assert_eq!(clamp_interval_secs(3_600), 3_600);
    }

    /// How many seconds a wait takes if the interval changes in the meantime, or
    /// `None` if it's still going on a day later.
    async fn wait_with_change(from: u64, to: u64, changed_after: u64) -> Option<u64> {
        let cfg = SchedulerConfig::new(from);
        let began = Instant::now();
        let change = async {
            sleep(Duration::from_secs(changed_after)).await;
            cfg.set_interval(to);
            sleep(Duration::from_secs(86_400)).await;
        };
        tokio::select! {
            _ = cfg.wait(|_| {}) => Some(began.elapsed().as_secs()),
            _ = change => None,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_interval_counts_from_when_the_wait_began() {
        for (from, to, changed_after, ends_after) in [
            (MANUAL_INTERVAL_SECS, 300, 60, Some(300)),
            (MANUAL_INTERVAL_SECS, 300, 600, Some(600)),
            (3600, 30, 60, Some(60)),
            (30, 3600, 10, Some(3600)),
            (300, 300, 60, Some(300)),
            (300, MANUAL_INTERVAL_SECS, 60, None),
        ] {
            let ended_after = wait_with_change(from, to, changed_after).await;
            assert_eq!(ended_after, ends_after, "{from} to {to}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_wait_shows_what_is_left_after_a_change() {
        let cfg = SchedulerConfig::new(MANUAL_INTERVAL_SECS);
        let shown = RefCell::new(Vec::new());
        let change = async {
            sleep(Duration::from_secs(60)).await;
            cfg.set_interval(300);
        };
        tokio::join!(cfg.wait(|left| shown.borrow_mut().push(left)), change);
        assert_eq!(shown.into_inner(), [None, Some(240)]);
    }

    #[test]
    fn is_manual_flips_on_zero() {
        let cfg = SchedulerConfig::default();
        assert!(!cfg.is_manual());
        cfg.set_interval(0);
        assert!(cfg.is_manual());
        cfg.set_interval(60);
        assert!(!cfg.is_manual());
    }
}
