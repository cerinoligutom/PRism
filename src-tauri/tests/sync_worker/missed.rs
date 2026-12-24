//! A pull request that the searches stop returning although it's still open.
//! Often it comes back: the review is requested again, or it slipped from one
//! page of results to another while a sync read them. So what the user did with
//! it stays for a while.

use prism_lib::auth::store::Account;
use prism_lib::dashboard::query::{list_pull_requests, list_view_counts};
use prism_lib::dashboard::DashboardSort::Updated;
use prism_lib::dashboard::DashboardView::{self, Archive, Assigned, Authored, Tracked, Watching};
use prism_lib::sync::CycleOutcome;
use prism_lib::triage::query::{count_sidebar_attention, list_filter_chip_counts, mark_archived};

use crate::github::{pull, Call, Pull, LAST_UPDATED};
use crate::world::World;

const EVERY_OPEN_VIEW: [DashboardView; 4] = [Authored, Assigned, Watching, Tracked];

/// Bob watches `pulls`, and has read and archived all of them. Number `noticed`
/// mentioned him, which notified him.
async fn dealt_with(pulls: Vec<Pull>, noticed: i64) -> (World, Account) {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    for pull in pulls {
        world.github.open(pull.involves("bob"));
    }
    world
        .github
        .change(noticed, |pull| pull.comment("alice", "Thoughts, @bob?"));
    world.sync(&bob).await;
    assert_eq!(world.prism.notify_sink.count(), 1);
    world.execute(
        "UPDATE pull_request_viewer_relations
            SET read_at = unixepoch(), general_stream_seen_at = unixepoch(),
                read_pr_updated_at = 9999999999, archived_at = unixepoch()",
    );
    world.github.take_calls();
    (world, bob)
}

/// Check that this is all still archived and read, without a new notification.
fn assert_dealt_with(world: &World, bob: &Account, numbers: &[i64]) {
    assert_eq!(world.numbers(Archive, bob), numbers);
    assert!(world.list(Archive, bob).iter().all(|pr| !pr.unread));
    assert_eq!(world.prism.notify_sink.count(), 1);
}

#[tokio::test]
async fn losing_access_for_a_while_changes_nothing_for_the_user() {
    for is_tracked in [false, true] {
        let (world, bob) = dealt_with(vec![pull(42, "alice")], 42).await;
        if is_tracked {
            world.track(&bob, 100, "repo");
        }
        let mut taken_away = None;
        world
            .github
            .change(42, |pull| taken_away = Some(pull.clone()));

        world.github.hide(42);
        world.sync(&bob).await;
        world.github.open(taken_away.unwrap());
        world.sync(&bob).await;

        assert_dealt_with(&world, &bob, &[42]);
    }
}

#[tokio::test]
async fn results_that_leave_it_out_once_change_nothing_for_the_user() {
    for is_tracked in [false, true] {
        let (world, bob) = dealt_with(vec![pull(42, "alice")], 42).await;
        if is_tracked {
            world.track(&bob, 100, "repo");
        }

        world.github.change(42, |pull| pull.involved.clear());
        world.sync(&bob).await;
        world
            .github
            .change(42, |pull| pull.involved.push("bob".into()));
        world.sync(&bob).await;

        assert_dealt_with(&world, &bob, &[42]);
    }
}

/// Sixty pull requests, which makes two pages. Number 51 is the first of the
/// second one.
fn two_pages() -> Vec<Pull> {
    (1..=60)
        .map(|number| Pull {
            updated_at: LAST_UPDATED - number * 600,
            ..pull(number, "alice")
        })
        .collect()
}

/// Sync twice, and check that the first time missed number 51.
async fn sync_past_a_miss(world: &World, bob: &Account) {
    world.sync(bob).await;
    assert!(world.github.take_calls().contains(&Call::Detail(51)));
    world.sync(bob).await;
}

#[tokio::test]
async fn a_merge_between_two_pages_of_results_changes_nothing_for_the_user() {
    let (world, bob) = dealt_with(two_pages(), 51).await;

    // Number 51 moves up to the first page, which has been read already.
    world
        .github
        .between_pages(|pulls| pulls[0].state = "MERGED");
    sync_past_a_miss(&world, &bob).await;

    let everything: Vec<i64> = (1..=60).collect();
    assert_dealt_with(&world, &bob, &everything);
}

#[tokio::test]
async fn a_push_between_two_pages_of_results_changes_nothing_for_the_user() {
    let (world, bob) = dealt_with(two_pages(), 51).await;

    // Number 51 is now the first of all.
    world
        .github
        .between_pages(|pulls| pulls[50].updated_at = LAST_UPDATED);
    sync_past_a_miss(&world, &bob).await;

    let everything: Vec<i64> = (1..=60).collect();
    assert_dealt_with(&world, &bob, &everything);
}

