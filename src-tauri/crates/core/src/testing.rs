//! Ready-made facts for tests. Each one is a plain value, so a test changes only
//! what it is about.

use crate::model::{
    CheckOutcome, CheckRun, CheckState, Checks, Comment, Description, DraftChange, Event,
    EventKind, MergeState, Mergeable, Observed, PastPullRequest, PastReview, Person, PullRequest,
    Review, ReviewRequest, ReviewState, Reviewer, ReviewerKind, State, Thread, Timestamp, Viewer,
};

/// Who the tests look through the eyes of.
pub const YOU: &str = "you";

pub fn viewer() -> Viewer {
    Viewer {
        login: YOU.into(),
        teams: vec!["acme/platform".into()],
    }
}

pub fn person(login: &str) -> Person {
    Person {
        login: login.into(),
        avatar_url: None,
        is_bot: false,
    }
}

pub fn bot(login: &str) -> Person {
    Person {
        is_bot: true,
        ..person(login)
    }
}

pub fn reviewer(login: &str) -> Reviewer {
    Reviewer {
        kind: ReviewerKind::Person,
        name: login.into(),
        avatar_url: None,
    }
}

pub fn team(slug: &str) -> Reviewer {
    Reviewer {
        kind: ReviewerKind::Team,
        ..reviewer(slug)
    }
}

pub fn asked(reviewer: Reviewer) -> ReviewRequest {
    ReviewRequest {
        reviewer,
        as_code_owner: false,
    }
}

/// Written by `author`, open since 1000, reviewed by nobody and with nothing in
/// its way except that a review is required.
pub fn pull_request(id: &str, author: &str) -> PullRequest {
    PullRequest {
        id: id.into(),
        owner: "acme".into(),
        repo: "web".into(),
        number: 1,
        url: "https://github.com/acme/web/pull/1".into(),
        title: "Add a thing".into(),
        author: Some(person(author)),
        state: State::Open,
        is_draft: false,
        base_branch: "main".into(),
        head_branch: "add-a-thing".into(),
        head_sha: "sha-1".into(),
        opened_at: 1000,
        updated_at: 1000,
        closed_at: None,
        additions: 10,
        deletions: 2,
        changed_files: 1,
        labels: Vec::new(),
        assignees: Vec::new(),
        viewer_can_merge: true,
        review_decision: Some(crate::model::ReviewDecision::ReviewRequired),
        mergeable: Mergeable::Yes,
        merge_state: MergeState::Blocked,
        auto_merge: false,
        queue: None,
        stack: None,
        checks: no_checks(),
        review_requests: Vec::new(),
        reviews: Vec::new(),
        threads: Vec::new(),
        comments: Vec::new(),
        description: Description::default(),
        events: Vec::new(),
        observed: Observed::default(),
    }
}

pub fn no_checks() -> Checks {
    Checks {
        state: CheckState::None,
        total: 0,
        passed: 0,
        failed: 0,
        running: 0,
        runs: Vec::new(),
    }
}

/// The state and the counts follow from the outcomes.
pub fn checks(runs: &[(&str, CheckOutcome)]) -> Checks {
    use CheckOutcome::{Neutral, Passed, Queued, Running, Skipped};
    let count = |wanted: &[CheckOutcome]| {
        runs.iter()
            .filter(|(_, outcome)| wanted.contains(outcome))
            .count() as i64
    };
    let total = runs.len() as i64;
    let passed = count(&[Passed, Neutral, Skipped]);
    let running = count(&[Running, Queued]);
    let failed = total - passed - running;
    Checks {
        state: if total == 0 {
            CheckState::None
        } else if failed > 0 {
            CheckState::Failed
        } else if running > 0 {
            CheckState::Running
        } else {
            CheckState::Passed
        },
        total,
        passed,
        failed,
        running,
        runs: runs
            .iter()
            .map(|(name, outcome)| CheckRun {
                name: (*name).into(),
                workflow: None,
                outcome: *outcome,
                started_at: Some(1000),
                finished_at: Some(1100),
                url: None,
            })
            .collect(),
    }
}

pub fn comment(id: &str, author: &str, at: Timestamp) -> Comment {
    Comment {
        id: id.into(),
        url: format!("https://github.com/acme/web/pull/1#{id}"),
        author: Some(person(author)),
        at,
        excerpt: format!("{id} by {author}"),
        mentions_you: false,
        you_reacted: false,
    }
}

pub fn thread(id: &str, comments: Vec<Comment>) -> Thread {
    Thread {
        id: id.into(),
        path: "src/lib.rs".into(),
        line: Some(12),
        is_resolved: false,
        is_outdated: false,
        resolved_by: None,
        comments,
    }
}

/// A review without a summary.
pub fn review(id: &str, author: &str, state: ReviewState, at: Timestamp) -> Review {
    Review {
        id: id.into(),
        url: format!("https://github.com/acme/web/pull/1#{id}"),
        author: Some(person(author)),
        state,
        at,
        excerpt: String::new(),
        mentions_you: false,
        you_reacted: false,
        commit: Some("sha-1".into()),
    }
}

pub fn event(kind: EventKind, actor: &str, at: Timestamp) -> Event {
    Event {
        kind,
        at,
        actor: Some(person(actor)),
        reviewer: None,
        text: None,
    }
}

/// `actor` asked `reviewer` for a review.
pub fn review_requested(actor: &str, reviewer: Reviewer, at: Timestamp) -> Event {
    Event {
        reviewer: Some(reviewer),
        ..event(EventKind::ReviewRequested, actor, at)
    }
}

/// A past pull request, open since 1000, with nothing in its lists of changes,
/// requests or reviews.
pub fn past_pull_request(id: &str, author: &str, is_yours: bool) -> PastPullRequest {
    PastPullRequest {
        id: id.into(),
        owner: "acme".into(),
        repo: "web".into(),
        number: 1,
        url: "https://github.com/acme/web/pull/1".into(),
        title: "Add a thing".into(),
        author: Some(person(author)),
        is_yours,
        state: State::Open,
        is_draft: false,
        opened_at: 1000,
        updated_at: 1000,
        closed_at: None,
        additions: 10,
        deletions: 2,
        draft_changes: Vec::new(),
        asked_at: Vec::new(),
        reviews: Vec::new(),
    }
}

/// Somebody else's review on your pull request.
pub fn past_review(author: &str, state: ReviewState, at: Timestamp) -> PastReview {
    PastReview {
        author: Some(person(author)),
        state,
        at,
        comments: 0,
    }
}

/// One of your reviews on somebody else's pull request.
pub fn past_your_review(state: ReviewState, at: Timestamp, comments: i64) -> PastReview {
    PastReview {
        author: None,
        state,
        at,
        comments,
    }
}

pub fn draft_change(at: Timestamp, is_draft: bool) -> DraftChange {
    DraftChange { at, is_draft }
}
