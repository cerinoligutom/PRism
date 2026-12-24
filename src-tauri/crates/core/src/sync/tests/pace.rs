use std::time::Duration;

use crate::model::{Budget, SyncProblem};
use crate::sync::pace::{self, Cause, JITTER_PERCENT};

const ANCHOR: i64 = 10_000;

fn budget(limit: i64, remaining: i64, resets_at: i64) -> Option<Budget> {
    Some(Budget {
        limit,
        remaining,
        resets_at,
    })
}

#[test]
fn a_complete_round_waits_sync_seconds_with_ten_percent_jitter() {
    let none = pace::pace(Cause::Complete, 100, ANCHOR, None, 0);
    assert_eq!(none.next_sync_at, Some(ANCHOR + 100));
    let plus = pace::pace(Cause::Complete, 100, ANCHOR, None, JITTER_PERCENT);
    assert_eq!(plus.next_sync_at, Some(ANCHOR + 110));
    let minus = pace::pace(Cause::Complete, 100, ANCHOR, None, -JITTER_PERCENT);
    assert_eq!(minus.next_sync_at, Some(ANCHOR + 90));
    let clamped = pace::pace(Cause::Complete, 100, ANCHOR, None, 50);
    assert!(clamped.next_sync_at.unwrap() <= ANCHOR + 110);

    for seconds in [30, 31, 59, 61, 3600] {
        for jitter in [-10, -3, 0, 7, 10] {
            let wait = pace::pace(Cause::Complete, seconds, ANCHOR, None, jitter)
                .next_sync_at
                .unwrap()
                - ANCHOR;
            let expected = seconds * (100 + jitter) / 100;
            assert_eq!(wait, expected, "{seconds} {jitter} {wait}");
        }
    }
}

#[test]
fn a_low_budget_waits_five_minutes_or_until_reset() {
    let normal = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 500, ANCHOR + 300),
        0,
    );
    assert_eq!(normal.next_sync_at, Some(ANCHOR + 100));

    let low_just_reset_sooner = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 499, ANCHOR + 299),
        0,
    );
    assert_eq!(low_just_reset_sooner.next_sync_at, Some(ANCHOR + 299));

    let low_reset_at_floor = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 499, ANCHOR + 300),
        0,
    );
    assert_eq!(low_reset_at_floor.next_sync_at, Some(ANCHOR + 300));

    let low_reset_later = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 499, ANCHOR + 1000),
        0,
    );
    assert_eq!(low_reset_later.next_sync_at, Some(ANCHOR + 300));

    let long_sync = pace::pace(
        Cause::Complete,
        400,
        ANCHOR,
        budget(5000, 499, ANCHOR + 1000),
        0,
    );
    assert_eq!(long_sync.next_sync_at, Some(ANCHOR + 400));
}

#[test]
fn a_low_budget_never_shortens_the_normal_pause() {
    let soon_reset = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 499, ANCHOR + 10),
        0,
    );
    assert_eq!(soon_reset.next_sync_at, Some(ANCHOR + 100));

    let past_reset = pace::pace(
        Cause::Complete,
        100,
        ANCHOR,
        budget(5000, 499, ANCHOR - 10),
        0,
    );
    assert_eq!(past_reset.next_sync_at, Some(ANCHOR + 100));

    let long_but_reset_soon = pace::pace(
        Cause::Complete,
        400,
        ANCHOR,
        budget(5000, 499, ANCHOR + 10),
        0,
    );
    assert_eq!(long_but_reset_soon.next_sync_at, Some(ANCHOR + 400));
}

#[test]
fn sync_seconds_zero_plans_no_automatic_round() {
    let complete = pace::pace(Cause::Complete, 0, ANCHOR, None, 0);
    assert_eq!(complete.next_sync_at, None);
    let problem = pace::pace(
        Cause::Problem {
            problem: SyncProblem::Offline,
            streak: 1,
        },
        0,
        ANCHOR,
        None,
        0,
    );
    assert_eq!(problem.next_sync_at, None);
    assert_eq!(problem.github_asked_until, None);
    let limited = pace::pace(
        Cause::RateLimited {
            retry_after: Some(Duration::from_secs(120)),
        },
        0,
        ANCHOR,
        None,
        0,
    );
    assert_eq!(limited.next_sync_at, None);
    assert_eq!(limited.github_asked_until, Some(ANCHOR + 120));
}

