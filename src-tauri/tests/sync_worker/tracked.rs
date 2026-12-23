//! The open pull requests of the repositories an account tracks (issue #489).

use prism_lib::auth::store::Account;
use prism_lib::dashboard::DashboardView::{Archive, Assigned, Authored, Tracked, Watching};
use prism_lib::github::{RepoNode, RepoOwner};
use prism_lib::repos::store::upsert_for_account;
use prism_lib::sync::CycleOutcome;
use prism_lib::triage::query::{count_sidebar_attention, mark_archived};
use serde_json::json;
use wiremock::ResponseTemplate;

use crate::github::{pull, Call, Trouble, LAST_UPDATED};
use crate::world::World;

/// Alice tracks `owner/repo`, which has a pull request of Carol's.
async fn tracking() -> (World, Account) {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    world.track(&alice, 100, "repo");
    world.github.open(pull(50, "carol"));
    (world, alice)
}

/// Alice and Bob both track it, and the pull request is stored under Alice's.
async fn both_tracking() -> (World, Account, Account) {
    let (world, alice) = tracking().await;
    let bob = world.sign_in(2, "bob");
    world.track(&bob, 100, "repo");
    for account in [&alice, &bob] {
        world.sync(account).await;
    }
    (world, alice, bob)
}

/// Open pull requests of Carol's in `owner/repo`. The highest number is the one
/// that was updated last.
fn open_many(world: &World, numbers: std::ops::RangeInclusive<i64>) {
    for number in numbers {
        let mut pull = pull(number, "carol");
        pull.updated_at = LAST_UPDATED + number;
        world.github.open(pull);
    }
}

fn details(calls: &[Call]) -> usize {
    calls
        .iter()
        .filter(|call| matches!(call, Call::Detail(_)))
        .count()
}

#[tokio::test]
async fn tracked_lists_the_open_pull_requests_that_dont_involve_the_account() {
    let (world, alice) = tracking().await;
    world
        .github
        .change(50, |pull| pull.review_thread("bob", "Typo"));
    world.github.open(pull(51, "carol").in_repo(200, "other"));

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    let listed = world.only(Tracked, &alice);
    assert_eq!((listed.number, listed.account_ids), (50, vec![1]));
    assert_eq!(listed.threads.unwrap().unresolved_uninvolved, 1);
    for view in [Authored, Assigned, Watching, Archive] {
        assert!(world.numbers(view, &alice).is_empty(), "{view:?}");
    }
}

#[tokio::test]
async fn a_tracked_pull_request_needs_attention_only_once_it_involves_the_account() {
    let (world, alice) = tracking().await;
    world
        .github
        .change(50, |pull| pull.comment("bob", "Ready for review, @dave."));
    world.sync(&alice).await;
    assert!(!world.only(Tracked, &alice).needs_attention);
    assert_eq!(world.prism.notify_sink.count(), 0);

    world.github.change(50, |pull| {
        pull.comment("bob", "What do you think, @alice?");
        pull.involved.push("alice".into());
    });
    world.sync(&alice).await;

    assert!(world.only(Tracked, &alice).needs_attention);
    assert_eq!(world.numbers(Watching, &alice), [50]);
    assert_eq!(world.prism.notify_sink.count(), 1);
    let sidebar = count_sidebar_attention(&world.prism.db.lock().unwrap(), 1).unwrap();
    assert_eq!((sidebar.tracked, sidebar.watching), (1, 1));
}

#[tokio::test]
async fn a_tracked_pull_request_that_ends_is_removed() {
    for ending in ["MERGED", "CLOSED"] {
        let (world, alice) = tracking().await;
        world.sync(&alice).await;

        world.github.end(50, ending);
        world.sync(&alice).await;

        assert!(world.numbers(Tracked, &alice).is_empty());
        assert!(world.numbers(Archive, &alice).is_empty());
        assert_eq!(world.read::<i64>("SELECT COUNT(*) FROM pull_requests"), 0);
    }
}

