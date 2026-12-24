//! PRism with its own database, syncing against the stand-in for GitHub.

use prism_lib::auth::store::Account;
use prism_lib::conversation::query::list_pr_threads;
use prism_lib::dashboard::query::list_pull_requests;
use prism_lib::dashboard::{DashboardPullRequest, DashboardSort, DashboardView};
use prism_lib::sync::worker::run_one_cycle;
use prism_lib::sync::{ClientFactory, CycleOutcome};
use prism_lib::triage::query::recompute_needs_attention;
use prism_lib::triage::units::{
    advance_general_stream_seen, advance_read_watermark, advance_reviews_seen, advance_thread_seen,
};
use rusqlite::params;
use rusqlite::types::FromSql;
use serde_json::Value;
use wiremock::MockServer;

use crate::github::GitHub;
use crate::harness::{seed_account, setup_harness, Harness};

pub struct World {
    pub github: GitHub,
    pub prism: Harness,
    _server: MockServer,
}

impl World {
    pub async fn new() -> Self {
        let server = MockServer::start().await;
        Self {
            github: GitHub::serve(&server).await,
            prism: setup_harness(&server),
            _server: server,
        }
    }

    pub fn sign_in(&self, id: u64, login: &str) -> Account {
        seed_account(&self.prism, id, login)
    }

    /// Track `owner/{name}`, as the switch in Settings does.
    pub fn track(&self, account: &Account, id: i64, name: &str) {
        let conn = self.prism.db.lock().unwrap();
        conn.execute(
            "INSERT INTO repos (account_id, github_id, owner, name, visibility, is_tracked)
                VALUES (?1, ?2, 'owner', ?3, 'public', 1)
             ON CONFLICT (account_id, owner, name) DO UPDATE SET is_tracked = 1",
            params![account.id as i64, id, name],
        )
        .unwrap();
    }

    pub async fn sync(&self, account: &Account) -> CycleOutcome {
        let client = self.prism.factory.build(account).unwrap();
        run_one_cycle(&self.prism.ctx(), &client, account)
            .await
            .outcome
    }

    /// What opening the pull request in PRism does.
    pub fn open(&self, account: &Account, pr_id: i64) {
        let conn = self.prism.db.lock().unwrap();
        let account_id = account.id as i64;
        advance_read_watermark(&conn, account_id, pr_id, now()).unwrap();
        recompute_needs_attention(&conn, account_id, pr_id).unwrap();
    }

    /// What "Mark seen" does, for everything there is to mark.
    pub fn mark_seen(&self, account: &Account, pr_id: i64) {
        let conn = self.prism.db.lock().unwrap();
        let account_id = account.id as i64;
        for thread in list_pr_threads(&conn, pr_id, None).unwrap() {
            advance_thread_seen(&conn, account_id, &thread.node_id).unwrap();
        }
        advance_general_stream_seen(&conn, account_id, pr_id).unwrap();
        advance_reviews_seen(&conn, account_id, pr_id).unwrap();
        recompute_needs_attention(&conn, account_id, pr_id).unwrap();
    }

    /// Move the times that PRism has recorded an hour back.
    pub fn an_hour_passes(&self) {
        self.execute(
            "UPDATE requested_reviewers SET requested_at = requested_at - 3600;
             UPDATE pull_request_viewer_relations SET read_at = read_at - 3600;",
        );
    }

    /// What the account's dashboard lists under `view`.
    pub fn list(&self, view: DashboardView, account: &Account) -> Vec<DashboardPullRequest> {
        let conn = self.prism.db.lock().unwrap();
        let scope = Some(account.id as i64);
        list_pull_requests(&conn, view, DashboardSort::Updated, scope, &[]).unwrap()
    }

    /// The only pull request [`list`](Self::list) returns.
    pub fn only(&self, view: DashboardView, account: &Account) -> DashboardPullRequest {
        let [pull] = <[_; 1]>::try_from(self.list(view, account)).expect("one pull request");
        pull
    }

    /// The numbers of the pull requests [`list`](Self::list) returns, sorted.
    pub fn numbers(&self, view: DashboardView, account: &Account) -> Vec<i64> {
        let mut numbers: Vec<i64> = self
            .list(view, account)
            .iter()
            .map(|pr| pr.number)
            .collect();
        numbers.sort_unstable();
        numbers
    }

    /// The activity panel's entries of one kind.
    pub fn activity(&self, kind: &str) -> Vec<Value> {
        let mut entries = self.prism.emit.payloads("sync://activity");
        entries.retain(|entry| entry["kind"] == kind);
        entries
    }

    pub fn execute(&self, sql: &str) {
        self.prism.db.lock().unwrap().execute_batch(sql).unwrap();
    }

    pub fn read<T: FromSql>(&self, sql: &str) -> T {
        let conn = self.prism.db.lock().unwrap();
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    }
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}
