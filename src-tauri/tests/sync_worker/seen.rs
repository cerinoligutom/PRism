//! What the user has seen. PRism only shows what the last sync stored, so what
//! came in after that is news, even if they were looking at that very moment.

use prism_lib::dashboard::DashboardView::{Assigned, Authored, Watching};

use crate::github::{pull, Pull};
use crate::world::World;

/// Something that happens to a pull request on GitHub.
type Change = fn(&mut Pull);

#[tokio::test]
async fn requested_changes_are_noticed_if_the_user_looked_just_before_the_sync() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world
        .github
        .change(42, |pull| pull.review("bob", "CHANGES_REQUESTED"));
    world.open(&alice, 1042);
    world.sync(&alice).await;

    assert!(world.only(Authored, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 1);
}

#[tokio::test]
async fn another_review_that_requests_changes_notifies_again() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let mut blocked = pull(42, "alice");
    blocked.review("bob", "CHANGES_REQUESTED");
    world.github.open(blocked);
    world.sync(&alice).await;
    world.open(&alice, 1042);
    world.sync(&alice).await;
    assert!(!world.only(Authored, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 1);

    world
        .github
        .change(42, |pull| pull.review("carol", "CHANGES_REQUESTED"));
    world.sync(&alice).await;

    assert!(world.only(Authored, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 2);
}

#[tokio::test]
async fn what_came_in_after_the_last_sync_is_not_marked_as_seen() {
    let ways: [(&str, Change); 3] = [
        ("a reply", |pull| pull.reply("bob", "What about this?")),
        ("a comment", |pull| pull.comment("bob", "What about this?")),
        ("a review", |pull| {
            pull.review("bob", "COMMENTED");
            pull.reviews[0].body = "@alice what about this?".into();
        }),
    ];
    for (what, add) in ways {
        let world = World::new().await;
        let alice = world.sign_in(1, "alice");
        let mut reviewed = pull(42, "alice");
        reviewed.review_thread("bob", "Typo");
        world.github.open(reviewed);
        world.sync(&alice).await;

        world.github.change(42, add);
        world.mark_seen(&alice, 1042);
        assert!(!world.only(Authored, &alice).needs_attention);
        world.sync(&alice).await;

        assert!(world.only(Authored, &alice).needs_attention, "{what}");
        assert_eq!(world.prism.notify_sink.count(), 2, "{what}");
    }
}

/// Nobody sees a review before it's submitted, so Alice can reply to an earlier
/// comment while Bob is still writing.
#[tokio::test]
async fn a_reply_that_came_in_while_the_user_wrote_a_review_is_noticed() {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    let mut reviewed = pull(42, "alice").involves("bob");
    reviewed.review_thread("bob", "Why?");
    world.github.open(reviewed);
    world.sync(&bob).await;

    world.github.change(42, |pull| {
        pull.reply("bob", "This one too.");
        pull.reply("alice", "Because of the cache.");
        pull.updated_at += 60;
        pull.threads[0].comments[1].published_at = pull.updated_at;
    });
    world.sync(&bob).await;

    assert!(world.only(Watching, &bob).needs_attention);
}

/// Bob reviews it, and Alice asks him for another review.
fn ask_again(pull: &mut Pull) {
    pull.review("bob", "COMMENTED");
    pull.ask("bob");
}

#[tokio::test]
async fn another_review_request_between_two_syncs_notifies_again() {
    for was_opened in [true, false] {
        let world = World::new().await;
        let bob = world.sign_in(2, "bob");
        world.github.open(pull(42, "alice").asks("bob"));
        world.sync(&bob).await;
        if was_opened {
            world.open(&bob, 1042);
        }
        world.an_hour_passes();

        world.github.change(42, ask_again);
        world.sync(&bob).await;

        assert!(world.only(Assigned, &bob).needs_attention);
        assert_eq!(world.prism.notify_sink.count(), 2, "opened: {was_opened}");
    }
}

/// Accounts share what PRism stores about a pull request, so Carol's syncs see
/// Bob's first request end, or the second one begin.
#[tokio::test]
async fn another_review_request_notifies_whichever_account_syncs_first() {
    for carol_syncs_in_between in [true, false] {
        let world = World::new().await;
        let bob = world.sign_in(2, "bob");
        let carol = world.sign_in(3, "carol");
        world
            .github
            .open(pull(42, "alice").asks("bob").involves("carol"));
        world.sync(&bob).await;
        world.sync(&carol).await;

        if carol_syncs_in_between {
            world
                .github
                .change(42, |pull| pull.review("bob", "COMMENTED"));
            world.sync(&carol).await;
            world.github.change(42, |pull| pull.ask("bob"));
        } else {
            world.github.change(42, ask_again);
        }
        world.sync(&carol).await;
        world.sync(&bob).await;

        assert!(world.only(Assigned, &bob).needs_attention);
        let count = world.prism.notify_sink.count();
        assert_eq!(count, 2, "in between: {carol_syncs_in_between}");
    }
}

#[tokio::test]
async fn a_review_request_that_was_seen_stays_quiet_when_something_else_changes() {
    let world = World::new().await;
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(42, "alice").asks("bob"));
    world.sync(&bob).await;
    world.open(&bob, 1042);
    world.an_hour_passes();

    world.github.change(42, |pull| pull.ask("carol"));
    world.sync(&bob).await;

    assert!(!world.only(Assigned, &bob).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 1);
}
