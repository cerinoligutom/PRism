//! Numbers about your own work over a window of time.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::derive::people::same_login;
use crate::model::{
    PastPullRequest, PastReview, Person, ReviewState, State, Timestamp, WorkItem, WorkNumbers,
    WorkPart, WorkPerson, WorkRepository, WorkSpan, WorkStats,
};

pub(crate) fn is_valid_span(span: &WorkSpan) -> bool {
    let edges = &span.edges;
    (2..=400).contains(&edges.len())
        && edges.windows(2).all(|pair| pair[1] > pair[0])
        && span.previous_from < edges[0]
}

pub(crate) fn work(past: &[PastPullRequest], span: &WorkSpan) -> WorkStats {
    if !is_valid_span(span) {
        return WorkStats::default();
    }
    let windows = Windows::new(span);
    let facts = Facts::collect(past);
    WorkStats {
        now: count_numbers(&facts, windows.now),
        before: count_numbers(&facts, windows.before),
        parts: count_parts(&facts, &windows),
        repositories: count_repositories(&facts, windows.now),
        people: count_people(&facts, windows.now),
        merged: count_merged(&facts, windows.now),
        reviewed: count_reviewed(&facts, windows.now),
    }
}

#[derive(Debug, Clone, Copy)]
struct Window {
    from: Timestamp,
    until: Timestamp,
}

impl Window {
    fn contains(&self, at: Timestamp) -> bool {
        at >= self.from && at < self.until
    }
}

struct Windows<'a> {
    edges: &'a [Timestamp],
    now: Window,
    before: Window,
}

impl<'a> Windows<'a> {
    fn new(span: &'a WorkSpan) -> Self {
        let first = span.edges[0];
        let last = span.edges[span.edges.len() - 1];
        Self {
            edges: &span.edges,
            now: Window {
                from: first,
                until: last,
            },
            before: Window {
                from: span.previous_from,
                until: first,
            },
        }
    }

    fn part(&self, at: Timestamp) -> Option<usize> {
        let part = self
            .edges
            .partition_point(|&edge| edge <= at)
            .checked_sub(1)?;
        (part < self.edges.len() - 1).then_some(part)
    }
}

struct Facts<'a> {
    yours: Vec<YoursFacts<'a>>,
    reviewed: Vec<ReviewedFacts<'a>>,
}

struct YoursFacts<'a> {
    order: usize,
    pr: &'a PastPullRequest,
    merged_at: Option<Timestamp>,
    merge_seconds: Option<i64>,
    merged_after_review: bool,
    merged_first_try: bool,
    first_other_at: Option<Timestamp>,
    first_other_seconds: Option<i64>,
    other_reviews: Vec<&'a PastReview>,
}

struct ReviewedFacts<'a> {
    order: usize,
    pr: &'a PastPullRequest,
    /// How long you took for each of your reviews, `None` when nobody had asked.
    answers: Vec<Option<i64>>,
}

/// What you did on somebody else's pull request in a window.
struct ReviewedIn {
    first_at: Timestamp,
    last_at: Timestamp,
    /// Your last approval or request for changes, and otherwise a comment.
    verdict: ReviewState,
    comments: i64,
    answers: Vec<i64>,
}

impl ReviewedFacts<'_> {
    fn within(&self, window: Window) -> Option<ReviewedIn> {
        let mut found: Option<ReviewedIn> = None;
        for (review, answer) in self.pr.reviews.iter().zip(&self.answers) {
            if !window.contains(review.at) {
                continue;
            }
            let all = found.get_or_insert(ReviewedIn {
                first_at: review.at,
                last_at: review.at,
                verdict: ReviewState::Commented,
                comments: 0,
                answers: Vec::new(),
            });
            all.last_at = review.at;
            all.comments += review.comments;
            all.answers.extend(answer);
            if matches!(
                review.state,
                ReviewState::Approved | ReviewState::ChangesRequested
            ) {
                all.verdict = review.state;
            }
        }
        found
    }
}

impl<'a> Facts<'a> {
    fn collect(past: &'a [PastPullRequest]) -> Self {
        let mut seen_yours = HashSet::new();
        let mut seen_reviewed = HashSet::new();
        let mut yours = Vec::new();
        let mut reviewed = Vec::new();
        for (order, pr) in past.iter().enumerate() {
            if pr.is_yours {
                if !seen_yours.insert(pr.id.as_str()) {
                    continue;
                }
                yours.push(yours_facts(order, pr));
            } else {
                if !seen_reviewed.insert(pr.id.as_str()) {
                    continue;
                }
                let answers = answer_samples(pr);
                reviewed.push(ReviewedFacts { order, pr, answers });
            }
        }
        Self { yours, reviewed }
    }
}

