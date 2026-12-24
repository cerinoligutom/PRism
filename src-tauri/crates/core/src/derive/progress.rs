//! What the pull request itself asks of you, what it waits for, and where it
//! sits.

use crate::model::{
    Ask, AskKind, CheckOutcome, CheckState, Event, EventKind, Marks, MergeState, Mergeable,
    PullRequest, QueuePosition, ReviewDecision, ReviewState, Reviewer, ReviewerKind, Timestamp,
    Viewer, Waiting, WaitingKind,
};

use crate::derive::people::{
    Opinion, has_review_by_someone_else, is_asked, is_submitted, is_viewer_opt, latest_event,
    latest_review_requested_event, latest_review_requested_for_person, same_login, viewer_opinion,
};
use crate::derive::{Circumstances, Context, excerpt_opt, new_ask};

pub(crate) struct ProgressOutcome {
    pub asks: Vec<Ask>,
    pub waiting: Vec<Waiting>,
}

pub(crate) fn pr_asks_and_waiting(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
    is_yours: bool,
    opinions: &[Opinion],
    standing: &[usize],
    unresolved_threads: i64,
) -> ProgressOutcome {
    if is_yours {
        yours_asks_and_waiting(
            context,
            pr,
            circumstances,
            opinions,
            standing,
            unresolved_threads,
        )
    } else {
        not_yours_asks_and_waiting(
            context,
            pr,
            circumstances,
            opinions,
            is_asked(pr, context.viewer),
        )
    }
}

fn yours_asks_and_waiting(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
    opinions: &[Opinion],
    standing: &[usize],
    unresolved_threads: i64,
) -> ProgressOutcome {
    let mut asks = Vec::new();
    let mut waiting = Vec::new();
    if pr.is_draft {
        return ProgressOutcome { asks, waiting };
    }
    add_standing_changes(pr, context, circumstances, standing, &mut asks);
    add_checks_failed(pr, context, circumstances, &mut asks);
    add_conflicts(pr, context, circumstances, &mut asks);
    add_unsubmitted(pr, context, circumstances, &mut asks);
    let cleared = Cleared {
        people: cleared_by_people(pr, standing),
        checks: checks_cleared(pr),
        git: pr.mergeable == Mergeable::Yes,
    };
    if let Some(queue) = &pr.queue {
        waiting.push(waiting_queue(queue));
    } else {
        let table_waiting = apply_merge_rules(
            pr,
            context,
            circumstances.marks,
            opinions,
            unresolved_threads,
            cleared,
            &mut asks,
        );
        add_review_waiting(pr, standing, &mut waiting);
        add_checks_waiting(pr, &mut waiting);
        if let Some(kind) = table_waiting {
            waiting.push(plain_waiting(kind));
        }
        if pr.auto_merge
            && !(cleared.people && cleared.checks)
            && !waiting
                .iter()
                .any(|item| item.kind == WaitingKind::AutoMerge)
        {
            waiting.push(plain_waiting(WaitingKind::AutoMerge));
        }
    }
    ProgressOutcome { asks, waiting }
}

fn not_yours_asks_and_waiting(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
    opinions: &[Opinion],
    is_asked: bool,
) -> ProgressOutcome {
    let mut asks = Vec::new();
    let mut waiting = Vec::new();
    add_review_asks(pr, context, circumstances, &mut asks);
    add_unsubmitted(pr, context, circumstances, &mut asks);
    add_team_review(pr, context, circumstances, is_asked, &mut asks);
    if let Some(opinion) = viewer_opinion(opinions, context.viewer)
        && opinion.state == ReviewState::ChangesRequested
        && !is_asked
    {
        waiting.push(Waiting {
            kind: WaitingKind::Author,
            since: Some(opinion.at),
            reviewers: Vec::new(),
            done: 0,
            total: 0,
        });
    }
    ProgressOutcome { asks, waiting }
}

