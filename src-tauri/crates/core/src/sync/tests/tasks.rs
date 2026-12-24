use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::model::{Budget, Fetched, Found, Settings, SyncPhase, SyncProblem, SyncStatus};
use crate::sync::Sync;

use super::{Call, Event, Fake, FakeMap, Fault, Harness, Step, bodies, viewer, wait_for};
use crate::testing::pull_request;

fn fakes_map() -> FakeMap {
    Arc::new(Mutex::new(HashMap::new()))
}

fn add_fake(map: &FakeMap, login: &str, fake: Arc<Fake>) {
    map.lock().unwrap().insert(login.into(), Ok(fake));
}

fn add_connect_fault(map: &FakeMap, login: &str, fault: Fault) {
    map.lock().unwrap().insert(login.into(), Err(fault));
}

fn build_sync(h: &Harness, fakes: FakeMap) -> Arc<Sync> {
    Sync::new(
        tokio::runtime::Handle::current(),
        Arc::clone(&h.store),
        Arc::clone(&h.board),
        h.outlet.clone(),
        Harness::connect(fakes),
        Arc::clone(&h.clock),
    )
}

fn discovery_for(login: &str, prs: &[crate::model::PullRequest]) -> crate::github::Discovery {
    crate::github::Discovery {
        viewer: viewer(login),
        pull_requests: prs
            .iter()
            .map(|pr| crate::github::Discovered {
                id: pr.id.clone(),
                owner: pr.owner.clone(),
                repo: pr.repo.clone(),
                number: pr.number,
                updated_at: pr.updated_at,
                found: Found {
                    involved: true,
                    ..Found::default()
                },
            })
            .collect(),
        is_complete: true,
        unreadable: Vec::new(),
    }
}

fn fetched(pr: crate::model::PullRequest) -> Fetched {
    Fetched {
        bodies: bodies(),
        pull_request: pr,
    }
}

fn account_status(statuses: &[SyncStatus], id: i64) -> SyncStatus {
    statuses
        .iter()
        .find(|status| status.account_id == id)
        .unwrap()
        .clone()
}

#[tokio::test(start_paused = true)]
async fn accounts_changed_starts_tasks_and_one_signed_out_account_does_not_stop_the_other() {
    let h = Harness::new();
    let ada = h.account("ada");
    let grace = h.account("grace");
    let fakes = fakes_map();
    let fake_ada = Fake::new("ada");
    let pr = pull_request("PR_1", "you");
    fake_ada.put(fetched(pr.clone()));
    fake_ada.set_discovery(discovery_for("ada", &[pr]));
    add_fake(&fakes, "ada", fake_ada);
    add_connect_fault(&fakes, "grace", Fault::AuthMissing);
    let sync = build_sync(&h, fakes);

    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        let statuses = sync.statuses();
        statuses.len() == 2
            && account_status(&statuses, ada.id).last_synced_at.is_some()
            && account_status(&statuses, grace.id).problem == Some(SyncProblem::SignedOut)
    })
    .await;

    let statuses = sync.statuses();
    assert!(
        statuses
            .windows(2)
            .all(|pair| pair[0].account_id < pair[1].account_id)
    );
    let ada_status = account_status(&statuses, ada.id);
    assert_eq!(ada_status.problem, None);
    assert_eq!(ada_status.phase, SyncPhase::Waiting);
    let grace_status = account_status(&statuses, grace.id);
    assert_eq!(grace_status.problem, Some(SyncProblem::SignedOut));
    assert_eq!(grace_status.last_synced_at, None);
    assert!(grace_status.next_sync_at.is_some());
    let last_snapshot = h
        .outlet
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::SyncChanged(statuses) => Some(statuses),
            _ => None,
        })
        .next_back()
        .unwrap();
    assert_eq!(last_snapshot, statuses);
    assert_eq!(h.board.inbox().rows.len(), 1);
    sync.stop(ada.id).await;
    sync.stop(grace.id).await;
}

#[tokio::test(start_paused = true)]
async fn stop_returns_while_github_never_answers() {
    let h = Harness::new();
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    fake.hold(Step::Discover);
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.calls()
            .iter()
            .any(|call| matches!(call, Call::Discover(_)))
    })
    .await;
    assert_eq!(sync.statuses().len(), 1);
    assert_eq!(sync.statuses()[0].phase, SyncPhase::Syncing);
    assert_eq!(sync.statuses()[0].next_sync_at, None);

    sync.stop(ada.id).await;

    assert!(sync.statuses().is_empty());
}

