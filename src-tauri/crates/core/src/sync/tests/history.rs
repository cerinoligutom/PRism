use std::sync::Arc;
use std::time::Duration;

use crate::github::Whose;
use crate::model::{
    Budget, HistoryStatus, PastPullRequest, Progress, Settings, SyncPhase, SyncProblem,
};
use crate::store::Reach;
use crate::sync::Sync;
use crate::testing::{past_pull_request, pull_request};

use super::tasks::{add_fake, build_sync, fakes_map};
use super::{Call, Event, Fake, Fault, Harness, Step, wait_for};

const DAY: i64 = 86_400;

fn setup(login: &str) -> (Harness, Arc<Fake>, Arc<Sync>) {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    h.account(login);
    let fakes = fakes_map();
    let fake = Fake::new(login);
    add_fake(&fakes, login, Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    (h, fake, sync)
}

async fn start(sync: &Sync) {
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting
                && status.problem.is_none()
                && status.last_synced_at.is_some()
        })
    })
    .await;
}

fn past_doc(id: &str, updated_at: i64, is_yours: bool) -> PastPullRequest {
    PastPullRequest {
        updated_at,
        ..past_pull_request(id, if is_yours { "ada" } else { "ben" }, is_yours)
    }
}

fn past_list_calls(fake: &Fake) -> Vec<(Whose, i64, Option<i64>)> {
    fake.calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::PastList { whose, from, until } => Some((whose, from, until)),
            _ => None,
        })
        .collect()
}

fn past_fetch_calls(fake: &Fake) -> Vec<(Whose, Vec<String>)> {
    fake.calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::PastFetch { whose, ids } => Some((whose, ids)),
            _ => None,
        })
        .collect()
}

fn history_events(h: &Harness) -> Vec<Vec<HistoryStatus>> {
    h.outlet
        .events()
        .into_iter()
        .filter_map(|event| match event {
            Event::HistoryChanged(statuses) => Some(statuses),
            _ => None,
        })
        .collect()
}

fn status_of(sync: &Sync, id: i64) -> HistoryStatus {
    sync.history_statuses()
        .into_iter()
        .find(|status| status.account_id == id)
        .unwrap()
}

fn stored_ids(h: &Harness) -> Vec<String> {
    let mut ids: Vec<String> = h
        .store
        .history(None, 0)
        .unwrap()
        .into_iter()
        .map(|item| item.id)
        .collect();
    ids.sort();
    ids
}

async fn wait_history_done(sync: &Sync) {
    wait_for(|| {
        sync.history_statuses()
            .iter()
            .all(|status| status.progress.is_none())
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn first_load_lists_and_fetches_newest_first() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 1_000;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 200, true));
    fake.put_past(Whose::Yours, past_doc("PR_3", h.base - 50, true));
    fake.put_past(Whose::Reviewed, past_doc("PR_4", h.base - 150, false));
    start(&sync).await;
    h.outlet.take();

    sync.load_history(since);
    wait_for(|| stored_ids(&h).len() == 4).await;
    wait_history_done(&sync).await;

    let lists = past_list_calls(&fake);
    assert_eq!(
        lists,
        vec![(Whose::Yours, since, None), (Whose::Reviewed, since, None)]
    );
    let fetches = past_fetch_calls(&fake);
    assert_eq!(fetches.len(), 2);
    assert_eq!(
        fetches[0],
        (
            Whose::Yours,
            vec!["PR_3".to_string(), "PR_1".to_string(), "PR_2".to_string()]
        )
    );
    assert_eq!(fetches[1], (Whose::Reviewed, vec!["PR_4".to_string()]));

    let account_id = h.store.accounts().unwrap()[0].id;
    let status = status_of(&sync, account_id);
    assert_eq!(status.known_since, Some(since));
    assert_eq!(status.refreshed_at, Some(h.base));
    assert_eq!(status.problem, None);
    assert_eq!(
        h.store.history_reach(account_id).unwrap(),
        Some(Reach {
            known_since: since,
            refreshed_at: h.base,
            left_out_since: None,
        })
    );

    let events = history_events(&h);
    assert_eq!(
        events.first().and_then(|statuses| statuses[0].progress),
        Some(Progress { done: 0, total: 0 })
    );
    assert!(
        events
            .iter()
            .any(|statuses| { statuses[0].progress == Some(Progress { done: 4, total: 4 }) })
    );
    assert_eq!(
        events.last().and_then(|statuses| statuses[0].progress),
        None
    );
    assert_eq!(events.last().and_then(|statuses| statuses[0].problem), None);
}