#[tokio::test]
async fn a_repository_that_cant_be_listed_keeps_its_pull_requests() {
    for trouble in [Trouble::Unreadable, Trouble::Unavailable] {
        let (world, alice) = tracking().await;
        world.track(&alice, 200, "other");
        world.sync(&alice).await;
        world.github.trouble("repo", trouble);
        world.github.end(50, "MERGED");
        world.github.open(pull(51, "carol").in_repo(200, "other"));

        assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

        assert_eq!(world.numbers(Tracked, &alice), [50, 51], "{trouble:?}");
        let failed = world.activity("repo_failed");
        assert_eq!(failed.len(), 1, "{trouble:?}");
        assert_eq!(failed[0]["level"], "warn");
        assert_eq!(failed[0]["name"], "repo");
        assert_eq!(failed[0]["url"], "https://github.com/owner/repo/pulls");

        world.github.recover();
        world.sync(&alice).await;
        assert_eq!(world.numbers(Tracked, &alice), [51]);
    }
}

#[tokio::test]
async fn a_tracked_pull_request_stays_read_and_stays_archived() {
    let (world, alice) = tracking().await;
    world.github.open(pull(51, "carol"));
    world.sync(&alice).await;
    world.execute(
        "UPDATE pull_request_viewer_relations
            SET read_at = 1, read_pr_updated_at =
                (SELECT updated_at FROM pull_requests WHERE id = pull_request_id)",
    );
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1051).unwrap();

    world
        .github
        .change(51, |pull| pull.comment("carol", "Rebased."));
    world.sync(&alice).await;

    let left = world.only(Tracked, &alice);
    assert_eq!((left.number, left.unread), (50, false));
    assert_eq!(world.numbers(Archive, &alice), [51]);
}

#[tokio::test]
async fn an_archived_pull_request_that_ends_stays_in_the_archive_as_merged() {
    let (world, alice) = tracking().await;
    world.sync(&alice).await;
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1050).unwrap();

    world.github.end(50, "MERGED");
    world.sync(&alice).await;
    assert_eq!(world.only(Archive, &alice).state, "merged");
    world.github.take_calls();

    world.sync(&alice).await;
    assert_eq!(details(&world.github.take_calls()), 0);
    assert_eq!(world.numbers(Archive, &alice), [50]);
}

#[tokio::test]
async fn an_archived_pull_request_past_the_limit_is_looked_up_once() {
    let (world, alice) = tracking().await;
    world.github.hide(50);
    open_many(&world, 1..=200);
    world.sync(&alice).await;
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1001).unwrap();

    open_many(&world, 201..=201);
    for is_first in [true, false] {
        world.github.take_calls();
        world.sync(&alice).await;
        let calls = world.github.take_calls();
        assert_eq!(calls.contains(&Call::Detail(1)), is_first);
        assert_eq!(world.numbers(Archive, &alice), [1]);
    }

    world.github.change(1, |pull| pull.comment("bob", "Ping."));
    world.sync(&alice).await;
    assert_eq!(world.numbers(Archive, &alice), [1]);
    assert!(!world.numbers(Tracked, &alice).contains(&1));
}

#[tokio::test]
async fn a_repository_that_is_renamed_stays_tracked() {
    let (world, alice) = tracking().await;
    world.sync(&alice).await;

    world.github.rename("repo", "renamed");
    world.sync(&alice).await;
    world.github.open(pull(51, "carol").in_repo(100, "renamed"));
    world.github.end(50, "MERGED");
    world.sync(&alice).await;

    let listed = world.only(Tracked, &alice);
    assert_eq!((listed.number, listed.repo.name.as_str()), (51, "renamed"));
}

/// Somebody renames `repo` to `legacy`, and creates another `repo`.
#[tokio::test]
async fn a_repository_whose_name_another_one_takes_stays_tracked() {
    let (world, alice) = tracking().await;
    world.sync(&alice).await;

    world
        .github
        .change(50, |pull| pull.repo.name = "legacy".into());
    world.github.open(pull(51, "carol").in_repo(200, "repo"));
    world.github.trouble("repo (old 1)", Trouble::Unreadable);
    for _ in 0..2 {
        world.sync(&alice).await;
        assert!(world.numbers(Tracked, &alice).is_empty());
    }
    let failed = world.activity("repo_failed");
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["name"], "repo (old 1)");

    // What Settings does with GitHub's list of repositories.
    let renamed = RepoNode {
        id: 100,
        name: "legacy".into(),
        owner: RepoOwner {
            login: "owner".into(),
        },
        visibility: "public".into(),
    };
    upsert_for_account(&mut world.prism.db.lock().unwrap(), 1, &[renamed]).unwrap();
    world.sync(&alice).await;

    assert_eq!(world.numbers(Tracked, &alice), [50]);
}

