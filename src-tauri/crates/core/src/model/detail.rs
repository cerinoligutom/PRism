//! Everything the detail pane shows about one pull request.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CheckRun, Event, Person, ReviewState, Row, Timestamp};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct PullRequestDetail {
    /// The same as in the list, so the two can't disagree.
    pub row: Row,
    /// HTML from GitHub. The window cleans it before showing it.
    pub description: String,
    /// The ones that need you first, then the open ones, then the resolved
    /// ones. Within those, the most recently active first.
    pub threads: Vec<ThreadDetail>,
    /// The general conversation and the reviews, oldest first.
    pub stream: Vec<StreamEntry>,
    pub checks: Vec<CheckRun>,
    /// Oldest first.
    pub events: Vec<Event>,
    pub stats: Stats,
    /// When this was fetched from GitHub.
    pub fetched_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ThreadDetail {
    pub id: String,
    pub url: String,
    pub path: String,
    pub line: Option<i64>,
    pub state: ThreadState,
    pub is_outdated: bool,
    pub resolved_by: Option<Person>,
    /// The key of the ask it belongs to, if it needs you.
    pub ask: Option<String>,
    /// The code around it, as a diff.
    pub hunk: String,
    pub comments: Vec<CommentDetail>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ThreadState {
    NeedsYou,
    Open,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CommentDetail {
    pub id: String,
    pub url: String,
    pub author: Option<Person>,
    pub at: Timestamp,
    pub html: String,
    /// It's part of an ask you haven't seen.
    pub is_new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct StreamEntry {
    pub kind: StreamKind,
    /// Set for a review.
    pub review: Option<ReviewState>,
    pub comment: CommentDetail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum StreamKind {
    Comment,
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Stats {
    /// Comments in threads by people, including deleted accounts.
    pub thread_comments: i64,
    /// Comments in the general discussion by people, including deleted accounts.
    pub general_comments: i64,
    /// Submitted review summaries by people, including deleted accounts.
    pub review_summaries: i64,
    /// Comments and review summaries by bots, in those same three places.
    pub bot_comments: i64,
    /// Everyone who commented or reviewed, without bots. The most active first.
    pub participants: Vec<Person>,
    /// Submitted reviews by people, including deleted accounts.
    pub reviews: i64,
    /// Those of them that approved it, and those that requested changes.
    pub approvals: i64,
    pub change_requests: i64,
    pub threads: i64,
    pub threads_resolved: i64,
    /// When the oldest thread that isn't resolved was started.
    pub oldest_open_thread_at: Option<Timestamp>,
    /// The median time until another person answers in a thread a person started.
    pub response_seconds: Option<i64>,
    /// From being ready for review until the first review by someone else.
    pub first_review_seconds: Option<i64>,
    /// Who gave that review.
    pub first_review_by: Option<Person>,
    /// The newest comment or submitted review by a person, or by a bot if no
    /// person wrote anything.
    pub last_comment_at: Option<Timestamp>,
}
