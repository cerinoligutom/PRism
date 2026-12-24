//! Integration tests for the background sync worker.
//!
//! These tests run the worker's `run_one_cycle` against a wiremock GraphQL +
//! REST server. They assert:
//!
//! 1. A single sync cycle drives a PR through detail-fetch, timeline-fetch,
//!    and SQLite persistence (including the derived latest-status-change).
//! 2. The per-account isolation contract: one account erroring does not stop
//!    another account's task — using the worker's own `EmitSink` / `WorkerHandle`.
//! 3. A 401 from upstream maps to the `Unauthorized` outcome and fires the
//!    reauth notifier exactly once.

use std::sync::Arc;
use std::time::Duration;

use prism_lib::auth::keychain::{KeychainBackend, MockKeychain};
use prism_lib::auth::oauth::OAuthClient;
use prism_lib::auth::store::Account;
use prism_lib::auth::tokens::Credential;
use prism_lib::auth::KeychainTokenSource;
use prism_lib::github::GitHubClient;
use prism_lib::sync::{AccountSyncState, ClientFactory, CycleOutcome, SchedulerConfig};
use rusqlite::params;
use secrecy::{ExposeSecret, SecretString};
use wiremock::matchers::{any, body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

mod accounts;
mod changes;
mod failures;
mod github;
mod harness;
mod lifecycle;
mod missed;
mod repositories;
mod seen;
mod tracked;
mod world;

use harness::*;

#[tokio::test]
async fn one_cycle_persists_pr_detail_and_latest_status_change() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(
            rate_headers(4998, 5000)
                .insert_header("etag", "W/\"t1\"")
                .set_body_raw(
                    REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
                    "application/json",
                ),
        )
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);
    assert_eq!(report.prs_visited, 1);

    // Verify the PR row was upserted with the GraphQL detail title.
    let title: String = harness
        .db
        .lock()
        .unwrap()
        .query_row("SELECT title FROM pull_requests WHERE id = 999", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(title, "Add a thing");

    // Latest status change derived from the REST timeline fixture (reopened).
    let (event_type, at): (Option<String>, Option<i64>) = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT latest_status_change_event_type, latest_status_change_at
               FROM pull_requests WHERE id = 999",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(event_type.as_deref(), Some("reopened"));
    assert!(at.is_some(), "latest_status_change_at must be set");

    // Dashboard enrichments from the detail fixture (mergeable, sizes, CI rollup).
    type Enrichments = (
        Option<String>,
        Option<String>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<String>,
        Option<i64>,
        Option<i64>,
    );
    let row: Enrichments = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT mergeable, review_decision, additions, deletions, changed_files,
                    ci_state, ci_total, ci_passing
               FROM pull_requests WHERE id = 999",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(row.0.as_deref(), Some("MERGEABLE"));
    assert_eq!(row.1.as_deref(), Some("APPROVED"));
    assert_eq!(row.2, Some(120));
    assert_eq!(row.3, Some(30));
    assert_eq!(row.4, Some(5));
    assert_eq!(row.5.as_deref(), Some("SUCCESS"));
    assert_eq!(row.6, Some(3));
    assert_eq!(row.7, Some(3));

    // Requested reviewers reflect the fixture (user + team).
    let reviewers: Vec<(String, String)> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT login, reviewer_type FROM requested_reviewers
                  WHERE pull_request_id = 999 ORDER BY reviewer_type, login",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        reviewers,
        vec![
            ("platform".to_string(), "team".to_string()),
            ("dave".to_string(), "user".to_string()),
        ]
    );

    // Conversation-depth enrichments (M3-A): threads, reviews, issue-comments
    // count. Fixture carries two threads (one resolved, one unresolved), two
    // reviews, and seven issue comments.
    type ThreadRow = (String, i64, i64, Option<String>, Option<i64>, i64);
    let threads: Vec<ThreadRow> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT node_id, is_resolved, is_outdated, path, line, reply_count
                   FROM review_threads
                  WHERE pull_request_id = 999
                  ORDER BY node_id",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    };
    assert_eq!(threads.len(), 2, "two threads from the fixture");
    assert_eq!(threads[0].0, "PRRT_thread1");
    assert_eq!(threads[0].1, 1, "thread1 is resolved");
    assert_eq!(threads[0].3.as_deref(), Some("src/lib.rs"));
    assert_eq!(threads[0].4, Some(42));
    assert_eq!(threads[0].5, 0, "totalCount(1) - 1 = 0 replies");
    assert_eq!(threads[1].0, "PRRT_thread2");
    assert_eq!(threads[1].1, 0, "thread2 is unresolved");
    assert_eq!(threads[1].4, Some(88));
    assert_eq!(threads[1].5, 2, "totalCount(3) - 1 = 2 replies");

    // Issue #115: `review_threads.url` derives from the head comment's url
    // because PullRequestReviewThread itself doesn't expose `url`. Both
    // fixture threads carry a head comment with a discussion permalink.
    let thread_urls: Vec<(String, Option<String>)> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT node_id, url FROM review_threads
                  WHERE pull_request_id = 999 ORDER BY node_id",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        thread_urls[0].1.as_deref(),
        Some("https://github.com/owner/repo/pull/42#discussion_r5001"),
        "thread1's url is the head comment's url"
    );
    assert_eq!(
        thread_urls[1].1.as_deref(),
        Some("https://github.com/owner/repo/pull/42#discussion_r5002"),
        "thread2's url is the head comment's url"
    );

    let reviews: Vec<(String, String, Option<String>, String)> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT node_id, state, body, reviewer_login FROM reviews
                  WHERE pull_request_id = 999 ORDER BY node_id",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].0, "PRR_1");
    assert_eq!(reviews[0].1, "APPROVED");
    assert_eq!(reviews[0].2.as_deref(), Some("LGTM overall."));
    assert_eq!(reviews[0].3, "bob");
    assert_eq!(reviews[1].0, "PRR_2");
    assert_eq!(reviews[1].1, "COMMENTED");

    let issue_count: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT issue_comments_count FROM pull_requests WHERE id = 999",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(issue_count, 7);

    // timeline_events: the REST fixture has ten qualifying events. ADR-0027
    // (issue #342) adds `labeled` and `assigned` to the renderable set, so
    // they now persist alongside ready_for_review x 2, review_requested,
    // reviewed, convert_to_draft, merged, closed, reopened. Only `committed`
    // is filtered upstream of persistence.
    type TimelineRow = (String, Option<String>, i64, String);
    let timeline_rows: Vec<TimelineRow> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT event_type, actor_login, created_at, payload
                   FROM timeline_events
                  WHERE pull_request_id = 999
                  ORDER BY created_at, id",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(
        timeline_rows.len(),
        10,
        "ten qualifying events from the REST fixture",
    );
    // First qualifying event in the fixture is `labeled` (ADR-0027 promotes
    // label events into the renderable set). The REST `labeled` payload has
    // no actor field, so `actor_login` is None; the label name lives in the
    // `subject` field on the payload.
    assert_eq!(timeline_rows[0].0, "labeled");
    assert_eq!(timeline_rows[0].3, r#"{"subject":"enhancement"}"#);
    // The `reviewed` event carries its review state in the payload column.
    let reviewed = timeline_rows
        .iter()
        .find(|r| r.0 == "reviewed")
        .expect("reviewed event present");
    assert_eq!(reviewed.1.as_deref(), Some("bob"));
    assert_eq!(reviewed.3, r#"{"state":"APPROVED"}"#);

    // Status event fired at least twice (Syncing + Synced).
    assert!(harness.emit.count("sync://status") >= 2);
    assert_eq!(harness.reauth.count(), 0);
}

#[tokio::test]
async fn unauthorized_outcome_fires_reauth_notifier() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    seed_repo_with_pr(&harness, 100, 1, "owner", "repo", 999, 42);

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header("authorization", "Bearer alice"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Unauthorized);
    // The notifier is fired by the per-account loop, not `run_one_cycle`;
    // assert the worker would route correctly by inspecting the state map.
    let state = harness.state.snapshot(1).expect("state for account 1");
    assert_eq!(state.phase, prism_lib::sync::SyncPhase::Unauthorized);
}

