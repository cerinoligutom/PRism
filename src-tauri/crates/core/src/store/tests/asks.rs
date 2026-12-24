use super::*;
use crate::model::{ActivityState, Signals};

fn setup_pull_request(store: &Store, account: AccountId, id: &str, title: &str) -> PullRequestKey {
    let mut pr = pull_request(id, 1);
    pr.title = title.into();
    store.save_fetched(account, &[fetched(pr)], 100).unwrap();
    key(account, id)
}

#[test]
fn record_asks_raises_once_and_the_second_call_writes_nothing() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let first_ask = ask("mention", AskKind::Mention);
    let semantics_ask = ask("checks", AskKind::ChecksFailed);
    let rows = [row(
        k.clone(),
        vec![first_ask.clone(), semantics_ask.clone()],
    )];

    let raised = store.record_asks(&rows, &HashSet::new(), 10).unwrap();
    assert_eq!(raised.len(), 2);
    assert_eq!(raised[0].pull_request, k);
    assert_eq!(raised[0].ask, first_ask);
    assert_eq!(raised[1].ask, semantics_ask);

    let before = total_changes(&store);
    let again = store.record_asks(&rows, &HashSet::new(), 20).unwrap();
    assert!(again.is_empty());
    assert_eq!(total_changes(&store), before);

    let activity = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(activity.len(), 2);
    assert_eq!(activity[0].ask, semantics_ask);
    assert_eq!(activity[1].ask, first_ask);
}

#[test]
fn a_stored_snapshot_and_noticed_at_never_change() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let original = ask("mention", AskKind::Mention);
    store
        .record_asks(
            &[row(k.clone(), vec![original.clone()])],
            &HashSet::new(),
            10,
        )
        .unwrap();

    let mut changed = original.clone();
    changed.excerpt = Some("something else".into());
    changed.at = 999;
    changed.is_new = false;
    let before = total_changes(&store);
    let raised = store
        .record_asks(&[row(k, vec![changed])], &HashSet::new(), 20)
        .unwrap();
    assert!(raised.is_empty());
    assert_eq!(total_changes(&store), before);

    let activity = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(activity[0].ask, original);
    let noticed_at: Timestamp = raw(&store)
        .query_row(
            "SELECT noticed_at FROM asks WHERE pull_request_id = 'PR_1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(noticed_at, 10);
}