#[tokio::test(start_paused = true)]
async fn second_load_fetches_only_what_changed() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 1_000;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 200, true));
    start(&sync).await;
    sync.load_history(since);
    wait_for(|| stored_ids(&h).len() == 2).await;
    wait_history_done(&sync).await;

    h.advance(400).await;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base + 10, true));
    fake.put_past(Whose::Yours, past_doc("PR_3", h.base + 20, true));
    h.outlet.take();
    let before = h.now();
    sync.load_history(since);
    wait_for(|| {
        h.store
            .history(None, 0)
            .unwrap()
            .iter()
            .any(|item| item.id == "PR_3")
    })
    .await;
    wait_history_done(&sync).await;

    let lists = past_list_calls(&fake);
    assert_eq!(lists.len(), 4);
    assert_eq!(lists[2], (Whose::Yours, h.base - 7 * DAY, None));
    let fetches = past_fetch_calls(&fake);
    assert_eq!(
        fetches.last().unwrap(),
        &(Whose::Yours, vec!["PR_3".to_string(), "PR_1".to_string()])
    );
    let account_id = h.store.accounts().unwrap()[0].id;
    let status = status_of(&sync, account_id);
    assert_eq!(status.known_since, Some(since));
    assert_eq!(status.refreshed_at, Some(before));
    let versions = h.store.history_versions(account_id).unwrap();
    assert_eq!(versions["PR_1"], h.base + 10);
}

#[tokio::test(start_paused = true)]
async fn wider_since_fetches_only_the_older_part() {
    let (h, fake, sync) = setup("ada");
    let narrow = h.base - 1_000;
    let wide = h.base - 20_000;
    fake.put_past(Whose::Yours, past_doc("PR_new", h.base - 100, true));
    fake.put_past(Whose::Yours, past_doc("PR_old", h.base - 10_000, true));
    start(&sync).await;
    sync.load_history(narrow);
    wait_for(|| stored_ids(&h).len() == 1).await;
    wait_history_done(&sync).await;

    h.advance(400).await;
    h.outlet.take();
    sync.load_history(wide);
    wait_for(|| stored_ids(&h).len() == 2).await;
    wait_history_done(&sync).await;

    let lists = past_list_calls(&fake);
    assert_eq!(lists.len(), 6);
    assert_eq!(lists[2], (Whose::Yours, h.base - 7 * DAY, None));
    assert!(lists.contains(&(Whose::Yours, wide, Some(narrow))));
    assert!(lists.contains(&(Whose::Reviewed, wide, Some(narrow))));
    let fetches = past_fetch_calls(&fake);
    let last: Vec<String> = fetches.last().unwrap().1.clone();
    assert_eq!(last, vec!["PR_old".to_string()]);
    let account_id = h.store.accounts().unwrap()[0].id;
    let status = status_of(&sync, account_id);
    assert_eq!(status.known_since, Some(wide));
    assert_eq!(status.problem, None);
}