#[tokio::test(start_paused = true)]
async fn sync_account_during_a_round_starts_another_round_right_after() {
    let h = Harness::new();
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let pr = pull_request("PR_1", "you");
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_for("ada", &[pr]));
    fake.hold(Step::Discover);
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.calls()
            .iter()
            .any(|call| matches!(call, Call::Discover(_)))
    })
    .await;

    sync.sync_account(ada.id);
    fake.release(Step::Discover);
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) >= 2).await;
    wait_for(|| {
        sync.statuses()
            .first()
            .and_then(|status| status.last_synced_at)
            .is_some()
    })
    .await;
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 2);
    assert_eq!(h.board.inbox().rows.len(), 1);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn sync_seconds_zero_only_syncs_when_asked_and_focus_does_nothing() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) >= 1
            && sync
                .statuses()
                .first()
                .is_some_and(|status| status.last_synced_at.is_some())
    })
    .await;
    assert_eq!(sync.statuses()[0].next_sync_at, None);

    h.advance(10_000).await;
    sync.window_focused();
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);

    sync.sync_now();
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) >= 2).await;
    wait_for(|| {
        sync.statuses()
            .first()
            .is_some_and(|status| status.phase == SyncPhase::Waiting)
    })
    .await;
    assert_eq!(sync.statuses()[0].next_sync_at, None);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn sync_now_ends_a_pause_but_not_during_a_round_or_a_pause_github_asked_for() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 3600,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync
                .statuses()
                .first()
                .is_some_and(|status| status.last_synced_at.is_some())
    })
    .await;
    sync.sync_now();
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) == 2).await;
    wait_for(|| {
        sync.statuses()
            .first()
            .is_some_and(|status| status.phase == SyncPhase::Waiting)
    })
    .await;

    fake.hold(Step::Discover);
    sync.sync_now();
    wait_for(|| {
        fake.calls()
            .iter()
            .filter(|call| matches!(call, Call::Discover(_)))
            .count()
            == 3
    })
    .await;
    sync.sync_now();
    fake.release(Step::Discover);
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        })
    })
    .await;
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 3);

    *fake.fail_discover.lock().unwrap() = Some(Fault::RateLimited(Some(120)));
    sync.sync_now();
    wait_for(|| {
        sync.statuses()
            .first()
            .is_some_and(|status| status.problem == Some(SyncProblem::RateLimited))
    })
    .await;
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 4);
    sync.sync_now();
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 4);

    h.advance(120).await;
    *fake.fail_discover.lock().unwrap() = None;
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) >= 5).await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn focus_ends_a_pause_only_after_thirty_seconds() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 3600,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync
                .statuses()
                .first()
                .is_some_and(|status| status.last_synced_at.is_some())
    })
    .await;

    h.advance(30).await;
    sync.window_focused();
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);

    h.advance(1).await;
    sync.window_focused();
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) == 2).await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn accounts_added_and_removed_while_a_round_runs() {
    let h = Harness::new();
    let ada = h.account("ada");
    let grace = h.account("grace");
    let fakes = fakes_map();
    let fake_ada = Fake::new("ada");
    fake_ada.hold(Step::Discover);
    add_fake(&fakes, "ada", Arc::clone(&fake_ada));
    let fake_grace = Fake::new("grace");
    let pr = pull_request("PR_1", "you");
    fake_grace.put(fetched(pr.clone()));
    fake_grace.set_discovery(discovery_for("grace", &[pr]));
    add_fake(&fakes, "grace", Arc::clone(&fake_grace));
    h.store.finish_sync(ada.id, h.base).unwrap();
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake_ada
            .calls()
            .iter()
            .any(|call| matches!(call, Call::Discover(_)))
    })
    .await;

    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        let statuses = sync.statuses();
        statuses.len() == 2 && account_status(&statuses, grace.id).last_synced_at.is_some()
    })
    .await;
    let statuses = sync.statuses();
    assert_eq!(account_status(&statuses, ada.id).phase, SyncPhase::Syncing);
    assert!(account_status(&statuses, grace.id).last_synced_at.is_some());

    h.store.remove_account(ada.id).unwrap();
    sync.accounts_changed().await.unwrap();
    let statuses = sync.statuses();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].account_id, grace.id);
    sync.stop(grace.id).await;
}

