//! Integration tests for the needs_attention recompute. Exercises
//! [`super::recompute_attention`] through the enrichment write path so the
//! per-cycle transaction guarantees hold.

use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};

use super::super::enrichment::write_pr_updates;
use crate::db::DbHandle;

fn seed_db_with_pr() -> (DbHandle, i64, i64) {
    let mut conn = Connection::open_in_memory().expect("in-memory db");
    crate::db::migrate::run(&mut conn).expect("migrations");
    conn.execute_batch(
        "INSERT INTO accounts (id, label, host, login, created_at)
            VALUES (1, 'a', 'github.com', 'me', 0);
         INSERT INTO repos (id, account_id, owner, name, visibility)
            VALUES (10, 1, 'owner', 'repo', 'public');
         INSERT INTO pull_requests
            (id, repo_id, number, title, state, is_draft, author_login,
             created_at, updated_at, base_ref, head_ref)
            VALUES (100, 10, 42, 'placeholder', 'open', 0, '', 0, 0, 'main', 'feat');",
    )
    .unwrap();
    (Arc::new(Mutex::new(conn)), 10, 100)
}

fn seed_relation(db: &DbHandle, account_id: i64, pr_id: i64) {
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at, needs_attention)
                VALUES (?1, ?2, 0, 0, 0, 0, 0)",
            params![account_id, pr_id],
        )
        .unwrap();
}

fn read_needs_attention(db: &DbHandle, account_id: i64, pr_id: i64) -> i64 {
    db.lock()
        .unwrap()
        .query_row(
            "SELECT needs_attention FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
}

// --- needs_attention recompute tests (ADR 0031 roll-up) ---

#[test]
fn needs_attention_stays_zero_when_no_signal_fires() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);
}

#[test]
fn needs_attention_fires_on_thread_with_fresh_other_reply() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // 'me' authored the PR and engaged in a thread (t=10); a later
    // other-authored reply (t=20) lights the roll-up's (A) branch (ADR 0031).
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (1001, 100, 0, 0, 'RT_n');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2001, 1001, 'me',  'reply', 10),
                (2002, 1001, 'bob', 'pong',  20);",
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);
}

#[test]
fn needs_attention_fires_when_viewer_is_requested_reviewer() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // ADR 0033: branch C gates on `requested_at > read_at`. The seed relation
    // row leaves read_at NULL (coalesces to 0), so a positive onset lights it.
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 1000);",
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);
}

#[test]
fn needs_attention_fires_on_unread_mention() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO issue_comments
                (id, pull_request_id, author_login, body, created_at, mentions)
                VALUES (3001, 100, 'bob', 'hi @me', 10, ' me ');",
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);
}

#[test]
fn needs_attention_fires_on_changes_requested_for_pr_author() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // ADR 0033: branch D requires a synced blocking review (state +
    // positive submitted_at) past the open watermark, not just the PR-level
    // decision. The seed relation row's read_at is NULL (coalesces to 0).
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests
                SET author_login = 'me',
                    review_decision = 'CHANGES_REQUESTED'
              WHERE id = 100;
             INSERT INTO reviews
                (id, pull_request_id, reviewer_login, state, submitted_at)
                VALUES (9001, 100, 'bob', 'CHANGES_REQUESTED', 1000);",
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);
}

#[test]
fn needs_attention_does_not_fire_on_changes_requested_for_other_author() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // PR author is somebody else; CHANGES_REQUESTED on a PR you didn't
    // author isn't a signal for you.
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests
                SET author_login = 'someone-else',
                    review_decision = 'CHANGES_REQUESTED'
              WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);
}

#[test]
fn needs_attention_clears_when_signal_disappears() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // Cycle 1: fire on requested-reviewer signal (ADR 0033: requested_at >
    // read_at; the seed relation row's read_at is NULL -> 0).
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 1000);",
        )
        .unwrap();
    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);

    // Cycle 2: reviewer request rescinded.
    db.lock()
        .unwrap()
        .execute(
            "DELETE FROM requested_reviewers WHERE pull_request_id = ?1",
            params![pr_id],
        )
        .unwrap();
    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(
        read_needs_attention(&db, 1, pr_id),
        0,
        "removing the only signal must clear needs_attention"
    );
}

