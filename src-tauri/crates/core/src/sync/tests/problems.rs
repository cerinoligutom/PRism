use std::sync::Arc;

use crate::model::{Account, Budget, Settings, SyncPhase, SyncProblem, SyncStatus};
use crate::sync::Sync;
use crate::testing::pull_request;

use super::tasks::{account_status, add_fake, build_sync, discovery_for, fakes_map, fetched};
use super::{Call, Event, Fake, Fault, Harness, Step, wait_for};

fn single_account(fault: Option<Fault>) -> (Harness, Account, Arc<Fake>, Arc<Sync>) {
    let h = Harness::new();
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    if let Some(fault) = fault {
        *fake.fail_discover.lock().unwrap() = Some(fault);
    }
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    (h, ada, fake, sync)
}

#[tokio::test(start_paused = true)]
async fn the_first_automatic_failure_stays_quiet_and_the_next_round_recovers() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Server(502)));
    sync.accounts_changed().await.unwrap();

    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting
                    && status.problem.is_none()
                    && status.next_sync_at.is_some()
            })
    })
    .await;
    let first = account_status(&sync.statuses(), ada.id);
    assert_eq!(first.phase, SyncPhase::Waiting);
    assert_eq!(first.problem, None);
    assert_eq!(first.next_sync_at, Some(h.now() + 5));
    assert_eq!(first.last_synced_at, None);

    *fake.fail_discover.lock().unwrap() = None;
    h.advance(5).await;
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        })
    })
    .await;
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 2);

    let snapshots: Vec<Vec<SyncStatus>> = h
        .outlet
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::SyncChanged(statuses) => Some(statuses),
            _ => None,
        })
        .collect();
    assert!(!snapshots.is_empty());
    assert!(
        snapshots
            .iter()
            .flatten()
            .all(|status| status.problem.is_none()),
        "a problem was shown: {snapshots:?}"
    );
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn the_second_failure_in_a_row_is_shown_and_a_complete_round_clears_it() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Server(502)));
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting
                    && status.problem.is_none()
                    && status.next_sync_at.is_some()
            })
    })
    .await;

    h.advance(5).await;
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 2
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
            })
    })
    .await;
    let second = account_status(&sync.statuses(), ada.id);
    assert_eq!(second.problem, Some(SyncProblem::Outage));
    assert_eq!(second.next_sync_at, Some(h.now() + 10));

    *fake.fail_discover.lock().unwrap() = None;
    h.advance(10).await;
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting
                && status.problem.is_none()
                && status.last_synced_at.is_some()
        })
    })
    .await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn a_failure_after_sync_now_is_shown_at_once() {
    let (_h, ada, fake, sync) = single_account(None);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
            })
    })
    .await;

    *fake.fail_discover.lock().unwrap() = Some(Fault::Server(502));
    sync.sync_now();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 2
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
            })
    })
    .await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn sync_now_during_a_round_marks_its_failure_as_asked_for() {
    let (_h, ada, fake, sync) = single_account(Some(Fault::Server(502)));
    fake.hold(Step::Discover);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.calls()
            .iter()
            .any(|call| matches!(call, Call::Discover(_)))
    })
    .await;

    sync.sync_now();
    fake.release(Step::Discover);
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
        })
    })
    .await;
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn a_sync_account_rerun_counts_as_asked_for() {
    let (_h, ada, fake, sync) = single_account(None);
    fake.hold(Step::Discover);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.calls()
            .iter()
            .any(|call| matches!(call, Call::Discover(_)))
    })
    .await;

    *fake.fail_discover.lock().unwrap() = Some(Fault::Server(502));
    sync.sync_account(ada.id);
    fake.release(Step::Discover);
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 2
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
            })
    })
    .await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn manual_sync_shows_the_first_failure_at_once() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Server(502)));
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
        })
    })
    .await;
    assert_eq!(sync.statuses()[0].next_sync_at, None);
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn signed_out_keychain_and_rate_limited_are_shown_at_once() {
    let cases = [
        (Fault::Unauthorized, SyncProblem::SignedOut),
        (Fault::AuthKeychain, SyncProblem::Keychain),
        (Fault::RateLimited(Some(120)), SyncProblem::RateLimited),
    ];
    for (fault, expected) in cases {
        let (_h, ada, _fake, sync) = single_account(Some(fault));
        sync.accounts_changed().await.unwrap();
        wait_for(|| {
            sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.problem == Some(expected)
            })
        })
        .await;
        assert_eq!(sync.statuses()[0].problem, Some(expected));
        sync.stop(ada.id).await;
    }
}

