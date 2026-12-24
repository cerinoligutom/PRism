use super::*;
use crate::model::Bodies;

#[test]
fn save_fetched_stores_facts_bodies_and_a_new_row_starts_unfound() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let pr = pull_request("PR_1", 1);
    store
        .save_fetched(ada.id, &[fetched(pr.clone())], 100)
        .unwrap();

    assert_eq!(
        store.known(ada.id).unwrap(),
        vec![super::super::Known {
            id: "PR_1".into(),
            owner: "acme".into(),
            repo: "web".into(),
            number: 1,
            state: State::Open,
            updated_at: pr.updated_at,
            is_archived: false,
            has_facts: true,
            found: Found::default(),
        }]
    );
    let stored = store.pull_request(&key(ada.id, "PR_1")).unwrap().unwrap();
    assert_eq!(stored.0.account_id, ada.id);
    assert_eq!(stored.0.pull_request, pr);
    assert_eq!(stored.0.found, Found::default());
    assert_eq!(stored.0.archived_at, None);
    assert_eq!(stored.0.fetched_at, 100);
    assert_eq!(stored.1.description, "<p>description</p>");
}

#[test]
fn save_fetched_keeps_found_and_archived_at_and_replaces_documents() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let first = pull_request("PR_1", 1);
    store.save_fetched(ada.id, &[fetched(first)], 100).unwrap();
    store
        .save_found(ada.id, &[("PR_1".into(), found(true, true, false))])
        .unwrap();
    let k = key(ada.id, "PR_1");
    store.archive(std::slice::from_ref(&k), 110).unwrap();

    let mut second = pull_request("PR_1", 1);
    second.title = "Updated title".into();
    second.updated_at = 200;
    let mut fetched_second = fetched(second.clone());
    fetched_second.bodies.description = "<p>new description</p>".into();
    store.save_fetched(ada.id, &[fetched_second], 300).unwrap();

    let known = store.known(ada.id).unwrap();
    assert_eq!(known[0].found, found(true, true, false));
    assert!(known[0].is_archived);
    assert_eq!(known[0].updated_at, 200);

    let (stored, bodies) = store.pull_request(&k).unwrap().unwrap();
    assert_eq!(stored.pull_request, second);
    assert_eq!(stored.found, found(true, true, false));
    assert_eq!(stored.archived_at, Some(110));
    assert_eq!(stored.fetched_at, 300);
    assert_eq!(bodies.description, "<p>new description</p>");
}

#[test]
fn save_facts_updates_only_existing_rows_and_leaves_bodies_and_fetched_at() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_1", 1))], 100)
        .unwrap();
    store
        .save_found(ada.id, &[("PR_1".into(), found(false, false, true))])
        .unwrap();

    let mut changed = pull_request("PR_1", 1);
    changed.title = "From a check".into();
    changed.updated_at = 250;
    let mut unknown = pull_request("PR_missing", 2);
    unknown.title = "Should not appear".into();
    store
        .save_facts(ada.id, &[changed.clone(), unknown])
        .unwrap();

    assert_eq!(store.known(ada.id).unwrap().len(), 1);
    let (stored, bodies) = store.pull_request(&key(ada.id, "PR_1")).unwrap().unwrap();
    assert_eq!(stored.pull_request, changed);
    assert_eq!(stored.fetched_at, 100);
    assert_eq!(stored.found, found(false, false, true));
    assert_eq!(stored.archived_at, None);
    assert_eq!(bodies.description, "<p>description</p>");
}

#[test]
fn save_found_updates_only_known_rows() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_1", 1))], 100)
        .unwrap();
    store
        .save_found(
            ada.id,
            &[
                ("PR_1".into(), found(true, false, true)),
                ("PR_missing".into(), found(true, true, true)),
            ],
        )
        .unwrap();
    assert_eq!(
        store.known(ada.id).unwrap()[0].found,
        found(true, false, true)
    );
    assert_eq!(store.known(ada.id).unwrap().len(), 1);
}

