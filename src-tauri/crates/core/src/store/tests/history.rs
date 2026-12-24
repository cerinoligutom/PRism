use rusqlite::Connection;
use tempfile::tempdir;

use super::*;
use crate::model::PastPullRequest;
use crate::store::Reach;
use crate::testing::past_pull_request;

fn past(id: &str, updated_at: Timestamp) -> PastPullRequest {
    PastPullRequest {
        updated_at,
        ..past_pull_request(id, "ada", true)
    }
}

fn ids(items: &[PastPullRequest]) -> Vec<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

#[test]
fn a_database_with_only_step_one_gets_history_and_keeps_its_data() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prism-v2.sqlite");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(crate::store::SCHEMA).unwrap();
        conn.execute(
            "INSERT INTO facts_version (id, version) VALUES (1, ?1)",
            [crate::store::FACTS_VERSION],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO accounts
                (login, label, avatar_url, scopes, teams, teams_checked_at, last_synced_at, created_at)
             VALUES ('ada', 'Work', NULL, '[\"repo\"]', '[]', NULL, NULL, 1000)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO pull_requests
                (account_id, id, owner, repo, number, title, state, updated_at,
                 archived_at, found, facts, fetched_at)
             VALUES (1, 'PR_1', 'acme', 'web', 1, 'Add a thing', 'open', 1000,
                     NULL, '{}', NULL, 1000)",
            [],
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 1);
    let known = store.known(1).unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].id, "PR_1");
    assert_eq!(known[0].owner, "acme");
    assert_eq!(store.history_reach(1).unwrap(), None);
    store.save_history(1, &[past("PR_1", 100)]).unwrap();
    assert_eq!(store.history(None, 0).unwrap().len(), 1);
}

#[test]
fn saving_replaces_what_is_there_and_keeps_everything_else() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_history(ada.id, &[past("PR_1", 100), past("PR_2", 200)])
        .unwrap();
    let changed = PastPullRequest {
        title: "Changed".into(),
        updated_at: 300,
        ..past_pull_request("PR_1", "ada", true)
    };
    store
        .save_history(ada.id, &[changed.clone(), past("PR_3", 400)])
        .unwrap();

    let stored = store.history(Some(ada.id), 0).unwrap();
    assert_eq!(ids(&stored), vec!["PR_1", "PR_2", "PR_3"]);
    assert_eq!(stored[0], changed);
    assert_eq!(stored[1].updated_at, 200);
    let versions = store.history_versions(ada.id).unwrap();
    assert_eq!(versions.get("PR_1"), Some(&300));
    assert_eq!(versions.get("PR_2"), Some(&200));
    assert_eq!(versions.get("PR_3"), Some(&400));
    assert_eq!(versions.len(), 3);
}

#[test]
fn history_reads_by_time_and_by_account_lowest_first() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let ben = account(&store, "ben");
    store
        .save_history(ada.id, &[past("PR_2", 200), past("PR_1", 100)])
        .unwrap();
    store
        .save_history(ben.id, &[past("PR_3", 300), past("PR_4", 50)])
        .unwrap();

    assert_eq!(
        ids(&store.history(Some(ada.id), 0).unwrap()),
        vec!["PR_1", "PR_2"]
    );
    assert_eq!(
        ids(&store.history(Some(ada.id), 200).unwrap()),
        vec!["PR_2"]
    );
    assert_eq!(
        ids(&store.history(Some(ada.id), 201).unwrap()),
        Vec::<&str>::new()
    );
    assert_eq!(
        ids(&store.history(None, 100).unwrap()),
        vec!["PR_1", "PR_2", "PR_3"]
    );
    assert_eq!(
        ids(&store.history(None, 0).unwrap()),
        vec!["PR_1", "PR_2", "PR_3", "PR_4"]
    );
}

#[test]
fn a_broken_history_document_is_left_out() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_history(ada.id, &[past("PR_good", 100), past("PR_bad", 200)])
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE history SET document = '{not json' WHERE id = 'PR_bad'",
            [],
        )
        .unwrap();
    assert_eq!(
        ids(&store.history(Some(ada.id), 0).unwrap()),
        vec!["PR_good"]
    );
}

#[test]
fn removing_an_account_removes_its_history_and_reach() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let ben = account(&store, "ben");
    store.save_history(ada.id, &[past("PR_1", 100)]).unwrap();
    store.save_history(ben.id, &[past("PR_2", 100)]).unwrap();
    store
        .save_history_reach(
            ada.id,
            Reach {
                known_since: 50,
                refreshed_at: 80,
                left_out_since: None,
            },
        )
        .unwrap();
    store
        .save_history_reach(
            ben.id,
            Reach {
                known_since: 40,
                refreshed_at: 90,
                left_out_since: Some(60),
            },
        )
        .unwrap();

    store.remove_account(ada.id).unwrap();

    assert!(store.history(Some(ada.id), 0).unwrap().is_empty());
    assert_eq!(store.history_reach(ada.id).unwrap(), None);
    assert_eq!(store.history_versions(ada.id).unwrap().len(), 0);
    assert_eq!(ids(&store.history(None, 0).unwrap()), vec!["PR_2"]);
    assert_eq!(
        store.history_reach(ben.id).unwrap(),
        Some(Reach {
            known_since: 40,
            refreshed_at: 90,
            left_out_since: Some(60),
        })
    );
}

#[test]
fn another_facts_version_empties_history_and_reach() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prism-v2.sqlite");
    let ada_id;
    {
        let store = Store::open(dir.path()).unwrap();
        let ada = account(&store, "ada");
        ada_id = ada.id;
        store.save_history(ada.id, &[past("PR_1", 100)]).unwrap();
        store
            .save_history_reach(
                ada.id,
                Reach {
                    known_since: 50,
                    refreshed_at: 80,
                    left_out_since: None,
                },
            )
            .unwrap();
    }
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute("UPDATE facts_version SET version = version + 100", [])
            .unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 1);
    assert!(store.history(None, 0).unwrap().is_empty());
    assert_eq!(store.history_versions(ada_id).unwrap().len(), 0);
    assert_eq!(store.history_reach(ada_id).unwrap(), None);
    let rows: i64 = raw(&store)
        .query_row("SELECT COUNT(*) FROM history_reach", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 0);
}

#[test]
fn reopened_database_keeps_history_and_reach() {
    let dir = tempdir().unwrap();
    let item = past("PR_1", 100);
    {
        let store = Store::open(dir.path()).unwrap();
        let ada = account(&store, "ada");
        store
            .save_history(ada.id, std::slice::from_ref(&item))
            .unwrap();
        store
            .save_history_reach(
                ada.id,
                Reach {
                    known_since: 50,
                    refreshed_at: 80,
                    left_out_since: None,
                },
            )
            .unwrap();
    }
    let store = Store::open(dir.path()).unwrap();
    let ada = store.accounts().unwrap().remove(0);
    assert_eq!(store.history(Some(ada.id), 0).unwrap(), vec![item]);
    assert_eq!(
        store.history_reach(ada.id).unwrap(),
        Some(Reach {
            known_since: 50,
            refreshed_at: 80,
            left_out_since: None,
        })
    );
}
