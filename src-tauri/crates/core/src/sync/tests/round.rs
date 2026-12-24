use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;

use crate::github::{Discovered, Discovery};
use crate::model::{AccountId, Comment, Fetched, Found, Progress, PullRequest, State, Timestamp};
use crate::sync::round::{self, RoundContext, RoundOutcome};

use super::{Call, Fake, Harness, bodies, viewer};
use crate::testing::{YOU, comment, person, pull_request, thread};

pub(super) fn fetched(pr: PullRequest) -> Fetched {
    Fetched {
        bodies: bodies(),
        pull_request: pr,
    }
}

pub(super) fn found(involved: bool, team_review: bool, tracked: bool) -> Found {
    Found {
        involved,
        team_review,
        tracked,
        missing_since: None,
    }
}

pub(super) fn hit(pr: &PullRequest, found: Found) -> Discovered {
    Discovered {
        id: pr.id.clone(),
        owner: pr.owner.clone(),
        repo: pr.repo.clone(),
        number: pr.number,
        updated_at: pr.updated_at,
        found,
    }
}

pub(super) fn discovery_of(hits: Vec<Discovered>) -> Discovery {
    Discovery {
        viewer: viewer("ada"),
        pull_requests: hits,
        is_complete: true,
        unreadable: Vec::new(),
    }
}

pub(super) fn fresh_checked() -> Arc<Mutex<HashMap<String, Timestamp>>> {
    Arc::new(Mutex::new(HashMap::new()))
}

pub(super) async fn run(
    harness: &Harness,
    account_id: AccountId,
    fake: &Arc<Fake>,
    checked: &Arc<Mutex<HashMap<String, Timestamp>>>,
) -> (RoundOutcome, Vec<Progress>) {
    let progress = Arc::new(Mutex::new(Vec::new()));
    let progress_sink = Arc::clone(&progress);
    let context = RoundContext {
        store: Arc::clone(&harness.store),
        board: Arc::clone(&harness.board),
        clock: Arc::clone(&harness.clock),
        account_id,
        github: fake.clone(),
        cancel: CancellationToken::new(),
        progress: Box::new(move |value| {
            progress_sink.lock().unwrap().push(value);
        }),
        checked_at: Arc::clone(checked),
    };
    let outcome = round::run(context).await;
    let progress = progress.lock().unwrap().clone();
    (outcome, progress)
}

pub(super) fn make_pr(id: &str, number: i64, author: &str) -> PullRequest {
    let mut pr = pull_request(id, author);
    pr.number = number;
    pr.url = format!("https://github.com/acme/web/pull/{number}");
    pr.title = format!("Title {number}");
    pr
}

fn mention_pr(id: &str, number: i64, at: Timestamp) -> PullRequest {
    let mut pr = make_pr(id, number, YOU);
    pr.updated_at = at;
    let mut comment = Comment {
        excerpt: "hello".into(),
        ..comment("C_1", "ben", at)
    };
    comment.mentions_you = true;
    let mut review_thread = thread("T_1", vec![comment]);
    review_thread.path = "src/worker.rs".into();
    review_thread.line = Some(142);
    pr.threads = vec![review_thread];
    pr
}

#[tokio::test(start_paused = true)]
async fn first_sync_with_30_pull_requests_fetches_and_fills_the_inbox() {
    let h = Harness::new();
    let ada = h.account("ada");
    let fake = Fake::new("ada");
    let mut hits = Vec::new();
    for index in 0..30 {
        let pr = make_pr(&format!("PR_{index}"), index + 1, "you");
        fake.put(fetched(pr.clone()));
        hits.push(hit(&pr, found(true, false, false)));
    }
    fake.set_discovery(discovery_of(hits));
    let checked = fresh_checked();

    let (outcome, progress) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete, "{outcome:?}");
    assert_eq!(h.store.known(ada.id).unwrap().len(), 30);
    let inbox = h.board.inbox();
    assert_eq!(inbox.rows.len(), 30);
    assert_eq!(inbox.new_count, 0);
    assert!(outlet_has_no_notice(&h));
    assert_eq!(
        h.store.sync_times(ada.id).unwrap().last_synced_at,
        Some(h.now())
    );
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 6);
    assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 0);
    assert!(!progress.is_empty());
    let last = progress.last().unwrap();
    assert_eq!(last.done, 30);
    assert_eq!(last.total, 30);
    assert_eq!(progress[0].done, 0);
}