#[test]
fn forget_deletes_the_pull_request_its_bodies_and_its_asks() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    store
        .save_fetched(
            ada.id,
            &[
                fetched(pull_request("PR_1", 1)),
                fetched(pull_request("PR_2", 2)),
            ],
            100,
        )
        .unwrap();
    let k = key(ada.id, "PR_1");
    store
        .record_asks(
            &[row(k.clone(), vec![ask("a", AskKind::Mention)])],
            &HashSet::new(),
            120,
        )
        .unwrap();

    store.forget(ada.id, &["PR_1".into()]).unwrap();
    store.forget(ada.id, &[]).unwrap();

    assert_eq!(store.known(ada.id).unwrap().len(), 1);
    assert_eq!(store.pull_request(&k).unwrap(), None);
    assert!(store.marks(ada.id).unwrap().is_empty());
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
fn known_includes_archived_closed_merged_and_rows_without_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut merged = pull_request("PR_2", 2);
    merged.state = State::Merged;
    let mut closed = pull_request("PR_3", 3);
    closed.state = State::Closed;
    store
        .save_fetched(
            ada.id,
            &[
                fetched(pull_request("PR_1", 1)),
                fetched(pull_request("PR_archived", 4)),
                fetched(merged),
                fetched(closed),
                fetched(pull_request("PR_no_facts", 5)),
            ],
            100,
        )
        .unwrap();
    store.archive(&[key(ada.id, "PR_archived")], 150).unwrap();
    store
        .save_found(ada.id, &[("PR_1".into(), found(true, false, false))])
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = NULL WHERE id = 'PR_no_facts'",
            [],
        )
        .unwrap();

    let known = store.known(ada.id).unwrap();
    assert_eq!(known.len(), 5);

    let by_id = |id: &str| known.iter().find(|item| item.id == id).unwrap();
    assert_eq!(by_id("PR_1").found, found(true, false, false));
    assert!(by_id("PR_archived").is_archived);
    assert!(by_id("PR_archived").has_facts);
    assert_eq!(by_id("PR_2").state, State::Merged);
    assert_eq!(by_id("PR_3").state, State::Closed);
    assert!(!by_id("PR_no_facts").has_facts);
}

#[test]
fn open_pull_requests_are_open_unarchived_with_readable_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    let mut merged = pull_request("PR_merged", 2);
    merged.state = State::Merged;
    store
        .save_fetched(
            ada.id,
            &[
                fetched(pull_request("PR_open", 1)),
                fetched(pull_request("PR_archived", 3)),
                fetched(merged),
                fetched(pull_request("PR_broken", 4)),
            ],
            100,
        )
        .unwrap();
    store.archive(&[key(ada.id, "PR_archived")], 110).unwrap();
    store
        .save_fetched(grace.id, &[fetched(pull_request("PR_other", 5))], 120)
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = 'not json' WHERE id = 'PR_broken'",
            [],
        )
        .unwrap();

    let open = store.open_pull_requests().unwrap();
    let ids: Vec<_> = open
        .iter()
        .map(|stored| (stored.account_id, stored.pull_request.id.as_str()))
        .collect();
    assert_eq!(ids, vec![(ada.id, "PR_open"), (grace.id, "PR_other")]);
    assert_eq!(open[0].archived_at, None);
    assert_eq!(open[0].fetched_at, 100);
}

#[test]
fn archived_pull_requests_are_newest_archived_first_and_need_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut closed = pull_request("PR_closed", 2);
    closed.state = State::Closed;
    store
        .save_fetched(
            ada.id,
            &[
                fetched(pull_request("PR_a", 1)),
                fetched(closed),
                fetched(pull_request("PR_b", 3)),
                fetched(pull_request("PR_c", 4)),
                fetched(pull_request("PR_broken", 5)),
            ],
            100,
        )
        .unwrap();
    store.archive(&[key(ada.id, "PR_a")], 100).unwrap();
    store.archive(&[key(ada.id, "PR_closed")], 200).unwrap();
    store.archive(&[key(ada.id, "PR_b")], 300).unwrap();
    store.archive(&[key(ada.id, "PR_c")], 250).unwrap();
    store.archive(&[key(ada.id, "PR_broken")], 400).unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = NULL WHERE id = 'PR_broken'",
            [],
        )
        .unwrap();

    let archived = store.archived_pull_requests().unwrap();
    let ids: Vec<_> = archived
        .iter()
        .map(|stored| stored.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_b", "PR_c", "PR_closed", "PR_a"]);
    assert_eq!(archived[0].archived_at, Some(300));
    assert_eq!(archived[1].archived_at, Some(250));
}

