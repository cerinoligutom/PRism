use super::*;
use crate::model::Viewer;

#[test]
fn accounts_keep_their_ids_and_come_back_by_id() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");

    assert_eq!(ada.id, 1);
    assert_eq!(grace.id, 2);
    assert_eq!(store.accounts().unwrap(), vec![ada.clone(), grace.clone()]);
    assert_eq!(store.account(1).unwrap(), Some(ada.clone()));
    assert_eq!(store.account(99).unwrap(), None);
}

#[test]
fn account_by_login_ignores_case() {
    let store = Store::in_memory();
    let ada = account(&store, "Ada");
    assert_eq!(store.account_by_login("ada").unwrap(), Some(ada.clone()));
    assert_eq!(store.account_by_login("ADA").unwrap(), Some(ada));
    assert_eq!(store.account_by_login("missing").unwrap(), None);
}

#[test]
fn adding_the_same_login_in_another_case_is_a_duplicate() {
    let store = Store::in_memory();
    account(&store, "Ada");
    let err = store
        .add_account(
            &super::super::NewAccount {
                login: "aDA".into(),
                label: "Again".into(),
                avatar_url: None,
                scopes: Vec::new(),
            },
            NOW,
        )
        .unwrap_err();
    assert!(matches!(err, StoreError::Duplicate));
}

#[test]
fn adding_an_account_keeps_its_fields() {
    let store = Store::in_memory();
    let new = super::super::NewAccount {
        login: "ada".into(),
        label: "Work \"home\" 100% café".into(),
        avatar_url: Some("https://example.test/avatar.png".into()),
        scopes: vec!["repo".into(), "read:org".into()],
    };
    let created = store.add_account(&new, 42).unwrap();

    assert_eq!(created.login, new.login);
    assert_eq!(created.label, new.label);
    assert_eq!(created.avatar_url, new.avatar_url);
    assert_eq!(created.scopes, new.scopes);
    assert_eq!(created.id, 1);
    assert_eq!(store.account(created.id).unwrap(), Some(created));
}

#[test]
fn update_sign_in_changes_only_avatar_and_scopes() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");

    let updated = store
        .update_sign_in(
            ada.id,
            Some("https://example.test/new.png"),
            &["repo".into(), "gist".into()],
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        updated.avatar_url.as_deref(),
        Some("https://example.test/new.png")
    );
    assert_eq!(updated.scopes, vec!["repo".to_string(), "gist".into()]);
    assert_eq!(updated.login, ada.login);
    assert_eq!(updated.label, ada.label);

    let cleared = store.update_sign_in(ada.id, None, &[]).unwrap().unwrap();
    assert_eq!(cleared.avatar_url, None);
    assert!(cleared.scopes.is_empty());
    assert_eq!(store.update_sign_in(99, None, &[]).unwrap(), None);
}

#[test]
fn rename_account_returns_the_new_label_and_none_when_missing() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let renamed = store
        .rename_account(ada.id, "Client work")
        .unwrap()
        .unwrap();
    assert_eq!(renamed.label, "Client work");
    assert_eq!(store.account(ada.id).unwrap().unwrap().label, "Client work");
    assert_eq!(store.rename_account(99, "Nope").unwrap(), None);
}

fn viewer_account(store: &Store, login: &str, label: &str, avatar: Option<&str>) -> Account {
    store
        .add_account(
            &super::super::NewAccount {
                login: login.into(),
                label: label.into(),
                avatar_url: avatar.map(str::to_string),
                scopes: vec!["repo".into()],
            },
            NOW,
        )
        .unwrap()
}

#[test]
fn save_viewer_changes_a_new_login_and_a_default_label() {
    let store = Store::in_memory();
    let ada = viewer_account(&store, "ada", "ada", None);

    assert!(
        store
            .save_viewer(ada.id, "ada-renamed", Some("https://example.test/ada.png"))
            .unwrap()
    );

    let saved = store.account(ada.id).unwrap().unwrap();
    assert_eq!(saved.login, "ada-renamed");
    assert_eq!(saved.label, "ada-renamed");
    assert_eq!(
        saved.avatar_url.as_deref(),
        Some("https://example.test/ada.png")
    );
}

#[test]
fn save_viewer_changes_only_the_picture() {
    let store = Store::in_memory();
    let ada = viewer_account(&store, "ada", "ada", Some("https://example.test/old.png"));

    assert!(
        store
            .save_viewer(ada.id, "ada", Some("https://example.test/new.png"))
            .unwrap()
    );

    let saved = store.account(ada.id).unwrap().unwrap();
    assert_eq!(saved.login, "ada");
    assert_eq!(saved.label, "ada");
    assert_eq!(
        saved.avatar_url.as_deref(),
        Some("https://example.test/new.png")
    );
}

#[test]
fn save_viewer_with_the_same_values_again_writes_nothing() {
    let store = Store::in_memory();
    let ada = viewer_account(&store, "ada", "ada", Some("https://example.test/ada.png"));
    let before_account = store.account(ada.id).unwrap().unwrap();
    let before = total_changes(&store);

    assert!(
        !store
            .save_viewer(ada.id, "ada", Some("https://example.test/ada.png"))
            .unwrap()
    );

    assert_eq!(total_changes(&store), before);
    assert_eq!(store.account(ada.id).unwrap().unwrap(), before_account);
}

