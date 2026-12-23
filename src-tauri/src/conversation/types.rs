//! DTO types for the conversation query surface.
//!
//! Mirrors the TypeScript shapes documented in
//! `docs/contracts/conversation-depth.md`. The serde `kebab-case` rename is
//! the wire contract for the enum — frontend code reads `"unresolved"`, not
//! `"Unresolved"`.

use serde::{Deserialize, Serialize};

use crate::dashboard::types::{CiSummary, RepoRef};

/// Per-thread state surfaced on the threads list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThreadState {
    Unresolved,
    Resolved,
    Outdated,
}

/// One review thread on a PR.
///
/// The `head_comment` snapshot is populated during the sync cycle from the
/// GraphQL `comments(first:1)` head; full comment bodies live on
/// [`ThreadComment`] after the lazy hydrator runs (`fetch_pr_conversation`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestThread {
    pub id: i64,
    pub node_id: String,
    pub pull_request_id: i64,
    pub state: ThreadState,
    pub path: Option<String>,
    pub line: Option<i64>,
    pub start_line: Option<i64>,
    pub original_line: Option<i64>,
    pub reply_count: i64,
    pub head_comment: Option<ThreadHeadComment>,
    pub created_at: Option<i64>,
    pub resolved_at: Option<i64>,
    pub last_reply_at: Option<i64>,
    /// True when the active account's login appears as a comment author
    /// anywhere in this thread.
    pub is_involved: bool,
    /// Resolved-state flag carried separately from `state` so the frontend can
    /// pick the four-state icon palette (`(is_resolved, is_involved)`) without
    /// losing the orthogonal `is_outdated` cue. `state` collapses outdated +
    /// resolved into `Outdated`; this field preserves the underlying bit.
    pub is_resolved: bool,
    /// `is_outdated` mirror so the frontend can apply the dim treatment + badge
    /// regardless of which bucket the four-state icon resolves to.
    pub is_outdated: bool,
    /// GitHub permalink for the thread; the conversation surface uses this for
    /// the "Open in GitHub" per-thread action. `None` for legacy rows written
    /// before the column was introduced.
    pub url: Option<String>,
    /// True when this thread has activity the active account hasn't seen yet.
    /// Derivation (see issue #158): the thread's latest activity timestamp
    /// (`last_reply_at`, falling back to the head comment's `created_at`,
    /// then `created_at`) is newer than the viewer's `read_at` from
    /// `pull_request_viewer_relations`. A NULL `read_at` means the viewer has
    /// never opened the PR; the thread is unread. Always `false` when
    /// `account_id` is None (no viewer = no read state).
    pub unread: bool,
    /// Unified-diff hunk GitHub attaches to every inline review comment in
    /// the thread. Persisted once per thread by the lazy hydrator (all
    /// comments in a thread share the same hunk); rendered as the
    /// file-context block above each thread card. `None` until the hydrator
    /// has run for the PR (legacy rows + PRs whose drawer has never been
    /// opened). See issue #162.
    pub diff_hunk: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadHeadComment {
    pub author_login: String,
    /// GitHub avatar URL for `author_login`, resolved via `LEFT JOIN users`
    /// at query time. `None` when the user hasn't been seen by any sync cycle
    /// yet (frontend falls back to the initials avatar). See ADR 0013.
    pub avatar_url: Option<String>,
    pub body_text: String,
    pub created_at: i64,
    /// GitHub permalink for the head comment (matches the thread's url, which
    /// is derived from this on the worker write path). `None` for rows
    /// written before issue #115.
    pub url: Option<String>,
}