#[test]
fn a_cleared_ask_that_comes_back_keeps_its_marks_and_is_not_raised_again() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let mention = ask("mention", AskKind::Mention);
    let rows = [row(k.clone(), vec![mention.clone()])];
    let empty: [Row; 0] = [];

    assert_eq!(
        store.record_asks(&rows, &HashSet::new(), 10).unwrap().len(),
        1
    );
    store.mark_seen(&k, &["mention".into()], 15).unwrap();
    store.record_asks(&empty, &HashSet::new(), 20).unwrap();

    let cleared = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(cleared[0].state, ActivityState::Over);
    assert_eq!(
        store.marks(ada.id).unwrap()["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );

    let before = total_changes(&store);
    store.record_asks(&empty, &HashSet::new(), 25).unwrap();
    assert_eq!(total_changes(&store), before);

    assert!(
        store
            .record_asks(&rows, &HashSet::new(), 30)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store.marks(ada.id).unwrap()["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );
    let back = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(back[0].state, ActivityState::Seen);
    assert_eq!(back[0].ask, mention);
    let cleared_at: Option<Timestamp> = raw(&store)
        .query_row(
            "SELECT cleared_at FROM asks WHERE pull_request_id = 'PR_1' AND \"key\" = 'mention'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(cleared_at, None);
}

#[test]
fn marks_are_kept_for_cleared_asks_and_undo_done_keeps_seen() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let mention = ask("mention", AskKind::Mention);
    let empty: [Row; 0] = [];
    store
        .record_asks(&[row(k.clone(), vec![mention])], &HashSet::new(), 10)
        .unwrap();
    store.mark_done(&k, &["mention".into()], 15).unwrap();
    store.record_asks(&empty, &HashSet::new(), 20).unwrap();

    let marks = store.marks(ada.id).unwrap();
    assert_eq!(
        marks["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: true
        }
    );

    store.undo_done(&k, &["mention".into()]).unwrap();
    let marks = store.marks(ada.id).unwrap();
    assert_eq!(
        marks["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );
}

#[test]
fn new_asks_for_as_seen_accounts_are_stored_as_seen() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let raised = store
        .record_asks(
            &[row(k.clone(), vec![ask("mention", AskKind::Mention)])],
            &as_seen(&[ada.id]),
            10,
        )
        .unwrap();
    assert_eq!(raised.len(), 1);
    assert_eq!(
        store.marks(ada.id).unwrap()["PR_1"]["mention"],
        crate::model::Mark {
            seen: true,
            done: false
        }
    );
    assert_eq!(
        store.activity(&Signals::default(), 10).unwrap()[0].state,
        ActivityState::Seen
    );
}

#[test]
fn rows_of_a_removed_account_are_skipped() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    let ada_key = setup_pull_request(&store, ada.id, "PR_1", "First");
    let grace_key = setup_pull_request(&store, grace.id, "PR_2", "Second");
    assert!(store.remove_account(ada.id).unwrap());

    let raised = store
        .record_asks(
            &[
                row(ada_key, vec![ask("mention", AskKind::Mention)]),
                row(
                    grace_key.clone(),
                    vec![ask("review", AskKind::ReviewRequested)],
                ),
            ],
            &HashSet::new(),
            10,
        )
        .unwrap();
    assert_eq!(raised.len(), 1);
    assert_eq!(raised[0].pull_request, grace_key);
    assert_eq!(store.marks(ada.id).unwrap().len(), 0);
    assert_eq!(store.marks(grace.id).unwrap().len(), 1);
}

#[test]
fn mark_seen_marks_only_the_named_asks_and_mark_all_seen_marks_the_rest() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    let k1 = setup_pull_request(&store, ada.id, "PR_1", "First");
    let k2 = setup_pull_request(&store, grace.id, "PR_2", "Second");
    store
        .record_asks(
            &[
                row(
                    k1.clone(),
                    vec![ask("a", AskKind::Mention), ask("b", AskKind::Mention)],
                ),
                row(k2.clone(), vec![ask("c", AskKind::Mention)]),
            ],
            &HashSet::new(),
            10,
        )
        .unwrap();

    store.mark_seen(&k1, &["a".into()], 20).unwrap();
    store.mark_seen(&k1, &[], 20).unwrap();
    store
        .mark_seen(&key(ada.id, "PR_missing"), &["a".into()], 20)
        .unwrap();
    let marks = store.marks(ada.id).unwrap();
    assert!(marks["PR_1"]["a"].seen);
    assert!(!marks["PR_1"]["b"].seen);
    assert!(!store.marks(grace.id).unwrap()["PR_2"]["c"].seen);

    store.mark_all_seen(None, 30).unwrap();
    assert!(store.marks(ada.id).unwrap()["PR_1"]["b"].seen);
    assert!(store.marks(grace.id).unwrap()["PR_2"]["c"].seen);
    store.mark_all_seen(None, 40).unwrap();
    let seen_at: Timestamp = raw(&store)
        .query_row(
            "SELECT seen_at FROM asks WHERE pull_request_id = 'PR_1' AND \"key\" = 'a'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(seen_at, 20);
}

#[test]
fn mark_all_seen_for_one_account_marks_shared_pull_requests_too() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    let shared_ada = setup_pull_request(&store, ada.id, "PR_1", "Shared");
    let shared_grace = setup_pull_request(&store, grace.id, "PR_1", "Shared");
    let grace_only = setup_pull_request(&store, grace.id, "PR_2", "Grace only");
    store
        .record_asks(
            &[
                row(shared_ada.clone(), vec![ask("a", AskKind::Mention)]),
                row(shared_grace.clone(), vec![ask("b", AskKind::Mention)]),
                row(grace_only.clone(), vec![ask("c", AskKind::Mention)]),
            ],
            &HashSet::new(),
            10,
        )
        .unwrap();

    store.mark_all_seen(Some(ada.id), 30).unwrap();

    assert!(store.marks(ada.id).unwrap()["PR_1"]["a"].seen);
    assert!(store.marks(grace.id).unwrap()["PR_1"]["b"].seen);
    assert!(!store.marks(grace.id).unwrap()["PR_2"]["c"].seen);
}

#[test]
fn mark_done_and_undo_done_on_missing_rows_are_no_ops() {
    let store = Store::in_memory();
    let k = key(1, "PR_missing");
    store.mark_done(&k, &[], 10).unwrap();
    store.undo_done(&k, &[]).unwrap();
    store.mark_done(&k, &["a".into()], 10).unwrap();
    store.undo_done(&k, &["a".into()]).unwrap();
    assert!(store.marks(1).unwrap().is_empty());
}

#[test]
fn activity_lists_newest_first_with_new_seen_and_over() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k1 = setup_pull_request(&store, ada.id, "PR_1", "First title");
    let k2 = setup_pull_request(&store, ada.id, "PR_2", "Second title");
    let ask_a = ask("a", AskKind::Mention);
    let ask_b = ask("b", AskKind::Mention);
    let ask_c = ask("c", AskKind::ReviewRequested);

    store
        .record_asks(&[row(k1.clone(), vec![ask_a.clone()])], &HashSet::new(), 10)
        .unwrap();
    store
        .record_asks(
            &[
                row(k1.clone(), vec![ask_a.clone()]),
                row(k2.clone(), vec![ask_b.clone()]),
            ],
            &HashSet::new(),
            20,
        )
        .unwrap();
    store
        .record_asks(
            &[
                row(k1.clone(), vec![ask_a.clone()]),
                row(k2.clone(), vec![ask_b.clone(), ask_c.clone()]),
            ],
            &HashSet::new(),
            30,
        )
        .unwrap();
    store.mark_done(&k1, &["a".into()], 35).unwrap();
    store.mark_seen(&k2, &["b".into()], 36).unwrap();

    let items = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].ask, ask_c);
    assert_eq!(items[0].state, ActivityState::New);
    assert_eq!(items[0].owner, "acme");
    assert_eq!(items[0].title, "Second title");
    assert_eq!(items[1].ask, ask_b);
    assert_eq!(items[1].state, ActivityState::Seen);
    assert_eq!(items[2].ask, ask_a);
    assert_eq!(items[2].state, ActivityState::Over);

    let none = Signals {
        conversations: false,
        reviews: false,
        team_reviews: false,
        changes_requested: false,
        problems: false,
        ready: false,
    };
    let muted = store.activity(&none, 10).unwrap();
    assert_eq!(muted[0].state, ActivityState::Seen);
    assert_eq!(muted[1].state, ActivityState::Seen);
    assert_eq!(muted[2].state, ActivityState::Over);

    assert_eq!(store.activity(&Signals::default(), 1).unwrap().len(), 1);
    assert!(store.activity(&Signals::default(), 0).unwrap().is_empty());
}

