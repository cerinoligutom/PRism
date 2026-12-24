use std::fs;

use tempfile::tempdir;

use super::*;
use crate::model::{Repository, Settings, Signals};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn store_is_send_and_sync() {
    assert_send_sync::<Store>();
}

#[test]
fn a_poisoned_lock_is_recovered() {
    let store = Store::in_memory();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _conn = store.lock();
        panic!("poison the lock");
    }));
    account(&store, "ada");
    assert_eq!(store.accounts().unwrap().len(), 1);
}

#[test]
fn open_creates_the_directory_and_a_private_database() {
    let dir = tempdir().unwrap();
    let nested = dir.path().join("data").join("nested");
    let store = Store::open(&nested).unwrap();
    let path = nested.join("prism-v2.sqlite");
    assert!(path.is_file());
    assert_eq!(store.settings().unwrap(), Settings::default());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}

#[test]
fn pragmas_are_set_and_every_table_is_strict() {
    let dir = tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let conn = raw(&store);
    let journal: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    let foreign_keys: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .unwrap();
    let synchronous: i64 = conn
        .query_row("PRAGMA synchronous", [], |row| row.get(0))
        .unwrap();
    let timeout: i64 = conn
        .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
        .unwrap();
    assert_eq!(journal, "wal");
    assert_eq!(foreign_keys, 1);
    assert_eq!(synchronous, 1);
    assert_eq!(timeout, 5000);

    let mut stmt = conn
        .prepare(
            "SELECT name, sql FROM sqlite_master
              WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
              ORDER BY name",
        )
        .unwrap();
    let tables: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let names: Vec<&str> = tables.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "accounts",
            "asks",
            "bodies",
            "facts_version",
            "history",
            "history_reach",
            "pull_requests",
            "repositories",
            "settings",
            "tracked_repositories",
        ]
    );
    for (name, sql) in tables {
        assert!(sql.contains("STRICT"), "{name} is not STRICT");
    }
}

