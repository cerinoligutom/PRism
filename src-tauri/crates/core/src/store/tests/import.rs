use std::fs;
use std::path::Path;

use rusqlite::params;
use tempfile::tempdir;

use super::*;
use crate::model::Settings;

fn v1_schema(version: i64) -> String {
    let github_id = if version >= 29 {
        "github_id INTEGER,"
    } else {
        ""
    };
    let notify_mention = if version < 27 {
        "notify_on_mention INTEGER NOT NULL DEFAULT 1,"
    } else {
        ""
    };
    let retention = if version >= 23 {
        "notification_retention_max INTEGER NOT NULL DEFAULT 500,"
    } else {
        ""
    };
    format!(
        "
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY,
    label TEXT NOT NULL,
    host TEXT NOT NULL,
    login TEXT NOT NULL,
    scopes TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    expires_at TEXT,
    UNIQUE (host, login)
);
CREATE TABLE repos (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    owner TEXT NOT NULL,
    name TEXT NOT NULL,
    visibility TEXT NOT NULL,
    etag TEXT,
    is_tracked INTEGER NOT NULL DEFAULT 0,
    {github_id}
    UNIQUE (account_id, owner, name)
);
CREATE TABLE app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    notifications_enabled INTEGER NOT NULL DEFAULT 1,
    notify_on_needs_attention INTEGER NOT NULL DEFAULT 1,
    {notify_mention}
    notification_permission_state TEXT NOT NULL DEFAULT 'unprompted',
    sync_interval_seconds INTEGER NOT NULL DEFAULT 300,
    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    last_seen_version TEXT,
    auto_update_enabled INTEGER NOT NULL DEFAULT 0,
    auto_update_interval_seconds INTEGER NOT NULL DEFAULT 21600,
    auto_update_last_check_at INTEGER,
    auto_update_last_failure_message TEXT,
    auto_archive_days INTEGER NOT NULL DEFAULT 30 CHECK (auto_archive_days BETWEEN 0 AND 365),
    {retention}
    UNIQUE (id)
);
INSERT INTO app_settings (id) VALUES (1);
"
    )
}

fn make_v1(path: &Path, version: i64) -> Connection {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(&v1_schema(version)).unwrap();
    conn.pragma_update(None, "user_version", version).unwrap();
    conn
}

fn seed_settings(conn: &Connection, sync_seconds: i64, last_seen: Option<&str>) {
    conn.execute(
        "UPDATE app_settings
            SET notifications_enabled = 0,
                auto_archive_days = 45,
                auto_update_enabled = 1,
                last_seen_version = ?1,
                sync_interval_seconds = ?2
          WHERE id = 1",
        params![last_seen, sync_seconds],
    )
    .unwrap();
}

fn seed_v1(conn: &Connection, sync_seconds: i64, last_seen: Option<&str>) {
    conn.execute_batch(
        "INSERT INTO accounts (id, label, host, login, scopes, created_at) VALUES
            (3, 'Work', 'github.com', 'Ada', 'repo,read:org', 100),
            (5, 'OSS', 'github.com', 'Grace', '', 150),
            (8, 'Other', 'ghe.example.com', 'ada', 'repo', 200);
         INSERT INTO repos (id, account_id, owner, name, visibility, is_tracked) VALUES
            (1, 3, 'acme', 'web', 'private', 1),
            (2, 3, 'acme', 'untracked', 'public', 0),
            (3, 5, 'acme', 'api', 'public', 1),
            (4, 8, 'other', 'repo', 'public', 1);",
    )
    .unwrap();
    seed_settings(conn, sync_seconds, last_seen);
}

fn expected_settings(sync_seconds: i64, last_seen: Option<&str>) -> Settings {
    Settings {
        notifications: false,
        archive_after_days: 45,
        check_for_updates: true,
        last_seen_version: last_seen.map(str::to_string),
        sync_seconds,
        ..Settings::default()
    }
}

