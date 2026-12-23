//! Which changes on GitHub reach PRism, and after how many syncs.

use prism_lib::dashboard::DashboardView::Authored;
use prism_lib::sync::CycleOutcome;

use crate::github::{pull, Call};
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
