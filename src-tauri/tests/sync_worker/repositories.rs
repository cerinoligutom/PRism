//! How a sync matches GitHub's repositories to the ones PRism already has.

use prism_lib::dashboard::DashboardView::{Archive, Authored};
use prism_lib::github::RepoNode;
use prism_lib::repos::store::{list_for_account, set_tracked, upsert_for_account};
use prism_lib::repos::types::RepoSummary;
use prism_lib::sync::CycleOutcome;
use prism_lib::triage::query::mark_archived;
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

/// The names of the account's repositories, and whether it tracks them.
fn names(world: &World, account_id: i64) -> Vec<(String, bool)> {
    let repos = repositories(world, account_id).into_iter();
    repos.map(|repo| (repo.name, repo.is_tracked)).collect()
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
async fn a_repository_recreated_under_the_same_name_is_a_new_one() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1042).unwrap();

    world.github.change(42, |pull| {
        pull.repo.id = 200;
        pull.id = 2042;
    });
    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    assert_eq!(world.only(Authored, &alice).id, 2042);
    assert_eq!(world.only(Archive, &alice).id, 1042);
    let expected = [("repo".into(), false), ("repo (old 1)".into(), false)];
    assert_eq!(names(&world, 1), expected);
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

/// Somebody renames `repo` to `legacy`, and then `next` to `repo`.
#[tokio::test]
async fn a_repository_that_takes_over_a_name_costs_the_other_one_nothing() {
    for was_known in [true, false] {
        let world = World::new().await;
        let alice = world.sign_in(1, "alice");
        let mut next = pull(41, "alice");
        next.repo.id = 200;
        next.repo.name = "next".into();
        world.github.open(pull(42, "alice"));
        if was_known {
            world.github.open(next.clone());
        }
        world.sync(&alice).await;
        mark_archived(&world.prism.db.lock().unwrap(), 1, 1042).unwrap();
        world.execute("UPDATE repos SET is_tracked = 1 WHERE name = 'repo'");

        world
            .github
            .change(42, |pull| pull.repo.name = "legacy".into());
        next.repo.name = "repo".into();
        world.github.hide(41);
        world.github.open(next);
        assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

        assert_eq!(world.numbers(Archive, &alice), [42], "{was_known}");
        let expected = [("legacy".into(), true), ("repo".into(), false)];
        assert_eq!(names(&world, 1), expected, "{was_known}");
    }
}