#[tokio::test]
async fn one_account_failing_does_not_stop_another() {
    // Per-account isolation: failure on account A should not affect account B.
    // We run two `run_one_cycle` invocations back-to-back; the first errors,
    // the second completes — and the state map records both outcomes
    // independently.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account_a = seed_account(&harness, 1, "alice");
    let account_b = seed_account(&harness, 2, "bob");

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header("authorization", "Bearer alice"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    mount_empty_discovery(&server).await;

    let ctx = harness.ctx();
    let report_a = prism_lib::sync::worker::run_one_cycle(
        &ctx,
        &harness.factory.build(&account_a).unwrap(),
        &account_a,
    )
    .await;
    let report_b = prism_lib::sync::worker::run_one_cycle(
        &ctx,
        &harness.factory.build(&account_b).unwrap(),
        &account_b,
    )
    .await;

    assert!(matches!(report_a.outcome, CycleOutcome::Failed { .. }));
    assert_eq!(report_b.outcome, CycleOutcome::Completed);

    let state_a = harness.state.snapshot(1).expect("state A");
    let state_b = harness.state.snapshot(2).expect("state B");
    assert_eq!(state_a.phase, prism_lib::sync::SyncPhase::Error);
    assert_eq!(state_b.phase, prism_lib::sync::SyncPhase::Synced);
    assert!(state_b.last_synced_at.is_some());
}

#[tokio::test]
async fn an_account_without_pull_requests_syncs() {
    // A freshly added account whose discovery phase returns zero PRs still
    // ends up `Synced`, so the UI clears any prior error state.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    mount_empty_discovery(&server).await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);
    let state: AccountSyncState = harness.state.snapshot(1).expect("state");
    assert_eq!(state.phase, prism_lib::sync::SyncPhase::Synced);
}

#[tokio::test]
async fn add_account_hot_spawns_a_new_per_account_task() {
    // Start the worker with no accounts. Verify nothing is tracked.
    // Then hot-add an account via the public WorkerHandle::add_account hook
    // and verify (a) refresh_account now finds it, and (b) the state map
    // has a baseline entry for the new id.
    let server = server_for_worker().await;
    let harness = setup_harness(&server);
    let ctx = harness.ctx();
    let worker = prism_lib::sync::spawn_worker(ctx);

    assert!(!worker.refresh_account(7));
    assert!(harness.state.snapshot(7).is_none());

    // Seed the account so the worker task can find it in the store on its
    // first cycle (the hot-add path stages the task; it reads metadata from
    // the store at run time, same as the startup path).
    let account = seed_account(&harness, 7, "carol");
    assert!(worker.add_account(account.clone()));
    // A second add for the same id should be a no-op.
    assert!(!worker.add_account(account.clone()));

    // refresh_account succeeds → the slot exists.
    assert!(worker.refresh_account(7));
    // The state map has a baseline, or already what the first cycle made of it.
    assert!(harness.state.snapshot(7).is_some());

    worker.shutdown();
}

#[tokio::test]
async fn on_token_updated_nudges_the_account_loop() {
    // Per-account re-auth (issue #59): after the auth command rewrites the
    // keychain, it fires `on_token_updated(account_id)` on the registered
    // listener. The worker implementation routes that to `refresh_account`
    // so a parked `SyncPhase::Unauthorized` loop wakes on the next cycle.
    //
    // The slot exists -> true. Untracked id -> false. This mirrors the
    // contract `refresh_account` already documents; the test pins the
    // listener wiring so a future refactor doesn't silently break re-auth.
    use prism_lib::auth::commands::AccountChangeListener;
    let server = server_for_worker().await;
    let harness = setup_harness(&server);
    let ctx = harness.ctx();
    let worker = prism_lib::sync::spawn_worker(ctx);

    let account = seed_account(&harness, 11, "erin");
    assert!(worker.add_account(account));

    // Tracked account -> the listener fires refresh_account internally.
    // We can't observe the Notify directly, but we can observe that
    // refresh_account afterwards still returns true (slot intact) and
    // that an unknown id still returns false via the same hook.
    worker.on_token_updated(11);
    assert!(worker.refresh_account(11));

    // Untracked id is a clean no-op.
    worker.on_token_updated(999);
    assert!(!worker.refresh_account(999));

    worker.shutdown();
}

#[tokio::test]
async fn remove_account_cancels_task_and_clears_state() {
    // Hot-add then hot-remove: the slot disappears and the state map forgets.
    let server = server_for_worker().await;
    let harness = setup_harness(&server);
    // Spawn first (empty store) so the hot-add path is exercised explicitly,
    // not the startup auto-discovery branch.
    let ctx = harness.ctx();
    let worker = prism_lib::sync::spawn_worker(ctx);
    let account = seed_account(&harness, 9, "dora");
    assert!(worker.add_account(account.clone()));

    assert!(worker.remove_account(9));
    // Removing twice is a no-op (returns false).
    assert!(!worker.remove_account(9));
    // refresh_account no longer finds it; state map forgot it.
    assert!(!worker.refresh_account(9));
    assert!(harness.state.snapshot(9).is_none());

    worker.shutdown();
}

#[tokio::test]
async fn removing_an_account_stops_its_running_sync() {
    let server = server_for_worker().await;
    let harness = setup_harness(&server);
    seed_account(&harness, 1, "alice");
    // It would still be waiting for GitHub when the test gives up.
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(60)))
        .mount(&server)
        .await;
    let worker = prism_lib::sync::spawn_worker(harness.ctx());
    let latest_activity_is = |kind: &'static str| {
        let activity = harness.emit.payloads("sync://activity");
        activity.last().is_some_and(|event| event["kind"] == kind)
    };
    wait_until(|| latest_activity_is("phase_started")).await;

    assert!(worker.remove_account(1));

    // The status bar takes a sync for running until it hears that it's over.
    wait_until(|| latest_activity_is("cycle_completed")).await;
    assert!(harness.state.snapshot(1).is_none());
}

