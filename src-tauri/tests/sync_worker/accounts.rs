//! Two accounts that share a repository.

use prism_lib::auth::store::Account;
use prism_lib::dashboard::DashboardView::{Archive, Assigned, Authored, Tracked, Watching};
use prism_lib::sync::CycleOutcome;
use prism_lib::triage::query::mark_archived;

use crate::github::pull;
use crate::world::World;

/// Alice asks Bob for a review, and Bob has a pull request of his own.
async fn two_accounts() -> (World, Account, Account) {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(42, "alice").asks("bob"));
    world.github.open(pull(43, "bob"));
    for account in [&alice, &bob] {
        assert_eq!(world.sync(account).await, CycleOutcome::Completed);
    }
    (world, alice, bob)
}

#[tokio::test]
async fn both_accounts_sync_the_pull_requests_they_are_involved_in() {
    let (world, alice, bob) = two_accounts().await;

    assert_eq!(world.numbers(Authored, &alice), [42]);
    assert_eq!(world.numbers(Authored, &bob), [43]);
    let requested = world.only(Assigned, &bob);
    assert_eq!(requested.number, 42);
    assert!(requested.needs_attention);
}

#[tokio::test]
async fn removing_one_account_leaves_the_other_one_alone() {
    let (world, alice, bob) = two_accounts().await;

    world.prism.accounts.remove(alice.id).unwrap();

    assert_eq!(world.numbers(Assigned, &bob), [42]);
    assert_eq!(world.numbers(Authored, &bob), [43]);
}

#[tokio::test]
async fn removing_one_account_after_a_rename_leaves_the_archive_of_the_other_one_alone() {
    let (world, alice, bob) = two_accounts().await;
    world.github.end(42, "MERGED");
    world.sync(&alice).await;
    world.sync(&bob).await;
    assert_eq!(world.numbers(Archive, &bob), [42]);

    // Only Alice has something open there, so only her sync sees the new name.
    world.github.hide(43);
    let mut next = pull(44, "alice");
    next.repo.name = "renamed".into();
    world.github.open(next);
    world.sync(&alice).await;
    world.sync(&bob).await;
    world.prism.accounts.remove(alice.id).unwrap();

    assert_eq!(world.numbers(Archive, &bob), [42]);
}

/// What syncs stored while accounts still shared one row for a repository: the
/// row belongs to Alice, whose pull request Bob was asked to review.
fn store_like_before(world: &World) {
    world.execute(
        "INSERT INTO repos (id, account_id, github_id, owner, name, visibility)
            VALUES (100, 1, 100, 'owner', 'repo', 'public');
         INSERT INTO pull_requests
            (id, repo_id, number, title, state, is_draft, author_login,
             created_at, updated_at, base_ref, head_ref)
            VALUES (1042, 100, 42, 't', 'open', 0, 'alice', 0, 1779271200, 'main', 'f');
         INSERT INTO requested_reviewers (pull_request_id, login, reviewer_type, requested_at)
            VALUES (1042, 'bob', 'user', 1779271200);
         INSERT INTO pull_request_viewer_relations
            (account_id, pull_request_id, is_authored, is_review_requested,
             is_involved, relation_observed_at)
            VALUES (1, 1042, 1, 0, 1, 0), (2, 1042, 0, 1, 0, 0);",
    );
}

#[tokio::test]
async fn removing_one_account_right_after_the_upgrade_leaves_the_other_one_alone() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    store_like_before(&world);
    mark_archived(&world.prism.db.lock().unwrap(), 2, 1042).unwrap();

    world.prism.accounts.remove(alice.id).unwrap();

    assert_eq!(world.numbers(Archive, &bob), [42]);
}

/// The repository was deleted and created again since, and Bob has loaded the
/// new one in Settings. The old pull request goes to it because of the name.
#[tokio::test]
async fn removing_one_account_right_after_the_upgrade_does_not_break_the_next_sync() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    store_like_before(&world);
    world.execute(
        "INSERT INTO repos (account_id, github_id, owner, name, visibility)
            VALUES (2, 200, 'owner', 'repo', 'public')",
    );
    let mut recreated = pull(42, "alice").asks("bob");
    recreated.repo.id = 200;
    recreated.id = 2042;
    world.github.open(recreated);

    world.prism.accounts.remove(alice.id).unwrap();
    assert_eq!(world.sync(&bob).await, CycleOutcome::Completed);

    assert_eq!(world.only(Assigned, &bob).id, 2042);
}

#[tokio::test]
async fn the_upgrade_does_not_notify_about_a_request_that_was_opened_already() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    store_like_before(&world);
    world.execute("UPDATE pull_request_viewer_relations SET read_at = unixepoch() - 3600");
    world.github.open(pull(42, "alice").asks("bob"));

    world.sync(&alice).await;
    world.sync(&bob).await;

    assert!(!world.only(Assigned, &bob).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 0);
}

#[tokio::test]
async fn tracked_has_a_shared_pull_request_whichever_account_found_it_first() {
    let (world, alice, bob) = two_accounts().await;
    world.execute("UPDATE repos SET is_tracked = 1 WHERE account_id = 1");

    world
        .github
        .open(pull(44, "carol").asks("alice").asks("bob"));
    world.sync(&bob).await;
    world.sync(&alice).await;

    assert_eq!(world.numbers(Tracked, &alice), [42, 43, 44]);
    assert!(world.numbers(Tracked, &bob).is_empty());
}

#[tokio::test]
async fn a_shared_pull_request_stays_in_tracked_after_a_rename() {
    let (world, alice, bob) = two_accounts().await;
    world.execute("UPDATE repos SET is_tracked = 1 WHERE account_id = 1");

    for number in [42, 43] {
        world
            .github
            .change(number, |pull| pull.repo.name = "renamed".into());
    }
    world.sync(&bob).await;
    assert_eq!(world.numbers(Tracked, &alice), [42]);
    world.sync(&alice).await;
    assert_eq!(world.numbers(Tracked, &alice), [42, 43]);
}

#[tokio::test]
async fn a_mention_is_for_the_account_it_names() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    let mut discussed = pull(42, "carol").involves("alice").involves("bob");
    discussed.comment("carol", "Any thoughts, @bob?");
    world.github.open(discussed);
    world.sync(&alice).await;
    world.sync(&bob).await;

    world
        .github
        .change(42, |pull| pull.comment("carol", "No rush."));
    world.sync(&alice).await;

    assert!(!world.only(Watching, &alice).needs_attention);
    assert!(world.only(Watching, &bob).needs_attention);
}

#[tokio::test]
async fn a_login_in_code_is_not_a_mention() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "carol").involves("alice"));
    world.sync(&alice).await;

    for body in ["Run `npm i @alice/tools` first.", "Any thoughts, @alice?"] {
        assert!(!world.only(Watching, &alice).needs_attention);
        assert_eq!(world.prism.notify_sink.count(), 0);
        world.github.change(42, |pull| pull.comment("bob", body));
        world.sync(&alice).await;
    }

    assert!(world.only(Watching, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 1);
}
