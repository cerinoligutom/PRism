//! What happens to a pull request that ends, or that stops involving the
//! account.

use prism_lib::auth::store::Account;
use prism_lib::dashboard::DashboardView::{self, Archive, Assigned, Authored, Tracked, Watching};
use prism_lib::sync::CycleOutcome;
use prism_lib::triage::query::{count_sidebar_attention, list_filter_chip_counts, mark_archived};

use crate::github::{pull, Call};
use crate::world::World;

fn unix_now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

const EVERY_OPEN_VIEW: [DashboardView; 4] = [Authored, Assigned, Watching, Tracked];

/// Alice's own pull request, already synced, in a repository she tracks.
async fn synced_pull_request() -> (World, Account) {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice").asks("carol"));
    world.sync(&alice).await;
    world.execute("UPDATE repos SET is_tracked = 1");
    world.github.take_calls();
    (world, alice)
}

#[tokio::test]
async fn an_answered_review_request_leaves_the_requests_and_stays_in_watching() {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    world
        .github
        .open(pull(42, "alice").asks("bob").involves("bob"));
    world.sync(&bob).await;
    assert_eq!(world.numbers(Assigned, &bob), [42]);

    world.github.change(42, |pull| pull.review_requests.clear());
    world.sync(&bob).await;

    assert!(world.numbers(Assigned, &bob).is_empty());
    assert_eq!(world.numbers(Watching, &bob), [42]);
}

#[tokio::test]
async fn a_merged_or_closed_pull_request_moves_to_the_archive() {
    for (on_github, stored) in [("MERGED", "merged"), ("CLOSED", "closed")] {
        let (world, alice) = synced_pull_request().await;

        world.github.end(42, on_github);
        assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

        for view in EVERY_OPEN_VIEW {
            assert!(world.numbers(view, &alice).is_empty(), "{view:?}");
        }
        // It last changed in May, well past the 30 days before archiving.
        assert_eq!(world.only(Archive, &alice).state, stored);
    }
}

#[tokio::test]
async fn a_merged_pull_request_is_fetched_once_more_and_then_left_alone() {
    let (world, alice) = synced_pull_request().await;

    world.github.end(42, "MERGED");
    world.sync(&alice).await;
    assert!(world.github.take_calls().contains(&Call::Detail(42)));
    world.sync(&alice).await;

    assert_eq!(world.github.take_calls(), [Call::Search; 3]);
}

#[tokio::test]
async fn a_merged_pull_request_does_not_notify_or_count() {
    let (world, alice) = synced_pull_request().await;

    world
        .github
        .change(42, |pull| pull.review_thread("bob", "Typo"));
    world.github.end(42, "MERGED");
    world.sync(&alice).await;
    world.execute("UPDATE pull_request_viewer_relations SET archived_at = NULL");

    assert_eq!(world.prism.notify_sink.count(), 0);
    let conn = world.prism.db.lock().unwrap();
    let sidebar = count_sidebar_attention(&conn, 1).unwrap();
    assert_eq!((sidebar.authored, sidebar.tracked), (0, 0));
    for view in EVERY_OPEN_VIEW {
        for scope in [Some(1), None] {
            let chips = list_filter_chip_counts(&conn, view, scope).unwrap();
            let counted = (chips.needs_attention, chips.unresolved_threads, chips.stale);
            assert_eq!(counted, (0, 0, 0), "{view:?} for {scope:?}");
        }
    }
}

#[tokio::test]
async fn a_reopened_pull_request_comes_back_from_the_archive() {
    let (world, alice) = synced_pull_request().await;
    world.github.end(42, "CLOSED");
    world.sync(&alice).await;
    assert_eq!(world.numbers(Archive, &alice), [42]);

    world.github.end(42, "OPEN");
    world.sync(&alice).await;

    assert_eq!(world.numbers(Authored, &alice), [42]);
    assert!(world.numbers(Archive, &alice).is_empty());
}

#[tokio::test]
async fn a_reopened_pull_request_stays_archived_if_the_user_put_it_there() {
    let (world, alice) = synced_pull_request().await;
    let recently = unix_now() - 3600;
    world.github.change(42, |pull| pull.updated_at = recently);
    world.sync(&alice).await;
    world.execute(&format!(
        "UPDATE pull_request_viewer_relations SET archived_at = {}",
        recently + 30
    ));

    world.github.end(42, "CLOSED");
    world.sync(&alice).await;
    world.github.end(42, "OPEN");
    world.sync(&alice).await;

    assert_eq!(world.numbers(Archive, &alice), [42]);
}

#[tokio::test]
async fn an_open_pull_request_archived_long_ago_is_kept() {
    let (world, alice) = synced_pull_request().await;
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1042).unwrap();
    world.execute("UPDATE pull_request_viewer_relations SET archived_at = 1779271200");

    world.sync(&alice).await;
    assert_eq!(world.numbers(Archive, &alice), [42]);

    world
        .github
        .change(42, |pull| pull.updated_at = unix_now() - 60);
    world.github.end(42, "MERGED");
    world.sync(&alice).await;
    assert_eq!(world.only(Archive, &alice).state, "merged");
}

#[tokio::test]
async fn a_pull_request_that_stops_involving_the_account_is_removed() {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(42, "alice").asks("bob"));
    world.sync(&bob).await;

    world.github.change(42, |pull| pull.review_requests.clear());
    world.sync(&bob).await;

    assert!(world.numbers(Assigned, &bob).is_empty());
    assert_eq!(world.read::<i64>("SELECT COUNT(*) FROM pull_requests"), 0);
}

#[tokio::test]
async fn a_pull_request_the_account_can_no_longer_read_is_removed() {
    let (world, alice) = synced_pull_request().await;

    world.github.hide(42);
    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    assert!(world.numbers(Authored, &alice).is_empty());
    assert_eq!(world.read::<i64>("SELECT COUNT(*) FROM pull_requests"), 0);
}
