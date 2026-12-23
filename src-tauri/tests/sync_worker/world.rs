//! PRism with its own database, syncing against the stand-in for GitHub.

use prism_lib::auth::store::Account;
use prism_lib::dashboard::query::list_pull_requests;
use prism_lib::dashboard::{DashboardPullRequest, DashboardSort, DashboardView};
use prism_lib::sync::worker::run_one_cycle;
use prism_lib::sync::{ClientFactory, CycleOutcome};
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

    pub async fn sync(&self, account: &Account) -> CycleOutcome {
        let client = self.prism.factory.build(account).unwrap();
        run_one_cycle(&self.prism.ctx(), &client, account)
            .await
            .outcome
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
