//! What a failed request does to the rest of the sync.

use prism_lib::dashboard::DashboardView::{Archive, Authored};
use prism_lib::sync::CycleOutcome;
use serde_json::json;
use wiremock::ResponseTemplate;

use crate::github::{pull, Call, Pull, LAST_UPDATED};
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
    assert_eq!(details(&world).len(), 5);
    assert_eq!(world.numbers(Authored, &alice).len(), 20);
}

/// The numbers of the pull requests whose details were asked for.
fn details(world: &World) -> Vec<i64> {
    let calls = world.github.take_calls().into_iter();
    calls
        .filter_map(|call| match call {
            Call::Detail(number) => Some(number),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn pull_requests_that_always_fail_take_turns_after_the_others() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    // Number 1 changed last, so it's first in line. Only number 6 works.
    for number in 1..=11 {
        let updated_at = LAST_UPDATED - number;
        world.github.open(Pull {
            updated_at,
            ..pull(number, "alice")
        });
        if number != 6 {
            world.github.fail(Call::Detail(number), 502);
        }
    }

    for expected in [1..=5, 6..=11, 1..=5] {
        world.sync(&alice).await;
        assert_eq!(details(&world), expected.collect::<Vec<_>>());
        world.execute(
            "UPDATE pull_request_viewer_relations SET detail_failed_at = detail_failed_at - 60",
        );
    }
}

#[tokio::test]
async fn pull_requests_that_always_fail_do_not_hold_up_the_rest_of_the_sync() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut waiting = pull(6, "alice");
    waiting.checks = Some("PENDING");
    world.github.open(waiting);
    world.github.open(pull(7, "alice"));
    world.sync(&alice).await;

    for number in 1..=5 {
        world.github.open(pull(number, "alice"));
        world.github.fail(Call::Detail(number), 502);
    }
    world.github.change(6, |pull| pull.checks = Some("SUCCESS"));
    world.github.end(7, "MERGED");

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);
    let ci: String = world.read("SELECT ci_state FROM pull_requests WHERE number = 6");
    assert_eq!(ci, "SUCCESS");
    assert_eq!(world.numbers(Archive, &alice), [7]);
    assert_eq!(
        world.activity("cycle_completed")[1]["summary"],
        "synced 2 pull request(s), 5 failed"
    );
}

#[tokio::test]
async fn one_pull_request_that_fails_to_refresh_does_not_hold_back_the_others() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    for number in 1..=30 {
        let mut waiting = pull(number, "alice");
        waiting.checks = Some("PENDING");
        waiting.refresh_fails = number == 10;
        world.github.open(waiting);
    }
    world.sync(&alice).await;
    for number in 1..=30 {
        world
            .github
            .change(number, |pull| pull.checks = Some("SUCCESS"));
    }

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let mut still_waiting = world.list(Authored, &alice);
    still_waiting.retain(|pr| pr.ci.as_ref().unwrap().state == "PENDING");
    let numbers: Vec<i64> = still_waiting.iter().map(|pr| pr.number).collect();
    assert_eq!(numbers, [10]);
}

#[tokio::test]
async fn refreshing_ends_after_five_failures_in_a_row() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    for number in 1..=100 {
        world.github.open(pull(number, "alice"));
    }
    world.sync(&alice).await;
    world.github.take_calls();
    world.github.fail(Call::Refresh, 502);

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let calls = world.github.take_calls();
    let refreshes = calls.iter().filter(|call| **call == Call::Refresh).count();
    assert!(refreshes < 15, "{refreshes}");
    assert_eq!(
        world.activity("cycle_completed")[1]["summary"],
        "synced 0 pull request(s), 100 failed"
    );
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

    assert_eq!(details(&world).len(), 1);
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
    let soon = ResponseTemplate::new(429).insert_header("retry-after", "1");
    let no_idea = ResponseTemplate::new(403)
        .set_body_json(json!({ "message": "You have exceeded a secondary rate limit." }));
    for answer in [soon, no_idea] {
        let world = World::new().await;
        world.prism.config.set_interval(30);
        let alice = world.sign_in(1, "alice");
        world.github.fail_with(Call::Search, answer);

        let outcome = world.sync(&alice).await;

        let reset_in_seconds = Some(60);
        assert_eq!(outcome, CycleOutcome::RateLimited { reset_in_seconds });
    }
}