#[test]
fn pull_request_returns_any_state_with_bodies_or_empty_bodies_when_they_are_missing() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut merged = pull_request("PR_merged", 1);
    merged.state = State::Merged;
    store
        .save_fetched(ada.id, &[fetched(merged.clone())], 100)
        .unwrap();
    store.archive(&[key(ada.id, "PR_merged")], 150).unwrap();

    let (stored, bodies) = store
        .pull_request(&key(ada.id, "PR_merged"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request, merged);
    assert_eq!(stored.archived_at, Some(150));
    assert_eq!(bodies.description, "<p>description</p>");
    assert_eq!(
        store.pull_request(&key(ada.id, "PR_missing")).unwrap(),
        None
    );

    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_facts", 2))], 100)
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = NULL WHERE id = 'PR_facts'",
            [],
        )
        .unwrap();
    assert_eq!(store.pull_request(&key(ada.id, "PR_facts")).unwrap(), None);

    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_bodies", 3))], 100)
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE bodies SET document = 'not json' WHERE pull_request_id = 'PR_bodies'",
            [],
        )
        .unwrap();
    let (stored, bodies) = store
        .pull_request(&key(ada.id, "PR_bodies"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request, pull_request("PR_bodies", 3));
    assert_eq!(bodies, Bodies::default());

    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_null", 4))], 100)
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE bodies SET document = NULL WHERE pull_request_id = 'PR_null'",
            [],
        )
        .unwrap();
    let (stored, bodies) = store
        .pull_request(&key(ada.id, "PR_null"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request, pull_request("PR_null", 4));
    assert_eq!(bodies, Bodies::default());

    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_no_bodies", 5))], 100)
        .unwrap();
    raw(&store)
        .execute(
            "DELETE FROM bodies WHERE pull_request_id = 'PR_no_bodies'",
            [],
        )
        .unwrap();
    let (stored, bodies) = store
        .pull_request(&key(ada.id, "PR_no_bodies"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request, pull_request("PR_no_bodies", 5));
    assert_eq!(bodies, Bodies::default());
}

#[test]
fn find_pull_request_ignores_case_and_prefers_open_then_lowest_account() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");

    let mut closed = pull_request("PR_a_closed", 1);
    closed.state = State::Closed;
    closed.owner = "Acme".into();
    closed.repo = "Web".into();
    store.save_fetched(ada.id, &[fetched(closed)], 100).unwrap();
    let mut open = pull_request("PR_g_open", 1);
    open.owner = "acme".into();
    open.repo = "web".into();
    store.save_fetched(grace.id, &[fetched(open)], 100).unwrap();
    assert_eq!(
        store.find_pull_request("ACME", "WEB", 1).unwrap(),
        Some(key(grace.id, "PR_g_open"))
    );

    let mut first_open = pull_request("PR_a_open", 2);
    first_open.number = 2;
    store
        .save_fetched(ada.id, &[fetched(first_open)], 100)
        .unwrap();
    let mut second_open = pull_request("PR_g_open_2", 2);
    second_open.number = 2;
    store
        .save_fetched(grace.id, &[fetched(second_open)], 100)
        .unwrap();
    assert_eq!(
        store.find_pull_request("acme", "web", 2).unwrap(),
        Some(key(ada.id, "PR_a_open"))
    );

    let mut a_closed = pull_request("PR_a_closed_3", 3);
    a_closed.number = 3;
    a_closed.state = State::Merged;
    store
        .save_fetched(ada.id, &[fetched(a_closed)], 100)
        .unwrap();
    let mut g_closed = pull_request("PR_g_closed_3", 3);
    g_closed.number = 3;
    g_closed.state = State::Closed;
    store
        .save_fetched(grace.id, &[fetched(g_closed)], 100)
        .unwrap();
    assert_eq!(
        store.find_pull_request("acme", "web", 3).unwrap(),
        Some(key(ada.id, "PR_a_closed_3"))
    );

    assert_eq!(store.find_pull_request("acme", "web", 99).unwrap(), None);
    assert_eq!(store.find_pull_request("other", "web", 1).unwrap(), None);
}

#[test]
fn find_pull_request_skips_rows_without_usable_facts() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_no_facts", 7))], 100)
        .unwrap();
    store
        .save_fetched(ada.id, &[fetched(pull_request("PR_broken", 7))], 100)
        .unwrap();
    store
        .save_fetched(grace.id, &[fetched(pull_request("PR_good", 7))], 100)
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = NULL WHERE id = 'PR_no_facts'",
            [],
        )
        .unwrap();
    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = '{not json' WHERE id = 'PR_broken'",
            [],
        )
        .unwrap();

    assert_eq!(
        store.find_pull_request("acme", "web", 7).unwrap(),
        Some(key(grace.id, "PR_good"))
    );

    raw(&store)
        .execute(
            "UPDATE pull_requests SET facts = '{not json' WHERE id = 'PR_good'",
            [],
        )
        .unwrap();
    assert_eq!(store.find_pull_request("acme", "web", 7).unwrap(), None);
}

