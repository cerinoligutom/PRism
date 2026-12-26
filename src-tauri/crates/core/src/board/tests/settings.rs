use std::sync::Arc;

use crate::auth::keychain::MockKeychain;
use crate::auth::oauth::OAuthClient;
use crate::model::Settings;
use crate::prism::{GitHubAddresses, Parts, Prism};

use super::*;

#[test]
fn an_old_window_does_not_take_the_keeps_running_flag_back() {
    let harness = Harness::new();
    harness
        .board
        .save_settings(Settings {
            told_it_keeps_running: true,
            ..Settings::default()
        })
        .unwrap();

    let saved = harness
        .board
        .save_settings(Settings {
            told_it_keeps_running: false,
            recent_days: 7,
            ..Settings::default()
        })
        .unwrap();

    assert!(saved.told_it_keeps_running);
    assert_eq!(saved.recent_days, 7);
    assert!(harness.store.settings().unwrap().told_it_keeps_running);
}

#[test]
fn telling_it_keeps_running_is_once_and_needs_notifications() {
    let harness = Harness::new();
    harness
        .board
        .save_settings(Settings {
            notifications: false,
            ..Settings::default()
        })
        .unwrap();
    harness.outlet.take();

    assert!(!harness.board.tell_it_keeps_running().unwrap());
    assert!(!harness.store.settings().unwrap().told_it_keeps_running);
    assert!(harness.outlet.take().is_empty());

    harness
        .board
        .save_settings(Settings {
            notifications: true,
            ..Settings::default()
        })
        .unwrap();
    harness.outlet.take();

    assert!(harness.board.tell_it_keeps_running().unwrap());
    assert!(harness.store.settings().unwrap().told_it_keeps_running);
    assert!(harness.outlet.take().is_empty());
    assert!(!harness.board.tell_it_keeps_running().unwrap());
}

#[tokio::test]
async fn prism_tell_it_keeps_running_uses_the_board() {
    let dir = tempfile::tempdir().unwrap();
    let outlet = Arc::new(RecordingOutlet::default());
    let clock: Clock = Arc::new(|| BASE);
    let parts = Parts {
        directory: dir.path().to_path_buf(),
        keychain: Arc::new(MockKeychain::new()),
        oauth: OAuthClient::new("test-client", "http://127.0.0.1:1", "http://127.0.0.1:1").unwrap(),
        outlet,
        clock,
        runtime: tokio::runtime::Handle::current(),
        github: GitHubAddresses::github(),
    };

    let prism = Prism::open(parts).unwrap();

    assert!(prism.tell_it_keeps_running().await);
    assert!(!prism.tell_it_keeps_running().await);
    assert!(prism.get_settings().await.unwrap().told_it_keeps_running);
}