#[test]
fn save_viewer_refuses_a_login_another_account_has() {
    let store = Store::in_memory();
    viewer_account(&store, "ada", "ada", None);
    let grace = viewer_account(
        &store,
        "grace",
        "Work",
        Some("https://example.test/old.png"),
    );
    let before = total_changes(&store);

    assert!(
        !store
            .save_viewer(grace.id, "ADA", Some("https://example.test/new.png"))
            .unwrap()
    );

    assert_eq!(total_changes(&store), before);
    let saved = store.account(grace.id).unwrap().unwrap();
    assert_eq!(saved.login, "grace");
    assert_eq!(saved.label, "Work");
    assert_eq!(
        saved.avatar_url.as_deref(),
        Some("https://example.test/old.png")
    );
}

#[test]
fn save_viewer_keeps_a_chosen_label() {
    let store = Store::in_memory();
    let ada = viewer_account(&store, "ada", "Work", None);

    assert!(store.save_viewer(ada.id, "ada-new", None).unwrap());

    let saved = store.account(ada.id).unwrap().unwrap();
    assert_eq!(saved.login, "ada-new");
    assert_eq!(saved.label, "Work");
}

#[test]
fn save_viewer_returns_false_for_a_missing_account() {
    let store = Store::in_memory();
    let before = total_changes(&store);

    assert!(!store.save_viewer(99, "ada", None).unwrap());

    assert_eq!(total_changes(&store), before);
}

#[test]
fn removing_an_account_reports_whether_it_existed() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    assert!(store.remove_account(ada.id).unwrap());
    assert!(!store.remove_account(ada.id).unwrap());
    assert!(store.accounts().unwrap().is_empty());
}

#[test]
fn removing_an_account_removes_everything_of_that_account() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    store
        .save_repositories(
            ada.id,
            &[crate::model::Repository {
                owner: "acme".into(),
                name: "web".into(),
                is_private: false,
                is_tracked: false,
            }],
        )
        .unwrap();
    store.track_repository(ada.id, "acme", "web", true).unwrap();
    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_1", 1))], 100)
        .unwrap();
    store
        .save_fetched(grace.id, &[fetched(pull_request("PR_2", 2))], 100)
        .unwrap();
    store
        .record_asks(
            &[row(key(ada.id, "PR_1"), vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            110,
        )
        .unwrap();

    assert!(store.remove_account(ada.id).unwrap());
    assert_eq!(store.accounts().unwrap().len(), 1);
    assert!(store.repositories(ada.id).unwrap().is_empty());
    assert!(store.tracked_repositories(ada.id).unwrap().is_empty());
    assert!(store.known(ada.id).unwrap().is_empty());
    assert!(store.marks(ada.id).unwrap().is_empty());
    assert_eq!(store.known(grace.id).unwrap().len(), 1);
    let bodies: i64 = raw(&store)
        .query_row("SELECT COUNT(*) FROM bodies", [], |row| row.get(0))
        .unwrap();
    assert_eq!(bodies, 1);
    let asks: i64 = raw(&store)
        .query_row("SELECT COUNT(*) FROM asks", [], |row| row.get(0))
        .unwrap();
    assert_eq!(asks, 0);
}

#[test]
fn account_ids_are_never_reused() {
    let store = Store::in_memory();
    let first = account(&store, "ada");
    assert!(store.remove_account(first.id).unwrap());
    let second = account(&store, "grace");
    assert!(second.id > first.id);
}

#[test]
fn viewer_returns_login_and_teams() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    assert_eq!(
        store.viewer(ada.id).unwrap(),
        Some(Viewer {
            login: "ada".into(),
            teams: Vec::new(),
        })
    );

    store
        .save_teams(ada.id, &["acme/platform".into(), "acme/design".into()], 50)
        .unwrap();
    assert_eq!(
        store.viewer(ada.id).unwrap(),
        Some(Viewer {
            login: "ada".into(),
            teams: vec!["acme/platform".into(), "acme/design".into()],
        })
    );
    assert_eq!(store.viewer(99).unwrap(), None);
}

#[test]
fn sync_times_are_null_until_recorded() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    assert_eq!(
        store.sync_times(ada.id).unwrap(),
        super::super::SyncTimes {
            last_synced_at: None,
            teams_checked_at: None,
        }
    );
    assert_eq!(
        store.sync_times(99).unwrap(),
        super::super::SyncTimes {
            last_synced_at: None,
            teams_checked_at: None,
        }
    );

    store
        .save_teams(ada.id, &["acme/platform".into()], 20)
        .unwrap();
    store.finish_sync(ada.id, 30).unwrap();
    assert_eq!(
        store.sync_times(ada.id).unwrap(),
        super::super::SyncTimes {
            last_synced_at: Some(30),
            teams_checked_at: Some(20),
        }
    );
}

#[test]
fn saving_teams_for_a_missing_account_is_a_no_op() {
    let store = Store::in_memory();
    store.save_teams(99, &["acme/platform".into()], 20).unwrap();
    store.finish_sync(99, 30).unwrap();
    assert_eq!(
        store.sync_times(99).unwrap(),
        super::super::SyncTimes {
            last_synced_at: None,
            teams_checked_at: None,
        }
    );
}