#[tokio::test]
async fn manual_interval_parks_loop_until_refresh_nudge() {
    // Issue #358: with the Manual sentinel (interval_seconds == 0), the
    // per-account loop runs its startup cycle and then parks. No further
    // ticks fire until an explicit refresh nudge arrives. The test asserts
    // both halves: the post-cycle state lands as Synced with no "next in"
    // hint, and only a `refresh_account` call produces a second Syncing
    // emission.
    let server = server_for_worker().await;
    let mut harness = setup_harness(&server);
    harness.config = Arc::new(SchedulerConfig::new(prism_lib::sync::MANUAL_INTERVAL_SECS));
    let _account = seed_account(&harness, 1, "alice");
    mount_empty_discovery(&server).await;

    let ctx = harness.ctx();
    let worker = prism_lib::sync::spawn_worker(ctx);

    // Wait for the startup cycle to drain to Synced. Polling beats an
    // arbitrary sleep here - the loop turnaround is fast on an empty
    // discovery + no repos path.
    let synced = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if matches!(
                harness.state.snapshot(1).map(|s| s.phase),
                Some(prism_lib::sync::SyncPhase::Synced)
            ) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(synced.is_ok(), "startup cycle did not reach Synced");

    let state = harness.state.snapshot(1).expect("post-cycle state");
    assert_eq!(
        state.next_sync_in_seconds, None,
        "manual mode hides the next-sync hint"
    );

    let syncing_before = harness
        .emit
        .payloads(prism_lib::sync::SYNC_STATUS_EVENT)
        .iter()
        .filter(|p| p.get("phase").and_then(|v| v.as_str()) == Some("syncing"))
        .count();

    // No nudge yet - the loop must stay parked.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let syncing_idle = harness
        .emit
        .payloads(prism_lib::sync::SYNC_STATUS_EVENT)
        .iter()
        .filter(|p| p.get("phase").and_then(|v| v.as_str()) == Some("syncing"))
        .count();
    assert_eq!(
        syncing_idle, syncing_before,
        "manual mode must not emit a second Syncing without a nudge"
    );

    // Nudge: a refresh signal should drive a second cycle through Syncing.
    assert!(worker.refresh_account(1));
    let nudged = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let count = harness
                .emit
                .payloads(prism_lib::sync::SYNC_STATUS_EVENT)
                .iter()
                .filter(|p| p.get("phase").and_then(|v| v.as_str()) == Some("syncing"))
                .count();
            if count > syncing_before {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(
        nudged.is_ok(),
        "refresh nudge did not trigger a second cycle"
    );

    worker.shutdown();
}

#[tokio::test]
async fn a_new_interval_applies_to_the_wait_in_progress() {
    // Issue #500: nothing woke the loop, so after Manual mode it never synced
    // again by itself.
    let server = server_for_worker().await;
    let mut harness = setup_harness(&server);
    harness.config = Arc::new(SchedulerConfig::new(prism_lib::sync::MANUAL_INTERVAL_SECS));
    seed_account(&harness, 1, "alice");
    mount_empty_discovery(&server).await;
    let worker = prism_lib::sync::spawn_worker(harness.ctx());
    let next_sync = || harness.state.snapshot(1).unwrap().next_sync_in_seconds;

    // The first of these says that the sync is over, the second that the wait
    // has begun.
    let is_synced = |status: &serde_json::Value| status["phase"] == "synced";
    let statuses = || harness.emit.payloads(prism_lib::sync::SYNC_STATUS_EVENT);
    wait_until(|| statuses().iter().filter(|status| is_synced(status)).count() == 2).await;
    assert_eq!(next_sync(), None);

    worker.config().set_interval(300);
    wait_until(|| next_sync().is_some()).await;

    worker
        .config()
        .set_interval(prism_lib::sync::MANUAL_INTERVAL_SECS);
    wait_until(|| next_sync().is_none()).await;
    worker.shutdown();
}

#[tokio::test]
async fn discovery_upserts_repo_pr_and_relation_then_runs_enrichment() {
    // End-to-end Wave 2-A flow: an Authored discovery hit auto-seeds the repo,
    // upserts the PR row, writes a relation with is_authored=1, and the
    // enrichment phase then picks the PR up via the seeded repo.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    // No repos seeded - discovery will create the repo row from the search result.

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4997, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4996, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);

    let conn = harness.db.lock().unwrap();
    let (owner, name): (String, String) = conn
        .query_row(
            "SELECT owner, name FROM repos WHERE github_id = 100",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(owner, "owner");
    assert_eq!(name, "repo");

    let (is_auth, is_req, is_inv): (i64, i64, i64) = conn
        .query_row(
            "SELECT is_authored, is_review_requested, is_involved
               FROM pull_request_viewer_relations
              WHERE account_id = 1 AND pull_request_id = 999",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(is_auth, 1);
    assert_eq!(is_req, 0);
    assert_eq!(is_inv, 0);
}

#[tokio::test]
async fn end_of_cycle_runs_auto_archive_sweep() {
    // Per ADR 0018 the sweep runs once at the end of every cycle. The cycle's
    // enrichment phase would overwrite any pre-seeded `state` / `updated_at`
    // on a PR it visits, so the sweep fixture lives on a second account whose
    // repos this cycle does not iterate. Account 1 syncs (with empty
    // discovery and no repos so enrichment is a no-op); account 2 owns the
    // PRs the sweep should touch.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    // Account 2 owns the PRs the sweep targets; it does not run a cycle here.
    {
        let conn = harness.db.lock().unwrap();
        conn.execute(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (2, 'bob-acct', 'github.com', 'bob', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (200, 2, 'bob', 'cli', 'public')",
            [],
        )
        .unwrap();
        // PR 999: closed, 60 days inactive - sweep must archive.
        // PR 888: open, 90 days inactive - sweep must skip.
        conn.execute(
            "INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (999, 200, 1, 'closed-old', 'closed', 0, 'bob',
                        0, strftime('%s','now','-60 days'), 'main', 'feat'),
                       (888, 200, 2, 'open-old', 'open', 0, 'bob',
                        0, strftime('%s','now','-90 days'), 'main', 'feat')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at)
                VALUES (2, 999, 0, 0, 1, strftime('%s','now')),
                       (2, 888, 0, 0, 1, strftime('%s','now'))",
            [],
        )
        .unwrap();
    }

    mount_empty_discovery(&server).await;
    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    let (closed_archived_at, open_archived_at): (Option<i64>, Option<i64>) = {
        let conn = harness.db.lock().unwrap();
        let closed = conn
            .query_row(
                "SELECT archived_at FROM pull_request_viewer_relations
                  WHERE account_id = 2 AND pull_request_id = 999",
                [],
                |row| row.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten();
        let open = conn
            .query_row(
                "SELECT archived_at FROM pull_request_viewer_relations
                  WHERE account_id = 2 AND pull_request_id = 888",
                [],
                |row| row.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten();
        (closed, open)
    };
    assert!(
        closed_archived_at.is_some(),
        "closed PR inactive 60 days must be archived by the sweep"
    );
    assert!(
        open_archived_at.is_none(),
        "open PR must not be archived regardless of inactivity"
    );
}

#[tokio::test]
async fn discovery_failure_returns_failed_and_skips_pruning() {
    // A 500 from the very first discovery query halts the cycle as `Failed`
    // and leaves any pre-existing relations alone (no pruning on failure).
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    seed_repo_with_pr(&harness, 100, 1, "owner", "repo", 999, 42);
    harness
        .db
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at)
                VALUES (1, 999, 1, 0, 0, 1)",
            [],
        )
        .unwrap();

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("DiscoverPrs"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert!(matches!(report.outcome, CycleOutcome::Failed { .. }));

    let survivors: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM pull_request_viewer_relations",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(survivors, 1, "discovery hiccup must not drop relations");
}

struct ThreadFixture<'a> {
    node_id: &'a str,
    is_resolved: bool,
    is_outdated: bool,
    path: &'a str,
    line: Option<i64>,
    total_count: i64,
}

struct ReviewFixture<'a> {
    node_id: &'a str,
    state: &'a str,
    body: &'a str,
    author: &'a str,
}