#[tokio::test(start_paused = true)]
async fn requests_while_a_load_runs_become_one_for_the_earliest() {
    let (h, fake, sync) = setup("ada");
    fake.put_past(Whose::Yours, past_doc("PR_old1", h.base - 2_500, true));
    fake.put_past(Whose::Yours, past_doc("PR_old2", h.base - 2_800, true));
    start(&sync).await;
    fake.hold_past_list();
    sync.load_history(h.base - 1_000);
    wait_for(|| past_list_calls(&fake).len() == 2).await;
    sync.load_history(h.base - 2_000);
    sync.load_history(h.base - 3_000);
    fake.release_past_list();
    wait_for(|| stored_ids(&h).len() == 2).await;
    wait_history_done(&sync).await;

    let lists = past_list_calls(&fake);
    assert_eq!(lists.len(), 6);
    assert!(lists.contains(&(Whose::Yours, h.base - 3_000, Some(h.base - 1_000))));
    assert!(lists.contains(&(Whose::Reviewed, h.base - 3_000, Some(h.base - 1_000))));
    assert!(
        !lists
            .iter()
            .any(|(_, from, until)| *from == h.base - 2_000 && until.is_some())
    );
}

#[tokio::test(start_paused = true)]
async fn fresh_requests_ask_for_nothing_and_send_nothing() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 1_000;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    start(&sync).await;
    sync.load_history(since);
    wait_for(|| stored_ids(&h).len() == 1).await;
    wait_history_done(&sync).await;
    let calls = fake.calls().len();
    h.outlet.take();

    sync.load_history(h.base - 500);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.calls().len(), calls);
    assert!(history_events(&h).is_empty());

    sync.load_history(h.base + 1_000);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.calls().len(), calls);
    assert!(history_events(&h).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_change_in_the_inbox_is_looked_for_before_the_five_minutes_are_over() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 1_000;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 500, true));
    start(&sync).await;
    sync.load_history(since);
    wait_for(|| stored_ids(&h).len() == 1).await;
    wait_history_done(&sync).await;

    h.advance(100).await;
    let account_id = h.store.accounts().unwrap()[0].id;
    let merged_at = h.base + 90;
    fake.put_past(Whose::Yours, past_doc("PR_2", merged_at, true));
    let mut merged = pull_request("PR_2", "ada");
    merged.updated_at = merged_at;
    h.save(account_id, merged);
    sync.load_history(since);

    wait_for(|| stored_ids(&h).len() == 2).await;
}

#[tokio::test(start_paused = true)]
async fn load_history_clamps_to_eight_hundred_days_and_ignores_the_future() {
    let (h, fake, sync) = setup("ada");
    start(&sync).await;
    sync.load_history(h.now() + 10);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(past_list_calls(&fake).is_empty());

    sync.load_history(-1_000_000_000);
    wait_for(|| !past_list_calls(&fake).is_empty()).await;
    wait_history_done(&sync).await;
    let expected = h.base - 800 * DAY;
    let lists = past_list_calls(&fake);
    assert_eq!(lists[0], (Whose::Yours, expected, None));
    assert_eq!(lists[1], (Whose::Reviewed, expected, None));
    let account_id = h.store.accounts().unwrap()[0].id;
    assert_eq!(status_of(&sync, account_id).known_since, Some(expected));
}

#[tokio::test(start_paused = true)]
async fn low_budget_stops_before_searching_and_waits_before_trying_again() {
    let (h, fake, sync) = setup("ada");
    let account_id = h.store.accounts().unwrap()[0].id;
    *fake.budget.lock().unwrap() = Some(Budget {
        limit: 5_000,
        remaining: 400,
        resets_at: h.base + 1_000,
    });
    start(&sync).await;
    h.outlet.take();
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::RateLimited)).await;
    wait_history_done(&sync).await;
    assert!(past_list_calls(&fake).is_empty());
    assert_eq!(status_of(&sync, account_id).progress, None);

    h.outlet.take();
    h.advance(100).await;
    sync.load_history(h.base - 1_000);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(past_list_calls(&fake).is_empty());
    assert!(history_events(&h).is_empty());
    assert_eq!(
        status_of(&sync, account_id).problem,
        Some(SyncProblem::RateLimited)
    );

    *fake.budget.lock().unwrap() = Some(Budget {
        limit: 5_000,
        remaining: 5_000,
        resets_at: h.base + 5_000,
    });
    h.advance(250).await;
    sync.load_history(h.base - 1_000);
    wait_for(|| !past_list_calls(&fake).is_empty()).await;
    wait_history_done(&sync).await;
    assert_eq!(status_of(&sync, account_id).problem, None);
}

