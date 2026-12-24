//! Who is who: the viewer, reviewers, opinions and the lists a row appears on.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::model::{
    Event, EventKind, Found, Lists, Person, PullRequest, Review, ReviewState, Reviewer,
    ReviewerKind, ReviewerProgress, ReviewerState, Timestamp, Viewer,
};

pub(crate) fn same_login(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

pub(crate) fn same_reviewer(a: &Reviewer, b: &Reviewer) -> bool {
    a.kind == b.kind && same_login(&a.name, &b.name)
}

pub(crate) fn is_viewer(person: &Person, viewer: &Viewer) -> bool {
    same_login(&person.login, &viewer.login)
}

pub(crate) fn is_viewer_opt(person: &Option<Person>, viewer: &Viewer) -> bool {
    person.as_ref().is_some_and(|p| is_viewer(p, viewer))
}

pub(crate) fn is_authored(pr: &PullRequest, viewer: &Viewer) -> bool {
    is_viewer_opt(&pr.author, viewer)
}

pub(crate) fn is_assigned(pr: &PullRequest, viewer: &Viewer) -> bool {
    pr.assignees.iter().any(|p| is_viewer(p, viewer))
}

pub(crate) fn is_asked(pr: &PullRequest, viewer: &Viewer) -> bool {
    pr.review_requests.iter().any(|request| {
        request.reviewer.kind == ReviewerKind::Person
            && same_login(&request.reviewer.name, &viewer.login)
    })
}

pub(crate) fn is_yours(pr: &PullRequest, viewer: &Viewer) -> bool {
    if is_authored(pr, viewer) {
        return true;
    }
    let bot_author = pr.author.as_ref().is_some_and(|person| person.is_bot);
    bot_author && is_assigned(pr, viewer) && !is_asked(pr, viewer)
}

pub(crate) fn taking_part(pr: &PullRequest, viewer: &Viewer) -> bool {
    last_participation_at(pr, viewer).is_some()
}

pub(crate) fn last_participation_at(pr: &PullRequest, viewer: &Viewer) -> Option<Timestamp> {
    let mut latest: Option<Timestamp> = None;
    let mut consider = |at: Timestamp| {
        latest = Some(latest.map_or(at, |best| best.max(at)));
    };
    for thread in &pr.threads {
        for comment in &thread.comments {
            if is_viewer_opt(&comment.author, viewer) {
                consider(comment.at);
            }
        }
    }
    for comment in &pr.comments {
        if is_viewer_opt(&comment.author, viewer) {
            consider(comment.at);
        }
    }
    for review in &pr.reviews {
        if is_submitted(review) && is_viewer_opt(&review.author, viewer) {
            consider(review.at);
        }
    }
    latest
}

pub(crate) fn is_submitted(review: &Review) -> bool {
    review.state != ReviewState::Unsubmitted
}

pub(crate) fn is_deliberate(review: &Review) -> bool {
    matches!(
        review.state,
        ReviewState::Approved | ReviewState::ChangesRequested | ReviewState::Dismissed
    ) || (review.state == ReviewState::Commented && !review.excerpt.is_empty())
}

pub(crate) fn last_deliberate_review_at(pr: &PullRequest, viewer: &Viewer) -> Option<Timestamp> {
    pr.reviews
        .iter()
        .filter(|review| is_viewer_opt(&review.author, viewer) && is_deliberate(review))
        .map(|review| review.at)
        .max()
}

#[derive(Debug, Clone)]
pub(crate) struct Opinion {
    pub author: Person,
    pub state: ReviewState,
    pub at: Timestamp,
    pub review_index: usize,
}

/// Each reviewer's latest review that carries an opinion. `Commented` never
/// changes an opinion.
pub(crate) fn opinions(pr: &PullRequest) -> Vec<Opinion> {
    let mut latest: HashMap<String, Opinion> = HashMap::new();
    for (index, review) in pr.reviews.iter().enumerate() {
        if !matches!(
            review.state,
            ReviewState::Approved | ReviewState::ChangesRequested | ReviewState::Dismissed
        ) {
            continue;
        }
        let Some(author) = &review.author else {
            continue;
        };
        let key = author.login.to_lowercase();
        let replace = latest
            .get(&key)
            .is_none_or(|current| review.at >= current.at);
        if replace {
            latest.insert(
                key,
                Opinion {
                    author: author.clone(),
                    state: review.state,
                    at: review.at,
                    review_index: index,
                },
            );
        }
    }
    let mut list: Vec<Opinion> = latest.into_values().collect();
    list.sort_by_key(|opinion| opinion.review_index);
    list
}

pub(crate) fn is_login_requested(pr: &PullRequest, login: &str) -> bool {
    pr.review_requests.iter().any(|request| {
        matches!(
            request.reviewer.kind,
            ReviewerKind::Person | ReviewerKind::Bot
        ) && same_login(&request.reviewer.name, login)
    })
}

pub(crate) fn standing_changes(pr: &PullRequest, opinions: &[Opinion]) -> Vec<usize> {
    opinions
        .iter()
        .filter(|opinion| {
            opinion.state == ReviewState::ChangesRequested
                && !is_login_requested(pr, &opinion.author.login)
        })
        .map(|opinion| opinion.review_index)
        .collect()
}

pub(crate) fn viewer_opinion<'a>(opinions: &'a [Opinion], viewer: &Viewer) -> Option<&'a Opinion> {
    opinions
        .iter()
        .find(|opinion| same_login(&opinion.author.login, &viewer.login))
}