fn outlet_has_no_notice(h: &Harness) -> bool {
    h.outlet.notices().is_empty()
}

#[tokio::test(start_paused = true)]
async fn an_unchanged_second_round_checks_in_two_calls_writes_nothing_and_does_not_publish() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut hits = Vec::new();
    for index in 0..30 {
        let pr = make_pr(&format!("PR_{index}"), index + 1, "you");
        h.save(ada.id, pr.clone());
        fake.put(fetched(pr.clone()));
        hits.push(hit(&pr, found(true, false, false)));
    }
    h.store
        .save_found(
            ada.id,
            &hits
                .iter()
                .map(|hit| (hit.id.clone(), hit.found))
                .collect::<Vec<_>>(),
        )
        .unwrap();
    fake.set_discovery(discovery_of(hits));
    let checked = fresh_checked();
    let (first, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(first.complete);
    h.outlet.take();
    fake.calls.lock().unwrap().clear();
    let before = h.board.inbox();

    let (second, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(second.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Discover(_))), 1);
    assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 2);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
    assert_eq!(h.outlet.inbox_changes(), 0);
    assert_eq!(h.board.inbox().revision, before.revision);
}

#[tokio::test(start_paused = true)]
async fn a_changed_pull_request_is_fetched_and_published() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    h.save(ada.id, pr.clone());
    h.save_found(ada.id, "PR_1", found(true, false, false));
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let checked = fresh_checked();
    let (first, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(first.complete);
    h.outlet.take();
    fake.calls.lock().unwrap().clear();

    pr.updated_at += 10;
    pr.title = "New title".into();
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let (second, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(second.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 1);
    assert_eq!(h.outlet.inbox_changes(), 1);
    let (stored, _) = h
        .store
        .pull_request(&h.key(ada.id, "PR_1"))
        .unwrap()
        .unwrap();
    assert_eq!(stored.pull_request.title, "New title");
}

#[tokio::test(start_paused = true)]
async fn a_merged_pull_request_leaves_the_inbox_and_is_archived_when_old() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    pr.updated_at = h.base - 31 * 86_400;
    h.save(ada.id, pr.clone());
    h.save_found(ada.id, "PR_1", found(true, false, false));
    let mut merged = pr.clone();
    merged.state = State::Merged;
    merged.closed_at = Some(h.now());
    fake.put(fetched(merged.clone()));
    let mut check = super::fake::check_from(&pr);
    check.state = State::Merged;
    fake.check_answers
        .lock()
        .unwrap()
        .insert("PR_1".into(), check);
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete);
    let known = h.store.known(ada.id).unwrap();
    assert_eq!(known[0].state, State::Merged);
    assert!(known[0].is_archived);
    assert!(h.board.inbox().rows.is_empty());
    assert_eq!(h.board.archive().unwrap().len(), 1);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 1);

    h.outlet.take();
    fake.calls.lock().unwrap().clear();
    let empty = discovery_of(Vec::new());
    fake.set_discovery(empty);
    let (next, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(next.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 0);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
}

#[tokio::test(start_paused = true)]
async fn a_missing_open_pull_request_is_kept_before_ten_minutes_and_forgotten_after() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    pr.threads = vec![thread("T_1", vec![comment("C_1", "ben", h.base - 10)])];
    h.save(ada.id, pr.clone());
    let stale = Found {
        missing_since: Some(h.base - 599),
        ..found(true, false, false)
    };
    h.save_found(ada.id, "PR_1", stale);
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(Vec::new()));
    let checked = fresh_checked();

    let (before, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(before.complete);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 1);
    assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 1);

    h.advance(2).await;
    h.outlet.take();
    let (after, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(after.complete);
    assert!(h.store.known(ada.id).unwrap().is_empty());
    assert!(h.board.inbox().rows.is_empty());
    assert_eq!(h.outlet.inbox_changes(), 1);
}

