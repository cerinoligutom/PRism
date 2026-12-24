//! How far the copy of GitHub is.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AccountId, Timestamp};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SyncStatus {
    pub account_id: AccountId,
    pub phase: SyncPhase,
    pub last_synced_at: Option<Timestamp>,
    pub next_sync_at: Option<Timestamp>,
    /// Set while a first sync, or another long one, is loading pull requests.
    pub progress: Option<Progress>,
    /// Why the last attempt failed. `None` once one succeeds.
    pub problem: Option<SyncProblem>,
    /// Pull requests GitHub wouldn't hand over, such as `acme/web#12`.
    pub unreadable: Vec<String>,
    pub budget: Option<Budget>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SyncPhase {
    Waiting,
    Syncing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Progress {
    pub done: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SyncProblem {
    /// GitHub couldn't be reached.
    Offline,
    /// The person has to sign in again.
    SignedOut,
    /// GitHub asked PRism to wait.
    RateLimited,
    /// GitHub has a problem of its own.
    Outage,
    /// The keychain didn't hand over the sign-in.
    Keychain,
    Unexpected,
}

/// How much of GitHub's hourly allowance is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Budget {
    pub limit: i64,
    pub remaining: i64,
    pub resets_at: Timestamp,
}