fn is_another_person(pr: &PastPullRequest, review: &PastReview) -> bool {
    let Some(author) = &review.author else {
        return false;
    };
    if author.is_bot {
        return false;
    }
    !pr.author
        .as_ref()
        .is_some_and(|owner| same_login(&owner.login, &author.login))
}

fn yours_facts<'a>(order: usize, pr: &'a PastPullRequest) -> YoursFacts<'a> {
    let other_reviews: Vec<&PastReview> = pr
        .reviews
        .iter()
        .filter(|review| is_another_person(pr, review))
        .collect();
    let first_other = other_reviews.first();
    let first_other_at = first_other.map(|review| review.at);
    let first_other_seconds = first_other.map(|review| review.at - ready_at(pr, review.at));
    let merged_at = (pr.state == State::Merged)
        .then_some(pr.closed_at)
        .flatten();
    let mut merged_after_review = false;
    let mut merged_first_try = false;
    let mut merge_seconds = None;
    if let Some(merge_at) = merged_at {
        merge_seconds = Some(merge_at - ready_at(pr, merge_at));
        let mut changes_requested = false;
        for review in &other_reviews {
            if review.at <= merge_at {
                merged_after_review = true;
                if review.state == ReviewState::ChangesRequested {
                    changes_requested = true;
                }
            }
        }
        merged_first_try = merged_after_review && !changes_requested;
    }
    YoursFacts {
        order,
        pr,
        merged_at,
        merge_seconds,
        merged_after_review,
        merged_first_try,
        first_other_at,
        first_other_seconds,
        other_reviews,
    }
}

/// Every request counts for the first review after it, and the first request for
/// a review says how long it took.
fn answer_samples(pr: &PastPullRequest) -> Vec<Option<i64>> {
    let mut asks = pr.asked_at.iter().copied().peekable();
    pr.reviews
        .iter()
        .map(|review| {
            let mut asked: Option<Timestamp> = None;
            while let Some(at) = asks.next_if(|&at| at < review.at) {
                asked.get_or_insert(at);
            }
            asked.map(|at| review.at - answer_start(pr, at, review.at))
        })
        .collect()
}

/// Nobody has to answer while it's a draft, so then it starts when it's ready.
fn answer_start(pr: &PastPullRequest, asked_at: Timestamp, reviewed_at: Timestamp) -> Timestamp {
    if !is_draft_at(pr, asked_at) {
        return asked_at;
    }
    last_ready_change(pr, reviewed_at).map_or(asked_at, |ready| ready.max(asked_at))
}

fn last_ready_change(pr: &PastPullRequest, at: Timestamp) -> Option<Timestamp> {
    pr.draft_changes
        .iter()
        .rfind(|change| change.at <= at && !change.is_draft)
        .map(|change| change.at)
}

fn ready_at(pr: &PastPullRequest, at: Timestamp) -> Timestamp {
    last_ready_change(pr, at).unwrap_or(pr.opened_at)
}

/// Before the first change it was the opposite of what that made it.
fn is_draft_at(pr: &PastPullRequest, at: Timestamp) -> bool {
    let past = pr.draft_changes.iter().rfind(|change| change.at <= at);
    match (past, pr.draft_changes.first()) {
        (Some(change), _) => change.is_draft,
        (None, Some(next)) => !next.is_draft,
        (None, None) => pr.is_draft,
    }
}

fn median(mut samples: Vec<i64>) -> Option<i64> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_unstable();
    Some(samples[(samples.len() - 1) / 2])
}

fn count_numbers(facts: &Facts<'_>, window: Window) -> WorkNumbers {
    let mut numbers = WorkNumbers::default();
    let mut merge_samples = Vec::new();
    let mut first_review_samples = Vec::new();
    let mut answer_samples = Vec::new();
    count_yours_numbers(
        facts,
        window,
        &mut numbers,
        &mut merge_samples,
        &mut first_review_samples,
    );
    count_reviewed_numbers(facts, window, &mut numbers, &mut answer_samples);
    numbers.merge_seconds = median(merge_samples);
    numbers.first_review_seconds = median(first_review_samples);
    numbers.answer_seconds = median(answer_samples);
    numbers
}

