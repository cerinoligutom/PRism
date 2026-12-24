use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;

use crate::model::{AccountId, Found, SyncProblem};
use crate::sync::round::{self, RoundContext};

use super::round::{discovery_of, fetched, found, fresh_checked, hit, make_pr, run};
use super::{Call, Fake, Fault, Harness, Step};

fn fatal_faults() -> Vec<Fault> {
    vec![
        Fault::Unauthorized,
        Fault::AuthMissing,
        Fault::AuthRenewal,
        Fault::AuthKeychain,
        Fault::RateLimited(Some(45)),
        Fault::Network,
    ]
}

#[tokio::test(start_paused = true)]
async fn fatal_errors_end_the_round_at_once_in_every_step() {
    for fault in fatal_faults() {
        let expected = super::fake::fault_problem(fault);

        let h = Harness::new();
        let ada = h.account("ada");
        let fake = Fake::new("ada");
        *fake.fail_teams.lock().unwrap() = Some(fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(!outcome.complete, "{fault:?}");
        assert_eq!(
            outcome.problem.as_ref().unwrap().problem,
            expected,
            "{fault:?}"
        );
        assert_eq!(
            fake.count(|call| matches!(call, Call::Discover(_))),
            0,
            "{fault:?}"
        );

        let h = Harness::new();
        let ada = h.synced_account("ada");
        let fake = Fake::new("ada");
        *fake.fail_discover.lock().unwrap() = Some(fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(!outcome.complete, "{fault:?}");
        assert_eq!(
            outcome.problem.as_ref().unwrap().problem,
            expected,
            "{fault:?}"
        );
        assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
        assert!(h.store.known(ada.id).unwrap().is_empty());

        let h = Harness::new();
        let ada = h.synced_account("ada");
        let fake = Fake::new("ada");
        let pr = make_pr("PR_1", 1, "you");
        h.save(ada.id, pr.clone());
        h.save_found(ada.id, "PR_1", found(true, false, false));
        fake.put(fetched(pr.clone()));
        fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
        *fake.fail_check.lock().unwrap() = Some(fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(!outcome.complete, "{fault:?} check");
        assert_eq!(
            outcome.problem.as_ref().unwrap().problem,
            expected,
            "{fault:?}"
        );
        assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);

        let h = Harness::new();
        let ada = h.synced_account("ada");
        let fake = Fake::new("ada");
        let pr = make_pr("PR_1", 1, "you");
        fake.put(fetched(pr.clone()));
        fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
        *fake.fail_fetch_all.lock().unwrap() = Some(fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(!outcome.complete, "{fault:?} fetch");
        assert_eq!(
            outcome.problem.as_ref().unwrap().problem,
            expected,
            "{fault:?}"
        );
        assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 1);

        let h = Harness::new();
        let ada = h.synced_account("ada");
        let fake = Fake::new("ada");
        for number in 1..=2 {
            let pr = make_pr(&format!("PR_{number}"), number, "you");
            fake.put(fetched(pr.clone()));
        }
        let mut discovery = discovery_of(Vec::new());
        for number in 1..=2 {
            let pr = make_pr(&format!("PR_{number}"), number, "you");
            discovery
                .pull_requests
                .push(hit(&pr, found(true, false, false)));
        }
        fake.set_discovery(discovery);
        *fake.fail_fetch_many.lock().unwrap() = Some(Fault::Server(500));
        fake.fail_fetch_ids
            .lock()
            .unwrap()
            .insert("PR_1".into(), fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(!outcome.complete, "{fault:?} lone");
        assert_eq!(
            outcome.problem.as_ref().unwrap().problem,
            expected,
            "{fault:?}"
        );
        assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 2);
    }
}

#[tokio::test(start_paused = true)]
async fn a_rate_limited_failure_keeps_the_retry_after() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    *fake.fail_discover.lock().unwrap() = Some(Fault::RateLimited(Some(45)));
    let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
    let problem = outcome.problem.unwrap();
    assert_eq!(problem.problem, SyncProblem::RateLimited);
    assert_eq!(
        problem.retry_after,
        Some(std::time::Duration::from_secs(45))
    );
}

#[tokio::test(start_paused = true)]
async fn discover_errors_end_the_round_and_the_next_round_matches_a_clean_run() {
    for fault in [
        Fault::Forbidden,
        Fault::NotFound,
        Fault::Graphql,
        Fault::Server(503),
    ] {
        let dirty = Harness::new();
        let ada = dirty.synced_account("ada");
        let fake = Fake::new("ada");
        let pr = make_pr("PR_1", 1, "you");
        fake.put(fetched(pr.clone()));
        fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
        *fake.fail_discover.lock().unwrap() = Some(fault);
        let checked = fresh_checked();
        let (failed, _) = run(&dirty, ada.id, &fake, &checked).await;
        assert!(!failed.complete);
        assert_eq!(
            failed.problem.as_ref().unwrap().problem,
            super::fake::fault_problem(fault)
        );
        assert!(dirty.board.inbox().rows.is_empty());
        *fake.fail_discover.lock().unwrap() = None;
        let (recovered, _) = run(&dirty, ada.id, &fake, &checked).await;
        assert!(recovered.complete);

        let clean = Harness::new();
        let clean_ada = clean.synced_account("ada");
        let clean_fake = Fake::new("ada");
        clean_fake.put(fetched(pr.clone()));
        clean_fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
        let (ok, _) = run(&clean, clean_ada.id, &clean_fake, &fresh_checked()).await;
        assert!(ok.complete);
        assert_eq!(
            state_of(&dirty, ada.id),
            state_of(&clean, clean_ada.id),
            "{fault:?}"
        );
    }
}

fn state_of(h: &Harness, account_id: AccountId) -> (Vec<crate::store::Known>, Vec<String>) {
    let known = h.store.known(account_id).unwrap();
    let mut titles = Vec::new();
    for item in &known {
        let (stored, _) = h
            .store
            .pull_request(&crate::model::PullRequestKey {
                account_id,
                id: item.id.clone(),
            })
            .unwrap()
            .unwrap();
        titles.push(format!(
            "{:?}:{:?}:{:?}:{:?}:{:?}",
            stored.pull_request.title,
            stored.pull_request.state,
            stored.pull_request.updated_at,
            stored.archived_at,
            stored.found
        ));
    }
    (known, titles)
}

#[tokio::test(start_paused = true)]
async fn check_batch_errors_are_skipped_until_the_next_round() {
    for fault in [
        Fault::Forbidden,
        Fault::NotFound,
        Fault::Graphql,
        Fault::Server(500),
    ] {
        let dirty = Harness::new();
        let ada = dirty.synced_account("ada");
        let fake = Fake::new("ada");
        let mut pr = make_pr("PR_1", 1, "you");
        dirty.save(ada.id, pr.clone());
        dirty.save_found(ada.id, "PR_1", found(true, false, false));
        let mut changed = pr.clone();
        let mut check = super::fake::check_from(&pr);
        check.is_draft = true;
        changed.is_draft = true;
        fake.put(fetched(changed.clone()));
        fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
        *fake.fail_check.lock().unwrap() = Some(fault);
        let checked = fresh_checked();
        let (skipped, _) = run(&dirty, ada.id, &fake, &checked).await;
        assert!(skipped.complete);
        assert_eq!(skipped.problem, None);
        let (stored, _) = dirty
            .store
            .pull_request(&dirty.key(ada.id, "PR_1"))
            .unwrap()
            .unwrap();
        assert!(!stored.pull_request.is_draft);
        *fake.fail_check.lock().unwrap() = None;
        let (recovered, _) = run(&dirty, ada.id, &fake, &checked).await;
        assert!(recovered.complete);
        let (stored, _) = dirty
            .store
            .pull_request(&dirty.key(ada.id, "PR_1"))
            .unwrap()
            .unwrap();
        assert!(stored.pull_request.is_draft);
        assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 2);
        pr.is_draft = true;
        assert_eq!(
            state_of(&dirty, ada.id),
            {
                let clean = Harness::new();
                let clean_ada = clean.synced_account("ada");
                let clean_fake = Fake::new("ada");
                clean.save(clean_ada.id, pr.clone());
                clean.save_found(clean_ada.id, "PR_1", found(true, false, false));
                clean_fake.put(fetched(pr.clone()));
                clean_fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
                let (ok, _) = run(&clean, clean_ada.id, &clean_fake, &fresh_checked()).await;
                assert!(ok.complete);
                state_of(&clean, clean_ada.id)
            },
            "{fault:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_failed_fetch_batch_is_tried_one_by_one_and_the_failed_ones_are_skipped() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let first = make_pr("PR_1", 1, "you");
    let second = make_pr("PR_2", 2, "you");
    fake.put(fetched(first.clone()));
    fake.put(fetched(second.clone()));
    fake.set_discovery(discovery_of(vec![
        hit(&first, found(true, false, false)),
        hit(&second, found(true, false, false)),
    ]));
    *fake.fail_fetch_many.lock().unwrap() = Some(Fault::Server(500));
    *fake.fail_fetch_all.lock().unwrap() = None;
    fake.fail_fetch_ids
        .lock()
        .unwrap()
        .insert("PR_1".into(), Fault::Forbidden);
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete);
    assert_eq!(outcome.unreadable, vec!["acme/web#1"]);
    let known: Vec<String> = h
        .store
        .known(ada.id)
        .unwrap()
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(known, vec!["PR_2"]);
    let fetch_calls: Vec<Vec<String>> = fake
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::Fetch(ids) => Some(ids),
            _ => None,
        })
        .collect();
    assert_eq!(fetch_calls.len(), 3);
    assert_eq!(fetch_calls[0], vec!["PR_1", "PR_2"]);
    assert_eq!(fetch_calls[1], vec!["PR_1"]);
    assert_eq!(fetch_calls[2], vec!["PR_2"]);

    fake.fail_fetch_ids.lock().unwrap().clear();
    *fake.fail_fetch_many.lock().unwrap() = None;
    let (next, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(next.complete);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_known_pull_request_that_fails_alone_keeps_its_copy_and_is_not_called_unreadable() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let pr = make_pr("PR_1", 1, "you");
    h.save(ada.id, pr.clone());
    h.save_found(ada.id, "PR_1", found(true, false, false));
    let mut changed = pr.clone();
    changed.updated_at += 10;
    changed.title = "Changed".into();
    fake.put(fetched(changed.clone()));
    fake.set_discovery(discovery_of(vec![hit(&changed, found(true, false, false))]));
    *fake.fail_fetch_all.lock().unwrap() = Some(Fault::Server(500));
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete);
    assert!(outcome.unreadable.is_empty());
    let (stored, _) = h
        .store
        .pull_request(&h.key(ada.id, "PR_1"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request.title, "Title 1");
}