#[test]
fn recompute_is_a_noop_when_relation_row_missing() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    // Deliberately no `seed_relation` — Team-view path where this account
    // has no discovered relation to the PR.
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO issue_comments
                (id, pull_request_id, author_login, body, created_at, mentions)
                VALUES (3001, 100, 'bob', 'hi @me', 10, ' me ');",
        )
        .unwrap();

    // Should not error even with no relation row to update.
    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    let count: i64 = db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM pull_request_viewer_relations
              WHERE account_id = 1 AND pull_request_id = ?1",
            params![pr_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0, "missing relation row must remain missing");
}

// --- cross-host (login collision) isolation tests (issue #169) ---
//
// Two accounts share login `me` on different hosts. The PR is owned by
// account 1 (github.com). Without the host-aware joins the recompute
// would flag account 2 as the PR author / requested reviewer / etc.
// purely because the login string matches, even though account 2 lives
// on a different host and isn't the same identity.

/// Seed a fixture where the PR is owned by account 1 (github.com, login
/// `me`) and a second account on a different host shares the same login.
/// Both accounts get a relation row to the same PR so the recompute can run
/// for either.
fn seed_db_with_cross_host_login_collision() -> (DbHandle, i64, i64) {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (2, 'ghe', 'github.acme.corp', 'me', 0);",
        )
        .unwrap();
    seed_relation(&db, 1, pr_id);
    seed_relation(&db, 2, pr_id);
    (db, repo_id, pr_id)
}

#[test]
fn needs_attention_does_not_fire_cross_host_for_pr_author_match() {
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();

    // PR sits on github.com (account 1's host); author_login matches both
    // accounts' login string but the identity is only account 1's. Seed
    // an unresolved + involved thread via a `me`-authored comment so the
    // query-time involvement test would otherwise mark the thread as
    // involved for account 2 too (the EXISTS join is login-only). The
    // host-aware guard around signal #1 must reject the match.
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (1001, 100, 0, 0, 'RT_x');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (2001, 1001, 'me', 'reply', 10);",
        )
        .unwrap();

    write_pr_updates(&db, 2, repo_id, pr_id, None, None).unwrap();

    assert_eq!(
        read_needs_attention(&db, 2, pr_id),
        0,
        "account 2 lives on a different host, so the login-only author \
         match must not flag its needs_attention"
    );
}

#[test]
fn needs_attention_does_not_fire_cross_host_for_requested_reviewer_match() {
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();

    // Requested reviewer `me` on a github.com PR refers to the github.com
    // user, not account 2's ghe identity.
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();

    write_pr_updates(&db, 2, repo_id, pr_id, None, None).unwrap();

    assert_eq!(
        read_needs_attention(&db, 2, pr_id),
        0,
        "the requested reviewer is on the PR's host; cross-host login \
         match must not flag account 2"
    );
}

#[test]
fn needs_attention_does_not_fire_cross_host_for_changes_requested() {
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();

    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests
                SET author_login = 'me',
                    review_decision = 'CHANGES_REQUESTED'
              WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();

    write_pr_updates(&db, 2, repo_id, pr_id, None, None).unwrap();

    assert_eq!(
        read_needs_attention(&db, 2, pr_id),
        0,
        "CHANGES_REQUESTED on a github.com PR doesn't make account 2 \
         (different host) the author"
    );
}

#[test]
fn needs_attention_still_fires_same_host_for_pr_author_match() {
    // Regression guard: the host-aware join must not break the matching
    // account's recompute. Same fixture, but check the account that IS the PR
    // author still gets needs_attention=1 via the (A) branch (an other-authored
    // reply newer than its own comment).
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();

    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (1001, 100, 0, 0, 'RT_y');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2001, 1001, 'me',  'reply', 10),
                (2002, 1001, 'bob', 'pong',  20);",
        )
        .unwrap();

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();

    assert_eq!(
        read_needs_attention(&db, 1, pr_id),
        1,
        "account 1 is on the PR's host and the thread has a fresh reply - must flag"
    );
}

