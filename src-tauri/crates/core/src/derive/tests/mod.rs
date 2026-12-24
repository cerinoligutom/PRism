//! Topic-by-topic tests for the rules in `derive`.

use crate::derive::row as derive_row;
use crate::derive::{Circumstances, Context};
use crate::model::*;
use crate::testing::*;

mod carry_over;
mod case;
mod conversations;
mod detail;
mod invariants;
mod ordering;
mod progress;
mod requests;
mod reviewers;
mod roll_up;
mod row;
mod stats;
mod waiting;
mod work;

pub(crate) fn all_signals() -> Signals {
    Signals {
        conversations: true,
        reviews: true,
        team_reviews: true,
        changes_requested: true,
        problems: true,
        ready: true,
    }
}

pub(crate) fn no_signals() -> Signals {
    Signals {
        conversations: false,
        reviews: false,
        team_reviews: false,
        changes_requested: false,
        problems: false,
        ready: false,
    }
}

pub(crate) fn marks_with(entries: &[(&str, Mark)]) -> Marks {
    entries
        .iter()
        .map(|(key, mark)| ((*key).to_owned(), *mark))
        .collect()
}

pub(crate) fn seen(key: &str) -> Marks {
    marks_with(&[(
        key,
        Mark {
            seen: true,
            done: false,
        },
    )])
}

pub(crate) fn done(key: &str) -> Marks {
    marks_with(&[(
        key,
        Mark {
            seen: false,
            done: true,
        },
    )])
}

pub(crate) fn run_row(pr: &PullRequest, marks: &Marks) -> Row {
    let viewer = viewer();
    let signals = all_signals();
    let context = Context {
        account_id: 1,
        viewer: &viewer,
        signals: &signals,
    };
    let circumstances = Circumstances {
        found: Found::default(),
        archived_at: None,
        marks,
    };
    derive_row(&context, pr, &circumstances)
}

pub(crate) fn run_row_with(
    account_id: AccountId,
    pr: &PullRequest,
    viewer: &Viewer,
    signals: &Signals,
    found: Found,
    archived_at: Option<Timestamp>,
    marks: &Marks,
) -> Row {
    let context = Context {
        account_id,
        viewer,
        signals,
    };
    let circumstances = Circumstances {
        found,
        archived_at,
        marks,
    };
    derive_row(&context, pr, &circumstances)
}

pub(crate) fn run_detail(pr: &PullRequest, bodies: &Bodies) -> PullRequestDetail {
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    let context = Context {
        account_id: 1,
        viewer: &viewer,
        signals: &signals,
    };
    let circumstances = Circumstances {
        found: Found::default(),
        archived_at: None,
        marks: &marks,
    };
    crate::derive::detail(&context, pr, bodies, &circumstances, 9_000)
}

pub(crate) fn run_detail_with(
    pr: &PullRequest,
    bodies: &Bodies,
    marks: &Marks,
) -> PullRequestDetail {
    run_detail_with_signals(pr, bodies, marks, &all_signals())
}

pub(crate) fn run_detail_with_signals(
    pr: &PullRequest,
    bodies: &Bodies,
    marks: &Marks,
    signals: &Signals,
) -> PullRequestDetail {
    let viewer = viewer();
    let context = Context {
        account_id: 1,
        viewer: &viewer,
        signals,
    };
    let circumstances = Circumstances {
        found: Found::default(),
        archived_at: None,
        marks,
    };
    crate::derive::detail(&context, pr, bodies, &circumstances, 9_000)
}

pub(crate) fn mine(id: &str) -> PullRequest {
    pull_request(id, YOU)
}

pub(crate) fn theirs(id: &str) -> PullRequest {
    pull_request(id, "ada")
}

pub(crate) fn ready_base() -> PullRequest {
    let mut pr = mine("p");
    pr.review_decision = Some(ReviewDecision::Approved);
    pr.merge_state = MergeState::Clean;
    pr
}

pub(crate) fn with_found(pr: &PullRequest, found: Found) -> Row {
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    run_row_with(1, pr, &viewer, &signals, found, None, &marks)
}

pub(crate) fn mention(mut comment: Comment) -> Comment {
    comment.mentions_you = true;
    comment
}

pub(crate) fn react(mut comment: Comment) -> Comment {
    comment.you_reacted = true;
    comment
}

pub(crate) fn deleted(mut comment: Comment) -> Comment {
    comment.author = None;
    comment
}

pub(crate) fn text(mut comment: Comment, excerpt: &str) -> Comment {
    comment.excerpt = excerpt.to_owned();
    comment
}

pub(crate) fn summary(review: Review, excerpt: &str) -> Review {
    let mut review = review;
    review.excerpt = excerpt.to_owned();
    review
}

pub(crate) fn mention_review(mut review: Review) -> Review {
    review.mentions_you = true;
    review
}

pub(crate) fn deleted_review(mut review: Review) -> Review {
    review.author = None;
    review
}

pub(crate) fn ask_of(row: &Row, kind: AskKind) -> &Ask {
    row.asks
        .iter()
        .find(|ask| ask.kind == kind)
        .unwrap_or_else(|| panic!("no {kind:?} ask in {:?}", row.asks))
}

pub(crate) fn has_ask(row: &Row, kind: AskKind) -> bool {
    row.asks.iter().any(|ask| ask.kind == kind)
}

pub(crate) fn ask_kinds(row: &Row) -> Vec<AskKind> {
    row.asks.iter().map(|ask| ask.kind).collect()
}