#[tokio::test]
async fn untracking_a_repository_removes_what_doesnt_involve_the_account() {
    let (world, alice) = tracking().await;
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;
    assert_eq!(world.numbers(Tracked, &alice), [42, 50]);

    world.execute("UPDATE repos SET is_tracked = 0");
    assert!(world.numbers(Tracked, &alice).is_empty());
    world.sync(&alice).await;

    assert_eq!(world.numbers(Authored, &alice), [42]);
    assert_eq!(world.read::<i64>("SELECT COUNT(*) FROM pull_requests"), 1);
}

#[tokio::test]
async fn a_pull_request_that_stops_involving_the_account_stays_in_tracked() {
    let (world, alice) = tracking().await;
    world.github.change(50, |pull| {
        pull.review_requests.push("alice".into());
    });
    world.sync(&alice).await;
    assert_eq!(world.numbers(Assigned, &alice), [50]);
    world.execute("UPDATE pull_request_viewer_relations SET read_at = 1");

    world.github.change(50, |pull| pull.review_requests.clear());
    world.sync(&alice).await;

    assert!(world.numbers(Assigned, &alice).is_empty());
    assert_eq!(world.numbers(Tracked, &alice), [50]);
    let read_at: Option<i64> = world.read("SELECT read_at FROM pull_request_viewer_relations");
    assert_eq!(read_at, Some(1));
}

#[tokio::test]
async fn a_mention_still_needs_attention_after_the_results_left_it_out_once() {
    let (world, alice) = tracking().await;
    world
        .github
        .change(50, |pull| pull.comment("bob", "What do you think, @alice?"));
    for is_found in [true, false, true] {
        world.github.change(50, |pull| {
            pull.involved = if is_found {
                vec!["alice".into()]
            } else {
                Vec::new()
            };
        });
        world.sync(&alice).await;

        assert!(world.only(Tracked, &alice).needs_attention);
        assert_eq!(world.numbers(Watching, &alice).len(), usize::from(is_found));
        assert_eq!(world.prism.notify_sink.count(), 1);
    }
}

#[tokio::test]
async fn one_that_involves_the_account_and_goes_missing_for_a_while_stays_read() {
    let (world, alice) = tracking().await;
    world.github.change(50, |pull| {
        pull.involved.push("alice".into());
        pull.comment("bob", "What do you think, @alice?");
    });
    world.sync(&alice).await;
    world.execute(
        "UPDATE pull_request_viewer_relations
            SET read_at = unixepoch(), read_pr_updated_at = 9999999999,
                general_stream_seen_at = unixepoch()",
    );
    let mut taken_away = None;
    world
        .github
        .change(50, |pull| taken_away = Some(pull.clone()));

    world.github.hide(50);
    world.sync(&alice).await;
    assert!(world.numbers(Tracked, &alice).is_empty());
    world.github.open(taken_away.unwrap());
    world.sync(&alice).await;

    assert!(!world.only(Tracked, &alice).unread);
    assert_eq!(world.prism.notify_sink.count(), 1);
}

#[tokio::test]
async fn two_accounts_can_track_the_same_repository() {
    let (world, alice, bob) = both_tracking().await;

    mark_archived(&world.prism.db.lock().unwrap(), 1, 1050).unwrap();
    assert!(world.numbers(Tracked, &alice).is_empty());
    assert_eq!(world.numbers(Tracked, &bob), [50]);

    world.prism.accounts.remove(alice.id).unwrap();
    assert_eq!(world.numbers(Tracked, &bob), [50]);
}

#[tokio::test]
async fn one_that_ends_is_removed_from_every_account_that_tracks_it() {
    let (world, alice, bob) = both_tracking().await;
    // What a version that didn't know GitHub's ids stored.
    world.execute("UPDATE repos SET github_id = NULL WHERE account_id = 2");

    world.github.end(50, "MERGED");
    for account in [&bob, &alice] {
        world.sync(account).await;
        assert!(world.numbers(Tracked, account).is_empty());
    }
}

/// Bob's sync brings the new name, and nothing in the list that Alice's gets does.
#[tokio::test]
async fn the_last_one_in_a_renamed_repository_is_removed_once_it_ends() {
    let (world, alice, bob) = both_tracking().await;
    world.github.rename("repo", "renamed");
    world.sync(&bob).await;

    world.github.end(50, "MERGED");
    world.sync(&alice).await;

    assert!(world.numbers(Tracked, &alice).is_empty());
}