#[test]
fn needs_attention_does_not_fire_cross_host_for_mention() {
    // The same `@me` mention applies to whichever identity matches the PR's
    // host, which account 2 isn't.
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO issue_comments
                (id, pull_request_id, author_login, body, created_at, mentions)
                VALUES (3001, 100, 'bob', 'ping @me', 10, ' me ');",
        )
        .unwrap();

    write_pr_updates(&db, 2, repo_id, pr_id, None, None).unwrap();

    assert_eq!(read_needs_attention(&db, 2, pr_id), 0);
}

// ===== edge-with-re-arm dispatch (ADR 0031) =====
//
// `write_pr_updates` returns the per-unit triggers the sync worker dispatches
// after commit. These tests drive the re-arm logic end-to-end through that
// path so the per-PR `last_emitted_activity_at` dedup is exercised exactly as
// the worker runs it.

use crate::notify::{NotificationKind, NotificationUnitKind};

fn read_last_emitted(db: &DbHandle, account_id: i64, pr_id: i64) -> i64 {
    db.lock()
        .unwrap()
        .query_row(
            "SELECT COALESCE(last_emitted_activity_at, 0)
               FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
}

/// Seed a thread (`me` authored the PR + engaged) with one other-authored
/// reply at `reply_at`. Returns nothing; the caller drives the cycles.
fn seed_authored_thread_with_reply(db: &DbHandle, node_id: &str, my_at: i64, reply_at: i64) {
    db.lock()
        .unwrap()
        .execute_batch(&format!(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id, path, line)
                VALUES (1001, 100, 0, 0, '{node_id}', 'src/a.rs', 4);
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2001, 1001, 'me',  'mine',  {my_at}),
                (2002, 1001, 'bob', 'reply', {reply_at});"
        ))
        .unwrap();
}

#[test]
fn rearm_emits_once_then_stays_quiet_then_refires_on_new_reply() {
    // 3-cycle re-arm test (per-PR): a crossing fires exactly one dispatch and
    // advances last_emitted; a quiet cycle with the PR still needing me fires
    // nothing; a genuinely-new later reply fires again exactly once.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_authored_thread_with_reply(&db, "RT_a", 10, 20);

    // Cycle 1: crossing at t=20 -> one trigger, last_emitted advances to 20.
    let t1 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(t1.len(), 1, "first crossing emits exactly one trigger");
    assert_eq!(t1[0].kind, NotificationKind::NeedsAttention);
    assert_eq!(t1[0].unit_kind, NotificationUnitKind::Thread);
    assert_eq!(t1[0].unit_ref.as_deref(), Some("RT_a"));
    assert_eq!(t1[0].newest_activity_at, Some(20));
    assert_eq!(read_last_emitted(&db, 1, pr_id), 20);
    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);

    // Cycle 2: no new activity, PR still needs me -> zero dispatch, watermark
    // unchanged.
    let t2 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(t2.is_empty(), "no new activity must not re-fire");
    assert_eq!(read_last_emitted(&db, 1, pr_id), 20);

    // Cycle 3: a genuinely-new later other reply at t=30 -> fires once more.
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (2003, 1001, 'carol', 'again', 30)",
            [],
        )
        .unwrap();
    let t3 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(t3.len(), 1, "a new later reply re-fires exactly once");
    assert_eq!(t3[0].newest_activity_at, Some(30));
    assert_eq!(read_last_emitted(&db, 1, pr_id), 30);
}