pub(crate) fn reviewer_of_person(person: &Person) -> Reviewer {
    Reviewer {
        kind: if person.is_bot {
            ReviewerKind::Bot
        } else {
            ReviewerKind::Person
        },
        name: person.login.clone(),
        avatar_url: person.avatar_url.clone(),
    }
}

pub(crate) fn latest_event(
    pr: &PullRequest,
    mut matches: impl FnMut(&Event) -> bool,
) -> Option<&Event> {
    let mut best: Option<&Event> = None;
    for event in &pr.events {
        if matches(event) && best.is_none_or(|current| event.at >= current.at) {
            best = Some(event);
        }
    }
    best
}

pub(crate) fn latest_review_requested_event<'a>(
    pr: &'a PullRequest,
    reviewer: &Reviewer,
) -> Option<&'a Event> {
    latest_event(pr, |event| {
        event.kind == EventKind::ReviewRequested
            && event
                .reviewer
                .as_ref()
                .is_some_and(|requested| same_reviewer(requested, reviewer))
    })
}

pub(crate) fn latest_review_requested_for_person<'a>(
    pr: &'a PullRequest,
    login: &str,
) -> Option<&'a Event> {
    latest_event(pr, |event| {
        event.kind == EventKind::ReviewRequested
            && event.reviewer.as_ref().is_some_and(|reviewer| {
                reviewer.kind == ReviewerKind::Person && same_login(&reviewer.name, login)
            })
    })
}

pub(crate) fn has_review_by_someone_else(pr: &PullRequest) -> bool {
    pr.reviews
        .iter()
        .filter(|review| is_submitted(review))
        .any(|review| {
            let by_author = match (&review.author, &pr.author) {
                (Some(reviewer), Some(author)) => same_login(&reviewer.login, &author.login),
                (None, None) => true,
                _ => false,
            };
            !by_author
        })
}

pub(crate) fn lists(
    pr: &PullRequest,
    found: Found,
    authored: bool,
    asked: bool,
    assigned: bool,
    taking_part: bool,
) -> Lists {
    let team_requested = pr.review_requests.iter().any(|request| {
        matches!(
            request.reviewer.kind,
            ReviewerKind::Team | ReviewerKind::Hidden
        )
    });
    Lists {
        authored,
        review_requested: asked || (found.team_review && team_requested),
        assigned,
        tracked: found.tracked,
        involved: found.involved || authored || asked || assigned || taking_part,
    }
}