#[tokio::test]
async fn a_rename_that_another_account_notices_first_leaves_the_archive_alone() {
    let (world, alice) = tracking().await;
    let bob = world.sign_in(2, "bob");
    world.github.open(pull(51, "bob"));
    for account in [&alice, &bob] {
        world.sync(account).await;
    }
    mark_archived(&world.prism.db.lock().unwrap(), 1, 1051).unwrap();

    world.github.rename("repo", "renamed");
    for account in [&bob, &alice] {
        world.sync(account).await;
        assert_eq!(world.numbers(Archive, &alice), [51]);
        assert_eq!(world.numbers(Tracked, &alice), [50]);
    }
}

#[tokio::test]
async fn a_pull_request_that_was_opened_as_another_account_isnt_unread_again() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    let bob = world.sign_in(2, "bob");
    let mut blocked = pull(42, "bob");
    blocked.review("carol", "CHANGES_REQUESTED");
    let reviewed_at = blocked.reviews[0].submitted_at;
    world.github.open(blocked);
    world.sync(&bob).await;
    world.open(&bob, 1042);

    world.track(&alice, 100, "repo");
    world.sync(&alice).await;

    assert!(!world.only(Tracked, &alice).unread);
    let seen_at: Option<i64> = world.read(
        "SELECT changes_requested_seen_at FROM pull_request_viewer_relations WHERE account_id = 1",
    );
    assert_eq!(seen_at, Some(reviewed_at));
}

#[tokio::test]
async fn an_accounts_own_pull_requests_come_first() {
    let (world, alice) = tracking().await;
    world.github.open(pull(42, "alice"));

    world.sync(&alice).await;

    let calls = world.github.take_calls();
    let expected = [
        Call::Search,
        Call::Search,
        Call::Search,
        Call::Detail(42),
        Call::Timeline(42),
        Call::List(1),
        Call::Detail(50),
        Call::Timeline(50),
    ];
    assert_eq!(calls, expected);
    // Once with the account's own pull requests, once with the tracked ones as
    // they're listed, and once with everything.
    assert_eq!(world.prism.emit.count("dashboard://refresh"), 3);
}

#[tokio::test]
async fn a_failure_in_tracked_repositories_doesnt_keep_the_rest_from_being_tidied_up() {
    let (world, alice) = tracking().await;
    world.github.open(pull(42, "alice"));
    world.sync(&alice).await;

    world.github.end(42, "MERGED");
    world.github.fail(Call::List(1), 429);
    let outcome = world.sync(&alice).await;

    assert!(
        matches!(outcome, CycleOutcome::RateLimited { .. }),
        "{outcome:?}"
    );
    assert_eq!(world.numbers(Archive, &alice), [42]);
}

#[tokio::test]
async fn a_sync_without_changes_takes_one_request_for_ten_repositories() {
    let (world, alice) = tracking().await;
    for id in 101..=109 {
        world.track(&alice, id, &format!("repo-{id}"));
    }
    world.sync(&alice).await;
    world.github.take_calls();

    world.sync(&alice).await;

    let quiet = [
        Call::Search,
        Call::Search,
        Call::Search,
        Call::List(10),
        Call::Refresh,
    ];
    assert_eq!(world.github.take_calls(), quiet);
}

#[tokio::test]
async fn one_repository_that_fails_doesnt_take_the_rest_of_its_request_along() {
    let (world, alice) = tracking().await;
    world.track(&alice, 200, "broken");
    world.github.trouble("broken", Trouble::Unavailable);

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);

    assert_eq!(world.numbers(Tracked, &alice), [50]);
    assert_eq!(world.activity("repo_failed").len(), 1);
    assert_eq!(
        world.activity("cycle_completed")[0]["summary"],
        "synced 1 pull request(s), couldn't list 1 repo(s)"
    );
}

#[tokio::test]
async fn nothing_is_removed_if_github_leaves_a_pull_request_out() {
    let (world, alice) = tracking().await;
    world.sync(&alice).await;

    let answer = json!({
        "data": { "repo0": { "pullRequests": {
            "pageInfo": { "hasNextPage": false, "endCursor": null },
            "nodes": [null],
        } } },
        "errors": [{
            "type": "FORBIDDEN",
            "path": ["repo0", "pullRequests", "nodes", 0],
            "message": "Resource not accessible",
        }],
    });
    let answer = ResponseTemplate::new(200).set_body_json(answer);
    world.github.fail_with(Call::List(1), answer);
    world.sync(&alice).await;

    assert_eq!(world.numbers(Tracked, &alice), [50]);
}