#[tokio::test(start_paused = true)]
async fn two_different_transient_problems_in_a_row_count_as_two_failures() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Server(502)));
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting
                    && status.problem.is_none()
                    && status.next_sync_at.is_some()
            })
    })
    .await;

    *fake.fail_discover.lock().unwrap() = Some(Fault::AuthRenewal);
    h.advance(5).await;
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 2
            && sync.statuses().first().is_some_and(|status| {
                status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Offline)
            })
    })
    .await;
    assert_eq!(sync.statuses()[0].next_sync_at, Some(h.now() + 10));
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn settings_changed_with_sync_seconds_zero_does_not_start_after_a_failure() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Server(500)));
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
        })
    })
    .await;
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);

    h.advance(31).await;
    *fake.fail_discover.lock().unwrap() = None;
    sync.settings_changed();
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn an_early_round_keeps_the_previous_unreadable_and_budget() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 3600,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let mut discovery = discovery_for("ada", &[]);
    discovery.unreadable = vec!["acme/blocked".into()];
    fake.set_discovery(discovery);
    let budget = Budget {
        limit: 5000,
        remaining: 4000,
        resets_at: h.base + 1000,
    };
    *fake.budget.lock().unwrap() = Some(budget);
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        })
    })
    .await;
    let before = sync.statuses()[0].clone();
    assert_eq!(before.unreadable, vec!["acme/blocked"]);
    assert_eq!(before.budget, Some(budget));

    *fake.budget.lock().unwrap() = None;
    *fake.fail_discover.lock().unwrap() = Some(Fault::Server(500));
    sync.sync_now();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.problem == Some(SyncProblem::Outage)
        })
    })
    .await;
    let after = sync.statuses()[0].clone();
    assert_eq!(after.unreadable, vec!["acme/blocked"]);
    assert_eq!(after.budget, Some(budget));
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn a_panic_in_refresh_returns_the_unexpected_problem() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let pr = pull_request("PR_1", "you");
    h.save(ada.id, pr.clone());
    fake.put(fetched(pr));
    fake.panic_once(Step::Fetch);
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    let key = h.key(ada.id, "PR_1");
    h.advance(15).await;

    assert_eq!(
        sync.refresh(&key).await.unwrap_err(),
        SyncProblem::Unexpected
    );
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn a_panic_in_a_round_is_an_unexpected_problem_and_the_next_round_recovers() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 60,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let grace = h.account("grace");
    let fakes = fakes_map();
    let fake_ada = Fake::new("ada");
    let pr = pull_request("PR_1", "you");
    fake_ada.put(fetched(pr.clone()));
    fake_ada.set_discovery(discovery_for("ada", &[pr]));
    fake_ada.panic_once(Step::Fetch);
    add_fake(&fakes, "ada", Arc::clone(&fake_ada));
    let fake_grace = Fake::new("grace");
    add_fake(&fakes, "grace", Arc::clone(&fake_grace));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();

    wait_for(|| {
        let statuses = sync.statuses();
        account_status(&statuses, ada.id).phase == SyncPhase::Waiting
            && account_status(&statuses, ada.id).problem.is_none()
            && account_status(&statuses, ada.id).next_sync_at.is_some()
            && account_status(&statuses, grace.id).last_synced_at.is_some()
            && fake_ada.count(|call| matches!(call, Call::Fetch(_))) == 1
    })
    .await;
    let statuses = sync.statuses();
    let ada_status = account_status(&statuses, ada.id);
    assert_eq!(ada_status.problem, None);
    assert_eq!(ada_status.next_sync_at, Some(h.now() + 5));
    assert_eq!(ada_status.last_synced_at, None);
    let grace_status = account_status(&statuses, grace.id);
    assert_eq!(grace_status.phase, SyncPhase::Waiting);
    assert_eq!(grace_status.problem, None);
    assert!(grace_status.last_synced_at.is_some());

    fake_ada.panic_once(Step::Fetch);
    h.advance(5).await;
    wait_for(|| {
        let statuses = sync.statuses();
        account_status(&statuses, ada.id).phase == SyncPhase::Waiting
            && account_status(&statuses, ada.id).problem == Some(SyncProblem::Unexpected)
            && fake_ada.count(|call| matches!(call, Call::Fetch(_))) == 2
    })
    .await;
    let broken = account_status(&sync.statuses(), ada.id);
    assert_eq!(broken.problem, Some(SyncProblem::Unexpected));
    assert_eq!(broken.next_sync_at, Some(h.now() + 10));

    h.advance(10).await;
    wait_for(|| {
        let statuses = sync.statuses();
        let status = account_status(&statuses, ada.id);
        status.problem.is_none() && status.last_synced_at.is_some()
    })
    .await;
    assert_eq!(fake_ada.count(|call| matches!(call, Call::Fetch(_))), 3);
    assert_eq!(h.board.inbox().rows.len(), 1);
    sync.stop(ada.id).await;
    sync.stop(grace.id).await;
}