#[tokio::test(start_paused = true)]
async fn settings_changed_only_starts_a_round_if_the_new_pause_is_over() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 3600,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == 1
            && sync
                .statuses()
                .first()
                .is_some_and(|status| status.last_synced_at.is_some())
    })
    .await;
    let first_next = sync.statuses()[0].next_sync_at;
    assert!(first_next.is_some());

    h.advance(100).await;
    sync.settings_changed();
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    assert_eq!(sync.statuses()[0].next_sync_at, first_next);

    h.settings(Settings {
        sync_seconds: 30,
        ..Settings::default()
    });
    sync.settings_changed();
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) == 2).await;
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        })
    })
    .await;
    let second_next = sync.statuses()[0].next_sync_at.unwrap();
    h.settings(Settings {
        sync_seconds: 600,
        ..Settings::default()
    });
    sync.settings_changed();
    wait_for(|| {
        sync.statuses()[0]
            .next_sync_at
            .is_some_and(|next| next > second_next)
    })
    .await;
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 2);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn refresh_skips_within_15_seconds_and_only_publishes_on_change() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let mut pr = pull_request("PR_1", "you");
    pr.number = 1;
    crate::derive::carry_over(None, &mut pr, h.base);
    h.save(ada.id, pr.clone());
    fake.put(fetched(pr.clone()));
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    let key = h.key(ada.id, "PR_1");

    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
    h.advance(14).await;
    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
    h.advance(1).await;
    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 1);
    assert_eq!(h.outlet.inbox_changes(), 0);
    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 1);

    h.advance(15).await;
    let mut changed = pr.clone();
    changed.title = "Updated".into();
    changed.updated_at += 5;
    fake.put(fetched(changed.clone()));
    h.outlet.take();
    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 2);
    assert_eq!(h.outlet.inbox_changes(), 1);
    let (stored, _) = h.store.pull_request(&key).unwrap().unwrap();
    assert_eq!(stored.pull_request.title, "Updated");
    assert_eq!(stored.pull_request.updated_at, changed.updated_at);

    h.advance(15).await;
    h.outlet.take();
    sync.refresh(&key).await.unwrap();
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 3);
    assert_eq!(h.outlet.inbox_changes(), 0);
}