#[test]
fn two_units_one_cycle_emit_one_trigger_tagged_with_newest() {
    // Per-PR coarseness: two units crossing in one cycle produce ONE trigger,
    // tagged with the unit holding the newest crossing activity.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id, path, line)
                VALUES (1001, 100, 0, 0, 'RT_old', 'a.rs', 1),
                       (1002, 100, 0, 0, 'RT_new', 'b.rs', 2);
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2001, 1001, 'me',  'mine', 5),
                (2002, 1001, 'bob', 'old reply', 20),
                (2003, 1002, 'me',  'mine', 5),
                (2004, 1002, 'bob', 'new reply', 40);",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(triggers.len(), 1, "two units in one cycle => one trigger");
    assert_eq!(
        triggers[0].unit_ref.as_deref(),
        Some("RT_new"),
        "tagged with the unit holding the newest crossing activity"
    );
    assert_eq!(triggers[0].newest_activity_at, Some(40));
}

#[test]
fn marking_a_unit_seen_re_arms_for_a_later_reply() {
    // read re-arms: marking the thread seen advances its watermark; a later
    // new other-reply dispatches again.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_authored_thread_with_reply(&db, "RT_r", 10, 20);

    let t1 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(t1.len(), 1);

    // Mark the thread seen past the last reply.
    {
        let conn = db.lock().unwrap();
        crate::triage::units::advance_thread_seen(&conn, 1, "RT_r", 25).unwrap();
    }
    // Cycle with no new activity: the PR no longer needs me (seen past the
    // reply), so no dispatch.
    let t2 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(t2.is_empty(), "seen past the reply => quiet");
    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);

    // A later new other reply re-lights and re-fires.
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (2003, 1001, 'bob', 'later', 30)",
            [],
        )
        .unwrap();
    let t3 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(t3.len(), 1, "later reply past the seen mark re-fires");
    assert_eq!(t3[0].newest_activity_at, Some(30));
}

#[test]
fn dedup_same_comment_across_cycles_fires_once_old_comment_never() {
    // A single new comment seen across two cycles fires one toast; an old
    // (pre-watermark) comment fires nothing.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);

    // Pre-seed last_emitted past an old comment so it never fires.
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_request_viewer_relations
                SET last_emitted_activity_at = 100
              WHERE account_id = 1 AND pull_request_id = 100",
            [],
        )
        .unwrap();
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (1001, 100, 0, 0, 'RT_d');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2001, 1001, 'me',  'mine', 5),
                (2002, 1001, 'bob', 'old',  50);",
        )
        .unwrap();

    // Old comment (t=50) is below the last_emitted watermark (100) -> no fire.
    let t_old = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(t_old.is_empty(), "pre-watermark comment must not fire");

    // A genuinely-new comment at t=150 fires once.
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (2003, 1001, 'bob', 'new', 150)",
            [],
        )
        .unwrap();
    let first = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(first.len(), 1, "new comment fires once");
    // Same comment, next cycle, nothing new -> no re-fire.
    let second = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(
        second.is_empty(),
        "same comment must not re-fire next cycle"
    );
}

#[test]
fn general_stream_three_comments_one_cycle_emit_at_most_one() {
    // The general stream is one unit: three new other issue_comments in one
    // cycle produce at most one general-unit toast; marking the stream seen
    // clears it.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO issue_comments
                (id, pull_request_id, author_login, body, created_at) VALUES
                (3001, 100, 'bob',   'one',   10),
                (3002, 100, 'carol', 'two',   20),
                (3003, 100, 'dave',  'three', 30);",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(
        triggers.len(),
        1,
        "general stream is one unit => one trigger"
    );
    assert_eq!(triggers[0].unit_kind, NotificationUnitKind::General);
    assert!(triggers[0].unit_ref.is_none());
    assert_eq!(triggers[0].newest_activity_at, Some(30));

    // Marking the stream seen clears it: next cycle, no new activity, no fire,
    // roll-up drops to 0.
    {
        let conn = db.lock().unwrap();
        crate::triage::units::advance_general_stream_seen(&conn, 1, pr_id, 40).unwrap();
    }
    let after = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(after.is_empty(), "seen general stream stays quiet");
    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);
}

