//! What asked for you lately, in the order it happened.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Ask, PullRequestKey};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ActivityItem {
    pub pull_request: PullRequestKey,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub title: String,
    /// The branch it would merge into, taken from the stored facts.
    pub base_branch: String,
    /// As it was when it came up.
    pub ask: Ask,
    pub state: ActivityState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ActivityState {
    New,
    Seen,
    /// You marked it as done, answered it, or it no longer applies.
    Over,
}