#[test]
fn imports_accounts_tracked_repositories_settings_and_the_next_id() {
    for version in [20, 28, 34] {
        let dir = tempdir().unwrap();
        let v1_path = dir.path().join("prism.sqlite");
        {
            let conn = make_v1(&v1_path, version);
            seed_v1(&conn, 900, Some("1.8.2"));
        }
        let before = fs::read(&v1_path).unwrap();

        let store = Store::open(dir.path()).unwrap();
        let accounts = store.accounts().unwrap();
        assert_eq!(accounts.len(), 2, "version {version}");
        assert_eq!(accounts[0].id, 3);
        assert_eq!(accounts[0].login, "Ada");
        assert_eq!(accounts[0].label, "Work");
        assert_eq!(accounts[0].avatar_url, None);
        assert_eq!(
            accounts[0].scopes,
            vec!["repo".to_string(), "read:org".into()]
        );
        assert_eq!(accounts[1].id, 5);
        assert_eq!(accounts[1].login, "Grace");
        assert!(accounts[1].scopes.is_empty());

        assert_eq!(
            store.tracked_repositories(3).unwrap(),
            vec![("acme".to_string(), "web".to_string())]
        );
        assert_eq!(
            store.tracked_repositories(5).unwrap(),
            vec![("acme".to_string(), "api".to_string())]
        );
        assert_eq!(
            store.settings().unwrap(),
            expected_settings(900, Some("1.8.2"))
        );

        let next = store
            .add_account(
                &super::super::NewAccount {
                    login: "linus".into(),
                    label: "New".into(),
                    avatar_url: None,
                    scopes: Vec::new(),
                },
                NOW,
            )
            .unwrap();
        assert_eq!(next.id, 9, "version {version}");
        assert_eq!(store.accounts().unwrap().len(), 3);

        assert_eq!(fs::read(&v1_path).unwrap(), before, "version {version}");
        assert!(dir.path().join("prism-v2.sqlite").exists());
    }
}

/// What version 1 leaves behind when it's killed: its last changes are in the
/// write-ahead log and not in the database file.
#[test]
fn imports_what_only_the_write_ahead_log_of_version_1_has() {
    let running = tempdir().unwrap();
    let conn = make_v1(&running.path().join("prism.sqlite"), 28);
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    seed_v1(&conn, 900, Some("1.8.2"));
    let dir = tempdir().unwrap();
    for name in ["prism.sqlite", "prism.sqlite-wal"] {
        fs::copy(running.path().join(name), dir.path().join(name)).unwrap();
    }

    let store = Store::open(dir.path()).unwrap();

    assert_eq!(store.accounts().unwrap().len(), 2);
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(900, Some("1.8.2"))
    );
}

#[test]
fn the_300_second_version_1_default_becomes_version_2s_default() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 300, None);
    }
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(Settings::default().sync_seconds, None)
    );
    assert_eq!(store.settings().unwrap().sync_seconds, 60);
}

#[test]
fn a_missing_version_1_file_starts_empty() {
    let dir = tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    assert!(store.accounts().unwrap().is_empty());
    assert_eq!(store.settings().unwrap(), Settings::default());
    assert!(dir.path().join("prism-v2.sqlite").exists());
}

#[test]
fn a_broken_version_1_file_starts_empty() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    fs::write(&v1_path, b"this is not a sqlite database").unwrap();
    let before = fs::read(&v1_path).unwrap();

    let store = Store::open(dir.path()).unwrap();
    assert!(store.accounts().unwrap().is_empty());
    assert_eq!(store.settings().unwrap(), Settings::default());
    assert_eq!(fs::read(&v1_path).unwrap(), before);
}

#[test]
fn a_version_1_file_below_user_version_20_is_not_imported() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 19);
        seed_v1(&conn, 900, Some("1.8.2"));
    }
    let store = Store::open(dir.path()).unwrap();
    assert!(store.accounts().unwrap().is_empty());
    assert!(store.tracked_repositories(3).unwrap().is_empty());
    assert_eq!(store.settings().unwrap(), Settings::default());
}

