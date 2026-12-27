//! The data PRism works with. Nothing here reads a file or calls GitHub.
//!
//! - [`facts`]: what GitHub says about a pull request.
//! - [`inbox`]: what PRism makes of it, meaning where it belongs and what it
//!   asks of you.
//! - [`detail`]: everything the detail pane shows.
//! - [`work`]: your own work over time.
//! - [`settings`], [`account`], [`activity`], [`sync`], [`app`]: the rest.
//!
//! Types that reach the window derive `TS`. `tests/typescript.rs` writes them to
//! `src/api/types.ts` and fails when that file is out of date.

pub mod account;
pub mod activity;
pub mod app;
pub mod detail;
pub mod facts;
pub mod inbox;
pub mod settings;
pub mod sync;
pub mod work;

pub use account::{
    Account, AccountError, AccountId, Repository, SignInPrompt, SignInTarget, Viewer,
};
pub use activity::{ActivityItem, ActivityState};
pub use app::{AppInfo, AtLogin, CommandError, OpenPullRequest, Update};
pub use detail::{
    CommentDetail, PullRequestDetail, Stats, StreamEntry, StreamKind, ThreadDetail, ThreadState,
};
pub use facts::{
    Bodies, CheckOutcome, CheckRun, CheckState, Checks, Comment, Description, Event, EventKind,
    Fetched, Found, Label, MergeState, Mergeable, Observed, Person, PullRequest, QueuePosition,
    Review, ReviewDecision, ReviewRequest, ReviewState, Reviewer, ReviewerKind, StackPosition,
    State, Thread, Timestamp,
};
pub use inbox::{
    Ask, AskKind, CheckCounts, Inbox, Lists, Mark, Marks, PullRequestKey, ReviewerProgress,
    ReviewerState, Row, Section, Status, ThreadCounts, Waiting, WaitingKind,
};
pub use settings::{
    Group, ListName, SectionSetting, Settings, Signals, Sort, TrayLayout, TrayMenu, TrayRowEnd,
    View,
};
pub use sync::{Budget, Progress, SyncPhase, SyncProblem, SyncStatus};
pub use work::{
    DraftChange, HistoryStatus, PastPullRequest, PastReview, WorkItem, WorkNumbers, WorkPart,
    WorkPerson, WorkRepository, WorkSpan, WorkStats,
};