/// Alice asked Bob for a review.
async fn requested_review() -> (World, Account) {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(42, "alice").asks("bob"));
    world.sync(&bob).await;
    assert_eq!(world.numbers(Assigned, &bob), [42]);
    world.github.take_calls();
    (world, bob)
}

/// End the only thing that connects Bob with it.
fn withdraw_request(world: &World) {
    world.github.change(42, |pull| pull.review_requests.clear());
}

#[tokio::test]
async fn it_leaves_every_open_view_and_count() {
    for is_tracked in [false, true] {
        let (world, bob) = requested_review().await;
        if is_tracked {
            // Tracked would go on listing it for as long as it's open.
            world.track(&bob, 100, "repo");
            world.github.hide(42);
        } else {
            withdraw_request(&world);
        }
        assert_eq!(world.sync(&bob).await, CycleOutcome::Completed);

        let conn = world.prism.db.lock().unwrap();
        let sidebar = count_sidebar_attention(&conn, 2).unwrap();
        assert_eq!((sidebar.assigned, sidebar.tracked), (0, 0));
        for scope in [Some(2), None] {
            let counts = list_view_counts(&conn, scope).unwrap();
            assert_eq!((counts.assigned, counts.tracked), (0, 0), "{scope:?}");
            for view in EVERY_OPEN_VIEW {
                let listed = list_pull_requests(&conn, view, Updated, scope, &[]).unwrap();
                assert!(listed.is_empty(), "{view:?} for {scope:?}");
                let chips = list_filter_chip_counts(&conn, view, scope).unwrap();
                assert_eq!(chips.stale, 0, "{view:?} for {scope:?}");
            }
        }
    }
}

#[tokio::test]
async fn it_stays_in_the_archive_if_the_user_put_it_there() {
    let (world, bob) = requested_review().await;
    mark_archived(&world.prism.db.lock().unwrap(), 2, 1042).unwrap();

    withdraw_request(&world);
    world.sync(&bob).await;

    assert_eq!(world.numbers(Archive, &bob), [42]);
}

#[tokio::test]
async fn it_is_fetched_once_more_and_then_left_alone() {
    let (world, bob) = requested_review().await;

    withdraw_request(&world);
    world.sync(&bob).await;
    assert!(world.github.take_calls().contains(&Call::Detail(42)));
    world.sync(&bob).await;

    assert_eq!(world.github.take_calls(), [Call::Search; 3]);
}

#[tokio::test]
async fn a_review_that_is_requested_again_notifies_again() {
    let (world, bob) = requested_review().await;
    assert_eq!(world.prism.notify_sink.count(), 1);
    world.open(&bob, 1042);
    world.an_hour_passes();

    withdraw_request(&world);
    world.sync(&bob).await;
    assert_eq!(world.prism.notify_sink.count(), 1);
    world
        .github
        .change(42, |pull| pull.review_requests.push("bob".into()));
    world.sync(&bob).await;

    assert!(world.only(Assigned, &bob).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 2);
}

#[tokio::test]
async fn it_is_deleted_after_sixty_days() {
    let (world, bob) = requested_review().await;
    mark_archived(&world.prism.db.lock().unwrap(), 2, 1042).unwrap();
    withdraw_request(&world);
    world.sync(&bob).await;

    for (days, left) in [(59, 1), (61, 0)] {
        world.execute(&format!(
            "UPDATE pull_request_viewer_relations SET gone_at = unixepoch() - {days} * 86400"
        ));
        world.sync(&bob).await;
        let count: i64 = world.read("SELECT COUNT(*) FROM pull_requests");
        assert_eq!(count, left, "after {days} days");
    }
}

#[tokio::test]
async fn a_shared_one_goes_on_for_the_other_account_only() {
    let (world, bob) = requested_review().await;
    let alice = world.sign_in(1, "alice");
    world.sync(&alice).await;

    withdraw_request(&world);
    world.sync(&bob).await;

    let everywhere = {
        let conn = world.prism.db.lock().unwrap();
        list_pull_requests(&conn, Authored, Updated, None, &[]).unwrap()
    };
    assert_eq!(everywhere[0].account_ids, [1]);

    world.github.end(42, "MERGED");
    world.sync(&alice).await;
    assert_eq!(world.numbers(Archive, &alice), [42]);
    assert!(world.numbers(Archive, &bob).is_empty());
}