#[test]
fn rate_limited_honours_github_or_budget_or_five_minutes_and_at_least_a_minute() {
    let secs = |retry_after, budget| {
        let pacing = pace::pace(
            Cause::RateLimited { retry_after },
            sync_seconds(),
            ANCHOR,
            budget,
            0,
        );
        pacing.next_sync_at.unwrap() - ANCHOR
    };
    assert_eq!(secs(Some(Duration::from_secs(30)), None), 60);
    assert_eq!(secs(Some(Duration::from_secs(60)), None), 60);
    assert_eq!(secs(Some(Duration::from_secs(120)), None), 120);
    assert_eq!(secs(None, budget(5000, 0, ANCHOR + 120)), 120);
    assert_eq!(secs(None, budget(5000, 0, ANCHOR + 20)), 60);
    assert_eq!(secs(None, budget(5000, 0, ANCHOR + 1000)), 1000);
    assert_eq!(secs(None, budget(5000, 1, ANCHOR + 1000)), 300);
    assert_eq!(secs(None, None), 300);
}

fn sync_seconds() -> i64 {
    60
}

#[test]
fn other_problems_back_off_exponentially_with_their_caps() {
    let wait = |problem, streak| {
        pace::pace(Cause::Problem { problem, streak }, 60, ANCHOR, None, 0)
            .next_sync_at
            .unwrap()
            - ANCHOR
    };
    assert_eq!(wait(SyncProblem::Offline, 1), 5);
    assert_eq!(wait(SyncProblem::Offline, 2), 10);
    assert_eq!(wait(SyncProblem::Offline, 3), 20);
    assert_eq!(wait(SyncProblem::Offline, 4), 40);
    assert_eq!(wait(SyncProblem::Offline, 5), 80);
    assert_eq!(wait(SyncProblem::Offline, 6), 120);
    assert_eq!(wait(SyncProblem::Offline, 7), 120);
    assert_eq!(wait(SyncProblem::SignedOut, 1), 30);
    assert_eq!(wait(SyncProblem::SignedOut, 2), 60);
    assert_eq!(wait(SyncProblem::SignedOut, 3), 120);
    assert_eq!(wait(SyncProblem::Keychain, 4), 240);
    assert_eq!(wait(SyncProblem::Outage, 5), 480);
    assert_eq!(wait(SyncProblem::Unexpected, 6), 900);
    assert_eq!(wait(SyncProblem::Unexpected, 20), 900);
}

#[test]
fn jitter_stays_within_ten_percent_and_differs_between_accounts() {
    let values: Vec<i64> = (1..=20)
        .map(|account| pace::jitter_percent(account, 0))
        .collect();
    assert!(values.iter().all(|value| (-10..=10).contains(value)));
    assert!(
        values
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            > 1
    );
    let spread = values.iter().max().unwrap() - values.iter().min().unwrap();
    assert!(spread >= 10);
}

#[test]
fn focus_needs_more_than_thirty_seconds_since_the_last_round() {
    assert!(!pace::focus_is_stale(1000, 1030));
    assert!(pace::focus_is_stale(1000, 1031));
}

#[test]
fn github_asked_pauses_end_at_their_deadline() {
    let pacing = pace::pace(
        Cause::RateLimited {
            retry_after: Some(Duration::from_secs(60)),
        },
        60,
        ANCHOR,
        None,
        0,
    );
    assert!(pacing.github_asked_active(ANCHOR + 59));
    assert!(!pacing.github_asked_active(ANCHOR + 60));
    assert_eq!(pacing.github_asked_until, Some(ANCHOR + 60));
}