/// Aggregated conversation stats for the stats card on the conversation
/// surface. All values computed at read time from the local cache.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationStats {
    pub threads_total: i64,
    pub threads_unresolved: i64,
    pub threads_resolved: i64,
    pub threads_outdated: i64,
    /// Four-bucket breakdown matching the dashboard row's `ThreadsSummary`
    /// (ADR 0012). The buckets are disjoint over the full thread set including
    /// outdated; `threads_total` equals their sum. The conversation surface
    /// mounts the dashboard `ThreadsBar` against these so its bar renders
    /// identically to the row's.
    pub threads_unresolved_involved: i64,
    pub threads_unresolved_uninvolved: i64,
    pub threads_resolved_involved: i64,
    pub threads_resolved_uninvolved: i64,
    /// Oldest `review_threads.created_at` among unresolved threads (outdated
    /// or not, per ADR 0012). `None` when there are zero unresolved threads.
    pub oldest_unresolved_at: Option<i64>,
    /// Average gap (in seconds) between consecutive `review_comments.created_at`
    /// within each thread, averaged across threads with two or more comments.
    /// `None` when no thread has a reply yet.
    pub avg_response_seconds: Option<i64>,
    /// `threads_resolved / threads_total`. Outdated threads are counted
    /// in both numerator and denominator according to their `is_resolved`
    /// flag (see ADR 0012). Stays in `[0.0, 1.0]` by construction; `0.0`
    /// when `threads_total` is zero.
    pub resolution_rate: f64,
    pub comment_breakdown: CommentBreakdown,
    /// Distinct authors who've commented (review or issue) or submitted a
    /// review on this PR. The union runs at read time across
    /// `review_comments.author_login`, `issue_comments.author_login`, and
    /// `reviews.reviewer_login` so it reflects the live hydrated state.
    pub participants: i64,
    /// Submitted-review breakdown by `reviews.state`. `pending` rows are
    /// excluded; the surface only summarises reviews the author has actually
    /// submitted.
    pub reviews_summary: ReviewsSummary,
    /// Most recent activity timestamp across review comments, issue comments,
    /// and submitted reviews. `None` when the PR has no comments and no
    /// submitted reviews. Render relative on the frontend.
    pub last_activity_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentBreakdown {
    /// Count of `review_comments` rows for this PR.
    pub review: i64,
    /// `pull_requests.issue_comments_count` rollup written by the sync cycle.
    pub issue: i64,
    /// Count of `reviews` rows for this PR with a non-empty `body`.
    pub summary: i64,
    /// `review + issue + summary`.
    pub total: i64,
}

/// Per-state count of submitted reviews on a PR. Each field counts rows in
/// `reviews` whose `state` matches the GraphQL `PullRequestReviewState`
/// constant. `pending` is excluded by construction (those aren't submitted
/// yet).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReviewsSummary {
    pub approved: i64,
    pub changes_requested: i64,
    pub commented: i64,
    pub dismissed: i64,
    /// Sum of the four buckets above.
    pub total: i64,
}

/// One submitted `PullRequestReview` (top-level review body, separate from
/// inline review-thread comments).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestReview {
    pub id: i64,
    pub node_id: String,
    pub author_login: String,
    /// GitHub avatar URL for `author_login`. Resolved via `LEFT JOIN users`
    /// at query time. See ADR 0013.
    pub avatar_url: Option<String>,
    /// GraphQL `PullRequestReviewState`: `APPROVED`, `CHANGES_REQUESTED`,
    /// `COMMENTED`, `DISMISSED`, `PENDING`.
    pub state: String,
    pub body: Option<String>,
    /// Pre-rendered HTML from GitHub for the review summary body. Surfaced
    /// to the frontend's `PRismMarkdown` primitive; falls back to `body` as
    /// plain text when `None` (legacy rows). See ADR 0014 and issue #138.
    pub body_html: Option<String>,
    /// GitHub permalink for the review (`PullRequestReview.url`). Mirrors the
    /// thread-level `url` from M3 so the Reviews tab can offer a per-review
    /// "Open in GitHub" affordance. `None` for rows written before
    /// migration 0011.
    pub url: Option<String>,
    pub submitted_at: Option<i64>,
}

/// One comment inside a review thread. Hydrated lazily by
/// `fetch_pr_conversation`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadComment {
    pub id: i64,
    pub thread_id: i64,
    pub author_login: String,
    /// GitHub avatar URL for `author_login`. Resolved via `LEFT JOIN users`
    /// at query time. See ADR 0013.
    pub avatar_url: Option<String>,
    pub body: String,
    /// Pre-rendered HTML from GitHub for the comment body. Surfaced to the
    /// frontend's `PRismMarkdown` primitive; falls back to `body` as plain
    /// text when `None` (legacy rows). See ADR 0014 and issue #138.
    pub body_html: Option<String>,
    pub created_at: i64,
    pub line: Option<i64>,
    pub side: Option<String>,
    /// GitHub permalink for the comment; powers a per-comment "Open in
    /// GitHub" icon button on the expanded thread view. `None` for rows
    /// written before issue #115. See `PullRequestReviewComment.url`.
    pub url: Option<String>,
}