#[tokio::test(start_paused = true)]
async fn rate_limited_waits_at_least_sixty_seconds_and_keeps_the_problem() {
    let (h, fake, sync) = setup("ada");
    let account_id = h.store.accounts().unwrap()[0].id;
    start(&sync).await;
    *fake.fail_past_list.lock().unwrap() = Some(Fault::RateLimited(Some(10)));
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::RateLimited)).await;
    wait_history_done(&sync).await;

    h.advance(59).await;
    sync.load_history(h.base - 1_000);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert_eq!(past_list_calls(&fake).len(), 2);
    assert_eq!(
        status_of(&sync, account_id).problem,
        Some(SyncProblem::RateLimited)
    );

    *fake.fail_past_list.lock().unwrap() = None;
    h.advance(2).await;
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).problem.is_none()).await;
    wait_history_done(&sync).await;
    assert_eq!(past_list_calls(&fake).len(), 4);
}

#[tokio::test(start_paused = true)]
async fn a_failing_batch_leaves_out_the_one_that_fails_alone() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 1_000;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 200, true));
    fake.put_past(Whose::Yours, past_doc("PR_3", h.base - 300, true));
    start(&sync).await;
    *fake.fail_past_fetch_many.lock().unwrap() = Some(Fault::Forbidden);
    fake.fail_past_fetch_ids
        .lock()
        .unwrap()
        .insert("PR_2".into(), Fault::Forbidden);
    h.outlet.take();
    sync.load_history(since);
    wait_for(|| stored_ids(&h).len() == 2).await;
    wait_history_done(&sync).await;

    assert_eq!(stored_ids(&h), vec!["PR_1", "PR_3"]);
    let fetches = past_fetch_calls(&fake);
    assert_eq!(fetches.len(), 4);
    assert_eq!(
        fetches[0].1,
        vec!["PR_1".to_string(), "PR_2".to_string(), "PR_3".to_string()]
    );
    let account_id = h.store.accounts().unwrap()[0].id;
    let status = status_of(&sync, account_id);
    assert_eq!(status.problem, None);
    assert_eq!(status.known_since, Some(since));
    assert!(
        history_events(&h)
            .iter()
            .any(|events| { events[0].progress == Some(Progress { done: 3, total: 3 }) })
    );
}

#[tokio::test(start_paused = true)]
async fn three_lone_failures_in_a_row_stop_with_an_outage() {
    let (h, fake, sync) = setup("ada");
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 200, true));
    fake.put_past(Whose::Yours, past_doc("PR_3", h.base - 300, true));
    start(&sync).await;
    *fake.fail_past_fetch_many.lock().unwrap() = Some(Fault::Forbidden);
    for id in ["PR_1", "PR_2", "PR_3"] {
        fake.fail_past_fetch_ids
            .lock()
            .unwrap()
            .insert(id.into(), Fault::Forbidden);
    }
    sync.load_history(h.base - 1_000);
    let account_id = h.store.accounts().unwrap()[0].id;
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::Outage)).await;
    wait_history_done(&sync).await;

    assert!(stored_ids(&h).is_empty());
    assert_eq!(past_fetch_calls(&fake).len(), 4);
    assert_eq!(
        status_of(&sync, account_id).problem,
        Some(SyncProblem::Outage)
    );
}