#[tokio::test(start_paused = true)]
async fn three_failures_in_a_row_end_the_round_as_an_outage() {
    let h = Harness::new();
    let ada = h.account("ada");
    h.store.finish_sync(ada.id, h.base - 1000).unwrap();
    let fake = Fake::new("ada");
    let mut hits = Vec::new();
    for number in 1..=4 {
        let pr = make_pr(&format!("PR_{number}"), number, "you");
        fake.put(fetched(pr.clone()));
        hits.push(hit(&pr, found(true, false, false)));
    }
    fake.set_discovery(discovery_of(hits));
    *fake.fail_fetch_many.lock().unwrap() = Some(Fault::Server(500));
    for number in 1..=3 {
        fake.fail_fetch_ids
            .lock()
            .unwrap()
            .insert(format!("PR_{number}"), Fault::Forbidden);
    }
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(!outcome.complete);
    assert_eq!(outcome.problem.unwrap().problem, SyncProblem::Outage);
    assert_eq!(
        outcome.unreadable,
        vec!["acme/web#1", "acme/web#2", "acme/web#3"]
    );
    assert_eq!(
        h.store.sync_times(ada.id).unwrap().last_synced_at,
        Some(h.base - 1000)
    );
    assert_eq!(h.store.known(ada.id).unwrap().len(), 0);
    let fetch_calls: Vec<Vec<String>> = fake
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::Fetch(ids) => Some(ids),
            _ => None,
        })
        .collect();
    assert_eq!(fetch_calls.len(), 4);
    assert!(
        fetch_calls[1..]
            .iter()
            .all(|ids| !ids.contains(&"PR_4".to_string()))
    );
}

