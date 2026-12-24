use std::collections::HashSet;
use std::sync::MutexGuard;

use rusqlite::Connection;

use super::{Store, StoreError};
use crate::model::{
    Account, AccountId, Ask, AskKind, Bodies, CheckCounts, CheckState, Fetched, Found, Lists,
    PullRequest, PullRequestKey, Row, Section, State, Status, ThreadCounts, Timestamp,
};

mod accounts;
mod archive;
mod asks;
mod history;
mod import;
mod opening;
mod perf;
mod pull_requests;
mod settings_repositories;

const NOW: Timestamp = 1_000_000;

fn account(store: &Store, login: &str) -> Account {
    store
        .add_account(
            &super::NewAccount {
                login: login.into(),
                label: format!("{login} label"),
                avatar_url: None,
                scopes: vec!["repo".into()],
            },
            NOW,
        )
        .unwrap()
}

fn key(account_id: AccountId, id: &str) -> PullRequestKey {
    PullRequestKey {
        account_id,
        id: id.into(),
    }
}

fn pull_request(id: &str, number: i64) -> PullRequest {
    let mut pull_request = crate::testing::pull_request(id, "ada");
    pull_request.number = number;
    pull_request.url = format!("https://github.com/acme/web/pull/{number}");
    pull_request
}

fn fetched(pull_request: PullRequest) -> Fetched {
    Fetched {
        pull_request,
        bodies: Bodies {
            description: "<p>description</p>".into(),
            ..Bodies::default()
        },
    }
}

fn found(involved: bool, team_review: bool, tracked: bool) -> Found {
    Found {
        involved,
        team_review,
        tracked,
        missing_since: None,
    }
}

fn ask(key: &str, kind: AskKind) -> Ask {
    Ask {
        key: key.into(),
        kind,
        person: None,
        at: 10,
        is_new: true,
        thread: None,
        comment: None,
        path: None,
        line: None,
        excerpt: Some(format!("excerpt {key}")),
        count: 1,
        names: Vec::new(),
        url: format!("https://github.com/acme/web/pull/1#{key}"),
    }
}

fn row(key: PullRequestKey, asks: Vec<Ask>) -> Row {
    Row {
        key,
        owner: "acme".into(),
        repo: "web".into(),
        number: 1,
        url: "https://github.com/acme/web/pull/1".into(),
        title: "Add a thing".into(),
        author: None,
        is_yours: false,
        section: Some(Section::NeedsReview),
        asks,
        is_new: false,
        waiting: Vec::new(),
        state: State::Open,
        status: Status::InReview,
        status_since: 0,
        lists: Lists::default(),
        reviewers: Vec::new(),
        threads: ThreadCounts::default(),
        checks: CheckCounts {
            state: CheckState::None,
            total: 0,
            passed: 0,
            failed: 0,
            running: 0,
        },
        has_conflicts: false,
        auto_merge: false,
        queue: None,
        stack: None,
        labels: Vec::new(),
        assignees: Vec::new(),
        base_branch: "main".into(),
        head_branch: "add-a-thing".into(),
        additions: 0,
        deletions: 0,
        changed_files: 0,
        comments: 0,
        opened_at: 0,
        updated_at: 0,
        closed_at: None,
        archived_at: None,
        is_duplicate: false,
    }
}

fn raw(store: &Store) -> MutexGuard<'_, Connection> {
    store.lock()
}

fn total_changes(store: &Store) -> u64 {
    raw(store).total_changes()
}

fn as_seen(accounts: &[AccountId]) -> HashSet<AccountId> {
    accounts.iter().copied().collect()
}