fn count_yours_numbers(
    facts: &Facts<'_>,
    window: Window,
    numbers: &mut WorkNumbers,
    merge_samples: &mut Vec<i64>,
    first_review_samples: &mut Vec<i64>,
) {
    for fact in &facts.yours {
        let pr = fact.pr;
        if window.contains(pr.opened_at) {
            numbers.opened += 1;
        }
        if pr.state == State::Closed && pr.closed_at.is_some_and(|at| window.contains(at)) {
            numbers.closed += 1;
        }
        if let Some(at) = fact.merged_at
            && window.contains(at)
        {
            numbers.merged += 1;
            numbers.additions += pr.additions;
            numbers.deletions += pr.deletions;
            if fact.merged_after_review {
                numbers.merged_after_review += 1;
                if fact.merged_first_try {
                    numbers.merged_first_try += 1;
                }
            }
            if let Some(seconds) = fact.merge_seconds {
                merge_samples.push(seconds);
            }
        }
        if let Some(at) = fact.first_other_at
            && window.contains(at)
            && let Some(seconds) = fact.first_other_seconds
        {
            first_review_samples.push(seconds);
        }
    }
}

fn count_reviewed_numbers(
    facts: &Facts<'_>,
    window: Window,
    numbers: &mut WorkNumbers,
    answer_samples: &mut Vec<i64>,
) {
    for done in facts.reviewed.iter().filter_map(|fact| fact.within(window)) {
        numbers.reviewed += 1;
        numbers.code_comments += done.comments;
        match done.verdict {
            ReviewState::Approved => numbers.approved += 1,
            ReviewState::ChangesRequested => numbers.changes_requested += 1,
            _ => numbers.commented += 1,
        }
        answer_samples.extend(done.answers);
    }
}

fn count_parts(facts: &Facts<'_>, windows: &Windows<'_>) -> Vec<WorkPart> {
    let mut parts: Vec<WorkPart> = windows
        .edges
        .windows(2)
        .map(|pair| WorkPart {
            from: pair[0],
            merged: 0,
            reviewed: 0,
        })
        .collect();
    for fact in &facts.yours {
        if let Some(index) = fact.merged_at.and_then(|at| windows.part(at)) {
            parts[index].merged += 1;
        }
    }
    for fact in &facts.reviewed {
        let done = fact.within(windows.now);
        if let Some(index) = done.and_then(|done| windows.part(done.first_at)) {
            parts[index].reviewed += 1;
        }
    }
    parts
}

struct RepoAcc {
    owner: String,
    name: String,
    first_order: usize,
    merged: i64,
    reviewed: i64,
    merge_samples: Vec<i64>,
}

fn repo_acc<'a>(
    map: &'a mut HashMap<(String, String), RepoAcc>,
    order: usize,
    owner: &str,
    name: &str,
) -> &'a mut RepoAcc {
    let key = (owner.to_lowercase(), name.to_lowercase());
    let entry = map.entry(key).or_insert_with(|| RepoAcc {
        owner: owner.to_string(),
        name: name.to_string(),
        first_order: order,
        merged: 0,
        reviewed: 0,
        merge_samples: Vec::new(),
    });
    if order < entry.first_order {
        entry.first_order = order;
        entry.owner = owner.to_string();
        entry.name = name.to_string();
    }
    entry
}

fn count_repositories(facts: &Facts<'_>, window: Window) -> Vec<WorkRepository> {
    let mut by_repository: HashMap<(String, String), RepoAcc> = HashMap::new();
    for fact in &facts.yours {
        if let Some(at) = fact.merged_at
            && window.contains(at)
        {
            let acc = repo_acc(
                &mut by_repository,
                fact.order,
                &fact.pr.owner,
                &fact.pr.repo,
            );
            acc.merged += 1;
            if let Some(seconds) = fact.merge_seconds {
                acc.merge_samples.push(seconds);
            }
        }
    }
    for fact in &facts.reviewed {
        if fact.within(window).is_some() {
            let acc = repo_acc(
                &mut by_repository,
                fact.order,
                &fact.pr.owner,
                &fact.pr.repo,
            );
            acc.reviewed += 1;
        }
    }
    let mut list: Vec<WorkRepository> = by_repository
        .into_values()
        .filter(|acc| acc.merged + acc.reviewed > 0)
        .map(|acc| WorkRepository {
            owner: acc.owner,
            name: acc.name,
            merged: acc.merged,
            reviewed: acc.reviewed,
            merge_seconds: median(acc.merge_samples),
        })
        .collect();
    list.sort_by(compare_repositories);
    list
}

fn compare_repositories(a: &WorkRepository, b: &WorkRepository) -> Ordering {
    let total_a = a.merged + a.reviewed;
    let total_b = b.merged + b.reviewed;
    total_b
        .cmp(&total_a)
        .then_with(|| a.owner.to_lowercase().cmp(&b.owner.to_lowercase()))
        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        .then_with(|| a.owner.cmp(&b.owner))
        .then_with(|| a.name.cmp(&b.name))
}

