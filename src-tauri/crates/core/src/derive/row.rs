//! Putting the whole row together, and ordering its asks.

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::model::{
    Ask, AskKind, CheckCounts, Mergeable, PullRequest, PullRequestKey, Row, Section, State, Status,
    ThreadCounts, Timestamp, Viewer, Waiting,
};

use crate::derive::conversations::{self, StreamAnalysis, ThreadAnalysis};
use crate::derive::people::{self, Opinion};
use crate::derive::progress;
use crate::derive::status;
use crate::derive::{Circumstances, Context};

pub(crate) struct Analysis {
    pub is_yours: bool,
    pub is_authored: bool,
    pub is_asked: bool,
    pub is_assigned: bool,
    pub taking_part: bool,
    pub opinions: Vec<Opinion>,
    pub waiting: Vec<Waiting>,
    pub asks: Vec<Ask>,
    pub section: Option<Section>,
    pub status: Status,
    pub status_since: Timestamp,
    pub threads: Vec<ThreadAnalysis>,
    pub stream: StreamAnalysis,
    pub thread_counts: ThreadCounts,
    pub is_new: bool,
}

pub(crate) fn analyse(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
) -> Analysis {
    let identity = Identity::of(pr, context.viewer);
    let opinions = people::opinions(pr);
    let standing = people::standing_changes(pr, &opinions);
    let (status, status_since) = status::status(pr, &opinions, &standing);
    let is_active = pr.state == State::Open && circumstances.archived_at.is_none();
    let active = is_active.then(|| {
        analyse_active(
            context,
            pr,
            circumstances,
            identity.is_yours,
            identity.taking_part,
            &opinions,
            &standing,
        )
    });
    let (asks, waiting, threads, stream) = match active {
        Some(active) => (active.asks, active.waiting, active.threads, active.stream),
        None => (Vec::new(), Vec::new(), inactive_threads(pr), empty_stream()),
    };
    let thread_counts = count_threads(pr, &threads);
    let section = if is_active {
        status::section(pr, identity.is_yours, &asks)
    } else {
        None
    };
    let is_new = asks.iter().any(|ask| ask.is_new);
    Analysis {
        is_yours: identity.is_yours,
        is_authored: identity.is_authored,
        is_asked: identity.is_asked,
        is_assigned: identity.is_assigned,
        taking_part: identity.taking_part,
        opinions,
        waiting,
        asks,
        section,
        status,
        status_since,
        threads,
        stream,
        thread_counts,
        is_new,
    }
}

struct Identity {
    is_yours: bool,
    is_authored: bool,
    is_asked: bool,
    is_assigned: bool,
    taking_part: bool,
}

impl Identity {
    fn of(pr: &PullRequest, viewer: &Viewer) -> Self {
        Self {
            is_yours: people::is_yours(pr, viewer),
            is_authored: people::is_authored(pr, viewer),
            is_asked: people::is_asked(pr, viewer),
            is_assigned: people::is_assigned(pr, viewer),
            taking_part: people::taking_part(pr, viewer),
        }
    }
}

struct Active {
    asks: Vec<Ask>,
    waiting: Vec<Waiting>,
    threads: Vec<ThreadAnalysis>,
    stream: StreamAnalysis,
}

fn analyse_active(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
    is_yours: bool,
    taking_part: bool,
    opinions: &[Opinion],
    standing: &[usize],
) -> Active {
    let marks = circumstances.marks;
    let deliberate_at = people::last_deliberate_review_at(pr, context.viewer);
    let mut asks = Vec::new();
    let mut threads = Vec::new();
    for thread in &pr.threads {
        let thread_deliberate = if is_yours { None } else { deliberate_at };
        let analysis =
            conversations::analyse_thread(thread, pr, context, marks, is_yours, thread_deliberate);
        if let Some(ask) = &analysis.ask {
            asks.push(ask.clone());
        }
        threads.push(analysis);
    }
    let stream =
        conversations::analyse_stream(pr, context, marks, is_yours, taking_part, deliberate_at);
    if let Some(ask) = &stream.ask {
        asks.push(ask.clone());
    }
    let unresolved_threads = pr
        .threads
        .iter()
        .filter(|thread| !thread.is_resolved)
        .count() as i64;
    let outcome = progress::pr_asks_and_waiting(
        context,
        pr,
        circumstances,
        is_yours,
        opinions,
        standing,
        unresolved_threads,
    );
    asks.extend(outcome.asks);
    sort_asks(&mut asks);
    Active {
        asks,
        waiting: outcome.waiting,
        threads,
        stream,
    }
}

fn empty_stream() -> StreamAnalysis {
    StreamAnalysis {
        ask: None,
        new_entry_keys: HashSet::new(),
    }
}

fn inactive_threads(pr: &PullRequest) -> Vec<ThreadAnalysis> {
    pr.threads
        .iter()
        .map(|_| ThreadAnalysis {
            ask: None,
            new_entry_keys: HashSet::new(),
        })
        .collect()
}