#[tokio::test]
async fn a_sync_gives_up_after_five_repositories_in_a_row() {
    for has_its_own in [true, false] {
        let world = World::new().await;
        let alice = world.sign_in(1, "alice");
        if has_its_own {
            world.github.open(pull(42, "alice"));
        }
        for id in 1..=20 {
            let name = format!("repo-{id}");
            world.track(&alice, id, &name);
            world.github.trouble(&name, Trouble::Unavailable);
        }

        let outcome = world.sync(&alice).await;

        assert_eq!(world.activity("repo_failed").len(), 5);
        let phases = world.activity("phase_completed");
        let listing = phases.iter().find(|phase| phase["phase"] == "tracked");
        assert_eq!(
            listing.expect("a listing")["summary"],
            "listed 0 pull request(s) in 20 repo(s), 20 failed"
        );
        // It's only a failure if nothing is up to date.
        let failed = matches!(outcome, CycleOutcome::Failed { .. });
        assert_eq!(failed, !has_its_own, "{outcome:?}");
    }
}

#[tokio::test]
async fn repositories_the_account_cant_read_never_end_the_sync() {
    let world = World::new().await;
    let alice = world.sign_in(1, "alice");
    for id in 1..=20 {
        let name = format!("repo-{id}");
        world.track(&alice, id, &name);
        world.github.trouble(&name, Trouble::Unreadable);
    }

    assert_eq!(world.sync(&alice).await, CycleOutcome::Completed);
}

#[tokio::test]
async fn a_repository_shows_the_200_pull_requests_that_were_updated_last() {
    let (world, alice) = tracking().await;
    world.github.hide(50);
    open_many(&world, 1..=201);

    world.sync(&alice).await;
    let newest: Vec<i64> = (2..=201).collect();
    assert_eq!(world.numbers(Tracked, &alice), newest);

    world.github.change(1, |pull| pull.comment("bob", "Ping."));
    world.sync(&alice).await;
    let numbers = world.numbers(Tracked, &alice);
    assert_eq!((numbers.len(), numbers[0], numbers[1]), (200, 1, 3));
}

#[tokio::test]
async fn a_pull_request_thats_updated_between_two_pages_is_kept() {
    let (world, alice) = tracking().await;
    world.github.hide(50);
    open_many(&world, 1..=60);
    world.sync(&alice).await;

    world.github.between_pages(|pulls| {
        let oldest = pulls.iter_mut().find(|pull| pull.number == 1).unwrap();
        oldest.comment("bob", "Ping.");
    });
    world.sync(&alice).await;

    assert_eq!(world.numbers(Tracked, &alice).len(), 60);
}

#[tokio::test]
async fn a_sync_fetches_100_tracked_pull_requests_at_most() {
    let (world, alice) = tracking().await;
    world.github.hide(50);
    open_many(&world, 1..=130);
    // The dashboard says "not fetched yet" for a row without this.
    let not_fetched = || {
        let rows = world.list(Tracked, &alice);
        rows.iter().filter(|pr| pr.changed_files.is_none()).count()
    };

    world.sync(&alice).await;
    let first = world.github.take_calls();
    assert_eq!((details(&first), not_fetched()), (100, 30));
    assert!(first.contains(&Call::Detail(130)) && !first.contains(&Call::Detail(30)));

    world.sync(&alice).await;
    let second = world.github.take_calls();
    assert_eq!((details(&second), not_fetched()), (30, 0));
    assert!(second.contains(&Call::Detail(30)));
}

#[tokio::test]
async fn a_sync_refreshes_100_tracked_pull_requests_at_most() {
    let (world, alice) = tracking().await;
    world.github.hide(50);
    open_many(&world, 1..=130);
    world.sync(&alice).await;
    world.sync(&alice).await;
    world.github.take_calls();

    world.sync(&alice).await;

    let calls = world.github.take_calls();
    let refreshes = calls.iter().filter(|call| **call == Call::Refresh);
    assert_eq!((details(&calls), refreshes.count()), (0, 4));
}
