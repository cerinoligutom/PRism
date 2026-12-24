use super::*;
use crate::model::{Repository, Settings};

#[test]
fn settings_default_when_there_are_none() {
    let store = Store::in_memory();
    assert_eq!(store.settings().unwrap(), Settings::default());
}

#[test]
fn saved_settings_are_checked_and_stored() {
    let store = Store::in_memory();
    let saved = store
        .save_settings(Settings {
            recent_days: -5,
            archive_after_days: 900,
            sync_seconds: 1,
            notifications: false,
            ..Settings::default()
        })
        .unwrap();

    assert_eq!(saved.recent_days, 0);
    assert_eq!(saved.archive_after_days, 365);
    assert_eq!(saved.sync_seconds, 30);
    assert!(!saved.notifications);
    assert_eq!(store.settings().unwrap(), saved);
}

#[test]
fn settings_that_cannot_be_read_fall_back_to_defaults() {
    let store = Store::in_memory();
    raw(&store)
        .execute(
            "INSERT INTO settings (id, document) VALUES (1, '{not json')",
            [],
        )
        .unwrap();
    assert_eq!(store.settings().unwrap(), Settings::default());
}

#[test]
fn saving_settings_twice_keeps_one_row() {
    let store = Store::in_memory();
    store
        .save_settings(Settings {
            recent_days: 7,
            ..Settings::default()
        })
        .unwrap();
    let second = store
        .save_settings(Settings {
            recent_days: 9,
            ..Settings::default()
        })
        .unwrap();
    assert_eq!(store.settings().unwrap(), second);
    let rows: i64 = raw(&store)
        .query_row("SELECT COUNT(*) FROM settings", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 1);
}

#[test]
fn repositories_replace_the_github_list_and_ignore_is_tracked() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");

    let listed = vec![
        Repository {
            owner: "acme".into(),
            name: "web".into(),
            is_private: false,
            is_tracked: true,
        },
        Repository {
            owner: "acme".into(),
            name: "api".into(),
            is_private: true,
            is_tracked: true,
        },
    ];
    store.save_repositories(ada.id, &listed).unwrap();
    assert_eq!(
        store.repositories(ada.id).unwrap(),
        vec![
            Repository {
                owner: "acme".into(),
                name: "api".into(),
                is_private: true,
                is_tracked: false,
            },
            Repository {
                owner: "acme".into(),
                name: "web".into(),
                is_private: false,
                is_tracked: false,
            },
        ]
    );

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
    assert_eq!(
        store.repositories(ada.id).unwrap(),
        vec![Repository {
            owner: "acme".into(),
            name: "web".into(),
            is_private: true,
            is_tracked: false,
        }]
    );
}

#[test]
fn tracked_repositories_include_ones_github_did_not_list() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_repositories(
            ada.id,
            &[Repository {
                owner: "acme".into(),
                name: "web".into(),
                is_private: false,
                is_tracked: false,
            }],
        )
        .unwrap();
    store.track_repository(ada.id, "acme", "web", true).unwrap();
    store.track_repository(ada.id, "acme", "api", true).unwrap();

    assert_eq!(
        store.repositories(ada.id).unwrap(),
        vec![
            Repository {
                owner: "acme".into(),
                name: "api".into(),
                is_private: false,
                is_tracked: true,
            },
            Repository {
                owner: "acme".into(),
                name: "web".into(),
                is_private: false,
                is_tracked: true,
            },
        ]
    );
    assert_eq!(
        store.tracked_repositories(ada.id).unwrap(),
        vec![
            ("acme".to_string(), "api".to_string()),
            ("acme".to_string(), "web".to_string()),
        ]
    );

    store
        .track_repository(ada.id, "acme", "api", false)
        .unwrap();
    assert_eq!(
        store.tracked_repositories(ada.id).unwrap(),
        vec![("acme".to_string(), "web".to_string())]
    );
}

