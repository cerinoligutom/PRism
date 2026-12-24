//! Numbers about a pull request's conversation.

use std::collections::HashMap;

use crate::model::{EventKind, Person, PullRequest, Review, ReviewState, Stats, Timestamp};

use crate::derive::people::{is_submitted, same_login};

struct Tally {
    person: Person,
    count: i64,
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
    Stats {
        thread_comments: pr
            .threads
            .iter()
            .map(|thread| thread.comments.len() as i64)
            .sum(),
        general_comments: pr.comments.len() as i64,
        review_summaries: pr
            .reviews
            .iter()
            .filter(|review| is_submitted(review) && !review.excerpt.is_empty())
            .count() as i64,
        participants: participants(pr),
        reviews: pr
            .reviews
            .iter()
            .filter(|review| is_submitted(review))
            .count() as i64,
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
        first_review_seconds: first_review_seconds(pr),
        last_activity_at: last_activity_at(pr),
    }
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
        if let Some(reply) = thread
            .comments
            .iter()
            .skip(1)
            .find(|comment| !same_author(&first.author, &comment.author))
        {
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

fn first_review_seconds(pr: &PullRequest) -> Option<i64> {
    let first = pr
        .reviews
        .iter()
        .filter(|review| is_submitted(review))
        .filter(|review| review.author.as_ref().is_some_and(|author| !author.is_bot))
        .filter(|review| !is_by_pr_author(pr, review))
        .min_by_key(|review| review.at)?;
    let start = pr
        .events
        .iter()
        .filter(|event| event.kind == EventKind::MarkedReady && event.at <= first.at)
        .map(|event| event.at)
        .max()
        .unwrap_or(pr.opened_at);
    Some(first.at - start)
}

fn last_activity_at(pr: &PullRequest) -> Timestamp {
    let mut latest: Timestamp = pr.opened_at;
    for thread in &pr.threads {
        for comment in &thread.comments {
            latest = latest.max(comment.at);
        }
    }
    for comment in &pr.comments {
        latest = latest.max(comment.at);
    }
    for review in &pr.reviews {
        latest = latest.max(review.at);
    }
    for event in &pr.events {
        latest = latest.max(event.at);
    }
    latest
}
