//! What PRism makes of the facts: where a pull request belongs, what it asks of
//! you, and what it's waiting for. Only [`crate::derive`] builds these, so the
//! list, the dots, the badge, the counts and the notifications can't disagree.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{
    AccountId, CheckState, Label, Person, QueuePosition, Reviewer, StackPosition, State, Timestamp,
};

/// A pull request as one account sees it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
pub struct PullRequestKey {
    pub account_id: AccountId,
    /// GitHub's node id.
    pub id: String,
}

/// Every open pull request that isn't archived.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Inbox {
    /// Goes up with every change.
    pub revision: i64,
    /// Most recently updated first.
    pub rows: Vec<Row>,
    /// How many pull requests have something new for you. This is the number on
    /// the app icon and next to "Inbox".
    pub new_count: i64,
}

/// One pull request in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Row {
    pub key: PullRequestKey,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub url: String,
    pub title: String,
    pub author: Option<Person>,
    /// You wrote it, or a bot wrote it and it's assigned to you.
    pub is_yours: bool,
    /// Where it is in the inbox. `None` when nothing about it involves you now.
    pub section: Option<Section>,
    /// What it asks of you, the most important first.
    pub asks: Vec<Ask>,
    /// At least one of the asks is new.
    pub is_new: bool,
    /// What has to happen before it's your turn again.
    pub waiting: Vec<Waiting>,
    pub state: State,
    pub status: Status,
    pub status_since: Timestamp,
    pub lists: Lists,
    pub reviewers: Vec<ReviewerState>,
    pub threads: ThreadCounts,
    pub checks: CheckCounts,
    pub has_conflicts: bool,
    pub auto_merge: bool,
    pub queue: Option<QueuePosition>,
    pub stack: Option<StackPosition>,
    pub labels: Vec<Label>,
    pub assignees: Vec<Person>,
    pub base_branch: String,
    pub head_branch: String,
    pub additions: i64,
    pub deletions: i64,
    pub changed_files: i64,
    /// In threads, in the general conversation and in review summaries.
    pub comments: i64,
    pub opened_at: Timestamp,
    pub updated_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    pub archived_at: Option<Timestamp>,
    /// Another account shows the same pull request, with more to do. Left out
    /// when all accounts are shown together.
    pub is_duplicate: bool,
}

/// The parts of the inbox. A pull request is in one of them at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// Someone is waiting for your answer in a conversation.
    NeedsReply,
    /// You were asked to review.
    NeedsReview,
    /// Yours, and something is in the way: requested changes, failed checks,
    /// conflicts, an outdated branch or a branch rule.
    NeedsAction,
    /// Yours, and nothing is left but to merge it.
    ReadyToMerge,
    /// One of your teams was asked to review.
    TeamReview,
    /// Yours, and it's someone else's turn.
    Waiting,
    /// Yours, and not ready for review.
    Drafts,
    /// Yours, and in the merge queue.
    Merging,
}

impl Section {
    /// In the order the inbox shows them until the person changes it.
    pub const ALL: [Section; 8] = [
        Section::NeedsReply,
        Section::NeedsReview,
        Section::NeedsAction,
        Section::ReadyToMerge,
        Section::TeamReview,
        Section::Waiting,
        Section::Drafts,
        Section::Merging,
    ];
}