#[test]
fn tracking_is_unique_without_regard_to_case() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store.track_repository(ada.id, "Acme", "Web", true).unwrap();
    store.track_repository(ada.id, "acme", "web", true).unwrap();
    assert_eq!(
        store.tracked_repositories(ada.id).unwrap(),
        vec![("Acme".to_string(), "Web".to_string())]
    );

    store
        .save_repositories(
            ada.id,
            &[Repository {
                owner: "ACME".into(),
                name: "WEB".into(),
                is_private: false,
                is_tracked: false,
            }],
        )
        .unwrap();
    assert_eq!(
        store.repositories(ada.id).unwrap(),
        vec![Repository {
            owner: "ACME".into(),
            name: "WEB".into(),
            is_private: false,
            is_tracked: true,
        }]
    );

    store
        .track_repository(ada.id, "ACME", "WEB", false)
        .unwrap();
    assert!(store.tracked_repositories(ada.id).unwrap().is_empty());
}

#[test]
fn untracking_removes_the_mark_and_forgets_only_tracked_pull_requests() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store.track_repository(ada.id, "Acme", "Web", true).unwrap();
    let mut involved = pull_request("PR_1", 1);
    involved.title = "Involved".into();
    let mut tracked_only = pull_request("PR_2", 2);
    tracked_only.title = "Tracked only".into();
    let mut other = pull_request("PR_3", 3);
    other.owner = "acme".into();
    other.repo = "other".into();
    store
        .save_fetched(
            ada.id,
            &[fetched(involved), fetched(tracked_only), fetched(other)],
            NOW,
        )
        .unwrap();
    store
        .save_found(
            ada.id,
            &[
                ("PR_1".into(), found(true, false, true)),
                ("PR_2".into(), found(false, false, true)),
                ("PR_3".into(), found(false, false, true)),
            ],
        )
        .unwrap();
    store
        .record_asks(
            &[row(key(ada.id, "PR_2"), vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            NOW,
        )
        .unwrap();

    store
        .track_repository(ada.id, "ACME", "WEB", false)
        .unwrap();

    assert!(store.tracked_repositories(ada.id).unwrap().is_empty());
    let known = store.known(ada.id).unwrap();
    assert_eq!(known.len(), 2);
    assert_eq!(known[0].id, "PR_1");
    assert_eq!(known[0].found, found(true, false, false));
    assert_eq!(known[1].id, "PR_3");
    assert_eq!(known[1].found, found(false, false, true));
    assert!(store.pull_request(&key(ada.id, "PR_2")).unwrap().is_none());
    let bodies: i64 = raw(&store)
        .query_row(
            "SELECT COUNT(*) FROM bodies WHERE pull_request_id = 'PR_2'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(bodies, 0);
    let asks: i64 = raw(&store)
        .query_row(
            "SELECT COUNT(*) FROM asks WHERE pull_request_id = 'PR_2'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(asks, 0);
}

#[test]
fn repository_names_with_quotes_percent_and_non_ascii_round_trip() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let names = [
        ("acme", "100% \"quoted\" \\ path"),
        ("café", "naïve-é"),
        ("100%_org", "a'b"),
    ];
    let repositories: Vec<Repository> = names
        .iter()
        .map(|(owner, name)| Repository {
            owner: (*owner).into(),
            name: (*name).into(),
            is_private: false,
            is_tracked: false,
        })
        .collect();
    store.save_repositories(ada.id, &repositories).unwrap();
    for (owner, name) in names {
        store.track_repository(ada.id, owner, name, true).unwrap();
    }
    let read = store.repositories(ada.id).unwrap();
    assert_eq!(read.len(), names.len());
    for (owner, name) in names {
        assert!(
            read.iter()
                .any(|repo| repo.owner == owner && repo.name == name && repo.is_tracked)
        );
        assert!(
            store
                .tracked_repositories(ada.id)
                .unwrap()
                .contains(&(owner.to_string(), name.to_string()))
        );
        store.track_repository(ada.id, owner, name, false).unwrap();
    }
    assert!(store.tracked_repositories(ada.id).unwrap().is_empty());
}

#[test]
fn repositories_are_per_account() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    store
        .save_repositories(
            ada.id,
            &[Repository {
                owner: "acme".into(),
                name: "web".into(),
                is_private: false,
                is_tracked: false,
            }],
        )
        .unwrap();
    assert!(store.repositories(grace.id).unwrap().is_empty());
    assert!(store.repositories(99).unwrap().is_empty());
}
