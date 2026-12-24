//! The status word, when it started, and the inbox section.

use crate::model::{
    Ask, AskKind, EventKind, PullRequest, ReviewDecision, ReviewState, ReviewerKind, Section,
    State, Status, Timestamp,
};

use crate::derive::people::{Opinion, same_login};

pub(crate) fn status(
    pr: &PullRequest,
    opinions: &[Opinion],
    standing: &[usize],
) -> (Status, Timestamp) {
    let status = if pr.state == State::Merged {
        Status::Merged
    } else if pr.state == State::Closed {
        Status::Closed
    } else if pr.queue.is_some() {
        Status::Queued
    } else if pr.is_draft {
        Status::Draft
    } else if !standing.is_empty() {
        Status::ChangesRequested
    } else if is_approved(pr, opinions) {
        Status::Approved
    } else {
        Status::InReview
    };
    let since = match status {
        Status::Merged | Status::Closed => pr.closed_at.unwrap_or(pr.updated_at),
        Status::Queued => pr
            .queue
            .as_ref()
            .map_or(pr.updated_at, |queue| queue.entered_at),
        Status::Draft => latest_event_at(pr, EventKind::MarkedDraft).unwrap_or(pr.opened_at),
        Status::ChangesRequested => standing
            .iter()
            .map(|&index| pr.reviews[index].at)
            .max()
            .unwrap_or(pr.updated_at),
        Status::Approved => opinions
            .iter()
            .filter(|opinion| opinion.state == ReviewState::Approved)
            .map(|opinion| opinion.at)
            .max()
            .unwrap_or(pr.updated_at),
        Status::InReview => in_review_since(pr, opinions),
    };
    (status, since)
}

fn is_approved(pr: &PullRequest, opinions: &[Opinion]) -> bool {
    match pr.review_decision {
        Some(ReviewDecision::Approved) => true,
        None => {
            pr.review_requests.is_empty()
                && opinions
                    .iter()
                    .any(|opinion| opinion.state == ReviewState::Approved)
        }
        Some(_) => false,
    }
}

fn latest_event_at(pr: &PullRequest, kind: EventKind) -> Option<Timestamp> {
    pr.events
        .iter()
        .filter(|event| event.kind == kind)
        .map(|event| event.at)
        .max()
}

fn in_review_since(pr: &PullRequest, opinions: &[Opinion]) -> Timestamp {
    let changes: Vec<&str> = opinions
        .iter()
        .filter(|opinion| opinion.state == ReviewState::ChangesRequested)
        .map(|opinion| opinion.author.login.as_str())
        .collect();
    let mut latest = pr.opened_at;
    for event in &pr.events {
        let counts = match event.kind {
            EventKind::MarkedReady | EventKind::Reopened => true,
            EventKind::ReviewRequested => event.reviewer.as_ref().is_some_and(|reviewer| {
                matches!(reviewer.kind, ReviewerKind::Person | ReviewerKind::Bot)
                    && changes
                        .iter()
                        .any(|login| same_login(login, &reviewer.name))
            }),
            _ => false,
        };
        if counts {
            latest = latest.max(event.at);
        }
    }
    latest
}

pub(crate) fn section(pr: &PullRequest, is_yours: bool, asks: &[Ask]) -> Option<Section> {
    if !is_yours {
        if asks.iter().any(|ask| {
            matches!(
                ask.kind,
                AskKind::ReviewRequested | AskKind::ReviewAgain | AskKind::UnsubmittedReview
            )
        }) {
            Some(Section::NeedsReview)
        } else if asks.iter().any(|ask| ask.kind.is_conversation()) {
            Some(Section::NeedsReply)
        } else if asks.iter().any(|ask| ask.kind == AskKind::TeamReview) {
            Some(Section::TeamReview)
        } else {
            None
        }
    } else if pr.queue.is_some() {
        Some(Section::Merging)
    } else if asks.iter().any(|ask| {
        matches!(
            ask.kind,
            AskKind::ChangesRequested
                | AskKind::ChecksFailed
                | AskKind::Conflicts
                | AskKind::Behind
                | AskKind::Blocked
                | AskKind::UnsubmittedReview
        )
    }) {
        Some(Section::NeedsAction)
    } else if asks.iter().any(|ask| ask.kind.is_conversation()) {
        Some(Section::NeedsReply)
    } else if pr.is_draft {
        Some(Section::Drafts)
    } else if asks.iter().any(|ask| ask.kind == AskKind::Ready) {
        Some(Section::ReadyToMerge)
    } else {
        Some(Section::Waiting)
    }
}