#[tokio::test(start_paused = true)]
async fn refresh_saves_changed_bodies_and_returns_problem_codes() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let pr = pull_request("PR_1", "you");
    h.save(ada.id, pr.clone());
    let mut with_new_body = fetched(pr.clone());
    with_new_body.bodies.description = "<p>new body</p>".into();
    fake.put(with_new_body);
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    let key = h.key(ada.id, "PR_1");
    h.advance(15).await;
    sync.refresh(&key).await.unwrap();
    let (_, stored_bodies) = h.store.pull_request(&key).unwrap().unwrap();
    assert_eq!(stored_bodies.description, "<p>new body</p>");
    assert_eq!(h.outlet.inbox_changes(), 1);

    *fake.fail_fetch_all.lock().unwrap() = Some(Fault::RateLimited(Some(30)));
    h.advance(15).await;
    assert_eq!(
        sync.refresh(&key).await.unwrap_err(),
        SyncProblem::RateLimited
    );
    *fake.fail_fetch_all.lock().unwrap() = None;
    fake.omit_fetch.lock().unwrap().insert("PR_1".into());
    h.advance(15).await;
    assert_eq!(
        sync.refresh(&key).await.unwrap_err(),
        SyncProblem::Unexpected
    );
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
async fn refresh_reopens_an_archived_pull_request_and_runs_next_to_a_round() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let mut merged = pull_request("PR_1", "you");
    merged.number = 1;
    merged.state = crate::model::State::Merged;
    h.save(ada.id, merged.clone());
    h.store.archive(&[h.key(ada.id, "PR_1")], h.base).unwrap();
    let mut reopened = merged.clone();
    reopened.state = crate::model::State::Open;
    reopened.updated_at += 10;
    fake.put(fetched(reopened.clone()));
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    let key = h.key(ada.id, "PR_1");
    h.advance(15).await;
    sync.refresh(&key).await.unwrap();
    let known = h.store.known(ada.id).unwrap();
    assert!(!known[0].is_archived);
    assert_eq!(known[0].state, crate::model::State::Open);
    assert_eq!(h.board.inbox().rows.len(), 1);

    fake.hold(Step::Discover);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        fake.calls()
            .iter()
            .filter(|call| matches!(call, Call::Discover(_)))
            .count()
            >= 1
    })
    .await;
    let mut changed = reopened.clone();
    changed.title = "Refreshed next to a round".into();
    changed.updated_at += 10;
    fake.put(fetched(changed.clone()));
    let mut check = super::fake::check_from(&reopened);
    check.updated_at = changed.updated_at;
    fake.check_answers
        .lock()
        .unwrap()
        .insert("PR_1".into(), check);
    h.advance(15).await;
    sync.refresh(&key).await.unwrap();
    let (stored, _) = h.store.pull_request(&key).unwrap().unwrap();
    assert_eq!(stored.pull_request.title, "Refreshed next to a round");
    fake.release(Step::Discover);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn progress_is_shown_and_the_board_publishes_during_a_long_fetch() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 3600,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    let mut prs = Vec::new();
    for index in 0..12 {
        let mut pr = pull_request(&format!("PR_{index:02}"), "you");
        pr.number = index + 1;
        fake.put(fetched(pr.clone()));
        prs.push(pr);
    }
    fake.set_discovery(discovery_for("ada", &prs));
    *fake.fetch_delay.lock().unwrap() = Some(Duration::from_secs(2));
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    for _ in 0..500 {
        if sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        }) {
            break;
        }
        h.advance(1).await;
        tokio::task::yield_now().await;
    }
    assert!(
        sync.statuses()
            .first()
            .is_some_and(|status| status.last_synced_at.is_some())
    );
    let snapshots: Vec<SyncStatus> = h
        .outlet
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::SyncChanged(statuses) => statuses.into_iter().next(),
            _ => None,
        })
        .collect();
    assert!(snapshots.iter().any(|status| status.progress.is_some()));
    assert_eq!(h.board.inbox().rows.len(), 12);
    assert!(h.outlet.inbox_changes() >= 2);
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn settings_changed_with_sync_seconds_zero_does_not_start_after_a_failure() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    *fake.fail_discover.lock().unwrap() = Some(Fault::Server(500));
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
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
async fn a_clock_jump_forward_ends_a_pause_within_thirty_seconds() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 60,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting
                && status.last_synced_at.is_some()
                && status.next_sync_at.is_some()
        })
    })
    .await;
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    h.advance(1).await;
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    h.jump_clock(3600);
    h.advance(30).await;
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) >= 2).await;
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn a_clock_jump_back_a_day_ends_a_pause_within_thirty_seconds() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 60,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting
                && status.last_synced_at.is_some()
                && status.next_sync_at.is_some()
        })
    })
    .await;
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    h.advance(1).await;
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    h.jump_clock(-86_400);
    h.advance(30).await;
    wait_for(|| fake.count(|call| matches!(call, Call::Discover(_))) >= 2).await;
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
        statuses.len() == 2
            && account_status(&statuses, ada.id).problem == Some(SyncProblem::Unexpected)
            && account_status(&statuses, grace.id).last_synced_at.is_some()
    })
    .await;

    let statuses = sync.statuses();
    let ada_status = account_status(&statuses, ada.id);
    assert_eq!(ada_status.phase, SyncPhase::Waiting);
    assert_eq!(ada_status.problem, Some(SyncProblem::Unexpected));
    assert!(ada_status.next_sync_at.is_some_and(|next| next > h.now()));
    assert_eq!(ada_status.last_synced_at, None);
    let grace_status = account_status(&statuses, grace.id);
    assert_eq!(grace_status.phase, SyncPhase::Waiting);
    assert_eq!(grace_status.problem, None);
    assert!(grace_status.last_synced_at.is_some());
    assert_eq!(fake_ada.count(|call| matches!(call, Call::Fetch(_))), 1);

    h.advance(3600).await;
    wait_for(|| {
        let statuses = sync.statuses();
        let status = account_status(&statuses, ada.id);
        status.problem.is_none() && status.last_synced_at.is_some()
    })
    .await;
    assert_eq!(fake_ada.count(|call| matches!(call, Call::Fetch(_))), 2);
    assert_eq!(h.board.inbox().rows.len(), 1);
    sync.stop(ada.id).await;
    sync.stop(grace.id).await;
}