fn add_standing_changes(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    standing: &[usize],
    asks: &mut Vec<Ask>,
) {
    for &index in standing {
        let review = &pr.reviews[index];
        let committed = pr
            .events
            .iter()
            .filter(|event| event.kind == EventKind::Committed && event.at > review.at)
            .count() as i64;
        let mut ask = new_ask(
            format!("changes:{}", review.id),
            AskKind::ChangesRequested,
            review.at,
            review.url.clone(),
            circumstances.marks,
            context.signals,
        );
        ask.person = review.author.clone();
        ask.comment = Some(review.id.clone());
        ask.excerpt = excerpt_opt(&review.excerpt);
        ask.count = committed;
        asks.push(ask);
    }
}

fn add_checks_failed(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    asks: &mut Vec<Ask>,
) {
    if pr.checks.state != CheckState::Failed {
        return;
    }
    let bad: Vec<_> = pr
        .checks
        .runs
        .iter()
        .filter(|run| {
            matches!(
                run.outcome,
                CheckOutcome::Failed | CheckOutcome::ActionRequired | CheckOutcome::Cancelled
            )
        })
        .collect();
    let at = bad
        .iter()
        .filter_map(|run| run.finished_at)
        .max()
        .unwrap_or(pr.updated_at);
    let mut ask = new_ask(
        format!("checks:{}", pr.head_sha),
        AskKind::ChecksFailed,
        at,
        format!("{}/checks", pr.url),
        circumstances.marks,
        context.signals,
    );
    ask.count = pr.checks.failed;
    ask.names = bad.iter().map(|run| run.name.clone()).collect();
    asks.push(ask);
}

fn add_conflicts(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    asks: &mut Vec<Ask>,
) {
    if pr.mergeable != Mergeable::Conflicting {
        return;
    }
    let at = pr.observed.conflicting_since.unwrap_or(pr.updated_at);
    asks.push(new_ask(
        format!("conflicts:{}", pr.head_sha),
        AskKind::Conflicts,
        at,
        pr.url.clone(),
        circumstances.marks,
        context.signals,
    ));
}

fn add_unsubmitted(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    asks: &mut Vec<Ask>,
) {
    for review in &pr.reviews {
        if review.state != ReviewState::Unsubmitted
            || !is_viewer_opt(&review.author, context.viewer)
        {
            continue;
        }
        let mut ask = new_ask(
            format!("unsubmitted:{}", review.id),
            AskKind::UnsubmittedReview,
            review.at,
            format!("{}/files", pr.url),
            circumstances.marks,
            context.signals,
        );
        ask.comment = Some(review.id.clone());
        asks.push(ask);
    }
}

fn add_review_asks(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    asks: &mut Vec<Ask>,
) {
    if !is_asked(pr, context.viewer) {
        return;
    }
    let event = latest_review_requested_for_person(pr, &context.viewer.login);
    let time = event.map_or(pr.opened_at, |event| event.at);
    let submitted = pr
        .reviews
        .iter()
        .filter(|review| is_submitted(review) && is_viewer_opt(&review.author, context.viewer))
        .map(|review| review.at)
        .max();
    let (kind, count) = match submitted {
        None => (AskKind::ReviewRequested, 1),
        Some(review_at) => (
            AskKind::ReviewAgain,
            pr.events
                .iter()
                .filter(|event| event.kind == EventKind::Committed && event.at > review_at)
                .count() as i64,
        ),
    };
    let mut ask = new_ask(
        format!("review:{time}"),
        kind,
        time,
        format!("{}/files", pr.url),
        circumstances.marks,
        context.signals,
    );
    ask.person = event.and_then(|event| event.actor.clone());
    ask.count = count;
    asks.push(ask);
}

fn add_team_review(
    pr: &PullRequest,
    context: &Context<'_>,
    circumstances: &Circumstances<'_>,
    is_asked: bool,
    asks: &mut Vec<Ask>,
) {
    if !circumstances.found.team_review || is_asked {
        return;
    }
    let has_team_or_hidden = pr.review_requests.iter().any(|request| {
        matches!(
            request.reviewer.kind,
            ReviewerKind::Team | ReviewerKind::Hidden
        )
    });
    if !has_team_or_hidden {
        return;
    }
    let names = requested_team_names(pr, context.viewer);
    let event = latest_team_request(pr, &names);
    let time = event.map_or(pr.opened_at, |event| event.at);
    let mut ask = new_ask(
        format!("team-review:{time}"),
        AskKind::TeamReview,
        time,
        format!("{}/files", pr.url),
        circumstances.marks,
        context.signals,
    );
    ask.person = event.and_then(|event| event.actor.clone());
    ask.names = names;
    asks.push(ask);
}

