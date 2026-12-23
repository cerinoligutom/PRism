//! What a failed request does to the rest of the sync.

use prism_lib::dashboard::DashboardView::Authored;
use prism_lib::sync::CycleOutcome;

use crate::github::{pull, Call};
use crate::world::World;

#[tokio::test]
async fn one_pull_request_that_fails_does_not_hold_back_the_others() {
    for failing in [Call::Detail(42), Call::Timeline(42)] {
        let world = World::new().await;
        let alice = world.sign_in(1, "alice");
        for number in [41, 42, 43] {
            world.github.open(pull(number, "alice"));
        }
        world.github.fail(failing, 502);

        assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);
        let calls = world.github.take_calls();
        assert!(calls.contains(&Call::Timeline(41)) && calls.contains(&Call::Timeline(43)));

        let failed = world.activity("pr_failed");
        assert_eq!(failed.len(), 1, "{failing:?}");
        assert_eq!(failed[0]["number"], 42);
        assert_eq!(failed[0]["level"], "warn");
        assert_eq!(failed[0]["url"], "https://github.com/owner/repo/pull/42");

        world.github.recover();
        world.sync(&alice).await;
        assert_eq!(world.activity("pr_failed").len(), 1);
        assert!(world.github.take_calls().contains(&Call::Timeline(42)));
    }
}

#[tokio::test]
async fn a_sync_gives_up_after_five_failures_in_a_row() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    for number in 1..=20 {
        world.github.open(pull(number, "alice"));
        world.github.fail(Call::Detail(number), 502);
    }

    let outcome = world.sync(&alice).await;

    assert!(
        matches!(outcome, CycleOutcome::Failed { .. }),
        "{outcome:?}"
    );
    let details = world.github.take_calls();
    let details = details.iter().filter(|c| matches!(c, Call::Detail(_)));
    assert_eq!(details.count(), 5);
    assert_eq!(world.numbers(Authored, &alice).len(), 20);
}

#[tokio::test]
async fn a_sync_completes_without_the_check_results_that_fail_to_load() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(41, "alice"));
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world.github.change(42, |pull| pull.comment("bob", "Why?"));
    world.github.fail(Call::Refresh, 502);

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);
    let completed = world.activity("cycle_completed");
    assert_eq!(
        completed[1]["summary"],
        "synced 1 pull request(s), 1 failed"
    );
}

#[tokio::test]
async fn a_rejected_sign_in_stops_the_sync_at_once() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(41, "alice"));
    world.github.open(pull(42, "alice"));
    world.github.fail(Call::Detail(41), 401);
    world.github.fail(Call::Detail(42), 401);

    assert_eq!(world.sync(&alice).await, CycleOutcome::Unauthorized);

    let details = world.github.take_calls();
    let details = details.iter().filter(|c| matches!(c, Call::Detail(_)));
    assert_eq!(details.count(), 1);
}

#[tokio::test]
async fn a_sync_stops_before_the_budget_runs_out() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.github.use_up(4100);

    let outcome = world.sync(&alice).await;

    assert!(
        matches!(outcome, CycleOutcome::RateLimited { .. }),
        "{outcome:?}"
    );
    assert_eq!(world.github.take_calls(), [Call::Search; 3]);
    assert_eq!(world.activity("rate_limit_pause").len(), 1);
    let warnings = world.prism.emit.payloads("sync://rate-limit-warning");
    assert_eq!(warnings[0]["resource"], "graphql");
    assert_eq!(warnings[0]["rate_remaining_pct"], 18);
}

#[tokio::test]
async fn a_rate_limited_account_is_left_alone_for_at_least_a_minute() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.fail(Call::Search, 429);

    let outcome = world.sync(&alice).await;

    let reset_in_seconds = Some(60);
    assert_eq!(outcome, CycleOutcome::RateLimited { reset_in_seconds });
}