#[tokio::test(start_paused = true)]
async fn what_was_saved_before_a_round_ends_early_is_published() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut hits = Vec::new();
    for index in 0..12 {
        let pr = make_pr(&format!("PR_{index:02}"), index + 1, "you");
        fake.put(fetched(pr.clone()));
        hits.push(hit(&pr, found(true, false, false)));
    }
    fake.set_discovery(discovery_of(hits));
    fake.fail_fetch_ids
        .lock()
        .unwrap()
        .insert("PR_10".into(), Fault::Unauthorized);
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(!outcome.complete);
    assert_eq!(outcome.problem.unwrap().problem, SyncProblem::SignedOut);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 10);
    assert_eq!(h.board.inbox().rows.len(), 10);
    assert_eq!(h.outlet.inbox_changes(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_store_failure_ends_the_round() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let pr = make_pr("PR_1", 1, "you");
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let gate = fake.hold(Step::Fetch);
    let progress = Arc::new(Mutex::new(Vec::new()));
    let context = RoundContext {
        store: Arc::clone(&h.store),
        board: Arc::clone(&h.board),
        clock: Arc::clone(&h.clock),
        account_id: ada.id,
        github: fake.clone(),
        cancel: CancellationToken::new(),
        progress: Box::new({
            let progress = Arc::clone(&progress);
            move |value| progress.lock().unwrap().push(value)
        }),
        checked_at: fresh_checked(),
    };
    let task = tokio::spawn(round::run(context));
    super::wait_for(|| {
        fake.calls()
            .iter()
            .any(|call| matches!(call, Call::Fetch(_)))
    })
    .await;
    h.store.remove_account(ada.id).unwrap();
    gate.notify_one();
    let outcome = task.await.unwrap();
    assert!(!outcome.complete);
    assert_eq!(outcome.problem.unwrap().problem, SyncProblem::Unexpected);
}

#[tokio::test(start_paused = true)]
async fn teams_mean_none_when_forbidden_or_not_found_and_are_checked_once_an_hour() {
    for fault in [Fault::Forbidden, Fault::NotFound] {
        let h = Harness::new();
        let ada = h.synced_account("ada");
        let fake = Fake::new("ada");
        *fake.fail_teams.lock().unwrap() = Some(fault);
        let (outcome, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(outcome.complete);
        assert_eq!(
            h.store.viewer(ada.id).unwrap().unwrap().teams,
            Vec::<String>::new()
        );
        assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 1);
        h.outlet.take();
        let (again, _) = run(&h, ada.id, &fake, &fresh_checked()).await;
        assert!(again.complete);
        assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 1);
    }

    let h = Harness::new();
    let ada = h.synced_account("ada");
    h.store.save_teams(ada.id, &[], h.base).unwrap();
    let fake = Fake::new("ada");
    *fake.teams.lock().unwrap() = vec!["acme/platform".into()];
    let checked = fresh_checked();
    run(&h, ada.id, &fake, &checked).await;
    assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 0);
    h.advance(3600).await;
    *fake.fail_teams.lock().unwrap() = Some(Fault::Server(500));
    let (still_fresh, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(still_fresh.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 0);
    h.advance(1).await;
    let (failed, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(!failed.complete);
    assert_eq!(failed.problem.unwrap().problem, SyncProblem::Outage);
    assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 1);
    *fake.fail_teams.lock().unwrap() = None;
    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(outcome.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Teams)), 2);
    assert_eq!(
        h.store.viewer(ada.id).unwrap().unwrap().teams,
        vec!["acme/platform".to_string()]
    );
}

#[tokio::test(start_paused = true)]
async fn omitted_pull_requests_are_kept_and_named_until_fourteen_days_missing() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let pr = make_pr("PR_1", 1, "you");
    h.save(ada.id, pr.clone());
    h.save_found(
        ada.id,
        "PR_1",
        Found {
            missing_since: Some(h.base - 13 * 86_400),
            ..found(true, false, false)
        },
    );
    fake.put(fetched(pr.clone()));
    fake.omit_check.lock().unwrap().insert("PR_1".into());
    fake.set_discovery(discovery_of(Vec::new()));
    let checked = fresh_checked();

    let (kept, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(kept.complete);
    assert_eq!(kept.unreadable, vec!["acme/web#1"]);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 1);

    h.store
        .save_found(
            ada.id,
            &[(
                "PR_1".into(),
                Found {
                    missing_since: Some(h.base - 14 * 86_400),
                    ..found(true, false, false)
                },
            )],
        )
        .unwrap();
    let (forgotten, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(forgotten.complete);
    assert_eq!(forgotten.unreadable, vec!["acme/web#1"]);
    assert!(h.store.known(ada.id).unwrap().is_empty());
}