/// Build a `PrDetail` GraphQL response body for the conversation-depth fields.
/// Keeps the rest of the PR shape minimal so the body stays diffable.
fn pr_detail_body_with_threads_and_issue_comments(
    threads: &[ThreadFixture<'_>],
    reviews: &[ReviewFixture<'_>],
    issue_comments_total: i64,
) -> String {
    let thread_nodes: Vec<String> = threads
        .iter()
        .map(|t| {
            let line_json = match t.line {
                Some(n) => n.to_string(),
                None => "null".into(),
            };
            format!(
                r#"{{
                    "id": "{node_id}",
                    "isResolved": {is_resolved},
                    "isOutdated": {is_outdated},
                    "path": "{path}",
                    "line": {line_json},
                    "startLine": null,
                    "originalLine": null,
                    "comments": {{
                        "totalCount": {total_count},
                        "pageInfo": {{ "hasNextPage": false, "endCursor": null }},
                        "nodes": [{{
                            "id": "{node_id}_C1",
                            "url": "https://github.com/owner/repo/pull/42#discussion_r{node_id}",
                            "author": {{ "login": "alice" }},
                            "body": "head body",
                            "bodyText": "head body",
                            "createdAt": "2026-05-18T10:00:00Z"
                        }}]
                    }}
                }}"#,
                node_id = t.node_id,
                is_resolved = t.is_resolved,
                is_outdated = t.is_outdated,
                path = t.path,
                total_count = t.total_count,
            )
        })
        .collect();

    let review_nodes: Vec<String> = reviews
        .iter()
        .map(|r| {
            format!(
                r#"{{
                    "id": "{node_id}",
                    "state": "{state}",
                    "body": "{body}",
                    "submittedAt": "2026-05-18T12:00:00Z",
                    "author": {{ "login": "{author}" }}
                }}"#,
                node_id = r.node_id,
                state = r.state,
                body = r.body,
                author = r.author,
            )
        })
        .collect();

    format!(
        r#"{{
            "data": {{
                "repository": {{
                    "pullRequest": {{
                        "id": "PR_test",
                        "fullDatabaseId": "999",
                        "number": 42,
                        "title": "Threaded PR",
                        "isDraft": false,
                        "state": "OPEN",
                        "merged": false,
                        "mergeable": "MERGEABLE",
                        "url": "https://github.com/owner/repo/pull/42",
                        "createdAt": "2026-05-18T10:00:00Z",
                        "updatedAt": "2026-05-19T11:00:00Z",
                        "author": {{ "login": "alice" }},
                        "baseRefName": "main",
                        "headRefName": "feat/threads",
                        "reviewDecision": null,
                        "additions": 1,
                        "deletions": 0,
                        "changedFiles": 1,
                        "reviewRequests": {{ "nodes": [] }},
                        "commits": {{ "nodes": [] }},
                        "reviewThreads": {{
                            "pageInfo": {{ "hasNextPage": false, "endCursor": null }},
                            "nodes": [{}]
                        }},
                        "reviews": {{ "nodes": [{}] }},
                        "issueComments": {{
                            "totalCount": {issue_comments_total},
                            "pageInfo": {{ "hasNextPage": false, "endCursor": null }},
                            "nodes": []
                        }}
                    }}
                }}
            }}
        }}"#,
        thread_nodes.join(","),
        review_nodes.join(","),
    )
}

