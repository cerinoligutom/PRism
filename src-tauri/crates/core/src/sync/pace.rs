//! How long a task waits before its next round.

use std::time::Duration;

use crate::model::{AccountId, Budget, SyncProblem, Timestamp};

const RATE_LIMIT_MINIMUM: i64 = 60;
const RATE_LIMIT_FALLBACK: i64 = 300;
const LOW_BUDGET_FLOOR: i64 = 300;
const FOCUS_STALE: Timestamp = 30;
const PROBLEM_FIRST: i64 = 30;
const OFFLINE_MAXIMUM: i64 = 120;
const OTHER_MAXIMUM: i64 = 900;
pub(crate) const JITTER_PERCENT: i64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    Complete,
    RateLimited { retry_after: Option<Duration> },
    Problem { problem: SyncProblem, streak: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pacing {
    /// When a pause that has a fixed end finishes, even in manual mode.
    pub due_at: Option<Timestamp>,
    /// When the next round is planned to start on its own.
    pub next_sync_at: Option<Timestamp>,
    /// When a pause GitHub asked for ends.
    pub github_asked_until: Option<Timestamp>,
}

impl Pacing {
    pub(crate) fn none() -> Self {
        Self {
            due_at: None,
            next_sync_at: None,
            github_asked_until: None,
        }
    }

    pub(crate) fn github_asked_active(&self, now: Timestamp) -> bool {
        self.github_asked_until.is_some_and(|until| now < until)
    }
}

pub(crate) fn jitter_percent(account_id: AccountId, round: u64) -> i64 {
    let mut value = (account_id as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(round.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;
    let span = (JITTER_PERCENT * 2 + 1) as u64;
    (value % span) as i64 - JITTER_PERCENT
}

pub(crate) fn pace(
    cause: Cause,
    sync_seconds: i64,
    anchor: Timestamp,
    budget: Option<Budget>,
    jitter_percent: i64,
) -> Pacing {
    let automatic = sync_seconds > 0;
    match cause {
        Cause::Complete => {
            if !automatic {
                return Pacing::none();
            }
            let seconds = complete_wait(sync_seconds, anchor, budget, jitter_percent);
            let due = anchor.saturating_add(seconds);
            Pacing {
                due_at: Some(due),
                next_sync_at: Some(due),
                github_asked_until: None,
            }
        }
        Cause::RateLimited { retry_after } => {
            let seconds = rate_limit_wait(retry_after, budget, anchor).max(RATE_LIMIT_MINIMUM);
            let due = anchor.saturating_add(seconds);
            Pacing {
                due_at: Some(due),
                next_sync_at: automatic.then_some(due),
                github_asked_until: Some(due),
            }
        }
        Cause::Problem { problem, streak } => {
            let seconds = problem_wait(problem, streak);
            let due = anchor.saturating_add(seconds);
            Pacing {
                due_at: Some(due),
                next_sync_at: automatic.then_some(due),
                github_asked_until: None,
            }
        }
    }
}

fn complete_wait(
    sync_seconds: i64,
    anchor: Timestamp,
    budget: Option<Budget>,
    jitter_percent: i64,
) -> i64 {
    let jitter = jitter_percent.clamp(-JITTER_PERCENT, JITTER_PERCENT);
    let scaled = sync_seconds.saturating_mul(100 + jitter);
    let jittered = if jitter < 0 {
        scaled.saturating_add(99) / 100
    } else {
        scaled / 100
    };
    let Some(budget) = budget else {
        return jittered;
    };
    if budget.limit <= 0 || budget.remaining.saturating_mul(10) >= budget.limit {
        return jittered;
    }
    let reset_in = budget.resets_at.saturating_sub(anchor);
    if reset_in < LOW_BUDGET_FLOOR {
        reset_in.max(0)
    } else {
        jittered.max(LOW_BUDGET_FLOOR)
    }
}

fn rate_limit_wait(
    retry_after: Option<Duration>,
    budget: Option<Budget>,
    anchor: Timestamp,
) -> i64 {
    if let Some(retry_after) = retry_after {
        return i64::try_from(retry_after.as_secs()).unwrap_or(i64::MAX);
    }
    let Some(budget) = budget else {
        return RATE_LIMIT_FALLBACK;
    };
    if budget.remaining > 0 {
        return RATE_LIMIT_FALLBACK;
    }
    let seconds = budget.resets_at.saturating_sub(anchor);
    if seconds > 0 {
        seconds
    } else {
        RATE_LIMIT_FALLBACK
    }
}

fn problem_wait(problem: SyncProblem, streak: u32) -> i64 {
    let cap = if problem == SyncProblem::Offline {
        OFFLINE_MAXIMUM
    } else {
        OTHER_MAXIMUM
    };
    let exponent = streak.saturating_sub(1).min(6);
    let factor = 1i64 << exponent;
    PROBLEM_FIRST.saturating_mul(factor).min(cap)
}

pub(crate) fn focus_is_stale(last_round_ended: Timestamp, now: Timestamp) -> bool {
    now.saturating_sub(last_round_ended) > FOCUS_STALE
}