#[test]
fn addresses_with_quotes_percent_and_non_ascii_match() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut pr = pull_request("PR_odd", 1);
    pr.owner = "Café 100%".into();
    pr.repo = "web\"s_%.rs".into();
    store
        .save_fetched(ada.id, &[fetched(pr.clone())], 100)
        .unwrap();

    assert_eq!(
        store
            .find_pull_request("café 100%", "WEB\"S_%.RS", 1)
            .unwrap(),
        Some(key(ada.id, "PR_odd"))
    );
    let (stored, _) = store.pull_request(&key(ada.id, "PR_odd")).unwrap().unwrap();
    assert_eq!(stored.pull_request, pr);
}

#[test]
fn two_accounts_keep_their_own_copy_of_a_pull_request() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let grace = account(&store, "grace");
    let mut ada_pr = pull_request("PR_shared", 1);
    ada_pr.title = "Ada's copy".into();
    let mut grace_pr = pull_request("PR_shared", 1);
    grace_pr.title = "Grace's copy".into();
    let mut ada_fetched = fetched(ada_pr);
    ada_fetched.bodies.description = "ada bodies".into();
    let mut grace_fetched = fetched(grace_pr);
    grace_fetched.bodies.description = "grace bodies".into();
    store.save_fetched(ada.id, &[ada_fetched], 100).unwrap();
    store.save_fetched(grace.id, &[grace_fetched], 200).unwrap();

    let ada_key = key(ada.id, "PR_shared");
    store.archive(std::slice::from_ref(&ada_key), 300).unwrap();
    store
        .save_found(ada.id, &[("PR_shared".into(), found(true, false, false))])
        .unwrap();

    let grace_stored = store
        .pull_request(&key(grace.id, "PR_shared"))
        .unwrap()
        .unwrap();
    assert_eq!(grace_stored.0.pull_request.title, "Grace's copy");
    assert_eq!(grace_stored.0.archived_at, None);
    assert_eq!(grace_stored.0.found, Found::default());
    assert_eq!(grace_stored.1.description, "grace bodies");

    let ada_stored = store.pull_request(&ada_key).unwrap().unwrap();
    assert_eq!(ada_stored.0.pull_request.title, "Ada's copy");
    assert_eq!(ada_stored.0.archived_at, Some(300));
    assert_eq!(ada_stored.1.description, "ada bodies");

    assert!(store.remove_account(ada.id).unwrap());
    assert_eq!(store.known(ada.id).unwrap().len(), 0);
    assert_eq!(store.pull_request(&ada_key).unwrap(), None);
    assert_eq!(store.known(grace.id).unwrap().len(), 1);
    assert!(
        store
            .pull_request(&key(grace.id, "PR_shared"))
            .unwrap()
            .is_some()
    );
    let bodies: i64 = raw(&store)
        .query_row("SELECT COUNT(*) FROM bodies", [], |row| row.get(0))
        .unwrap();
    assert_eq!(bodies, 1);
}

#[test]
fn save_fetched_for_a_missing_account_fails_without_writing() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut pr = pull_request("PR_1", 1);
    pr.id = "PR_1".into();
    let result = store.save_fetched(99, &[fetched(pr)], 100);
    assert!(result.is_err());
    assert!(store.open_pull_requests().unwrap().is_empty());
    let mut check = pull_request("PR_2", 2);
    check.id = "PR_2".into();
    store.save_fetched(ada.id, &[fetched(check)], 100).unwrap();
    assert_eq!(store.known(ada.id).unwrap()[0].id, "PR_2");
}

#[test]
fn bodies_round_trip_with_hunks_and_comments() {
    let store = Store::in_memory();
    let ada = account(&store, "ada");
    let mut item = fetched(pull_request("PR_1", 1));
    item.bodies = Bodies {
        description: "<p>desc</p>".into(),
        comments: [("c1".to_string(), "<p>comment</p>".into())].into(),
        hunks: [("t1".to_string(), "@@ -1 +1 @@".into())].into(),
    };
    store.save_fetched(ada.id, &[item.clone()], 100).unwrap();
    let (_, bodies) = store.pull_request(&key(ada.id, "PR_1")).unwrap().unwrap();
    assert_eq!(bodies, item.bodies);
}