#[tokio::test(start_paused = true)]
async fn what_failed_alone_before_the_load_stopped_is_loaded_next_time() {
    for last in [Fault::Forbidden, Fault::Unauthorized] {
        let (h, fake, sync) = setup("ada");
        fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
        fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 200, true));
        fake.put_past(Whose::Yours, past_doc("PR_3", h.base - 300, true));
        start(&sync).await;
        *fake.fail_past_fetch_many.lock().unwrap() = Some(Fault::Forbidden);
        fake.fail_past_fetch_ids.lock().unwrap().extend([
            ("PR_1".to_string(), Fault::Forbidden),
            ("PR_2".to_string(), Fault::Forbidden),
            ("PR_3".to_string(), last),
        ]);
        sync.load_history(h.base - 1_000);
        let account_id = h.store.accounts().unwrap()[0].id;
        wait_for(|| status_of(&sync, account_id).problem.is_some()).await;

        *fake.fail_past_fetch_many.lock().unwrap() = None;
        fake.fail_past_fetch_ids.lock().unwrap().clear();
        sync.load_history(h.base - 1_000);
        wait_for(|| status_of(&sync, account_id).problem.is_none()).await;
        wait_history_done(&sync).await;

        assert_eq!(stored_ids(&h), vec!["PR_1", "PR_2", "PR_3"], "{last:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_change_that_failed_alone_before_the_load_stopped_is_loaded_next_time() {
    let (h, fake, sync) = setup("ada");
    let (known, wider) = (h.base - DAY, h.base - 9 * DAY);
    start(&sync).await;
    let account_id = h.store.accounts().unwrap()[0].id;
    sync.load_history(known);
    wait_for(|| status_of(&sync, account_id).known_since == Some(known)).await;
    h.advance(20 * 86_400).await;
    for (id, updated_at) in [
        ("PR_1", h.base + DAY),
        ("PR_2", h.base - 8 * DAY),
        ("PR_3", h.base - 9 * DAY),
    ] {
        fake.put_past(Whose::Yours, past_doc(id, updated_at, true));
        let mut faults = fake.fail_past_fetch_ids.lock().unwrap();
        faults.insert(id.into(), Fault::Forbidden);
    }
    sync.load_history(wider);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::Outage)).await;

    fake.fail_past_fetch_ids.lock().unwrap().clear();
    sync.load_history(wider);
    wait_for(|| status_of(&sync, account_id).problem.is_none()).await;
    wait_history_done(&sync).await;

    assert_eq!(stored_ids(&h), vec!["PR_1", "PR_2", "PR_3"]);
}

#[tokio::test(start_paused = true)]
async fn what_was_left_out_is_asked_for_again_until_it_is_there() {
    let (h, fake, sync) = setup("ada");
    let since = h.base - 10 * DAY;
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 8 * DAY, true));
    fake.put_past(Whose::Yours, past_doc("PR_2", h.base - 9 * DAY, true));
    let faults = || fake.fail_past_fetch_ids.lock().unwrap();
    faults().insert("PR_1".into(), Fault::Forbidden);
    start(&sync).await;
    let look = async |n: usize| {
        sync.load_history(since);
        wait_for(|| past_list_calls(&fake).len() == 2 * n).await;
        wait_history_done(&sync).await;
        h.advance(400).await;
        stored_ids(&h)
    };

    assert_eq!(look(1).await, vec!["PR_2"]);
    assert_eq!(look(2).await, vec!["PR_2"]);
    faults().clear();
    assert_eq!(look(3).await, vec!["PR_1", "PR_2"]);
    look(4).await;

    let from: Vec<i64> = past_list_calls(&fake)
        .iter()
        .step_by(2)
        .map(|(_, from, _)| from - h.base)
        .collect();
    assert_eq!(from, [-10 * DAY, -8 * DAY, -8 * DAY, 800 - 7 * DAY]);
}