pub(crate) fn reviewers(
    pr: &PullRequest,
    opinions: &[Opinion],
    viewer: &Viewer,
) -> Vec<ReviewerState> {
    let mut list = pending_reviewers(pr, viewer);
    let submitted = latest_submitted(pr);
    list.extend(submitted_reviewers(opinions, viewer, submitted));
    list.sort_by(compare_reviewer_states);
    list
}

fn pending_reviewers(pr: &PullRequest, viewer: &Viewer) -> Vec<ReviewerState> {
    let mut list = Vec::new();
    for request in &pr.review_requests {
        let at = latest_review_requested_event(pr, &request.reviewer).map(|event| event.at);
        list.push(ReviewerState {
            reviewer: request.reviewer.clone(),
            is_you: request.reviewer.kind == ReviewerKind::Person
                && same_login(&request.reviewer.name, &viewer.login),
            progress: ReviewerProgress::Pending,
            at,
        });
    }
    list
}

fn latest_submitted(pr: &PullRequest) -> HashMap<String, (Person, Timestamp)> {
    let mut latest: HashMap<String, (Person, Timestamp)> = HashMap::new();
    for review in &pr.reviews {
        if !is_submitted(review) {
            continue;
        }
        let Some(author) = &review.author else {
            continue;
        };
        if pr
            .author
            .as_ref()
            .is_some_and(|owner| same_login(&owner.login, &author.login))
        {
            continue;
        }
        if is_login_requested(pr, &author.login) {
            continue;
        }
        let key = author.login.to_lowercase();
        let replace = latest.get(&key).is_none_or(|(_, at)| review.at >= *at);
        if replace {
            latest.insert(key, (author.clone(), review.at));
        }
    }
    latest
}

fn submitted_reviewers(
    opinions: &[Opinion],
    viewer: &Viewer,
    submitted: HashMap<String, (Person, Timestamp)>,
) -> Vec<ReviewerState> {
    let mut list = Vec::new();
    for (key, (author, latest_at)) in submitted {
        let opinion = opinions
            .iter()
            .find(|opinion| opinion.author.login.to_lowercase() == key);
        let (progress, at) = match opinion {
            Some(opinion) => (
                match opinion.state {
                    ReviewState::ChangesRequested => ReviewerProgress::ChangesRequested,
                    ReviewState::Approved => ReviewerProgress::Approved,
                    ReviewState::Dismissed => ReviewerProgress::Dismissed,
                    _ => ReviewerProgress::Commented,
                },
                Some(opinion.at),
            ),
            None => (ReviewerProgress::Commented, Some(latest_at)),
        };
        list.push(ReviewerState {
            reviewer: reviewer_of_person(&author),
            is_you: same_login(&author.login, &viewer.login),
            progress,
            at,
        });
    }
    list
}

fn compare_reviewer_states(a: &ReviewerState, b: &ReviewerState) -> Ordering {
    let bot_a = a.reviewer.kind == ReviewerKind::Bot;
    let bot_b = b.reviewer.kind == ReviewerKind::Bot;
    bot_a
        .cmp(&bot_b)
        .then_with(|| progress_rank(a.progress).cmp(&progress_rank(b.progress)))
        .then_with(|| a.at.unwrap_or(0).cmp(&b.at.unwrap_or(0)))
        .then_with(|| {
            a.reviewer
                .name
                .to_lowercase()
                .cmp(&b.reviewer.name.to_lowercase())
        })
        .then_with(|| a.reviewer.name.cmp(&b.reviewer.name))
}

fn progress_rank(progress: ReviewerProgress) -> u8 {
    match progress {
        ReviewerProgress::ChangesRequested => 0,
        ReviewerProgress::Approved => 1,
        ReviewerProgress::Commented => 2,
        ReviewerProgress::Dismissed => 3,
        ReviewerProgress::Pending => 4,
    }
}
