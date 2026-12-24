//! Which changes on GitHub reach PRism, and after how many syncs.

use prism_lib::dashboard::DashboardView::{Authored, Watching};
use prism_lib::sync::CycleOutcome;

use crate::github::{pull, Call, LAST_UPDATED};
use crate::world::World;

#[tokio::test]
async fn a_comment_survives_a_sync_that_fails_halfway() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world.github.change(42, |pull| pull.comment("bob", "Why?"));
    world.github.fail(Call::Timeline(42), 502);
    world.sync(&alice).await;
    world.github.recover();
    world.sync(&alice).await;

    assert!(world.only(Authored, &alice).needs_attention);
}

#[tokio::test]
async fn a_mention_dated_before_the_previous_sync_ended_is_noticed() {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(42, "alice").involves("bob"));
    world.sync(&bob).await;

    world
        .github
        .change(42, |pull| pull.comment("alice", "Any thoughts, @bob?"));
    world.sync(&bob).await;

    assert!(world.only(Watching, &bob).needs_attention);
}

// Nobody sees the comments of a review before it's submitted, which can be long
// after they were written.

#[tokio::test]
async fn a_mention_in_a_review_that_took_a_while_notifies() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;
    world.github.change(42, |pull| pull.comment("bob", "Why?"));
    world.sync(&alice).await;
    assert_eq!(world.prism.notify_sink.count(), 1);

    world.github.change(42, |pull| {
        pull.review_thread("carol", "@alice this loses data");
        pull.threads[0].comments[0].created_at = LAST_UPDATED;
    });
    world.sync(&alice).await;

    assert_eq!(world.prism.notify_sink.count(), 2);
}

#[tokio::test]
async fn a_reply_written_before_the_thread_was_seen_needs_attention() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut reviewed = pull(42, "alice");
    reviewed.review_thread("bob", "Typo?");
    world.github.open(reviewed);
    world.sync(&alice).await;
    world.execute(&format!(
        "INSERT INTO thread_read_state (account_id, review_thread_node_id, seen_at)
            VALUES (1, 'PRRT_1042_0', {})",
        LAST_UPDATED + 600
    ));

    world.github.change(42, |pull| {
        pull.updated_at = LAST_UPDATED + 1800;
        pull.reply("carol", "It loses data as well.");
        pull.threads[0].comments[1].created_at = LAST_UPDATED + 300;
    });
    world.sync(&alice).await;

    assert!(world.only(Authored, &alice).needs_attention);
}

/// Every reply in a review thread is a review of its own, so 40 are few.
#[tokio::test]
async fn requested_changes_are_noticed_after_many_other_reviews() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut busy = pull(42, "alice");
    for _ in 0..40 {
        busy.review("bob", "COMMENTED");
    }
    busy.review("carol", "CHANGES_REQUESTED");
    world.github.open(busy);

    world.sync(&alice).await;

    assert!(world.only(Authored, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 1);
}

#[tokio::test]
async fn checks_that_finish_later_show_their_result() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut pushed = pull(42, "alice").asks("carol");
    pushed.checks = Some("PENDING");
    world.github.open(pushed);
    world.sync(&alice).await;

    world
        .github
        .change(42, |pull| pull.checks = Some("SUCCESS"));
    world.sync(&alice).await;

    let ci = world.only(Authored, &alice).ci.unwrap();
    assert_eq!((ci.state.as_str(), ci.passing, ci.total), ("SUCCESS", 1, 1));
}

#[tokio::test]
async fn a_conflict_with_the_base_branch_shows() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice").asks("carol"));
    world.sync(&alice).await;

    world
        .github
        .change(42, |pull| pull.mergeable = "CONFLICTING");
    world.sync(&alice).await;

    let mergeable = world.only(Authored, &alice).mergeable;
    assert_eq!(mergeable.as_deref(), Some("CONFLICTING"));
}

#[tokio::test]
async fn the_merge_status_stays_while_github_works_out_the_next_one() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world.github.change(42, |pull| pull.mergeable = "UNKNOWN");
    world.sync(&alice).await;

    let mergeable = world.only(Authored, &alice).mergeable;
    assert_eq!(mergeable.as_deref(), Some("MERGEABLE"));
}

#[tokio::test]
async fn a_thread_counts_as_resolved_for_as_long_as_it_is() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut reviewed = pull(42, "alice").asks("carol");
    reviewed.review_thread("bob", "Typo");
    world.github.open(reviewed);
    world.sync(&alice).await;

    for (is_resolved, unresolved, resolved) in [(true, 0, 1), (false, 1, 0)] {
        world
            .github
            .change(42, |pull| pull.threads[0].is_resolved = is_resolved);
        world.sync(&alice).await;

        let threads = world.only(Authored, &alice).threads.unwrap();
        assert_eq!(threads.unresolved_uninvolved, unresolved);
        assert_eq!(threads.resolved_uninvolved, resolved);
    }
}

#[tokio::test]
async fn a_pull_request_that_did_not_change_is_not_fetched_again() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;
    let first = world.github.take_calls();
    assert!(first.contains(&Call::Detail(42)) && first.contains(&Call::Timeline(42)));

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let second = world.github.take_calls();
    assert!(!second.contains(&Call::Detail(42)) && !second.contains(&Call::Timeline(42)));
}

#[tokio::test]
async fn a_sync_without_changes_takes_few_requests() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    for number in 1..=50 {
        world.github.open(pull(number, "alice"));
    }
    world.sync(&alice).await;
    assert!(!world.github.take_calls().contains(&Call::Refresh));

    world.sync(&alice).await;

    let (search, refresh) = (Call::Search, Call::Refresh);
    assert_eq!(
        world.github.take_calls(),
        [search, search, search, refresh, refresh]
    );
}