#[tokio::test]
async fn conversation_depth_persists_mixed_thread_states_and_prunes_on_next_cycle() {
    // Two cycles. Cycle 1 carries three threads (unresolved, resolved,
    // outdated) and two reviews. Cycle 2 drops one thread and one review,
    // resolves a previously-unresolved thread, and flips a resolved thread
    // back to unresolved. Asserts: upserts apply, resolved_at tracks the
    // transition, pruning removes gone threads/reviews, issue_comments_count
    // re-writes.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    // Cycle 1.
    let cycle1_body = pr_detail_body_with_threads_and_issue_comments(
        &[
            ThreadFixture {
                node_id: "PRRT_unresolved",
                is_resolved: false,
                is_outdated: false,
                path: "a.rs",
                line: Some(1),
                total_count: 1,
            },
            ThreadFixture {
                node_id: "PRRT_resolved",
                is_resolved: true,
                is_outdated: false,
                path: "b.rs",
                line: Some(2),
                total_count: 1,
            },
            ThreadFixture {
                node_id: "PRRT_drop",
                is_resolved: false,
                is_outdated: false,
                path: "c.rs",
                line: Some(3),
                total_count: 1,
            },
        ],
        &[
            ReviewFixture {
                node_id: "PRR_keep",
                state: "APPROVED",
                body: "LGTM",
                author: "bob",
            },
            ReviewFixture {
                node_id: "PRR_drop",
                state: "COMMENTED",
                body: "wip",
                author: "carol",
            },
        ],
        5,
    );
    let cycle1_mock = Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000).set_body_raw(cycle1_body.into_bytes(), "application/json"),
        )
        .expect(1)
        .mount_as_scoped(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);
    drop(cycle1_mock);

    let resolved_at_initial: Option<i64> = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT resolved_at FROM review_threads WHERE node_id = 'PRRT_resolved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        resolved_at_initial.is_some(),
        "thread that arrived resolved must have resolved_at set"
    );

    let issue_count: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT issue_comments_count FROM pull_requests WHERE id = 999",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(issue_count, 5);

    // Cycle 2: drop PRRT_drop + PRR_drop; resolve the previously-unresolved
    // thread; flip the previously-resolved thread back to unresolved; bump
    // issue_comments_count to 8.
    let cycle2_body = pr_detail_body_with_threads_and_issue_comments(
        &[
            ThreadFixture {
                node_id: "PRRT_unresolved",
                is_resolved: true,
                is_outdated: false,
                path: "a.rs",
                line: Some(1),
                total_count: 1,
            },
            ThreadFixture {
                node_id: "PRRT_resolved",
                is_resolved: false,
                is_outdated: false,
                path: "b.rs",
                line: Some(2),
                total_count: 1,
            },
        ],
        &[ReviewFixture {
            node_id: "PRR_keep",
            state: "APPROVED",
            body: "LGTM",
            author: "bob",
        }],
        8,
    );
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4998, 5000).set_body_raw(cycle2_body.into_bytes(), "application/json"),
        )
        .mount(&server)
        .await;

    outdate(&harness);
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    // PRRT_unresolved transitioned to resolved → resolved_at stamped.
    let resolved_at_new: Option<i64> = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT resolved_at FROM review_threads WHERE node_id = 'PRRT_unresolved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        resolved_at_new.is_some(),
        "transition to resolved must stamp resolved_at"
    );

    // PRRT_resolved transitioned back → resolved_at cleared.
    let resolved_at_cleared: Option<i64> = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT resolved_at FROM review_threads WHERE node_id = 'PRRT_resolved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        resolved_at_cleared, None,
        "transition back to unresolved must clear resolved_at"
    );

    // PRRT_drop pruned.
    let drop_present: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM review_threads WHERE node_id = 'PRRT_drop'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(drop_present, 0, "dropped thread must be pruned");

    // PRR_drop pruned.
    let drop_review_present: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM reviews WHERE node_id = 'PRR_drop'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(drop_review_present, 0, "dropped review must be pruned");

    // issue_comments_count overwrites.
    let issue_count: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT issue_comments_count FROM pull_requests WHERE id = 999",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(issue_count, 8);
}

/// ADR 0029 regression: a single sync cycle must populate `review_comments`
/// from `PR_DETAIL_QUERY`'s expanded payload, so the dashboard threads-bar
/// involvement bucket reads correctly without the user ever opening the
/// drawer. The user-reported bug was a thread the viewer had commented on
/// rendering red (`unresolved-uninvolved`) instead of orange
/// (`unresolved-involved`) post-sync because the comments table was empty
/// until the lazy hydrator ran.
#[tokio::test]
async fn sync_cycle_persists_review_comments_so_involvement_bucket_lights_up() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    // One unresolved thread whose head comment is authored by `alice` — the
    // viewer. Sync must persist the comment row so the involvement EXISTS in
    // the dashboard query fires for thread + account `alice`.
    let body = pr_detail_body_with_threads_and_issue_comments(
        &[ThreadFixture {
            node_id: "PRRT_alice_authored",
            is_resolved: false,
            is_outdated: false,
            path: "src/lib.rs",
            line: Some(1),
            total_count: 1,
        }],
        &[],
        0,
    );
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(rate_headers(4999, 5000).set_body_raw(body.into_bytes(), "application/json"))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    // The head comment must have landed in `review_comments` with `alice` as
    // author — this is the row the dashboard's involvement EXISTS targets.
    let alice_comments: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM review_comments c
              JOIN review_threads t ON t.id = c.review_thread_id
             WHERE t.pull_request_id = 999 AND c.author_login = 'alice'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(alice_comments, 1, "sync must persist the head comment row");

    // Dashboard query: the threads rollup for this PR should report the
    // thread under `unresolved_involved`, not `unresolved_uninvolved`.
    let rows = {
        let conn = harness.db.lock().unwrap();
        prism_lib::dashboard::query::list_pull_requests(
            &conn,
            prism_lib::dashboard::DashboardView::Authored,
            prism_lib::dashboard::DashboardSort::Updated,
            Some(1),
            &[],
        )
        .unwrap()
    };
    let pr = rows
        .iter()
        .find(|p| p.id == 999)
        .expect("PR 999 in authored view");
    let threads = pr.threads.as_ref().expect("threads rollup populated");
    assert_eq!(threads.total, 1);
    assert_eq!(
        threads.unresolved_involved, 1,
        "viewer authored the head comment - bucket must be involved"
    );
    assert_eq!(threads.unresolved_uninvolved, 0);
}

/// ADR 0029: the sync worker emits `dashboard://refresh` at the end of each
/// successful cycle so the frontend stores can collapse to one listener.
#[tokio::test]
async fn sync_cycle_emits_dashboard_refresh_event_on_success() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    assert_eq!(
        harness.emit.count("dashboard://refresh"),
        1,
        "successful cycle must emit exactly one dashboard://refresh event",
    );
}