#[test]
fn mentioning_review_emits_review_unit_then_seen_clears_it() {
    // ADR 0033: a fresh other-authored formal review whose body @-mentions the
    // viewer, past `reviews_seen_at`, yields a `Review`-kind trigger. Marking
    // the reviews stream seen past it yields none.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me' WHERE id = 100;
             INSERT INTO reviews
                (id, pull_request_id, reviewer_login, state, submitted_at, body, mentions)
                VALUES (8001, 100, 'bob', 'COMMENTED', 20, 'hey @me take a look', ' me ');",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(
        triggers.len(),
        1,
        "reviews stream is one unit => one trigger"
    );
    assert_eq!(triggers[0].kind, NotificationKind::NeedsAttention);
    assert_eq!(triggers[0].unit_kind, NotificationUnitKind::Review);
    assert!(
        triggers[0].unit_ref.is_none(),
        "the reviews unit carries no unit_ref (peer to the general stream)"
    );
    assert_eq!(triggers[0].newest_activity_at, Some(20));
    assert_eq!(read_needs_attention(&db, 1, pr_id), 1);

    // Marking the reviews stream seen past the review clears it: next cycle, no
    // new activity, no fire, roll-up drops to 0.
    {
        let conn = db.lock().unwrap();
        crate::triage::units::advance_reviews_seen(&conn, 1, pr_id, 40).unwrap();
    }
    let after = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(after.is_empty(), "seen reviews stream stays quiet");
    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);
}

#[test]
fn node_id_keying_survives_thread_delete_and_readd() {
    // node_id keying: a thread seen at one row id keeps the watermark after a
    // delete + re-add under a new row id, so the re-arm dedup still applies.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_authored_thread_with_reply(&db, "RT_keep", 10, 20);

    write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    {
        let conn = db.lock().unwrap();
        crate::triage::units::advance_thread_seen(&conn, 1, "RT_keep", 25).unwrap();
    }

    // Delete + re-add the thread node under a new row id, replaying the same
    // comments (a paginated fetch can do this).
    db.lock()
        .unwrap()
        .execute_batch(
            "DELETE FROM review_threads WHERE id = 1001;
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id, path, line)
                VALUES (1009, 100, 0, 0, 'RT_keep', 'src/a.rs', 4);
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (2101, 1009, 'me',  'mine',  10),
                (2102, 1009, 'bob', 'reply', 20);",
        )
        .unwrap();

    // The seen watermark (25) still applies via node_id, so the replayed
    // reply (20) is below it -> quiet.
    let after = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(
        after.is_empty(),
        "node-keyed seen survives delete+re-add; replayed reply stays quiet"
    );
    assert_eq!(read_needs_attention(&db, 1, pr_id), 0);
}

// ===== role-obligation dispatch (ADR 0031 amendment, issue #450) =====
//
// The viewer NEWLY acquiring a role obligation - becomes a requested reviewer,
// OR their authored PR flips to CHANGES_REQUESTED - fires ONE role trigger,
// deduped via `last_emitted_role` so it does not re-fire while the obligation
// persists, re-armed when it clears and later reappears. A separate dedup from
// `last_emitted_activity_at`: a PR may emit both a conversation trigger and a
// role trigger in one cycle.

fn read_last_emitted_role(db: &DbHandle, account_id: i64, pr_id: i64) -> Option<String> {
    db.lock()
        .unwrap()
        .query_row(
            "SELECT last_emitted_role FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id],
            |r| r.get::<_, Option<String>>(0),
        )
        .unwrap()
}

/// Bob asks for changes in a review submitted at `submitted_at`.
fn seed_blocking_review(db: &DbHandle, submitted_at: i64) {
    db.lock()
        .unwrap()
        .execute(
            "INSERT INTO reviews (pull_request_id, reviewer_login, state, submitted_at)
                VALUES (100, 'bob', 'CHANGES_REQUESTED', ?1)",
            params![submitted_at],
        )
        .unwrap();
}

fn open_pr(db: &DbHandle, read_at: i64) {
    let conn = db.lock().unwrap();
    crate::triage::units::advance_read_watermark(&conn, 1, 100, read_at).unwrap();
}

