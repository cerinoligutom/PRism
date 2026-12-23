//! How a sync matches GitHub's repositories to the ones PRism already has.

use prism_lib::dashboard::DashboardView::Authored;
use prism_lib::github::RepoNode;
use prism_lib::repos::store::{list_for_account, set_tracked, upsert_for_account};
use prism_lib::repos::types::RepoSummary;
use prism_lib::sync::CycleOutcome;
use serde_json::json;

use crate::github::pull;
use crate::world::World;

/// Load repositories the way Settings does.
fn load_repositories(world: &World, account_id: i64, repos: &[(i64, &str)]) {
    let nodes: Vec<RepoNode> = repos
        .iter()
        .map(|(id, name)| {
            let owner = json!({ "login": "owner" });
            let node = json!({ "id": id, "name": name, "owner": owner, "visibility": "public" });
            serde_json::from_value(node).unwrap()
        })
        .collect();
    let mut conn = world.prism.db.lock().unwrap();
    upsert_for_account(&mut conn, account_id, &nodes).unwrap();
}

fn repositories(world: &World, account_id: i64) -> Vec<RepoSummary> {
    list_for_account(&world.prism.db.lock().unwrap(), account_id).unwrap()
}

#[tokio::test]
async fn a_repository_loaded_in_settings_still_gets_its_pull_requests() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    load_repositories(&world, 1, &[(101, "other"), (100, "repo")]);
    world.github.open(pull(42, "alice"));

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    assert_eq!(world.numbers(Authored, &alice), [42]);
    let names: Vec<String> = repositories(&world, 1)
        .into_iter()
        .map(|r| r.name)
        .collect();
    assert_eq!(names, ["other", "repo"]);
}

#[tokio::test]
async fn a_renamed_repository_stays_tracked() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    load_repositories(&world, 1, &[(100, "repo")]);
    let before = repositories(&world, 1).remove(0);
    set_tracked(&world.prism.db.lock().unwrap(), before.id, true).unwrap();

    let mut renamed = pull(42, "alice");
    renamed.repo.name = "renamed".into();
    world.github.open(renamed);
    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let expected = RepoSummary {
        name: "renamed".into(),
        is_tracked: true,
        ..before
    };
    assert_eq!(repositories(&world, 1), [expected]);
}

#[tokio::test]
async fn a_repository_recreated_under_the_same_name_does_not_break_the_sync() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world.github.change(42, |pull| {
        pull.repo.id = 200;
        pull.id = 2042;
    });
    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let ids: Vec<i64> = world
        .list(Authored, &alice)
        .iter()
        .map(|pr| pr.id)
        .collect();
    assert_eq!(ids, [2042]);
    assert_eq!(repositories(&world, 1).len(), 1);
}

#[tokio::test]
async fn a_pull_request_that_took_over_a_number_is_not_taken_for_the_one_before() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    // The repository was made again, and somebody else's came to be number 42.
    world.github.change(42, |pull| {
        pull.repo.id = 200;
        pull.id = 2042;
        pull.author = "mallory".into();
        pull.state = "MERGED";
    });
    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let author: String = world.read("SELECT author_login FROM pull_requests WHERE id = 1042");
    assert_eq!(author, "alice");
    assert!(world.numbers(Authored, &alice).is_empty());
}