#[test]
fn reopening_keeps_everything() {
    let dir = tempdir().unwrap();
    let pr = pull_request("PR_1", 1);
    {
        let store = Store::open(dir.path()).unwrap();
        let ada = account(&store, "ada");
        store
            .update_sign_in(
                ada.id,
                Some("https://example.test/ada.png"),
                &["repo".into()],
            )
            .unwrap();
        store
            .save_teams(ada.id, &["acme/platform".into()], 10)
            .unwrap();
        store.finish_sync(ada.id, 20).unwrap();
        store
            .save_settings(Settings {
                recent_days: 12,
                notifications: false,
                ..Settings::default()
            })
            .unwrap();
        store
            .save_repositories(
                ada.id,
                &[Repository {
                    owner: "acme".into(),
                    name: "web".into(),
                    is_private: true,
                    is_tracked: false,
                }],
            )
            .unwrap();
        store.track_repository(ada.id, "acme", "web", true).unwrap();
        store
            .save_fetched(ada.id, &[fetched(pr.clone())], 30)
            .unwrap();
        store
            .save_found(ada.id, &[("PR_1".into(), found(true, false, true))])
            .unwrap();
        store.archive(&[key(ada.id, "PR_1")], 40).unwrap();
        let k = key(ada.id, "PR_1");
        store
            .record_asks(
                &[row(k.clone(), vec![ask("mention", AskKind::Mention)])],
                &HashSet::new(),
                50,
            )
            .unwrap();
        store.mark_seen(&k, &["mention".into()], 60).unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    let ada = store.accounts().unwrap().remove(0);
    assert_eq!(ada.login, "ada");
    assert_eq!(
        ada.avatar_url.as_deref(),
        Some("https://example.test/ada.png")
    );
    assert_eq!(store.settings().unwrap().recent_days, 12);
    assert_eq!(store.repositories(ada.id).unwrap().len(), 1);
    assert_eq!(
        store.tracked_repositories(ada.id).unwrap(),
        vec![("acme".to_string(), "web".to_string())]
    );
    assert_eq!(store.sync_times(ada.id).unwrap().last_synced_at, Some(20));
    assert_eq!(store.sync_times(ada.id).unwrap().teams_checked_at, Some(10));
    let known = store.known(ada.id).unwrap();
    assert_eq!(known.len(), 1);
    assert!(known[0].is_archived);
    assert_eq!(known[0].found, found(true, false, true));
    let (stored, bodies) = store.pull_request(&key(ada.id, "PR_1")).unwrap().unwrap();
    assert_eq!(stored.pull_request, pr);
    assert_eq!(stored.archived_at, Some(40));
    assert_eq!(bodies.description, "<p>description</p>");
    assert_eq!(
        store.marks(ada.id).unwrap()["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );
}

#[test]
fn a_database_from_a_newer_version_is_refused_and_untouched() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prism-v2.sqlite");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE future (value TEXT) STRICT;
             INSERT INTO future VALUES ('keep me');
             PRAGMA user_version = 3;",
        )
        .unwrap();
    }
    let before = fs::read(&path).unwrap();

    let result = Store::open(dir.path());
    match result {
        Err(StoreError::NewerVersion { found, known }) => {
            assert_eq!(found, 3);
            assert_eq!(known, 2);
        }
        Ok(_) => panic!("a newer database must be refused"),
        Err(other) => panic!("expected NewerVersion, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);

    let conn = Connection::open(&path).unwrap();
    let value: String = conn
        .query_row("SELECT value FROM future", [], |row| row.get(0))
        .unwrap();
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(value, "keep me");
    assert_eq!(version, 3);
}

#[test]
fn a_changed_facts_version_drops_documents_and_keeps_choices() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("prism-v2.sqlite");
    let ada_id;
    let pr = pull_request("PR_1", 1);
    {
        let store = Store::open(dir.path()).unwrap();
        let ada = account(&store, "ada");
        ada_id = ada.id;
        store
            .save_fetched(ada.id, &[fetched(pr.clone())], 100)
            .unwrap();
        store
            .save_found(ada.id, &[("PR_1".into(), found(true, true, false))])
            .unwrap();
        let k = key(ada.id, "PR_1");
        store.archive(std::slice::from_ref(&k), 500).unwrap();
        store
            .record_asks(
                &[row(
                    k.clone(),
                    vec![
                        ask("mention", AskKind::Mention),
                        ask("review", AskKind::ReviewRequested),
                    ],
                )],
                &HashSet::new(),
                510,
            )
            .unwrap();
        store.mark_seen(&k, &["mention".into()], 520).unwrap();
        store.mark_done(&k, &["review".into()], 530).unwrap();
    }
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute("UPDATE facts_version SET version = version + 100", [])
            .unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    let known = store.known(ada_id).unwrap();
    assert_eq!(known.len(), 1);
    assert!(known[0].is_archived);
    assert!(!known[0].has_facts);
    assert_eq!(known[0].found, found(true, true, false));
    assert!(store.open_pull_requests().unwrap().is_empty());
    assert!(store.archived_pull_requests().unwrap().is_empty());
    assert_eq!(store.pull_request(&key(ada_id, "PR_1")).unwrap(), None);
    let marks = store.marks(ada_id).unwrap();
    assert_eq!(
        marks["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );
    assert_eq!(
        marks["PR_1"]["review"],
        crate::model::Mark {
            seen: true,
            done: true
        }
    );
    let asks = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(asks.len(), 2);

    {
        let conn = raw(&store);
        let facts: Option<String> = conn
            .query_row(
                "SELECT facts FROM pull_requests WHERE id = 'PR_1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let document: Option<String> = conn
            .query_row(
                "SELECT document FROM bodies WHERE pull_request_id = 'PR_1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM bodies", [], |row| row.get(0))
            .unwrap();
        assert_eq!(facts, None);
        assert_eq!(document, None);
        assert_eq!(rows, 1);
    }

    let mut refetched = pull_request("PR_1", 1);
    refetched.title = "Refetched".into();
    let mut item = fetched(refetched.clone());
    item.bodies.description = "<p>fresh</p>".into();
    store.save_fetched(ada_id, &[item], 700).unwrap();
    let known = store.known(ada_id).unwrap();
    assert!(known[0].has_facts);
    assert!(known[0].is_archived);
    assert_eq!(known[0].found, found(true, true, false));
    let (stored, bodies) = store.pull_request(&key(ada_id, "PR_1")).unwrap().unwrap();
    assert_eq!(stored.pull_request.title, "Refetched");
    assert_eq!(stored.archived_at, Some(500));
    assert_eq!(bodies.description, "<p>fresh</p>");
    assert_eq!(store.marks(ada_id).unwrap().len(), 1);
}

#[test]
fn a_broken_facts_document_counts_as_missing() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_fetched(
            ada.id,
            &[
                fetched(pull_request("PR_good", 1)),
                fetched(pull_request("PR_bad", 2)),
            ],
            100,
        )
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = '{not json' WHERE id = 'PR_bad'",
            [],
        )
        .unwrap();

    let known = store.known(ada.id).unwrap();
    let bad = known.iter().find(|item| item.id == "PR_bad").unwrap();
    assert!(!bad.has_facts);
    assert_eq!(store.pull_request(&key(ada.id, "PR_bad")).unwrap(), None);
    let open = store.open_pull_requests().unwrap();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].pull_request.id, "PR_good");
}