/// Filter the cycle's triggers down to role-obligation kinds (the two role
/// `unit_kind`s) so a conversation trigger in the same cycle doesn't confuse
/// the role-only assertions.
fn role_triggers(
    triggers: &[crate::notify::NotificationTrigger],
) -> Vec<&crate::notify::NotificationTrigger> {
    triggers
        .iter()
        .filter(|t| {
            matches!(
                t.unit_kind,
                NotificationUnitKind::ReviewRequest | NotificationUnitKind::ChangesRequested
            )
        })
        .collect()
}

#[test]
fn becoming_requested_reviewer_emits_one_role_trigger() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    let roles = role_triggers(&triggers);
    assert_eq!(roles.len(), 1, "becoming a requested reviewer emits once");
    assert_eq!(roles[0].unit_kind, NotificationUnitKind::ReviewRequest);
    assert!(roles[0].unit_ref.is_none());
    assert!(roles[0].newest_activity_at.is_none(), "role carries no ts");
    assert!(
        roles[0].deep_link_url.is_some(),
        "PR conversation deep link"
    );
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id).as_deref(),
        Some("review_request")
    );
}

#[test]
fn still_requested_next_cycle_emits_nothing() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();

    let first = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(role_triggers(&first).len(), 1);

    // Cycle 2: obligation persists, nothing else changed -> zero role triggers.
    let second = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(
        role_triggers(&second).is_empty(),
        "the same obligation must not re-fire while it persists"
    );
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id).as_deref(),
        Some("review_request")
    );
}

#[test]
fn removed_from_requested_reviewers_rearms_then_refires() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();
    assert_eq!(
        role_triggers(&write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap()).len(),
        1
    );

    // Removed (review submitted): the marker re-arms to NULL.
    db.lock()
        .unwrap()
        .execute(
            "DELETE FROM requested_reviewers WHERE pull_request_id = ?1",
            params![pr_id],
        )
        .unwrap();
    let cleared = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(
        role_triggers(&cleared).is_empty(),
        "clearing the obligation emits nothing"
    );
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id),
        None,
        "marker re-arms to NULL when the obligation clears"
    );

    // Re-added: emits again.
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();
    let readded = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(
        role_triggers(&readded).len(),
        1,
        "re-adding the obligation re-fires once"
    );
}

#[test]
fn authored_pr_changes_requested_emits_then_rearms_on_approval_then_refires() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_blocking_review(&db, 20);
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests
                SET author_login = 'me', review_decision = 'CHANGES_REQUESTED'
              WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();

    let t1 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    let r1 = role_triggers(&t1);
    assert_eq!(r1.len(), 1, "CHANGES_REQUESTED on my PR emits once");
    assert_eq!(r1[0].unit_kind, NotificationUnitKind::ChangesRequested);
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id).as_deref(),
        Some("changes_requested")
    );

    // Decision flips to APPROVED -> re-arm.
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests SET review_decision = 'APPROVED' WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();
    let t2 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(role_triggers(&t2).is_empty(), "approval emits nothing");
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id),
        None,
        "approval re-arms the marker"
    );

    // Flips back to CHANGES_REQUESTED -> emits again.
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests SET review_decision = 'CHANGES_REQUESTED' WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();
    let t3 = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(
        role_triggers(&t3).len(),
        1,
        "flipping back to CHANGES_REQUESTED re-fires"
    );
}

#[test]
fn changes_requested_wins_when_both_obligations_hold() {
    // Author + requested are mutually exclusive in practice; if both somehow
    // held, prefer 'changes_requested'.
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_blocking_review(&db, 20);
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests
                SET author_login = 'me', review_decision = 'CHANGES_REQUESTED'
              WHERE id = 100;
             INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    let roles = role_triggers(&triggers);
    assert_eq!(roles.len(), 1, "exactly one role trigger");
    assert_eq!(
        roles[0].unit_kind,
        NotificationUnitKind::ChangesRequested,
        "changes_requested wins over review_request"
    );
}