#[tokio::test(start_paused = true)]
async fn a_problem_with_a_longer_time_is_gone_when_the_shorter_one_is_known() {
    let (h, fake, sync) = setup("ada");
    start(&sync).await;
    let account_id = h.store.accounts().unwrap()[0].id;
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).known_since == Some(h.base - 1_000)).await;
    *fake.fail_past_list.lock().unwrap() = Some(Fault::Network);
    sync.load_history(h.base - 5_000);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::Offline)).await;

    sync.load_history(h.base - 1_000);

    wait_for(|| status_of(&sync, account_id).problem.is_none()).await;
}

#[tokio::test(start_paused = true)]
async fn an_ending_error_stops_without_trying_each_id_alone() {
    let (h, fake, sync) = setup("ada");
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    start(&sync).await;
    *fake.fail_past_fetch_all.lock().unwrap() = Some(Fault::Unauthorized);
    sync.load_history(h.base - 1_000);
    let account_id = h.store.accounts().unwrap()[0].id;
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::SignedOut)).await;
    wait_history_done(&sync).await;
    assert_eq!(past_fetch_calls(&fake).len(), 1);
    assert!(stored_ids(&h).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_panic_ends_the_load_with_unexpected_and_the_loop_continues() {
    let (h, fake, sync) = setup("ada");
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    start(&sync).await;
    let account_id = h.store.accounts().unwrap()[0].id;
    fake.panic_once(Step::PastFetch);
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::Unexpected)).await;
    wait_history_done(&sync).await;
    assert!(stored_ids(&h).is_empty());

    sync.load_history(h.base - 1_000);
    wait_for(|| stored_ids(&h).len() == 1).await;
    wait_history_done(&sync).await;
    assert_eq!(status_of(&sync, account_id).problem, None);
}

#[tokio::test(start_paused = true)]
async fn a_zero_budget_waits_until_it_resets() {
    let (h, fake, sync) = setup("ada");
    let account_id = h.store.accounts().unwrap()[0].id;
    *fake.budget.lock().unwrap() = Some(Budget {
        limit: 5_000,
        remaining: 0,
        resets_at: h.base + 120,
    });
    start(&sync).await;
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, account_id).problem == Some(SyncProblem::RateLimited)).await;
    wait_history_done(&sync).await;
    assert!(past_list_calls(&fake).is_empty());

    *fake.budget.lock().unwrap() = Some(Budget {
        limit: 5_000,
        remaining: 5_000,
        resets_at: h.base + 5_000,
    });
    h.advance(119).await;
    sync.load_history(h.base - 1_000);
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(past_list_calls(&fake).is_empty());
    h.advance(2).await;
    sync.load_history(h.base - 1_000);
    wait_for(|| !past_list_calls(&fake).is_empty()).await;
    wait_history_done(&sync).await;
    assert_eq!(status_of(&sync, account_id).problem, None);
}

#[tokio::test(start_paused = true)]
async fn known_since_never_claims_more_than_is_stored_when_stopped_after_each_group() {
    for groups in 1..=3 {
        let (h, fake, sync) = setup("ada");
        let since = h.base - 10_000;
        let count = 230usize;
        let mut docs = Vec::new();
        for index in 0..count {
            let id = format!("PR_{index:03}");
            let updated_at = h.base - 100 - (index as i64) * 10;
            docs.push((id.clone(), updated_at));
            fake.put_past(Whose::Yours, past_doc(&id, updated_at, true));
        }
        start(&sync).await;
        *fake.fail_past_fetch_after.lock().unwrap() = Some(groups * 3);
        sync.load_history(since);
        let account_id = h.store.accounts().unwrap()[0].id;
        wait_for(|| status_of(&sync, account_id).problem.is_some()).await;
        wait_history_done(&sync).await;

        let stored = h.store.history(None, 0).unwrap();
        let stored_ids: std::collections::HashSet<String> =
            stored.into_iter().map(|item| item.id).collect();
        let reach = h.store.history_reach(account_id).unwrap().unwrap();
        let stored_from_reach: std::collections::HashSet<String> = docs
            .iter()
            .filter(|(_, updated_at)| *updated_at >= reach.known_since)
            .map(|(id, _)| id.clone())
            .collect();
        assert_eq!(stored_ids, stored_from_reach, "groups {groups}");
        assert_eq!(
            status_of(&sync, account_id).known_since,
            Some(reach.known_since)
        );
        assert_eq!(
            status_of(&sync, account_id).problem,
            Some(SyncProblem::SignedOut)
        );
        assert_eq!(stored_ids.len(), groups * 75, "groups {groups}");
    }
}