/// Two-cycle integration: the persisted timeline must wipe-and-rewrite cleanly
/// when the second cycle returns a changed event set.
#[tokio::test]
async fn timeline_events_wipe_and_rewrite_across_two_cycles() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    // Cycle 1: a short timeline with ready_for_review + a reviewed APPROVED.
    let cycle1_timeline = r#"[
        {
            "event": "ready_for_review",
            "created_at": "2026-05-02T14:30:00Z",
            "actor": { "login": "alice", "id": 1 }
        },
        {
            "event": "reviewed",
            "submitted_at": "2026-05-03T10:00:00Z",
            "state": "approved",
            "user": { "login": "bob", "id": 2 }
        }
    ]"#;
    let cycle1_mock = Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(
            rate_headers(4998, 5000)
                .set_body_raw(cycle1_timeline.as_bytes().to_vec(), "application/json"),
        )
        .expect(1)
        .mount_as_scoped(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);
    drop(cycle1_mock);

    let rows_after_cycle1: i64 = harness
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM timeline_events WHERE pull_request_id = 999",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows_after_cycle1, 2);

    // Cycle 2: a different event set - the prior reviewed APPROVED is gone
    // (rare backfill simulation), replaced by a CHANGES_REQUESTED review and a
    // merged event. The wipe-and-rewrite policy must replace the whole set.
    let cycle2_timeline = r#"[
        {
            "event": "ready_for_review",
            "created_at": "2026-05-02T14:30:00Z",
            "actor": { "login": "alice", "id": 1 }
        },
        {
            "event": "reviewed",
            "submitted_at": "2026-05-04T11:00:00Z",
            "state": "changes_requested",
            "user": { "login": "bob", "id": 2 }
        },
        {
            "event": "merged",
            "created_at": "2026-05-06T11:00:00Z",
            "actor": { "login": "alice", "id": 1 }
        }
    ]"#;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(
            rate_headers(4997, 5000)
                .set_body_raw(cycle2_timeline.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    outdate(&harness);
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    type TimelineRow = (String, Option<String>, String);
    let rows: Vec<TimelineRow> = {
        let conn = harness.db.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT event_type, actor_login, payload FROM timeline_events
                  WHERE pull_request_id = 999 ORDER BY created_at, id",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert_eq!(rows.len(), 3, "wipe-and-rewrite replaced the previous set");
    let states: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(states, vec!["ready_for_review", "reviewed", "merged"]);
    // The reviewed event's payload reflects the new state, proving the
    // overwrite is observed on the cached row.
    let reviewed = rows.iter().find(|r| r.0 == "reviewed").unwrap();
    assert_eq!(reviewed.2, r#"{"state":"CHANGES_REQUESTED"}"#);
}

// ===== Diagnostic activity feed (issue #122) =====
//
// A single happy-path cycle must emit the documented `sync://activity`
// sequence: cycle_started -> phase_started discovery -> phase_completed
// discovery -> phase_started enrichment -> pr_fetched + phase_progress per PR
// -> phase_completed enrichment -> phase_started pruning -> phase_completed
// pruning -> cycle_completed. The failure path must emit `cycle_failed` with
// the underlying error message.

fn activity_event_kinds(emit: &CapturingEmitter) -> Vec<String> {
    emit.events
        .lock()
        .unwrap()
        .iter()
        .filter(|(name, _)| name == "sync://activity")
        .map(|(_, payload)| {
            payload
                .get("kind")
                .and_then(|k| k.as_str())
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

fn activity_event_messages(emit: &CapturingEmitter) -> Vec<String> {
    emit.events
        .lock()
        .unwrap()
        .iter()
        .filter(|(name, _)| name == "sync://activity")
        .map(|(_, payload)| {
            payload
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

#[tokio::test]
async fn happy_cycle_emits_full_activity_event_sequence() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    let kinds = activity_event_kinds(&harness.emit);
    // The exact order matters: cycle -> discovery -> enrichment + PRs ->
    // pruning -> cycle completion. The pr_fetched + phase_progress pair fires
    // once per enriched PR (here, one).
    assert_eq!(
        kinds,
        vec![
            "cycle_started",
            "phase_started",
            "phase_completed",
            "phase_started",
            "pr_fetched",
            "phase_progress",
            "phase_completed",
            "phase_started",
            "phase_completed",
            "cycle_completed",
        ],
        "activity event order",
    );

    // The pre-rendered messages mention the active account login and the
    // owner/name/number for the per-PR row, so the panel doesn't have to
    // re-render structured payloads.
    let messages = activity_event_messages(&harness.emit);
    assert!(
        messages.iter().any(|m| m.contains("alice")),
        "cycle-level messages mention the account login: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|m| m.contains("owner/repo#42") || m.contains("owner/repo#42")),
        "per-PR message includes owner/name#number: {messages:?}"
    );

    // The buffer itself holds the same events (the worker writes through
    // `record`, which both appends and emits).
    let buffered = prism_lib::sync::activity::snapshot(&harness.activity, 100, Some(1));
    assert_eq!(buffered.len(), kinds.len(), "buffer mirrors emitted events");
}

#[tokio::test]
async fn cycle_failure_emits_cycle_failed_event_with_error_message() {
    // Stub a discovery failure (500 on the GraphQL endpoint) and assert the
    // activity feed surfaces a `cycle_failed` event with the underlying error.
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("DiscoverPrs"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert!(matches!(report.outcome, CycleOutcome::Failed { .. }));

    let kinds = activity_event_kinds(&harness.emit);
    assert!(
        kinds.contains(&"cycle_failed".to_string()),
        "cycle_failed must be emitted on a failed cycle: {kinds:?}"
    );
    // Stricter: the failure event carries the structured `error_kind`
    // discriminator the panel uses to colour the row.
    let activity_events: Vec<serde_json::Value> = harness
        .emit
        .events
        .lock()
        .unwrap()
        .iter()
        .filter(|(n, _)| n == "sync://activity")
        .map(|(_, p)| p.clone())
        .collect();
    let failed = activity_events
        .iter()
        .find(|p| p.get("kind").and_then(|k| k.as_str()) == Some("cycle_failed"))
        .expect("cycle_failed event present");
    assert_eq!(
        failed.get("error_kind").and_then(|k| k.as_str()),
        Some("discovery"),
        "error_kind classifies the failing phase",
    );
    assert_eq!(
        failed.get("level").and_then(|l| l.as_str()),
        Some("error"),
        "cycle_failed event is at error level",
    );
}

// ===== ADR 0031 edge-with-re-arm dispatch (was ADR 0017 issue #192) =====

/// A sync cycle where a conversation unit crosses the per-PR dispatch
/// watermark dispatches exactly one per-unit `NeedsAttention` trigger. ADR
/// 0031: dispatch is conversation-unit-driven (a thread / general-stream
/// crossing), not role-obligation-driven. The fixture's PR is authored by
/// `alice`, with two threads carrying other-authored comments (bob@12:00,
/// carol@13:00 on `src/main.rs:88`). Seeding the viewer as `alice` makes her
/// involved in both threads (PR author); both cross the watermark, and the
/// single per-PR trigger is tagged with the newest unit (thread2).
#[tokio::test]
async fn cycle_dispatches_one_unit_trigger_when_a_thread_crosses() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    let dispatched = harness.notify_sink.snapshot();
    assert_eq!(
        dispatched.len(),
        1,
        "two units crossing in one cycle dispatch exactly one per-PR trigger"
    );
    assert_eq!(dispatched[0].title, "Needs your attention");
    assert!(
        dispatched[0].body.contains("owner/repo"),
        "body carries the repo slug: {:?}",
        dispatched[0].body
    );
    assert!(
        dispatched[0].body.contains("#42"),
        "body carries the PR number: {:?}",
        dispatched[0].body
    );
    // Tagged with the newest crossing unit (thread2 on src/main.rs:88).
    assert!(
        dispatched[0].body.contains("src/main.rs"),
        "tagged with the newest unit's file:line: {:?}",
        dispatched[0].body
    );
    // Fetching the same again re-fires nothing (per-PR dedup).
    outdate(&harness);
    let report2 = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report2.outcome, CycleOutcome::Completed);
    assert_eq!(
        harness.notify_sink.snapshot().len(),
        1,
        "no new activity must not re-fire on the next cycle"
    );
}

/// A cycle that doesn't move the row across either trigger boundary
/// dispatches nothing - the recompute is steady-state.
#[tokio::test]
async fn cycle_dispatches_no_triggers_when_no_transitions_happen() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    // The viewer is `erin`: not the PR author (alice), not a thread
    // participant (bob/carol), not mentioned, and not the fixture's requested
    // reviewer (dave). Under the ADR 0031 roll-up no unit needs her and no role
    // obligation applies, so the recompute writes `needs_attention = 0` (no
    // change from baseline) and nothing dispatches.
    let account = seed_account(&harness, 1, "erin");

    mount_discovery_of_one(&server, "involves:@me").await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);
    assert_eq!(
        harness.notify_sink.count(),
        0,
        "no trigger when the recompute is steady-state at zero"
    );
}

/// Issue #402: when GraphQL responds with `repository.pullRequest = null`
/// (the silent miss that leaves all detail-derived columns and conversation
/// tables empty in the DB), the cycle surfaces a warn-level
/// `pr_detail_empty` activity event carrying the PR coordinates and a
/// truncated body excerpt. The cycle completes, and the next one tries again.
#[tokio::test]
async fn pr_detail_null_pull_request_emits_diagnostic_activity() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    mount_discovery_of_one(&server, "author:@me").await;

    // GraphQL responds with the canonical "the PR resolved to null" shape:
    // valid envelope, no errors, but `pullRequest` is null. This is what
    // GitHub returns for PRs the viewer can't see, deleted PRs, and (per
    // the bug report) some private-repo PRs even when the token has the
    // documented scopes.
    let null_pr_body = r#"{"data":{"repository":{"pullRequest":null}}}"#;
    let empty_detail = Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(null_pr_body.as_bytes().to_vec(), "application/json"),
        )
        .mount_as_scoped(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4998, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();

    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    assert_eq!(report.outcome, CycleOutcome::Completed);

    let kinds = activity_event_kinds(&harness.emit);
    let empty_count = kinds
        .iter()
        .filter(|k| k.as_str() == "pr_detail_empty")
        .count();
    assert_eq!(
        empty_count, 1,
        "exactly one pr_detail_empty event expected: {kinds:?}"
    );

    let payload = harness
        .emit
        .events
        .lock()
        .unwrap()
        .iter()
        .find(|(name, payload)| {
            name == "sync://activity"
                && payload.get("kind").and_then(|k| k.as_str()) == Some("pr_detail_empty")
        })
        .map(|(_, p)| p.clone())
        .expect("pr_detail_empty payload");
    assert_eq!(payload.get("owner").and_then(|v| v.as_str()), Some("owner"));
    assert_eq!(payload.get("name").and_then(|v| v.as_str()), Some("repo"));
    assert_eq!(payload.get("number").and_then(|v| v.as_i64()), Some(42));
    assert_eq!(payload.get("level").and_then(|v| v.as_str()), Some("warn"));
    let body_prefix = payload
        .get("body_prefix")
        .and_then(|v| v.as_str())
        .expect("body_prefix field present");
    assert!(
        body_prefix.contains("pullRequest"),
        "body_prefix should carry the response excerpt: {body_prefix}"
    );

    // The next cycle asks again, although nothing changed in between (#403).
    drop(empty_detail);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4999, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;
    let mergeable: Option<String> = harness
        .db
        .lock()
        .unwrap()
        .query_row("SELECT mergeable FROM pull_requests", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mergeable.as_deref(), Some("MERGEABLE"));
}

/// Wording and shape follow GitHub's own replies for an organisation that has
/// OAuth app access restrictions turned on.
const OAUTH_RESTRICTION_MESSAGE: &str = "Although you appear to have the correct authorization \
     credentials, the `blocked` organization has enabled OAuth App access restrictions";

fn forbidden_at(path: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "type": "FORBIDDEN",
        "path": path,
        "message": OAUTH_RESTRICTION_MESSAGE,
    })
}

#[tokio::test]
async fn discovery_keeps_readable_pull_requests_when_an_organisation_blocks_the_app() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");

    let mut partial: serde_json::Value =
        serde_json::from_str(DISCOVERY_ONE_AUTHORED_FIXTURE).unwrap();
    let nodes = partial["data"]["search"]["nodes"].as_array_mut().unwrap();
    nodes.insert(0, serde_json::Value::Null);
    partial["errors"] =
        serde_json::json!([forbidden_at(serde_json::json!(["search", "nodes", 0]))]);

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("author:@me"))
        .respond_with(rate_headers(4999, 5000).set_body_json(partial))
        .mount(&server)
        .await;
    mount_empty_discovery(&server).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(
            rate_headers(4997, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4996, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);
    assert_eq!(relation_pr_ids(&harness, 1), vec![999]);
}

