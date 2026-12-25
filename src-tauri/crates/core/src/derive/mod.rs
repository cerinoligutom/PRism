//! What PRism makes of the facts: where a pull request belongs, what it asks of
//! you, and what it is waiting for.
//!
//! Everything here is a pure function of the facts, the viewer, the settings
//! and the marks. Nothing reads a clock, a file or the network.

use crate::model::{
    AccountId, Ask, AskKind, Bodies, Found, Inbox, Marks, PastPullRequest, PullRequest,
    PullRequestDetail, Row, Signals, Timestamp, Viewer, WorkSpan, WorkStats,
};

mod carry_over;
mod conversations;
mod detail;
mod people;
mod progress;
mod roll_up;
mod row;
mod stats;
mod status;
mod work;

#[cfg(test)]
mod tests;

/// Who is looking, and what they want a dot for.
pub struct Context<'a> {
    pub account_id: AccountId,
    pub viewer: &'a Viewer,
    pub signals: &'a Signals,
}

/// What PRism knows about a pull request besides the pull request itself.
pub struct Circumstances<'a> {
    pub found: Found,
    pub archived_at: Option<Timestamp>,
    pub marks: &'a Marks,
}

/// One pull request as one account sees it.
pub fn row(
    context: &Context<'_>,
    pull_request: &PullRequest,
    circumstances: &Circumstances<'_>,
) -> Row {
    let analysis = row::analyse(context, pull_request, circumstances);
    row::build(context, pull_request, circumstances, &analysis)
}

/// One pull request with everything the detail pane shows.
pub fn detail(
    context: &Context<'_>,
    pull_request: &PullRequest,
    bodies: &Bodies,
    circumstances: &Circumstances<'_>,
    fetched_at: Timestamp,
) -> PullRequestDetail {
    let analysis = row::analyse(context, pull_request, circumstances);
    let built = row::build(context, pull_request, circumstances, &analysis);
    detail::build(pull_request, bodies, fetched_at, &analysis, built)
}

/// Turns the rows of all accounts into the inbox.
pub fn roll_up(rows: Vec<Row>, revision: i64) -> Inbox {
    roll_up::roll_up(rows, revision)
}

/// Your own work in the time a span names.
pub fn work(past: &[PastPullRequest], span: &WorkSpan) -> WorkStats {
    work::work(past, span)
}

/// Whether a span has edges that make sense for the stats page.
pub fn is_valid_span(span: &WorkSpan) -> bool {
    work::is_valid_span(span)
}

/// Fills in what only shows when two fetches are compared.
pub fn carry_over(previous: Option<&PullRequest>, next: &mut PullRequest, now: Timestamp) {
    carry_over::carry_over(previous, next, now);
}

pub(crate) fn new_ask(
    key: String,
    kind: AskKind,
    at: Timestamp,
    url: String,
    marks: &Marks,
    signals: &Signals,
) -> Ask {
    let unseen = marks.get(&key).is_none_or(|mark| !mark.seen && !mark.done);
    Ask {
        key,
        kind,
        person: None,
        at,
        is_new: unseen && signals.includes(kind),
        thread: None,
        comment: None,
        path: None,
        line: None,
        excerpt: None,
        count: 1,
        names: Vec::new(),
        url,
    }
}

pub(crate) fn excerpt_opt(excerpt: &str) -> Option<String> {
    if excerpt.is_empty() {
        None
    } else {
        Some(excerpt.to_owned())
    }
}
