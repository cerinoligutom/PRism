//! Two accounts that share a repository.

use prism_lib::auth::store::Account;
use prism_lib::dashboard::DashboardView::{Assigned, Authored};
use prism_lib::sync::CycleOutcome;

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