#[tokio::test(start_paused = true)]
async fn stop_during_a_load_ends_it_and_removes_its_status() {
    let (h, fake, sync) = setup("ada");
    fake.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    let account_id = h.store.accounts().unwrap()[0].id;
    start(&sync).await;
    fake.hold_past_fetch();
    sync.load_history(h.base - 1_000);
    wait_for(|| !past_fetch_calls(&fake).is_empty()).await;
    tokio::time::timeout(Duration::from_secs(5), sync.stop(account_id))
        .await
        .expect("stop returns");
    assert!(sync.history_statuses().is_empty());
    assert!(sync.statuses().is_empty());
    fake.release_past_fetch();
    assert!(stored_ids(&h).is_empty());
}

#[tokio::test(start_paused = true)]
async fn statuses_are_in_account_order_and_keep_the_old_problem_while_loading() {
    let h = Harness::new();
    h.settings(Settings {
        sync_seconds: 0,
        ..Settings::default()
    });
    let ada = h.account("ada");
    let ben = h.account("ben");
    let fakes = fakes_map();
    let fake_ada = Fake::new("ada");
    let fake_ben = Fake::new("ben");
    fake_ada.put_past(Whose::Yours, past_doc("PR_1", h.base - 100, true));
    add_fake(&fakes, "ada", Arc::clone(&fake_ada));
    add_fake(&fakes, "ben", Arc::clone(&fake_ben));
    let sync = build_sync(&h, fakes);
    sync.accounts_changed().await.unwrap();
    wait_for(|| {
        sync.statuses().iter().all(|status| {
            status.phase == SyncPhase::Waiting
                && status.problem.is_none()
                && status.last_synced_at.is_some()
        })
    })
    .await;
    let events = history_events(&h);
    assert_eq!(events[0].len(), 2);
    assert_eq!(events[0][0].account_id, ada.id);
    assert_eq!(events[0][1].account_id, ben.id);

    *fake_ada.fail_past_list.lock().unwrap() = Some(Fault::Forbidden);
    h.outlet.take();
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, ada.id).problem == Some(SyncProblem::Unexpected)).await;
    // Both load at the same time, so this one may not have started yet.
    wait_for(|| status_of(&sync, ben.id).known_since == Some(h.base - 1_000)).await;

    *fake_ada.fail_past_list.lock().unwrap() = None;
    h.outlet.take();
    sync.load_history(h.base - 1_000);
    wait_for(|| status_of(&sync, ada.id).problem.is_none()).await;
    wait_history_done(&sync).await;
    for snapshot in history_events(&h) {
        assert_eq!(snapshot.len(), 2);
        assert_eq!(snapshot[0].account_id, ada.id);
        assert_eq!(snapshot[1].account_id, ben.id);
    }
    let loading = history_events(&h)
        .into_iter()
        .find(|snapshot| snapshot[0].progress == Some(Progress { done: 0, total: 0 }))
        .unwrap();
    assert_eq!(loading[0].problem, Some(SyncProblem::Unexpected));
    let last_event = history_events(&h).into_iter().next_back().unwrap();
    assert_eq!(last_event[0].progress, None);
    assert_eq!(last_event[0].problem, None);
}