fn requested_team_names(pr: &PullRequest, viewer: &Viewer) -> Vec<String> {
    let all_teams: Vec<&Reviewer> = pr
        .review_requests
        .iter()
        .map(|request| &request.reviewer)
        .filter(|reviewer| reviewer.kind == ReviewerKind::Team)
        .collect();
    let mut chosen: Vec<&Reviewer> = all_teams
        .iter()
        .copied()
        .filter(|reviewer| {
            viewer
                .teams
                .iter()
                .any(|team| same_login(team, &reviewer.name))
        })
        .collect();
    if chosen.is_empty() {
        chosen = all_teams;
    }
    let mut names: Vec<String> = Vec::new();
    for reviewer in chosen {
        if !names.iter().any(|name| same_login(name, &reviewer.name)) {
            names.push(reviewer.name.clone());
        }
    }
    names
}

fn latest_team_request<'a>(pr: &'a PullRequest, names: &[String]) -> Option<&'a Event> {
    latest_event(pr, |event| {
        event.kind == EventKind::ReviewRequested
            && event.reviewer.as_ref().is_some_and(|reviewer| {
                reviewer.kind == ReviewerKind::Team
                    && names.iter().any(|name| same_login(name, &reviewer.name))
            })
    })
}

pub(crate) fn cleared_by_people(pr: &PullRequest, standing: &[usize]) -> bool {
    if !standing.is_empty() {
        return false;
    }
    match pr.review_decision {
        Some(ReviewDecision::Approved) => true,
        None => pr.review_requests.is_empty(),
        Some(_) => false,
    }
}

fn checks_cleared(pr: &PullRequest) -> bool {
    match pr.checks.state {
        CheckState::Passed => true,
        CheckState::None => !pr.observed.awaits_checks,
        CheckState::Running | CheckState::Failed => false,
    }
}

#[derive(Clone, Copy)]
struct Cleared {
    people: bool,
    checks: bool,
    git: bool,
}

fn apply_merge_rules(
    pr: &PullRequest,
    context: &Context<'_>,
    marks: &Marks,
    opinions: &[Opinion],
    unresolved_threads: i64,
    cleared: Cleared,
    asks: &mut Vec<Ask>,
) -> Option<WaitingKind> {
    if !(cleared.people && cleared.checks && cleared.git) {
        return None;
    }
    match pr.merge_state {
        MergeState::Behind => {
            asks.push(new_ask(
                format!("behind:{}", pr.head_sha),
                AskKind::Behind,
                pr.updated_at,
                pr.url.clone(),
                marks,
                context.signals,
            ));
            None
        }
        MergeState::Blocked => blocked_decision(pr, context, marks, unresolved_threads, asks),
        MergeState::Clean | MergeState::Unstable => {
            if pr.auto_merge {
                Some(WaitingKind::AutoMerge)
            } else if !pr.viewer_can_merge {
                Some(WaitingKind::Maintainer)
            } else {
                asks.push(ready_ask(pr, context, marks, opinions));
                None
            }
        }
        MergeState::Dirty | MergeState::Unknown => None,
    }
}

fn blocked_decision(
    pr: &PullRequest,
    context: &Context<'_>,
    marks: &Marks,
    unresolved_threads: i64,
    asks: &mut Vec<Ask>,
) -> Option<WaitingKind> {
    if unresolved_threads > 0 || (pr.viewer_can_merge && !pr.auto_merge) {
        let mut ask = new_ask(
            format!("blocked:{}", pr.head_sha),
            AskKind::Blocked,
            pr.updated_at,
            pr.url.clone(),
            marks,
            context.signals,
        );
        ask.count = unresolved_threads;
        asks.push(ask);
        None
    } else if pr.auto_merge {
        Some(WaitingKind::AutoMerge)
    } else {
        Some(WaitingKind::Maintainer)
    }
}