/// One reason a pull request needs you, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Ask {
    /// Names what happened. When something newer happens the key is different,
    /// which is how the ask becomes new again.
    pub key: String,
    pub kind: AskKind,
    /// Who did it. `None` when it was nobody in particular, such as a failed
    /// check, or when the account no longer exists.
    pub person: Option<Person>,
    pub at: Timestamp,
    /// You haven't seen it, and the settings say it's worth a dot.
    pub is_new: bool,
    /// The thread it's in.
    pub thread: Option<String>,
    /// The comment or review it's about.
    pub comment: Option<String>,
    pub path: Option<String>,
    pub line: Option<i64>,
    /// What they wrote. `None` when there's no text.
    pub excerpt: Option<String>,
    /// How many there are of what `kind` says it counts. Otherwise 1.
    pub count: i64,
    /// The names `kind` says it lists. Otherwise empty.
    pub names: Vec<String>,
    /// Where it is on GitHub.
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AskKind {
    /// Someone mentioned you. `count`: comments you haven't answered.
    Mention,
    /// Someone replied in a thread you're in. `count` as above.
    Reply,
    /// Someone started a thread on your pull request. `count` as above.
    Thread,
    /// Someone commented on your pull request. `count` as above.
    Comment,
    /// Someone commented on a pull request you joined. It goes away once you've
    /// seen it. `count` as above.
    FollowUp,
    /// You were asked to review.
    ReviewRequested,
    /// You were asked to review again. `count`: commits since your review.
    ReviewAgain,
    /// You started a review and haven't submitted it.
    UnsubmittedReview,
    /// Your teams were asked to review. `names`: the teams.
    TeamReview,
    /// `person` requested changes. `count`: commits since then, so 0 when nothing
    /// happened yet.
    ChangesRequested,
    /// `count`: failed checks. `names`: what they're called.
    ChecksFailed,
    Conflicts,
    /// It has to be brought up to date with its base branch before merging.
    Behind,
    /// A branch rule blocks it. `count`: open threads, a common reason.
    Blocked,
    /// `names`: who approved it. `person` is the one who did so last, and
    /// `excerpt` is what they wrote.
    Ready,
}

impl AskKind {
    /// Whether it's about a conversation, which you can mark as done. The others
    /// go away when the pull request changes.
    pub fn is_conversation(self) -> bool {
        matches!(
            self,
            AskKind::Mention
                | AskKind::Reply
                | AskKind::Thread
                | AskKind::Comment
                | AskKind::FollowUp
        )
    }
}

/// What someone else, or GitHub, still has to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Waiting {
    pub kind: WaitingKind,
    /// Since when, if that's known.
    pub since: Option<Timestamp>,
    /// Who it's waiting for.
    pub reviewers: Vec<Reviewer>,
    /// Checks that finished, or the position in the merge queue.
    pub done: i64,
    /// All checks.
    pub total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum WaitingKind {
    /// A review from `reviewers`. Another approval from anyone if that's empty.
    Review,
    /// A review is required and nobody was asked.
    NobodyAsked,
    /// `done` of `total` checks have finished.
    Checks,
    /// It merges by itself once the rest is done.
    AutoMerge,
    /// Someone with permission to merge has to do it.
    Maintainer,
    /// It's number `done` in the merge queue.
    Queue,
    /// You reviewed it, and the author has to act on that.
    Author,
}

/// The state shown as a word, together with how long it has been that way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    InReview,
    ChangesRequested,
    Approved,
    Queued,
    Merged,
    Closed,
}

/// The lists in the sidebar that a pull request is on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Lists {
    pub authored: bool,
    /// You or one of your teams was asked to review.
    pub review_requested: bool,
    pub assigned: bool,
    pub involved: bool,
    pub tracked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ReviewerState {
    pub reviewer: Reviewer,
    pub is_you: bool,
    pub progress: ReviewerProgress,
    /// When they were asked, or when they reviewed.
    pub at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReviewerProgress {
    /// Asked, and hasn't answered. Also when asked again.
    Pending,
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
}

/// Every thread is counted once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ThreadCounts {
    /// Waiting for your answer.
    pub needs_you: i64,
    /// Not resolved, and not waiting for you.
    pub open: i64,
    pub resolved: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CheckCounts {
    pub state: CheckState,
    pub total: i64,
    pub passed: i64,
    pub failed: i64,
    pub running: i64,
}

/// What you did about an ask.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mark {
    pub seen: bool,
    pub done: bool,
}

/// By the key of the ask.
pub type Marks = HashMap<String, Mark>;