struct PersonAcc {
    login: String,
    avatar_url: Option<String>,
    first_order: usize,
    reviewed_yours: i64,
    you_reviewed: i64,
}

fn person_acc<'a>(
    map: &'a mut HashMap<String, PersonAcc>,
    key: &str,
    person: &Person,
    order: usize,
) -> &'a mut PersonAcc {
    let entry = map.entry(key.to_string()).or_insert_with(|| PersonAcc {
        login: person.login.clone(),
        avatar_url: person.avatar_url.clone(),
        first_order: order,
        reviewed_yours: 0,
        you_reviewed: 0,
    });
    if order < entry.first_order {
        entry.first_order = order;
        entry.login = person.login.clone();
    }
    if entry.avatar_url.is_none() && person.avatar_url.is_some() {
        entry.avatar_url = person.avatar_url.clone();
    }
    entry
}

fn count_people(facts: &Facts<'_>, window: Window) -> Vec<WorkPerson> {
    let mut by_login: HashMap<String, PersonAcc> = HashMap::new();
    for fact in &facts.yours {
        let mut seen_for_pr: HashSet<String> = HashSet::new();
        for review in &fact.other_reviews {
            if !window.contains(review.at) {
                continue;
            }
            let Some(author) = &review.author else {
                continue;
            };
            let key = author.login.to_lowercase();
            if !seen_for_pr.insert(key.clone()) {
                continue;
            }
            let acc = person_acc(&mut by_login, &key, author, fact.order);
            acc.reviewed_yours += 1;
        }
    }
    for fact in &facts.reviewed {
        if fact.within(window).is_none() {
            continue;
        }
        let Some(author) = &fact.pr.author else {
            continue;
        };
        if author.is_bot {
            continue;
        }
        let key = author.login.to_lowercase();
        let acc = person_acc(&mut by_login, &key, author, fact.order);
        acc.you_reviewed += 1;
    }
    let mut list: Vec<WorkPerson> = by_login
        .into_values()
        .filter(|acc| acc.reviewed_yours + acc.you_reviewed > 0)
        .map(|acc| WorkPerson {
            person: Person {
                login: acc.login,
                avatar_url: acc.avatar_url,
                is_bot: false,
            },
            reviewed_yours: acc.reviewed_yours,
            you_reviewed: acc.you_reviewed,
        })
        .collect();
    list.sort_by(compare_people);
    list
}

fn compare_people(a: &WorkPerson, b: &WorkPerson) -> Ordering {
    let total_a = a.reviewed_yours + a.you_reviewed;
    let total_b = b.reviewed_yours + b.you_reviewed;
    total_b
        .cmp(&total_a)
        .then_with(|| compare_login(&a.person.login, &b.person.login))
}

fn compare_login(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

fn item_from(
    pr: &PastPullRequest,
    at: Timestamp,
    seconds: Option<i64>,
    verdict: Option<ReviewState>,
) -> WorkItem {
    WorkItem {
        id: pr.id.clone(),
        owner: pr.owner.clone(),
        repo: pr.repo.clone(),
        number: pr.number,
        url: pr.url.clone(),
        title: pr.title.clone(),
        author: pr.author.clone(),
        state: pr.state,
        is_draft: pr.is_draft,
        additions: pr.additions,
        deletions: pr.deletions,
        at,
        seconds,
        verdict,
    }
}

fn sort_items(items: &mut [WorkItem]) {
    items.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.url.cmp(&b.url)));
}

fn count_merged(facts: &Facts<'_>, window: Window) -> Vec<WorkItem> {
    let mut items: Vec<WorkItem> = facts
        .yours
        .iter()
        .filter_map(|fact| {
            let at = fact.merged_at?;
            if !window.contains(at) {
                return None;
            }
            let verdict = if fact.merged_after_review {
                Some(if fact.merged_first_try {
                    ReviewState::Approved
                } else {
                    ReviewState::ChangesRequested
                })
            } else {
                None
            };
            Some(item_from(fact.pr, at, fact.merge_seconds, verdict))
        })
        .collect();
    sort_items(&mut items);
    items
}

fn count_reviewed(facts: &Facts<'_>, window: Window) -> Vec<WorkItem> {
    let mut items: Vec<WorkItem> = facts
        .reviewed
        .iter()
        .filter_map(|fact| {
            let done = fact.within(window)?;
            let seconds = done.answers.last().copied();
            Some(item_from(
                fact.pr,
                done.last_at,
                seconds,
                Some(done.verdict),
            ))
        })
        .collect();
    sort_items(&mut items);
    items
}
