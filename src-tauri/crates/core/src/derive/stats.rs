//! Numbers about a pull request's conversation.

use std::collections::HashMap;

use crate::model::{EventKind, Person, PullRequest, Review, ReviewState, Stats, Timestamp};

use crate::derive::people::{is_submitted, same_login};

struct Tally {
    person: Person,
    count: i64,
}

#[derive(Default)]
struct CommentTotals {
    thread_comments: i64,
    general_comments: i64,
    review_summaries: i64,
    bot_comments: i64,
    reviews: i64,
    approvals: i64,
    change_requests: i64,
}

fn is_person(author: &Option<Person>) -> bool {
    author.as_ref().is_none_or(|person| !person.is_bot)
}

fn add_participant(by_login: &mut HashMap<String, Tally>, person: &Person) {
    if person.is_bot {
        return;
    }
    let key = person.login.to_lowercase();
    match by_login.get_mut(&key) {
        Some(tally) => tally.count += 1,
        None => {
            by_login.insert(
                key,
                Tally {
                    person: person.clone(),
                    count: 1,
                },
            );
        }
    }
}

pub(crate) fn compute(pr: &PullRequest) -> Stats {
    let totals = comment_totals(pr);
    let first_review = first_review(pr);
    Stats {
        thread_comments: totals.thread_comments,
        general_comments: totals.general_comments,
        review_summaries: totals.review_summaries,
        bot_comments: totals.bot_comments,
        participants: participants(pr),
        reviews: totals.reviews,
        approvals: totals.approvals,
        change_requests: totals.change_requests,
        threads: pr.threads.len() as i64,
        threads_resolved: pr
            .threads
            .iter()
            .filter(|thread| thread.is_resolved)
            .count() as i64,
        oldest_open_thread_at: pr
            .threads
            .iter()
            .filter(|thread| !thread.is_resolved)
            .filter_map(|thread| thread.comments.first().map(|comment| comment.at))
            .min(),
        response_seconds: response_seconds(pr),
        first_review_seconds: first_review.map(|review| review.at - ready_at(pr, review.at)),
        first_review_by: first_review.and_then(|review| review.author.clone()),
        last_comment_at: last_comment_at(pr),
    }
}

fn comment_totals(pr: &PullRequest) -> CommentTotals {
    let mut totals = CommentTotals::default();
    for thread in &pr.threads {
        for comment in &thread.comments {
            if is_person(&comment.author) {
                totals.thread_comments += 1;
            } else {
                totals.bot_comments += 1;
            }
        }
    }
    for comment in &pr.comments {
        if is_person(&comment.author) {
            totals.general_comments += 1;
        } else {
            totals.bot_comments += 1;
        }
    }
    for review in &pr.reviews {
        if !is_submitted(review) {
            continue;
        }
        if is_person(&review.author) {
            totals.reviews += 1;
            match review.state {
                ReviewState::Approved => totals.approvals += 1,
                ReviewState::ChangesRequested => totals.change_requests += 1,
                _ => {}
            }
            if !review.excerpt.is_empty() {
                totals.review_summaries += 1;
            }
        } else if !review.excerpt.is_empty() {
            totals.bot_comments += 1;
        }
    }
    totals
}

fn participants(pr: &PullRequest) -> Vec<Person> {
    let mut by_login: HashMap<String, Tally> = HashMap::new();
    for thread in &pr.threads {
        for comment in &thread.comments {
            if let Some(person) = &comment.author {
                add_participant(&mut by_login, person);
            }
        }
    }
    for comment in &pr.comments {
        if let Some(person) = &comment.author {
            add_participant(&mut by_login, person);
        }
    }
    for review in &pr.reviews {
        if !is_submitted(review) {
            continue;
        }
        let counts = !review.excerpt.is_empty()
            || matches!(
                review.state,
                ReviewState::Approved | ReviewState::ChangesRequested | ReviewState::Dismissed
            );
        if counts && let Some(person) = &review.author {
            add_participant(&mut by_login, person);
        }
    }
    let mut list: Vec<Tally> = by_login.into_values().collect();
    list.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| {
                a.person
                    .login
                    .to_lowercase()
                    .cmp(&b.person.login.to_lowercase())
            })
            .then_with(|| a.person.login.cmp(&b.person.login))
    });
    list.into_iter().map(|tally| tally.person).collect()
}

fn same_author(a: &Option<Person>, b: &Option<Person>) -> bool {
    match (a, b) {
        (Some(first), Some(second)) => same_login(&first.login, &second.login),
        (None, None) => true,
        _ => false,
    }
}

fn response_seconds(pr: &PullRequest) -> Option<i64> {
    let mut samples = Vec::new();
    for thread in &pr.threads {
        let Some(first) = thread.comments.first() else {
            continue;
        };
        if !is_person(&first.author) {
            continue;
        }
        if let Some(reply) = thread.comments.iter().skip(1).find(|comment| {
            is_person(&comment.author) && !same_author(&first.author, &comment.author)
        }) {
            samples.push(reply.at - first.at);
        }
    }
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    Some(samples[(samples.len() - 1) / 2])
}

fn is_by_pr_author(pr: &PullRequest, review: &Review) -> bool {
    match (&pr.author, &review.author) {
        (Some(author), Some(reviewer)) => same_login(&author.login, &reviewer.login),
        _ => false,
    }
}

/// By a person who didn't write the pull request.
fn first_review(pr: &PullRequest) -> Option<&Review> {
    pr.reviews
        .iter()
        .filter(|review| is_submitted(review))
        .filter(|review| review.author.as_ref().is_some_and(|author| !author.is_bot))
        .filter(|review| !is_by_pr_author(pr, review))
        .min_by_key(|review| review.at)
}

/// Since when it was ready for review at that time.
fn ready_at(pr: &PullRequest, at: Timestamp) -> Timestamp {
    pr.events
        .iter()
        .filter(|event| event.kind == EventKind::MarkedReady && event.at <= at)
        .map(|event| event.at)
        .max()
        .unwrap_or(pr.opened_at)
}

fn last_comment_at(pr: &PullRequest) -> Option<Timestamp> {
    let mut person: Option<Timestamp> = None;
    let mut bot: Option<Timestamp> = None;
    let mut consider = |author: &Option<Person>, at: Timestamp| {
        let latest = if author.as_ref().is_some_and(|person| person.is_bot) {
            &mut bot
        } else {
            &mut person
        };
        *latest = Some(latest.map_or(at, |best| best.max(at)));
    };
    for thread in &pr.threads {
        for comment in &thread.comments {
            consider(&comment.author, comment.at);
        }
    }
    for comment in &pr.comments {
        consider(&comment.author, comment.at);
    }
    for review in &pr.reviews {
        if is_submitted(review) {
            consider(&review.author, review.at);
        }
    }
    person.or(bot)
}