fn ready_ask(pr: &PullRequest, context: &Context<'_>, marks: &Marks, opinions: &[Opinion]) -> Ask {
    let mut approved: Vec<&Opinion> = opinions
        .iter()
        .filter(|opinion| opinion.state == ReviewState::Approved)
        .collect();
    approved.sort_by(|a, b| {
        a.at.cmp(&b.at)
            .then_with(|| a.review_index.cmp(&b.review_index))
    });
    let names = approved
        .iter()
        .map(|opinion| opinion.author.login.clone())
        .collect();
    let latest = approved.last().copied();
    let url = latest.map_or_else(
        || pr.url.clone(),
        |opinion| {
            let review = &pr.reviews[opinion.review_index];
            if review.url.is_empty() {
                pr.url.clone()
            } else {
                review.url.clone()
            }
        },
    );
    let at = ready_at(pr, latest);
    let mut ask = new_ask(
        format!("ready:{}", pr.head_sha),
        AskKind::Ready,
        at,
        url,
        marks,
        context.signals,
    );
    ask.names = names;
    if let Some(opinion) = latest {
        let review = &pr.reviews[opinion.review_index];
        ask.person = review.author.clone();
        ask.comment = Some(review.id.clone());
        ask.excerpt = excerpt_opt(&review.excerpt);
    }
    ask
}

fn ready_at(pr: &PullRequest, latest: Option<&Opinion>) -> Timestamp {
    let mut at = pr.opened_at;
    if let Some(opinion) = latest {
        at = at.max(opinion.at);
    }
    if let Some(finished) = pr
        .checks
        .runs
        .iter()
        .filter_map(|run| run.finished_at)
        .max()
    {
        at = at.max(finished);
    }
    if let Some(event) = pr
        .events
        .iter()
        .filter(|event| event.kind == EventKind::MarkedReady)
        .map(|event| event.at)
        .max()
    {
        at = at.max(event);
    }
    at
}

fn add_review_waiting(pr: &PullRequest, standing: &[usize], waiting: &mut Vec<Waiting>) {
    if !pr.review_requests.is_empty() {
        let mut since: Option<Timestamp> = None;
        for request in &pr.review_requests {
            if let Some(event) = latest_review_requested_event(pr, &request.reviewer) {
                since = Some(since.map_or(event.at, |best| best.min(event.at)));
            }
        }
        waiting.push(Waiting {
            kind: WaitingKind::Review,
            since,
            reviewers: pr
                .review_requests
                .iter()
                .map(|request| request.reviewer.clone())
                .collect(),
            done: 0,
            total: 0,
        });
        return;
    }
    if pr.review_decision == Some(ReviewDecision::ReviewRequired) && standing.is_empty() {
        let kind = if has_review_by_someone_else(pr) {
            WaitingKind::Review
        } else {
            WaitingKind::NobodyAsked
        };
        waiting.push(plain_waiting(kind));
    }
}

fn add_checks_waiting(pr: &PullRequest, waiting: &mut Vec<Waiting>) {
    if pr.observed.awaits_checks {
        waiting.push(Waiting {
            kind: WaitingKind::Checks,
            since: pr.observed.head_since,
            reviewers: Vec::new(),
            done: 0,
            total: 0,
        });
        return;
    }
    if pr.checks.state != CheckState::Running {
        return;
    }
    let since = pr
        .checks
        .runs
        .iter()
        .filter(|run| run.outcome == CheckOutcome::Running)
        .filter_map(|run| run.started_at)
        .min();
    waiting.push(Waiting {
        kind: WaitingKind::Checks,
        since,
        reviewers: Vec::new(),
        done: pr.checks.passed + pr.checks.failed,
        total: pr.checks.total,
    });
}

fn plain_waiting(kind: WaitingKind) -> Waiting {
    Waiting {
        kind,
        since: None,
        reviewers: Vec::new(),
        done: 0,
        total: 0,
    }
}

fn waiting_queue(queue: &QueuePosition) -> Waiting {
    Waiting {
        kind: WaitingKind::Queue,
        since: Some(queue.entered_at),
        reviewers: Vec::new(),
        done: queue.position,
        total: 0,
    }
}