#[test]
fn activity_includes_cleared_asks_as_over() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    store
        .record_asks(
            &[row(k, vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            10,
        )
        .unwrap();
    store
        .record_asks(&[] as &[Row], &HashSet::new(), 20)
        .unwrap();

    let items = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].state, ActivityState::Over);
}

#[test]
fn activity_sorts_by_ask_at_then_newest_row_and_limit_keeps_the_newest() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    let mut older = ask("a", AskKind::Mention);
    older.at = 100;
    let mut newest = ask("b", AskKind::Mention);
    newest.at = 300;
    let mut tie_first = ask("c", AskKind::Mention);
    tie_first.at = 200;
    let mut tie_second = ask("d", AskKind::Mention);
    tie_second.at = 200;

    store
        .record_asks(&[row(k.clone(), vec![newest.clone()])], &HashSet::new(), 10)
        .unwrap();
    store
        .record_asks(
            &[row(k, vec![newest, tie_first, tie_second, older])],
            &HashSet::new(),
            20,
        )
        .unwrap();

    let items = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(
        items
            .iter()
            .map(|item| item.ask.key.as_str())
            .collect::<Vec<_>>(),
        ["b", "d", "c", "a"]
    );
    let limited = store.activity(&Signals::default(), 2).unwrap();
    assert_eq!(
        limited
            .iter()
            .map(|item| item.ask.key.as_str())
            .collect::<Vec<_>>(),
        ["b", "d"]
    );
    assert_eq!(limited[0].ask.at, 300);
    assert_eq!(limited[1].ask.at, 200);
}

#[test]
fn activity_reads_the_base_branch_from_the_stored_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut pr = pull_request("PR_1", 1);
    pr.base_branch = "release".into();
    store.save_fetched(ada.id, &[fetched(pr)], 100).unwrap();
    let k = key(ada.id, "PR_1");
    store
        .record_asks(
            &[row(k, vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            10,
        )
        .unwrap();

    let items = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(items[0].base_branch, "release");
}

#[test]
fn activity_leaves_the_base_branch_empty_without_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let k = setup_pull_request(&store, ada.id, "PR_1", "First");
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = NULL WHERE id = 'PR_1'",
            [],
        )
        .unwrap();
    store
        .record_asks(
            &[row(k, vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            10,
        )
        .unwrap();

    let items = store.activity(&Signals::default(), 10).unwrap();
    assert_eq!(items[0].base_branch, "");
}