/// One issue comment (PR-level, not attached to a thread). Hydrated lazily
/// by `fetch_pr_conversation`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueComment {
    pub id: i64,
    pub author_login: String,
    /// GitHub avatar URL for `author_login`. Resolved via `LEFT JOIN users`
    /// at query time. See ADR 0013.
    pub avatar_url: Option<String>,
    pub body: String,
    /// Pre-rendered HTML from GitHub for the issue-comment body. Surfaced for
    /// parity with thread comments; issue comments aren't rendered on the
    /// conversation surface today. See ADR 0014 and issue #138.
    pub body_html: Option<String>,
    pub created_at: i64,
    /// GitHub permalink for the issue comment. Captured for parity; issue
    /// comments aren't yet rendered on the conversation surface (M3
    /// contract). See issue #115.
    pub url: Option<String>,
}

/// The PR that a conversation belongs to, for the header above it and for its
/// timeline. The dashboard's list can't be relied on for these: it doesn't have
/// a PR that has been merged or closed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestSummary {
    pub id: i64,
    pub number: i64,
    pub title: String,
    pub url: String,
    pub repo: RepoRef,
    pub state: String,
    pub is_draft: bool,
    pub mergeable: Option<String>,
    pub review_decision: Option<String>,
    pub author_login: String,
    pub author_avatar_url: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub latest_status_change_at: Option<i64>,
    pub ci: Option<CiSummary>,
}

/// Aggregate returned by `fetch_pr_conversation` — the complete conversation
/// state for one PR, hydrated from GitHub and persisted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HydratedConversation {
    pub pull_request_id: i64,
    pub pull_request: PullRequestSummary,
    /// The accounts that the PR concerns, whatever its state, or the ones that
    /// only track its repository if there are none. Marking part of the
    /// conversation as seen has to reach all of them.
    pub account_ids: Vec<i64>,
    /// False until a sync has fetched the PR for the first time, so there may be
    /// more to it than the empty lists say.
    pub is_fetched: bool,
    pub threads: Vec<PullRequestThread>,
    pub thread_comments: Vec<ThreadComment>,
    pub issue_comments: Vec<IssueComment>,
    pub reviews: Vec<PullRequestReview>,
    pub stats: ConversationStats,
}

/// One persisted row from `timeline_events`, surfaced through
/// `list_pr_timeline_events`. The frontend uses `event_type` to pick the
/// rendering branch, `review_state` to badge `reviewed` events, and `subject`
/// to render the label name / assignee / milestone on the ADR 0027 events.
///
/// `event_type` is the GitHub wire name: the seven ADR 0007 status-change
/// events (`ready_for_review`, `convert_to_draft`, `review_requested`,
/// `reviewed`, `merged`, `closed`, `reopened`) plus the ADR 0027 renderable
/// set (`assigned`, `unassigned`, `labeled`, `unlabeled`, `milestoned`,
/// `demilestoned`, `head_ref_force_pushed`, `base_ref_changed`, `locked`,
/// `unlocked`). `review_state` is extracted from the row's `payload` JSON on
/// `reviewed` events only. `subject` is extracted from the row's `payload`
/// JSON on the events that carry one.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEventRecord {
    pub event_type: String,
    pub actor_login: Option<String>,
    /// GitHub avatar URL for `actor_login`. Resolved via `LEFT JOIN users`
    /// at query time. `None` when the user hasn't been seen by any sync cycle
    /// yet. See ADR 0013.
    pub actor_avatar_url: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
    pub review_state: Option<String>,
    /// Secondary string for ADR 0027 renderable-only events: the label name on
    /// `labeled` / `unlabeled`, the assignee login on `assigned` /
    /// `unassigned`, the milestone title on `milestoned` / `demilestoned`.
    /// `review_requested` has the login of the user who was asked, which the
    /// timeline tab doesn't show. `None` for the other events.
    pub subject: Option<String>,
}
