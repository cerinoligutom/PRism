//! Made-up pull requests and accounts for the tests of the icon and its menu.

use prism_core::model::{
    AskKind, OpenPullRequest, PullRequestKey, SyncPhase, SyncProblem, SyncStatus, Timestamp,
    TrayMenu,
};
use prism_core::outlet::{Shortlist, ShortlistItem};

pub const NOW: Timestamp = 1_800_000_000;

/// `ada` replied in `acme/web #<number>` an hour ago.
pub fn pull_request(number: i64, is_new: bool) -> ShortlistItem {
    ShortlistItem {
        title: format!("Pull request {number}"),
        reason: "ada replied in auth.rs:42".to_string(),
        owner: "acme".to_string(),
        repo: "web".to_string(),
        number,
        person: Some("ada".to_string()),
        at: NOW - 3600,
        is_new,
        kind: AskKind::Reply,
        opens: opens(number),
    }
}

pub fn opens(number: i64) -> OpenPullRequest {
    OpenPullRequest {
        pull_request: PullRequestKey {
            account_id: 1,
            id: format!("PR_{number}"),
        },
        ask: Some("ask-1".to_string()),
    }
}

/// The new ones are numbered from 1, and the waiting ones from 101.
pub fn shortlist(new: i64, waiting: i64) -> Shortlist {
    Shortlist {
        look: TrayMenu::default(),
        new: (1..=new).map(|number| pull_request(number, true)).collect(),
        waiting: (101..=100 + waiting)
            .map(|number| pull_request(number, false))
            .collect(),
        sections: Vec::new(),
    }
}

pub fn status(problem: Option<SyncProblem>) -> SyncStatus {
    SyncStatus {
        account_id: 1,
        phase: SyncPhase::Waiting,
        last_synced_at: Some(NOW - 60),
        next_sync_at: Some(NOW + 60),
        progress: None,
        problem,
        unreadable: Vec::new(),
        budget: None,
    }
}
