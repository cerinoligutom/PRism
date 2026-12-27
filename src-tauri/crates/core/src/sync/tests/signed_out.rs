use std::sync::Arc;

use crate::model::{Account, Settings, SyncPhase};
use crate::sync::Sync;

use super::tasks::{add_fake, build_sync, fakes_map};
use super::{Call, Fake, Fault, Harness, wait_for};

fn single_account(fault: Option<Fault>) -> (Harness, Account, Arc<Fake>, Arc<Sync>) {
    let h = Harness::new();
    let ada = h.account("ada");
    let fakes = fakes_map();
    let fake = Fake::new("ada");
    if let Some(fault) = fault {
        *fake.fail_discover.lock().unwrap() = Some(fault);
    }
    add_fake(&fakes, "ada", Arc::clone(&fake));
    let sync = build_sync(&h, fakes);
    (h, ada, fake, sync)
}

async fn wait_round(sync: &Sync, fake: &Fake, rounds: usize) {
    wait_for(|| {
        fake.count(|call| matches!(call, Call::Discover(_))) == rounds
            && sync
                .statuses()
                .first()
                .is_some_and(|status| status.phase == SyncPhase::Waiting)
    })
    .await;
}

#[tokio::test(start_paused = true)]
async fn a_signed_out_notice_comes_once_and_again_after_a_complete_round() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Unauthorized));
    sync.accounts_changed().await.unwrap();
    wait_round(&sync, &fake, 1).await;
    let notices = h.outlet.notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "ada is signed out");
    assert_eq!(
        notices[0].body,
        "PRism can't look for changes in this account until you sign in again."
    );
    assert_eq!(notices[0].opens, None);

    sync.sync_now();
    wait_round(&sync, &fake, 2).await;
    assert_eq!(h.outlet.notices().len(), 1);

    *fake.fail_discover.lock().unwrap() = Some(Fault::AuthRenewal);
    sync.sync_now();
    wait_round(&sync, &fake, 3).await;
    assert_eq!(h.outlet.notices().len(), 1);

    *fake.fail_discover.lock().unwrap() = Some(Fault::Unauthorized);
    sync.sync_now();
    wait_round(&sync, &fake, 4).await;
    assert_eq!(h.outlet.notices().len(), 1);

    *fake.fail_discover.lock().unwrap() = None;
    sync.sync_now();
    wait_round(&sync, &fake, 5).await;
    assert_eq!(h.outlet.notices().len(), 1);

    *fake.fail_discover.lock().unwrap() = Some(Fault::Unauthorized);
    sync.sync_now();
    wait_round(&sync, &fake, 6).await;
    let notices = h.outlet.notices();
    assert_eq!(notices.len(), 2);
    assert_eq!(notices[1].title, "ada is signed out");
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn no_signed_out_notice_while_notifications_are_off() {
    let (h, ada, fake, sync) = single_account(Some(Fault::Unauthorized));
    h.settings(Settings {
        notifications: false,
        ..Settings::default()
    });
    sync.accounts_changed().await.unwrap();
    wait_round(&sync, &fake, 1).await;
    assert!(h.outlet.notices().is_empty());

    h.settings(Settings::default());
    sync.sync_now();
    wait_round(&sync, &fake, 2).await;
    let notices = h.outlet.notices();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "ada is signed out");
    sync.stop(ada.id).await;
}

#[tokio::test(start_paused = true)]
async fn other_problems_do_not_send_a_signed_out_notice() {
    for fault in [
        Fault::AuthKeychain,
        Fault::Server(502),
        Fault::AuthRenewal,
        Fault::RateLimited(Some(120)),
    ] {
        let (h, ada, fake, sync) = single_account(Some(fault));
        sync.accounts_changed().await.unwrap();
        wait_round(&sync, &fake, 1).await;
        assert!(
            h.outlet.notices().is_empty(),
            "{fault:?}: {:?}",
            h.outlet.notices()
        );
        sync.stop(ada.id).await;
    }
}
