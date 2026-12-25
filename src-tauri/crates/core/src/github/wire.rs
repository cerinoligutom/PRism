//! Private shapes of GitHub's GraphQL answers.
//!
//! Everything GitHub may withhold is optional, and every enum has an `Other`
//! arm so one unknown value never fails a whole answer.

use serde::Deserialize;

pub(super) mod past;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
    pub has_previous_page: bool,
    pub start_cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Connection<T> {
    #[serde(default)]
    pub page_info: Option<PageInfo>,
    #[serde(default)]
    pub nodes: Option<Vec<Option<T>>>,
}

pub(super) fn nodes<T>(connection: Option<&Connection<T>>) -> &[Option<T>] {
    connection
        .and_then(|connection| connection.nodes.as_deref())
        .unwrap_or(&[])
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Actor {
    #[serde(rename = "__typename")]
    pub typename: Option<String>,
    pub login: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ReactionGroup {
    pub viewer_has_reacted: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Label {
    pub name: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(super) enum RequestedReviewer {
    User {
        #[serde(default)]
        login: Option<String>,
        #[serde(default)]
        avatar_url: Option<String>,
    },
    Bot {
        #[serde(default)]
        login: Option<String>,
        #[serde(default)]
        avatar_url: Option<String>,
    },
    Mannequin {
        #[serde(default)]
        login: Option<String>,
        #[serde(default)]
        avatar_url: Option<String>,
    },
    Team {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        combined_slug: Option<String>,
        #[serde(default)]
        avatar_url: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ReviewRequest {
    pub as_code_owner: Option<bool>,
    pub requested_reviewer: Option<RequestedReviewer>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct CommitRef {
    pub oid: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Review {
    pub id: Option<String>,
    pub url: Option<String>,
    pub state: Option<PullRequestReviewState>,
    pub submitted_at: Option<String>,
    pub created_at: Option<String>,
    #[serde(rename = "bodyHTML")]
    pub body_html: Option<String>,
    pub author: Option<Actor>,
    pub commit: Option<CommitRef>,
    pub reaction_groups: Option<Vec<Option<ReactionGroup>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Comment {
    pub id: Option<String>,
    pub url: Option<String>,
    pub state: Option<CommentState>,
    pub created_at: Option<String>,
    #[serde(rename = "bodyHTML")]
    pub body_html: Option<String>,
    pub diff_hunk: Option<String>,
    pub is_minimized: Option<bool>,
    pub author: Option<Actor>,
    pub reaction_groups: Option<Vec<Option<ReactionGroup>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ReviewThread {
    pub id: Option<String>,
    pub is_resolved: Option<bool>,
    pub is_outdated: Option<bool>,
    pub path: Option<String>,
    pub line: Option<i64>,
    pub original_line: Option<i64>,
    pub subject_type: Option<ThreadSubjectType>,
    pub resolved_by: Option<Actor>,
    pub comments: Option<Connection<Comment>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ThreadConnection {
    pub page_info: Option<PageInfo>,
    pub nodes: Option<Vec<Option<ReviewThread>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct AutoMergeRequest {}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct MergeQueueEntry {
    pub position: Option<i64>,
    pub enqueued_at: Option<String>,
    pub estimated_time_to_merge: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct StackEntry {
    pub position: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Stack {
    pub size: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct RepositoryRef {
    pub name: Option<String>,
    pub owner: Option<Actor>,
    pub viewer_permission: Option<RepositoryPermission>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct CheckRunStateCount {
    pub state: Option<CheckRunState>,
    pub count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct StatusStateCount {
    pub state: Option<StatusState>,
    pub count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct CheckSuite {
    pub workflow_run: Option<WorkflowRun>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct WorkflowRun {
    pub run_number: Option<i64>,
    pub event: Option<String>,
    pub workflow: Option<Workflow>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct Workflow {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(super) enum CheckContext {
    CheckRun {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        status: Option<CheckStatusState>,
        #[serde(default)]
        conclusion: Option<CheckConclusionState>,
        #[serde(default)]
        started_at: Option<String>,
        #[serde(default)]
        completed_at: Option<String>,
        #[serde(default)]
        details_url: Option<String>,
        #[serde(default)]
        check_suite: Option<CheckSuite>,
    },
    StatusContext {
        #[serde(default)]
        context: Option<String>,
        #[serde(default)]
        state: Option<StatusState>,
        #[serde(default)]
        target_url: Option<String>,
        #[serde(default)]
        created_at: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct CheckContexts {
    pub page_info: Option<PageInfo>,
    pub check_run_counts_by_state: Option<Vec<Option<CheckRunStateCount>>>,
    pub status_context_counts_by_state: Option<Vec<Option<StatusStateCount>>>,
    pub nodes: Option<Vec<Option<CheckContext>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct StatusCheckRollup {
    pub contexts: Option<CheckContexts>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct CommitAuthor {
    pub user: Option<Actor>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct TimelineCommit {
    pub message_headline: Option<String>,
    pub committed_date: Option<String>,
    pub author: Option<CommitAuthor>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(super) enum TimelineEvent {
    ReadyForReviewEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    ConvertToDraftEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    ReviewRequestedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
        #[serde(default)]
        requested_reviewer: Option<RequestedReviewer>,
    },
    ReviewRequestRemovedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
        #[serde(default)]
        requested_reviewer: Option<RequestedReviewer>,
    },
    ReviewDismissedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
        #[serde(default)]
        dismissal_message: Option<String>,
    },
    HeadRefForcePushedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    MergedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    ClosedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    ReopenedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    AddedToMergeQueueEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    RemovedFromMergeQueueEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
        #[serde(default)]
        reason: Option<String>,
    },
    AutoMergeEnabledEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    AutoMergeDisabledEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        actor: Option<Actor>,
    },
    PullRequestCommit {
        #[serde(default)]
        commit: Option<TimelineCommit>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct TimelineConnection {
    pub nodes: Option<Vec<Option<TimelineEvent>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct DetailNode {
    pub id: Option<String>,
    pub number: Option<i64>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub state: Option<PullRequestState>,
    pub is_draft: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub closed_at: Option<String>,
    pub merged_at: Option<String>,
    pub base_ref_name: Option<String>,
    pub head_ref_name: Option<String>,
    pub head_ref_oid: Option<String>,
    pub additions: Option<i64>,
    pub deletions: Option<i64>,
    pub changed_files: Option<i64>,
    #[serde(rename = "bodyHTML")]
    pub body_html: Option<String>,
    pub author: Option<Actor>,
    pub repository: Option<RepositoryRef>,
    pub labels: Option<Connection<Label>>,
    pub assignees: Option<Connection<Actor>>,
    pub mergeable: Option<MergeableState>,
    pub merge_state_status: Option<MergeStateStatus>,
    pub review_decision: Option<ReviewDecision>,
    pub auto_merge_request: Option<AutoMergeRequest>,
    pub merge_queue_entry: Option<MergeQueueEntry>,
    pub stack_entry: Option<StackEntry>,
    pub stack: Option<Stack>,
    pub reaction_groups: Option<Vec<Option<ReactionGroup>>>,
    pub review_requests: Option<Connection<ReviewRequest>>,
    pub reviews: Option<Connection<Review>>,
    pub review_threads: Option<ThreadConnection>,
    pub comments: Option<Connection<Comment>>,
    pub status_check_rollup: Option<StatusCheckRollup>,
    pub commits: Option<TimelineConnection>,
    pub events: Option<TimelineConnection>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct DetailsData {
    pub nodes: Option<Vec<Option<DetailNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ThreadCheckNode {
    pub id: Option<String>,
    pub is_resolved: Option<bool>,
    pub is_outdated: Option<bool>,
    pub resolved_by: Option<Actor>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ThreadCheckConnection {
    pub nodes: Option<Vec<Option<ThreadCheckNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct PulseNode {
    pub id: Option<String>,
    pub updated_at: Option<String>,
    pub state: Option<PullRequestState>,
    pub is_draft: Option<bool>,
    pub head_ref_oid: Option<String>,
    pub mergeable: Option<MergeableState>,
    pub merge_state_status: Option<MergeStateStatus>,
    pub review_decision: Option<ReviewDecision>,
    pub auto_merge_request: Option<AutoMergeRequest>,
    pub merge_queue_entry: Option<MergeQueueEntry>,
    pub stack_entry: Option<StackEntry>,
    pub stack: Option<Stack>,
    pub status_check_rollup: Option<StatusCheckRollup>,
    pub review_threads: Option<ThreadCheckConnection>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct PulseData {
    pub nodes: Option<Vec<Option<PulseNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ContextsPageNode {
    pub status_check_rollup: Option<StatusCheckRollup>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ContextsPageData {
    pub node: Option<ContextsPageNode>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ThreadPageNode {
    pub review_threads: Option<ThreadConnection>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ThreadPageData {
    pub node: Option<ThreadPageNode>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct HistoryNode {
    pub comments: Option<Connection<Comment>>,
    pub reviews: Option<Connection<Review>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct HistoryPageData {
    pub node: Option<HistoryNode>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(super) enum SearchNode {
    PullRequest {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        number: Option<i64>,
        #[serde(default)]
        updated_at: Option<String>,
        #[serde(default)]
        repository: Option<RepositoryRef>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct SearchConnection {
    pub page_info: Option<PageInfo>,
    pub nodes: Option<Vec<Option<SearchNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct DiscoverData {
    pub viewer: Option<Actor>,
    pub authored: Option<SearchConnection>,
    pub asked: Option<SearchConnection>,
    pub team: Option<SearchConnection>,
    pub involved: Option<SearchConnection>,
    pub reviewed: Option<SearchConnection>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct SearchPageData {
    pub search: Option<SearchConnection>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct RepositoryOpenPrs {
    pub page_info: Option<PageInfo>,
    pub nodes: Option<Vec<Option<SearchNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct RepositoryNode {
    pub pull_requests: Option<RepositoryOpenPrs>,
}

pub(super) type RepositoriesData = std::collections::HashMap<String, Option<RepositoryNode>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum PullRequestState {
    Open,
    Merged,
    Closed,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum ReviewDecision {
    Approved,
    ChangesRequested,
    ReviewRequired,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum MergeableState {
    Mergeable,
    Conflicting,
    Unknown,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum MergeStateStatus {
    Behind,
    Blocked,
    Clean,
    Dirty,
    Draft,
    HasHooks,
    Unknown,
    Unstable,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum RepositoryPermission {
    Admin,
    Maintain,
    Moderate,
    Read,
    Triage,
    TriagePlus,
    Write,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum CheckStatusState {
    Completed,
    InProgress,
    Pending,
    Queued,
    Requested,
    Waiting,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum CheckConclusionState {
    ActionRequired,
    Cancelled,
    Failure,
    Neutral,
    Skipped,
    Stale,
    StartupFailure,
    Success,
    TimedOut,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum CheckRunState {
    ActionRequired,
    Cancelled,
    Completed,
    Failure,
    InProgress,
    Neutral,
    Pending,
    Queued,
    Skipped,
    Stale,
    StartupFailure,
    Success,
    TimedOut,
    Waiting,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum StatusState {
    Error,
    Expected,
    Failure,
    Pending,
    Success,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum PullRequestReviewState {
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
    Pending,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum CommentState {
    Pending,
    Submitted,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum ThreadSubjectType {
    File,
    Line,
    #[serde(other)]
    Other,
}

#[cfg(test)]
mod tests;
