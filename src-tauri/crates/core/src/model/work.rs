//! Your own work over time, for the page "Stats".
//!
//! [`PastPullRequest`] is what PRism keeps of a pull request you opened or
//! reviewed. It's a copy that can be fetched again, like the other facts.
//! [`WorkStats`] is what the page shows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AccountId, Person, Progress, ReviewState, State, SyncProblem, Timestamp};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastPullRequest {
    /// GitHub's node id.
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub url: String,
    pub title: String,
    /// `None` when the account no longer exists.
    pub author: Option<Person>,
    /// You opened it. Otherwise it's somebody else's, and you reviewed it.
    pub is_yours: bool,
    pub state: State,
    pub is_draft: bool,
    pub opened_at: Timestamp,
    pub updated_at: Timestamp,
    /// When it was merged or closed.
    pub closed_at: Option<Timestamp>,
    pub additions: i64,
    pub deletions: i64,
    /// Oldest first.
    pub draft_changes: Vec<DraftChange>,
    /// When somebody asked for your review by name, oldest first. Empty for
    /// your own.
    pub asked_at: Vec<Timestamp>,
    /// The submitted ones, oldest first. Everybody's for your own pull
    /// requests, and only yours for somebody else's.
    pub reviews: Vec<PastReview>,
}

/// It was marked as ready for review, or turned back into a draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftChange {
    pub at: Timestamp,
    pub is_draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastReview {
    pub author: Option<Person>,
    /// What it said, also when it was dismissed later.
    pub state: ReviewState,
    pub at: Timestamp,
    /// Comments on the code that came with it.
    pub comments: i64,
}

/// The time the stats are about. The window makes it, because the days start at
/// midnight where you are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkSpan {
    /// Where the time before it starts, which it's compared with. That time
    /// ends at the first edge.
    pub previous_from: Timestamp,
    /// Where each part starts, oldest first, and last of all where the last one
    /// ends. There's a bar for each part.
    pub edges: Vec<Timestamp>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkStats {
    pub now: WorkNumbers,
    /// The same for the time before.
    pub before: WorkNumbers,
    /// One for each part of the span.
    pub parts: Vec<WorkPart>,
    /// The one with the most of your work first.
    pub repositories: Vec<WorkRepository>,
    /// Without bots. The one you worked with most first.
    pub people: Vec<WorkPerson>,
    /// Your own that were merged, the newest first.
    pub merged: Vec<WorkItem>,
    /// Other people's that you reviewed, the newest first.
    pub reviewed: Vec<WorkItem>,
}

/// Bots never count as reviewers. Every number of seconds is a median.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkNumbers {
    /// Your own pull requests.
    pub opened: i64,
    pub merged: i64,
    /// Closed without being merged.
    pub closed: i64,
    /// Lines in what was merged.
    pub additions: i64,
    pub deletions: i64,
    /// Merged ones that somebody else had reviewed.
    pub merged_after_review: i64,
    /// Those of them that nobody had requested changes on.
    pub merged_first_try: i64,
    /// From being ready for review until it was merged.
    pub merge_seconds: Option<i64>,
    /// From being ready for review until somebody else's first review.
    pub first_review_seconds: Option<i64>,
    /// Other people's pull requests that you reviewed, each once.
    pub reviewed: i64,
    /// Your last verdict on each. The three add up to `reviewed`.
    pub approved: i64,
    pub changes_requested: i64,
    pub commented: i64,
    /// Your comments on the code in those reviews.
    pub code_comments: i64,
    /// From being asked by name until you reviewed.
    pub answer_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkPart {
    pub from: Timestamp,
    pub merged: i64,
    pub reviewed: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkRepository {
    pub owner: String,
    pub name: String,
    pub merged: i64,
    pub reviewed: i64,
    pub merge_seconds: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkPerson {
    pub person: Person,
    /// How many of yours they reviewed.
    pub reviewed_yours: i64,
    /// How many of theirs you reviewed.
    pub you_reviewed: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WorkItem {
    /// GitHub's id, the same as in a pull request's key.
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub url: String,
    pub title: String,
    pub author: Option<Person>,
    pub state: State,
    pub is_draft: bool,
    pub additions: i64,
    pub deletions: i64,
    /// When it was merged, or when you last reviewed it.
    pub at: Timestamp,
    /// How long it took until it was merged, or until you reviewed it.
    pub seconds: Option<i64>,
    /// For a merged one, `approved` when it went through without a request for
    /// changes, and `None` when nobody else reviewed it. For a reviewed one, your
    /// last verdict.
    pub verdict: Option<ReviewState>,
}

/// How much of your past pull requests is there for one account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct HistoryStatus {
    pub account_id: AccountId,
    /// Everything since then is there. `None` when nothing is yet.
    pub known_since: Option<Timestamp>,
    /// When PRism last looked for changes.
    pub refreshed_at: Option<Timestamp>,
    /// Set while it's loading.
    pub progress: Option<Progress>,
    /// Why the last attempt failed. `None` once one succeeds.
    pub problem: Option<SyncProblem>,
}