#[test]
fn accounts_on_another_host_are_not_imported_but_reserve_their_id() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 34);
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, scopes, created_at) VALUES
                (8, 'Other', 'ghe.example.com', 'ada', 'repo', 200);
             INSERT INTO repos (id, account_id, owner, name, visibility, is_tracked) VALUES
                (4, 8, 'other', 'repo', 'public', 1);",
        )
        .unwrap();
        seed_settings(&conn, 900, Some("1.8.2"));
    }

    let store = Store::open(dir.path()).unwrap();
    assert!(store.accounts().unwrap().is_empty());
    assert!(store.tracked_repositories(8).unwrap().is_empty());
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(900, Some("1.8.2"))
    );
    let next = store
        .add_account(
            &super::super::NewAccount {
                login: "linus".into(),
                label: "New".into(),
                avatar_url: None,
                scopes: Vec::new(),
            },
            NOW,
        )
        .unwrap();
    assert_eq!(next.id, 9);
}

#[test]
fn version_1_is_not_imported_again_when_the_new_database_already_exists() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 900, Some("1.8.2"));
    }

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 2);
    assert!(store.remove_account(3).unwrap());
    drop(store);

    let reopened = Store::open(dir.path()).unwrap();
    let accounts = reopened.accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].id, 5);
}

#[test]
fn an_empty_version_2_file_still_imports_version_1() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 900, Some("1.8.2"));
    }
    let v2_path = dir.path().join("prism-v2.sqlite");
    fs::write(&v2_path, b"").unwrap();

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 2);
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(900, Some("1.8.2"))
    );
    assert_eq!(
        store.tracked_repositories(3).unwrap(),
        vec![("acme".to_string(), "web".to_string())]
    );
}

#[test]
fn a_version_2_file_with_only_a_database_header_still_imports_version_1() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 34);
        seed_v1(&conn, 900, Some("1.8.2"));
    }
    let v2_path = dir.path().join("prism-v2.sqlite");
    {
        let conn = Connection::open(&v2_path).unwrap();
        conn.execute_batch("CREATE TABLE gone (x INTEGER); DROP TABLE gone;")
            .unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 0);
    }
    assert!(fs::metadata(&v2_path).unwrap().len() > 0);

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 2);
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(900, Some("1.8.2"))
    );
    assert_eq!(
        store.tracked_repositories(5).unwrap(),
        vec![("acme".to_string(), "api".to_string())]
    );
}

#[test]
fn a_missing_version_1_settings_row_only_loses_the_settings() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 900, Some("1.8.2"));
        conn.execute("DELETE FROM app_settings WHERE id = 1", [])
            .unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    let accounts = store.accounts().unwrap();
    assert_eq!(accounts.len(), 2);
    assert_eq!(accounts[0].id, 3);
    assert_eq!(
        store.tracked_repositories(3).unwrap(),
        vec![("acme".to_string(), "web".to_string())]
    );
    assert_eq!(store.settings().unwrap(), Settings::default());
}

#[test]
fn a_missing_version_1_repos_table_only_loses_the_tracked_repositories() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 900, Some("1.8.2"));
        conn.execute_batch("DROP TABLE repos;").unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 2);
    assert_eq!(
        store.settings().unwrap(),
        expected_settings(900, Some("1.8.2"))
    );
    assert!(store.tracked_repositories(3).unwrap().is_empty());
    assert!(store.tracked_repositories(5).unwrap().is_empty());
}

#[test]
fn a_wrong_version_1_setting_type_falls_back_to_defaults_without_losing_accounts() {
    let dir = tempdir().unwrap();
    let v1_path = dir.path().join("prism.sqlite");
    {
        let conn = make_v1(&v1_path, 28);
        seed_v1(&conn, 900, Some("1.8.2"));
        conn.execute_batch("UPDATE app_settings SET notifications_enabled = 'nope';")
            .unwrap();
    }

    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 2);
    assert_eq!(
        store.tracked_repositories(3).unwrap(),
        vec![("acme".to_string(), "web".to_string())]
    );
    assert_eq!(store.settings().unwrap(), Settings::default());
}