#[tokio::test(start_paused = true)]
async fn missing_open_pull_requests_stay_when_discovery_is_incomplete_or_the_repository_unreadable()
{
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let pr = make_pr("PR_1", 1, "you");
    h.save(ada.id, pr.clone());
    h.save_found(
        ada.id,
        "PR_1",
        Found {
            missing_since: Some(h.base - 1000),
            ..found(false, false, true)
        },
    );
    fake.put(fetched(pr.clone()));
    let checked = fresh_checked();
    let mut incomplete = discovery_of(Vec::new());
    incomplete.is_complete = false;
    fake.set_discovery(incomplete);
    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(outcome.complete);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 1);

    let mut unreadable = discovery_of(Vec::new());
    unreadable.unreadable = vec!["acme/web".into()];
    fake.set_discovery(unreadable);
    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(outcome.complete);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 1);
    assert_eq!(outcome.unreadable, vec!["acme/web"]);

    fake.set_discovery(discovery_of(Vec::new()));
    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(outcome.complete);
    assert!(h.store.known(ada.id).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn missing_for_one_round_and_then_back_does_not_notify_again() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let pr = mention_pr("PR_1", 1, h.base - 10);
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let checked = fresh_checked();
    let (first, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(first.complete);
    h.outlet.take();

    fake.set_discovery(discovery_of(Vec::new()));
    let (missing, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(missing.complete);
    assert_eq!(h.store.known(ada.id).unwrap().len(), 1);
    assert_eq!(
        h.store.known(ada.id).unwrap()[0].found.missing_since,
        Some(h.now())
    );

    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let (back, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(back.complete);
    let found = h.store.known(ada.id).unwrap()[0].found;
    assert_eq!(found.missing_since, None);
    assert!(h.outlet.notices().is_empty());
    assert_eq!(h.board.inbox().rows.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn unreadable_new_known_and_archived_pull_requests_are_reported_but_not_archived_ones() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let new_pr = make_pr("PR_new", 1, "you");
    let known_pr = make_pr("PR_known", 2, "you");
    let archived_pr = make_pr("PR_archived", 3, "you");
    h.save(ada.id, known_pr.clone());
    h.save_found(ada.id, "PR_known", found(true, false, false));
    h.save(ada.id, archived_pr.clone());
    h.store
        .archive(&[h.key(ada.id, "PR_archived")], h.base)
        .unwrap();
    h.save_found(ada.id, "PR_archived", found(true, false, false));
    let mut archived_newer = archived_pr.clone();
    archived_newer.updated_at += 10;
    fake.omit_check.lock().unwrap().insert("PR_known".into());
    fake.omit_fetch.lock().unwrap().insert("PR_new".into());
    fake.omit_fetch.lock().unwrap().insert("PR_archived".into());
    fake.put(fetched(new_pr.clone()));
    fake.put(fetched(known_pr.clone()));
    fake.put(fetched(archived_newer.clone()));
    let mut discovery = discovery_of(vec![
        hit(&new_pr, found(true, false, false)),
        hit(&known_pr, found(true, false, false)),
        hit(&archived_newer, found(true, false, false)),
    ]);
    discovery.unreadable = vec!["acme/blocked".into()];
    fake.set_discovery(discovery);
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete, "{outcome:?}");
    assert_eq!(
        outcome.unreadable,
        vec!["acme/blocked", "acme/web#1", "acme/web#2"]
    );
    let known = h.store.known(ada.id).unwrap();
    assert!(known.iter().all(|item| item.id != "PR_new"));
    assert!(known.iter().any(|item| item.id == "PR_known"));
    assert!(
        known
            .iter()
            .find(|item| item.id == "PR_archived")
            .unwrap()
            .is_archived
    );
}

#[tokio::test(start_paused = true)]
async fn a_reopened_pull_request_leaves_the_archive() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    pr.state = State::Merged;
    h.save(ada.id, pr.clone());
    h.save_found(ada.id, "PR_1", found(true, false, false));
    h.store.archive(&[h.key(ada.id, "PR_1")], h.base).unwrap();
    let mut reopened = pr.clone();
    reopened.state = State::Open;
    reopened.updated_at += 20;
    fake.put(fetched(reopened.clone()));
    fake.set_discovery(discovery_of(vec![hit(
        &reopened,
        found(true, false, false),
    )]));
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete);
    let known = h.store.known(ada.id).unwrap();
    assert!(!known[0].is_archived);
    assert_eq!(known[0].state, State::Open);
    assert_eq!(h.board.inbox().rows.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_thread_resolved_without_a_new_updated_at_is_saved_and_published() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    pr.threads = vec![thread("T_1", vec![comment("C_1", "ben", h.base - 10)])];
    h.save(ada.id, pr.clone());
    h.save_found(ada.id, "PR_1", found(true, false, false));
    let mut check = super::fake::check_from(&pr);
    check.threads = vec![crate::github::ThreadCheck {
        id: "T_1".into(),
        is_resolved: true,
        is_outdated: false,
        resolved_by: Some(person("ada")),
    }];
    fake.check_answers
        .lock()
        .unwrap()
        .insert("PR_1".into(), check);
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let checked = fresh_checked();

    let (outcome, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(outcome.complete);
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
    let (stored, _) = h
        .store
        .pull_request(&h.key(ada.id, "PR_1"))
        .unwrap()
        .unwrap();
    assert!(stored.pull_request.threads[0].is_resolved);
    assert_eq!(h.outlet.inbox_changes(), 1);
}

#[tokio::test(start_paused = true)]
async fn awaits_checks_clears_after_two_minutes_although_github_answered_the_same() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut pr = make_pr("PR_1", 1, "you");
    pr.updated_at = h.now();
    pr.checks = crate::testing::no_checks();
    fake.put(fetched(pr.clone()));
    fake.set_discovery(discovery_of(vec![hit(&pr, found(true, false, false))]));
    let checked = fresh_checked();

    let (first, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(first.complete, "{first:?}");
    let (stored, _) = h
        .store
        .pull_request(&h.key(ada.id, "PR_1"))
        .unwrap()
        .unwrap();
    assert!(stored.pull_request.observed.awaits_checks);
    assert_eq!(stored.pull_request.observed.head_since, Some(pr.updated_at));
    h.outlet.take();
    fake.calls.lock().unwrap().clear();

    h.advance(121).await;
    let (second, _) = run(&h, ada.id, &fake, &checked).await;

    assert!(second.complete, "{second:?}");
    assert_eq!(fake.count(|call| matches!(call, Call::Fetch(_))), 0);
    assert_eq!(fake.count(|call| matches!(call, Call::Check(_))), 1);
    let (stored, _) = h
        .store
        .pull_request(&h.key(ada.id, "PR_1"))
        .unwrap()
        .unwrap();
    assert!(!stored.pull_request.observed.awaits_checks);
    assert_eq!(stored.pull_request.observed.head_since, Some(pr.updated_at));
    assert!(h.outlet.inbox_changes() >= 1);
}

#[tokio::test(start_paused = true)]
async fn two_hundred_tracked_pull_requests_are_all_checked_within_two_rounds() {
    let h = Harness::new();
    let ada = h.synced_account("ada");
    let fake = Fake::new("ada");
    let mut hits = Vec::new();
    let mut involved = Vec::new();
    for index in 0..200 {
        let id = format!("PR_{index:03}");
        let pr = make_pr(&id, index + 1, "ada");
        let is_involved = index % 10 == 0;
        h.save(ada.id, pr.clone());
        let flags = found(is_involved, false, !is_involved);
        h.save_found(ada.id, &id, flags);
        fake.put(fetched(pr.clone()));
        hits.push(hit(&pr, flags));
        if is_involved {
            involved.push(id);
        }
    }
    fake.set_discovery(discovery_of(hits));
    let checked = fresh_checked();

    let (first, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(first.complete);
    let first_checked = check_ids(&fake);
    assert_eq!(first_checked.len(), 150);
    fake.calls.lock().unwrap().clear();

    let (second, _) = run(&h, ada.id, &fake, &checked).await;
    assert!(second.complete);
    let second_checked = check_ids(&fake);
    let mut all: std::collections::HashSet<String> = first_checked.iter().cloned().collect();
    all.extend(second_checked.iter().cloned());
    assert_eq!(all.len(), 200);
    for id in &involved {
        assert!(first_checked.contains(id), "{id} not checked first");
        assert!(second_checked.contains(id), "{id} not checked second");
    }
}

pub(super) fn check_ids(fake: &Arc<Fake>) -> Vec<String> {
    let mut ids = Vec::new();
    for call in fake.calls() {
        if let Call::Check(batch) = call {
            ids.extend(batch);
        }
    }
    ids
}
