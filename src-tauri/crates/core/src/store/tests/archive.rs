use super::*;
use crate::model::State;

const DAY: i64 = 86_400;

fn save_pr(store: &Store, account: AccountId, id: &str, state: State, updated_at: Timestamp) {
    let mut pr = pull_request(id, 1);
    pr.state = state;
    pr.updated_at = updated_at;
    store.save_fetched(account, &[fetched(pr)], 0).unwrap();
}

fn archived_at(store: &Store, account: AccountId, id: &str) -> Option<Timestamp> {
    store
        .pull_request(&key(account, id))
        .unwrap()
        .unwrap()
        .0
        .archived_at
}

#[test]
fn archive_keeps_an_earlier_time_and_unarchive_clears_it() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_1", State::Open, 100);
    let k = key(ada.id, "PR_1");

    store.archive(std::slice::from_ref(&k), 150).unwrap();
    store.archive(std::slice::from_ref(&k), 250).unwrap();
    assert_eq!(archived_at(&store, ada.id, "PR_1"), Some(150));

    store.unarchive(std::slice::from_ref(&k)).unwrap();
    assert_eq!(archived_at(&store, ada.id, "PR_1"), None);
    assert_eq!(
        store.open_pull_requests().unwrap()[0].pull_request.id,
        "PR_1"
    );

    store.archive(&[key(ada.id, "PR_missing")], 300).unwrap();
    store.unarchive(&[key(ada.id, "PR_missing")]).unwrap();
    store.archive(&[], 300).unwrap();
    store.unarchive(&[]).unwrap();
}

#[test]
fn tidy_changes_nothing_when_there_is_nothing_to_do() {
    let store = Store::in_memory();
    assert!(!store.tidy(30, 1_000 * DAY).unwrap());
}

#[test]
fn tidy_with_zero_days_does_not_archive_but_still_cleans_old_rows() {
    let store = Store::in_memory();
    let now = 1_000 * DAY;
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_closed", State::Closed, now - 100 * DAY);
    save_pr(&store, ada.id, "PR_too_old", State::Closed, now - 366 * DAY);

    assert!(store.tidy(0, now).unwrap());
    assert_eq!(archived_at(&store, ada.id, "PR_closed"), None);
    assert_eq!(
        store.pull_request(&key(ada.id, "PR_too_old")).unwrap(),
        None
    );
}

#[test]
fn tidy_archives_closed_and_merged_on_both_sides_of_the_limit() {
    let store = Store::in_memory();
    let now = 1_000 * DAY;
    let threshold = now - 30 * DAY;
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_old", State::Closed, threshold - 1);
    save_pr(&store, ada.id, "PR_exact", State::Merged, threshold);
    save_pr(&store, ada.id, "PR_new", State::Closed, threshold + 1);
    save_pr(
        &store,
        ada.id,
        "PR_open_old",
        State::Open,
        threshold - 100 * DAY,
    );
    save_pr(
        &store,
        ada.id,
        "PR_open_archived",
        State::Open,
        threshold - 200 * DAY,
    );
    store
        .archive(&[key(ada.id, "PR_open_archived")], now - 500 * DAY)
        .unwrap();

    assert!(store.tidy(30, now).unwrap());
    assert_eq!(archived_at(&store, ada.id, "PR_old"), Some(now));
    assert_eq!(archived_at(&store, ada.id, "PR_exact"), Some(now));
    assert_eq!(archived_at(&store, ada.id, "PR_new"), None);
    assert_eq!(archived_at(&store, ada.id, "PR_open_old"), None);
    assert_eq!(
        archived_at(&store, ada.id, "PR_open_archived"),
        Some(now - 500 * DAY)
    );

    assert!(!store.tidy(30, now).unwrap());
}

#[test]
fn tidy_deletes_archived_rows_60_days_after_archiving() {
    let store = Store::in_memory();
    let now = 1_000 * DAY;
    let threshold = now - 60 * DAY;
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_old", State::Closed, now);
    save_pr(&store, ada.id, "PR_exact", State::Merged, now);
    save_pr(&store, ada.id, "PR_new", State::Closed, now);
    save_pr(&store, ada.id, "PR_open", State::Open, now - 500 * DAY);
    store
        .archive(&[key(ada.id, "PR_old")], threshold - 1)
        .unwrap();
    store
        .archive(&[key(ada.id, "PR_exact")], threshold)
        .unwrap();
    store
        .archive(&[key(ada.id, "PR_new")], threshold + 1)
        .unwrap();
    store
        .archive(&[key(ada.id, "PR_open")], threshold - 1)
        .unwrap();
    store
        .record_asks(
            &[row(
                key(ada.id, "PR_old"),
                vec![ask("mention", AskKind::Mention)],
            )],
            &HashSet::new(),
            now,
        )
        .unwrap();

    assert!(store.tidy(0, now).unwrap());
    assert_eq!(store.pull_request(&key(ada.id, "PR_old")).unwrap(), None);
    assert_eq!(store.pull_request(&key(ada.id, "PR_exact")).unwrap(), None);
    assert!(
        store
            .pull_request(&key(ada.id, "PR_new"))
            .unwrap()
            .is_some()
    );
    assert_eq!(archived_at(&store, ada.id, "PR_open"), Some(threshold - 1));
    assert!(store.marks(ada.id).unwrap().is_empty());
    assert!(!store.tidy(0, now).unwrap());
}

#[test]
fn tidy_deletes_rows_that_never_were_archived_after_365_days_without_an_update() {
    let store = Store::in_memory();
    let now = 1_000 * DAY;
    let threshold = now - 365 * DAY;
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_old", State::Closed, threshold - 1);
    save_pr(&store, ada.id, "PR_exact", State::Merged, threshold);
    save_pr(&store, ada.id, "PR_keep", State::Closed, threshold + 1);

    assert!(store.tidy(0, now).unwrap());
    assert_eq!(store.pull_request(&key(ada.id, "PR_old")).unwrap(), None);
    assert_eq!(store.pull_request(&key(ada.id, "PR_exact")).unwrap(), None);
    assert_eq!(archived_at(&store, ada.id, "PR_keep"), None);
    assert!(
        store
            .pull_request(&key(ada.id, "PR_keep"))
            .unwrap()
            .is_some()
    );
}

#[test]
fn tidy_deletes_old_unarchived_rows_instead_of_archiving_them() {
    let store = Store::in_memory();
    let now = 1_000 * DAY;
    let threshold = now - 365 * DAY;
    let ada = account(&store, "ada");
    save_pr(&store, ada.id, "PR_old", State::Closed, threshold - 1);
    save_pr(&store, ada.id, "PR_stale", State::Closed, threshold + 1);

    assert!(store.tidy(30, now).unwrap());
    assert_eq!(store.pull_request(&key(ada.id, "PR_old")).unwrap(), None);
    assert_eq!(archived_at(&store, ada.id, "PR_stale"), Some(now));
}