#[test]
fn changes_requested_on_other_authors_pr_emits_no_role_trigger() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_blocking_review(&db, 20);
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests
                SET author_login = 'someone-else', review_decision = 'CHANGES_REQUESTED'
              WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(
        role_triggers(&triggers).is_empty(),
        "CHANGES_REQUESTED on a PR I didn't author is not my obligation"
    );
    assert_eq!(read_last_emitted_role(&db, 1, pr_id), None);
}

#[test]
fn conversation_crossing_and_new_role_in_one_cycle_emit_both() {
    // Separate dedups: a conversation crossing AND a new role obligation in one
    // cycle produce two triggers (one conversation, one role).
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    // 'me' authored the PR + a thread crossing, AND CHANGES_REQUESTED on it.
    seed_authored_thread_with_reply(&db, "RT_both", 10, 20);
    seed_blocking_review(&db, 20);
    db.lock()
        .unwrap()
        .execute(
            "UPDATE pull_requests SET review_decision = 'CHANGES_REQUESTED' WHERE id = ?1",
            params![pr_id],
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(triggers.len(), 2, "one conversation + one role trigger");
    let conv = triggers
        .iter()
        .filter(|t| t.unit_kind == NotificationUnitKind::Thread)
        .count();
    let role = role_triggers(&triggers);
    assert_eq!(conv, 1, "the thread crossing emits");
    assert_eq!(role.len(), 1, "the role obligation emits");
    assert_eq!(role[0].unit_kind, NotificationUnitKind::ChangesRequested);
    // Both dedup markers advanced.
    assert_eq!(read_last_emitted(&db, 1, pr_id), 20);
    assert_eq!(
        read_last_emitted_role(&db, 1, pr_id).as_deref(),
        Some("changes_requested")
    );
}

#[test]
fn a_request_from_before_the_pr_was_opened_emits_nothing_until_the_next_one() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();
    open_pr(&db, 30);
    let opened = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(role_triggers(&opened).is_empty());

    db.lock()
        .unwrap()
        .execute("UPDATE requested_reviewers SET requested_at = 40", [])
        .unwrap();
    let asked_again = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(role_triggers(&asked_again).len(), 1);
}

#[test]
fn a_second_blocking_review_emits_again_once_the_pr_was_opened_in_between() {
    let (db, repo_id, pr_id) = seed_db_with_pr();
    seed_relation(&db, 1, pr_id);
    seed_blocking_review(&db, 20);
    db.lock()
        .unwrap()
        .execute_batch(
            "UPDATE pull_requests SET author_login = 'me', review_decision = 'CHANGES_REQUESTED'",
        )
        .unwrap();
    let first = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(role_triggers(&first).len(), 1);

    open_pr(&db, 30);
    let opened = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert!(role_triggers(&opened).is_empty());

    seed_blocking_review(&db, 40);
    let second = write_pr_updates(&db, 1, repo_id, pr_id, None, None).unwrap();
    assert_eq!(role_triggers(&second).len(), 1);
}

#[test]
fn role_dispatch_is_a_noop_cross_host() {
    // Account 2 (github.acme.corp) shares login `me`; a requested-reviewer
    // record on the github.com PR refers to the github.com identity, so
    // account 2's scan early-exits on the host mismatch and emits no role
    // trigger / sets no marker.
    let (db, repo_id, pr_id) = seed_db_with_cross_host_login_collision();
    db.lock()
        .unwrap()
        .execute_batch(
            "INSERT INTO requested_reviewers
                (pull_request_id, login, reviewer_type, requested_at)
                VALUES (100, 'me', 'user', 20);",
        )
        .unwrap();

    let triggers = write_pr_updates(&db, 2, repo_id, pr_id, None, None).unwrap();
    assert!(
        role_triggers(&triggers).is_empty(),
        "cross-host account must not emit a role trigger"
    );
    assert_eq!(
        read_last_emitted_role(&db, 2, pr_id),
        None,
        "cross-host scan must not touch the marker"
    );
}