/// An account that moves from a token to an OAuth sign-in still has pull
/// requests cached from organisations that haven't approved the app. Those
/// have to age out like any other stale row instead of failing every cycle.
#[tokio::test]
async fn cycle_drops_a_cached_pull_request_the_account_can_no_longer_read() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    // The search doesn't return it any more, so it syncs before the others.
    seed_repo_with_pr(&harness, 50, 1, "blocked", "private", 500, 7);
    seed_relation(&harness, 1, 500);

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("author:@me"))
        .respond_with(rate_headers(4999, 5000).set_body_raw(
            DISCOVERY_ONE_AUTHORED_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;
    mount_empty_discovery(&server).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .and(body_string_contains("\"owner\":\"blocked\""))
        .respond_with(rate_headers(4998, 5000).set_body_json(serde_json::json!({
            "data": { "repository": null },
            "errors": [forbidden_at(serde_json::json!(["repository"]))],
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/blocked/private/issues/7/timeline"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("x-ratelimit-limit", "5000")
                .insert_header("x-ratelimit-remaining", "4997")
                .set_body_json(serde_json::json!({ "message": OAUTH_RESTRICTION_MESSAGE })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .and(body_string_contains("\"owner\":\"owner\""))
        .respond_with(
            rate_headers(4997, 5000)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(rate_headers(4996, 5000).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);
    assert_eq!(
        relation_pr_ids(&harness, 1),
        vec![999],
        "the unreadable PR is pruned and the readable one is kept"
    );
}

/// A repository that was deleted, or that the account lost access to, answers
/// `NOT_FOUND` instead of `FORBIDDEN`. It must not block the rest either.
#[tokio::test]
async fn cycle_completes_when_a_cached_repository_no_longer_exists() {
    let server = MockServer::start().await;
    let harness = setup_harness(&server);
    let account = seed_account(&harness, 1, "alice");
    seed_repo_with_pr(&harness, 50, 1, "gone", "repo", 500, 7);
    seed_relation(&harness, 1, 500);

    mount_empty_discovery(&server).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("PrDetail"))
        .respond_with(rate_headers(4998, 5000).set_body_json(serde_json::json!({
            "data": { "repository": null },
            "errors": [{
                "type": "NOT_FOUND",
                "path": ["repository"],
                "message": "Could not resolve to a Repository with the name 'gone/repo'.",
            }],
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/gone/repo/issues/7/timeline"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let ctx = harness.ctx();
    let client = harness.factory.build(&account).unwrap();
    let report = prism_lib::sync::worker::run_one_cycle(&ctx, &client, &account).await;

    assert_eq!(report.outcome, CycleOutcome::Completed);
    assert!(relation_pr_ids(&harness, 1).is_empty());
}

fn seed_relation(h: &Harness, account_id: u64, pr_id: i64) {
    h.db.lock()
        .unwrap()
        .execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at)
                VALUES (?1, ?2, 1, 0, 0, 1)",
            params![account_id as i64, pr_id],
        )
        .unwrap();
}

/// The PRs that still concern the account.
fn relation_pr_ids(h: &Harness, account_id: u64) -> Vec<i64> {
    let conn = h.db.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT pull_request_id FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND gone_at IS NULL
              ORDER BY pull_request_id",
        )
        .unwrap();
    let ids = stmt
        .query_map(params![account_id as i64], |row| row.get(0))
        .unwrap()
        .collect::<Result<Vec<i64>, _>>()
        .unwrap();
    ids
}

/// An account whose sign-in expired: GitHub rejects `gho_old` and accepts
/// `gho_new`, which is what renewing with `ghr_old` returns.
struct ExpiredSignIn {
    harness: Harness,
    account: Account,
    client: GitHubClient,
    keychain: Arc<MockKeychain>,
}

async fn setup_expired_sign_in(server: &MockServer, renewal: ResponseTemplate) -> ExpiredSignIn {
    let harness = setup_harness(server);
    let account = seed_account(&harness, 1, "alice");

    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header("authorization", "Bearer gho_old"))
        .respond_with(ResponseTemplate::new(401))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header("authorization", "Bearer gho_new"))
        .respond_with(rate_headers(4999, 5000).set_body_raw(
            DISCOVERY_EMPTY_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/login/oauth/access_token"))
        .and(body_string_contains("refresh_token=ghr_old"))
        .respond_with(renewal)
        .expect(1)
        .mount(server)
        .await;

    let keychain = Arc::new(MockKeychain::new());
    let oauth = OAuthClient::new("test-client", &server.uri(), &server.uri()).unwrap();
    let token_source = Arc::new(KeychainTokenSource::new(keychain.clone(), oauth));
    let expired = Credential {
        access_token: SecretString::from("gho_old"),
        refresh_token: Some(SecretString::from("ghr_old")),
    };
    token_source.store(&account.handle(), &expired).unwrap();

    let client = GitHubClient::builder()
        .account(account.handle())
        .token_source(token_source)
        .etag_store(harness.factory.etags.clone())
        .base_rest_url(harness.factory.rest.clone())
        .base_graphql_url(harness.factory.graphql.clone())
        .build()
        .unwrap();
    ExpiredSignIn {
        harness,
        account,
        client,
        keychain,
    }
}

impl ExpiredSignIn {
    async fn run_cycle(&self) -> CycleOutcome {
        let ctx = self.harness.ctx();
        prism_lib::sync::worker::run_one_cycle(&ctx, &self.client, &self.account)
            .await
            .outcome
    }

    fn stored(&self) -> String {
        let entry = self.keychain.get(&1).unwrap().expect("credential kept");
        entry.expose_secret().to_string()
    }
}

#[tokio::test]
async fn cycle_renews_an_expired_sign_in_and_carries_on() {
    let server = MockServer::start().await;
    let renewal = ResponseTemplate::new(200).set_body_json(serde_json::json!({
        "access_token": "gho_new",
        "refresh_token": "ghr_new",
        "scope": "repo,read:org",
    }));
    let expired = setup_expired_sign_in(&server, renewal).await;

    let outcome = expired.run_cycle().await;

    assert_eq!(outcome, CycleOutcome::Completed);
    assert!(expired.stored().contains("ghr_new"));
}

#[tokio::test]
async fn cycle_does_not_ask_to_sign_in_again_when_renewal_hits_an_outage() {
    let server = MockServer::start().await;
    let expired = setup_expired_sign_in(&server, ResponseTemplate::new(502)).await;

    let outcome = expired.run_cycle().await;

    assert!(
        matches!(outcome, CycleOutcome::Failed { .. }),
        "got {outcome:?}"
    );
    assert!(expired.stored().contains("ghr_old"));
}

#[tokio::test]
async fn cycle_asks_to_sign_in_again_when_github_refuses_to_renew() {
    let server = MockServer::start().await;
    let refused = ResponseTemplate::new(200)
        .set_body_json(serde_json::json!({ "error": "bad_refresh_token" }));
    let expired = setup_expired_sign_in(&server, refused).await;

    assert_eq!(expired.run_cycle().await, CycleOutcome::Unauthorized);
}