fn count_threads(pr: &PullRequest, analyses: &[ThreadAnalysis]) -> ThreadCounts {
    let mut counts = ThreadCounts::default();
    for (thread, analysis) in pr.threads.iter().zip(analyses) {
        if analysis.ask.is_some() {
            counts.needs_you += 1;
        } else if thread.is_resolved {
            counts.resolved += 1;
        } else {
            counts.open += 1;
        }
    }
    counts
}

pub(crate) fn build(
    context: &Context<'_>,
    pr: &PullRequest,
    circumstances: &Circumstances<'_>,
    analysis: &Analysis,
) -> Row {
    let lists = people::lists(
        pr,
        circumstances.found,
        analysis.is_authored,
        analysis.is_asked,
        analysis.is_assigned,
        analysis.taking_part,
    );
    let reviewers = people::reviewers(pr, &analysis.opinions, context.viewer);
    let comments = comment_count(pr);

    Row {
        key: PullRequestKey {
            account_id: context.account_id,
            id: pr.id.clone(),
        },
        owner: pr.owner.clone(),
        repo: pr.repo.clone(),
        number: pr.number,
        url: pr.url.clone(),
        title: pr.title.clone(),
        author: pr.author.clone(),
        is_yours: analysis.is_yours,
        section: analysis.section,
        asks: analysis.asks.clone(),
        is_new: analysis.is_new,
        waiting: analysis.waiting.clone(),
        state: pr.state,
        status: analysis.status,
        status_since: analysis.status_since,
        lists,
        reviewers,
        threads: analysis.thread_counts,
        checks: check_counts(pr),
        has_conflicts: pr.mergeable == Mergeable::Conflicting,
        auto_merge: pr.auto_merge,
        queue: pr.queue.clone(),
        stack: pr.stack,
        labels: pr.labels.clone(),
        assignees: pr.assignees.clone(),
        base_branch: pr.base_branch.clone(),
        head_branch: pr.head_branch.clone(),
        additions: pr.additions,
        deletions: pr.deletions,
        changed_files: pr.changed_files,
        comments,
        opened_at: pr.opened_at,
        updated_at: pr.updated_at,
        closed_at: pr.closed_at,
        archived_at: circumstances.archived_at,
        is_duplicate: false,
    }
}

fn comment_count(pr: &PullRequest) -> i64 {
    let thread_comments: usize = pr.threads.iter().map(|thread| thread.comments.len()).sum();
    let summaries = pr
        .reviews
        .iter()
        .filter(|review| people::is_submitted(review) && !review.excerpt.is_empty())
        .count();
    (thread_comments + pr.comments.len() + summaries) as i64
}

fn check_counts(pr: &PullRequest) -> CheckCounts {
    CheckCounts {
        state: pr.checks.state,
        total: pr.checks.total,
        passed: pr.checks.passed,
        failed: pr.checks.failed,
        running: pr.checks.running,
    }
}

fn ask_group(kind: AskKind) -> u8 {
    match kind {
        AskKind::ReviewAgain | AskKind::ReviewRequested | AskKind::UnsubmittedReview => 1,
        AskKind::ChangesRequested
        | AskKind::ChecksFailed
        | AskKind::Conflicts
        | AskKind::Blocked
        | AskKind::Behind => 2,
        AskKind::Mention | AskKind::Reply | AskKind::Thread | AskKind::Comment => 3,
        AskKind::TeamReview | AskKind::Ready | AskKind::FollowUp => 4,
    }
}

fn ask_kind_rank(kind: AskKind) -> u8 {
    match kind {
        AskKind::ReviewAgain => 0,
        AskKind::ReviewRequested => 1,
        AskKind::UnsubmittedReview => 2,
        AskKind::ChangesRequested => 0,
        AskKind::ChecksFailed => 1,
        AskKind::Conflicts => 2,
        AskKind::Blocked => 3,
        AskKind::Behind => 4,
        AskKind::TeamReview => 0,
        AskKind::Ready => 1,
        AskKind::FollowUp => 2,
        AskKind::Mention | AskKind::Reply | AskKind::Thread | AskKind::Comment => 0,
    }
}

pub(crate) fn sort_asks(asks: &mut [Ask]) {
    asks.sort_by(|a, b| {
        let group_a = ask_group(a.kind);
        let group_b = ask_group(b.kind);
        group_a
            .cmp(&group_b)
            .then_with(|| {
                if group_a == 3 {
                    Ordering::Equal
                } else {
                    ask_kind_rank(a.kind).cmp(&ask_kind_rank(b.kind))
                }
            })
            .then_with(|| {
                if group_a == 3 {
                    let mention_a = a.kind == AskKind::Mention;
                    let mention_b = b.kind == AskKind::Mention;
                    mention_b.cmp(&mention_a)
                } else {
                    Ordering::Equal
                }
            })
            .then_with(|| b.is_new.cmp(&a.is_new))
            .then_with(|| b.at.cmp(&a.at))
            .then_with(|| a.key.cmp(&b.key))
    });
}
