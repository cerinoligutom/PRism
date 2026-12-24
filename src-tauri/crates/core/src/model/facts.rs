//! What GitHub says about a pull request, as one account sees it.
//!
//! This is a copy that can always be fetched again, so nothing here records
//! what you did in PRism. [`PullRequest`] has everything the rules need and
//! stays small. [`Bodies`] has the long texts, which only the detail pane needs.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Unix time in seconds.
pub type Timestamp = i64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequest {
    /// GitHub's node id. It survives a repository being renamed or moved.
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub url: String,
    pub title: String,
    /// `None` when the account no longer exists.
    pub author: Option<Person>,
    pub state: State,
    pub is_draft: bool,
    pub base_branch: String,
    pub head_branch: String,
    pub head_sha: String,
    pub opened_at: Timestamp,
    pub updated_at: Timestamp,
    /// When it was merged or closed.
    pub closed_at: Option<Timestamp>,
    pub additions: i64,
    pub deletions: i64,
    pub changed_files: i64,
    pub labels: Vec<Label>,
    pub assignees: Vec<Person>,
    /// Whether this account is allowed to merge in the repository.
    pub viewer_can_merge: bool,
    /// `None` when the repository doesn't require a review.
    pub review_decision: Option<ReviewDecision>,
    pub mergeable: Mergeable,
    pub merge_state: MergeState,
    /// Merges by itself once everything passes.
    pub auto_merge: bool,
    pub queue: Option<QueuePosition>,
    pub stack: Option<StackPosition>,
    pub checks: Checks,
    /// Reviews that were asked for and not given yet.
    pub review_requests: Vec<ReviewRequest>,
    /// Oldest first.
    pub reviews: Vec<Review>,
    pub threads: Vec<Thread>,
    /// The general conversation, oldest first, without hidden comments.
    pub comments: Vec<Comment>,
    pub description: Description,
    /// Oldest first.
    pub events: Vec<Event>,
    pub observed: Observed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    Merged,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
pub struct Person {
    pub login: String,
    pub avatar_url: Option<String>,
    pub is_bot: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Label {
    pub name: String,
    /// Six hex digits, without a `#`.
    pub color: String,
}

/// GitHub's own verdict. It only gives one where a review is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approved,
    ChangesRequested,
    ReviewRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Mergeable {
    Yes,
    Conflicting,
    /// GitHub is still working it out.
    Unknown,
}

/// What GitHub's merge button would say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MergeState {
    Clean,
    /// The base branch has moved on, and a rule requires being up to date.
    Behind,
    /// A branch rule isn't met.
    Blocked,
    /// It has conflicts.
    Dirty,
    /// It can be merged, although a check that isn't required failed.
    Unstable,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct QueuePosition {
    /// 1 is next.
    pub position: i64,
    pub entered_at: Timestamp,
    pub estimated_seconds: Option<i64>,
}

/// Where a pull request sits in a stack, counted from the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct StackPosition {
    pub position: i64,
    pub size: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Checks {
    pub state: CheckState,
    pub total: i64,
    /// Succeeded, neutral or skipped, which is how GitHub counts too.
    pub passed: i64,
    pub failed: i64,
    pub running: i64,
    /// At most 100, the ones that need a look first.
    pub runs: Vec<CheckRun>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// There are no checks.
    None,
    Running,
    Passed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CheckRun {
    pub name: String,
    /// The workflow it belongs to, if it's a GitHub Actions job.
    pub workflow: Option<String>,
    pub outcome: CheckOutcome,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub url: Option<String>,
}

/// In the order they're listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CheckOutcome {
    /// Also a time-out, or a check that couldn't start.
    Failed,
    /// Someone has to approve or finish it on GitHub.
    ActionRequired,
    Cancelled,
    Running,
    /// Waiting for its turn.
    Queued,
    Passed,
    Neutral,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewRequest {
    pub reviewer: Reviewer,
    /// Asked by a CODEOWNERS file and not by a person.
    pub as_code_owner: bool,
}

/// A person or a team that can review.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
pub struct Reviewer {
    pub kind: ReviewerKind,
    /// A login, or `acme/platform` for a team. Empty when it's hidden.
    pub name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReviewerKind {
    Person,
    Bot,
    Team,
    /// This account isn't allowed to see who it is.
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    pub id: String,
    pub url: String,
    pub author: Option<Person>,
    pub state: ReviewState,
    /// When it was submitted, or started if it hasn't been.
    pub at: Timestamp,
    /// Plain text. Empty when the review has no summary.
    pub excerpt: String,
    pub mentions_you: bool,
    pub you_reacted: bool,
    /// The commit that was reviewed.
    pub commit: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
    /// Your own review that you haven't submitted. Nobody else can see it.
    Unsubmitted,
}

/// A conversation about a line, or about a whole file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thread {
    pub id: String,
    pub path: String,
    /// `None` when the thread is about the whole file.
    pub line: Option<i64>,
    pub is_resolved: bool,
    /// The code has changed since.
    pub is_outdated: bool,
    pub resolved_by: Option<Person>,
    /// Oldest first, without comments that aren't submitted. Never empty.
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub url: String,
    pub author: Option<Person>,
    pub at: Timestamp,
    /// Plain text, at most [`EXCERPT_LENGTH`] characters, on one line.
    pub excerpt: String,
    pub mentions_you: bool,
    /// You reacted to it with an emoji.
    pub you_reacted: bool,
}

pub const EXCERPT_LENGTH: usize = 280;

/// The text at the top of a pull request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Description {
    pub excerpt: String,
    pub mentions_you: bool,
    pub you_reacted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Event {
    pub kind: EventKind,
    pub at: Timestamp,
    pub actor: Option<Person>,
    /// Who was asked to review, for the two review request events.
    pub reviewer: Option<Reviewer>,
    /// The first line of a commit, or the reason that was given.
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Committed,
    ForcePushed,
    MarkedReady,
    MarkedDraft,
    ReviewRequested,
    ReviewRequestRemoved,
    ReviewDismissed,
    AutoMergeEnabled,
    AutoMergeDisabled,
    Queued,
    Dequeued,
    Merged,
    Closed,
    Reopened,
}

/// What GitHub gives no time for, as far as PRism noticed it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observed {
    /// For each resolved thread, by id: when its last comment was written at the
    /// time PRism first saw it resolved. Anything later was written afterwards.
    pub resolved: BTreeMap<String, Timestamp>,
    /// When PRism first saw the conflicts, or when the pull request was last
    /// updated if that was earlier and they may have been there all along.
    pub conflicting_since: Option<Timestamp>,
    /// When PRism first saw the head commit, or when the pull request was last
    /// updated if that was earlier.
    pub head_since: Option<Timestamp>,
    /// There are no checks, but the head commit is so new that they may not
    /// have started yet.
    pub awaits_checks: bool,
}

/// How PRism came across a pull request, where the pull request itself doesn't
/// tell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    /// You wrote it, were assigned or mentioned, or took part.
    pub involved: bool,
    /// One of your teams was asked to review.
    pub team_review: bool,
    /// It's in a repository you track.
    pub tracked: bool,
    /// Since when no search returns it, although it's open as far as PRism
    /// knows.
    #[serde(default)]
    pub missing_since: Option<Timestamp>,
}

/// The long texts of a pull request, as HTML that GitHub rendered.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bodies {
    pub description: String,
    /// By the id of a comment or a review.
    pub comments: BTreeMap<String, String>,
    /// The code around each thread, by thread id.
    pub hunks: BTreeMap<String, String>,
}

/// A pull request that was fetched in full.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub pull_request: PullRequest,
    pub bodies: Bodies,
}
