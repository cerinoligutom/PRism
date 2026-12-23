//! What every sync test needs: a temporary database, sinks that record what the
//! worker emits, and a client that talks to a mock server.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_lib::auth::store::{Account, AccountStore, SqlAccountStore};
use prism_lib::db::{open_at, DbHandle};
use prism_lib::github::{
    AccountHandle, EtagStore, GitHubClient, GitHubError, InMemoryEtagStore, StaticTokenSource,
};
use prism_lib::notify::{BadgeSink, Notification, NotificationSink, NotificationSinkHandle};
use prism_lib::sync::{
    new_activity_buffer, ActivityBuffer, ClientFactory, EmitSink, ReauthNotifier, SchedulerConfig,
    SyncStateMap, WorkerContext,
};
use rusqlite::params;
use tempfile::TempDir;
use url::Url;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub const PR_DETAIL_FIXTURE: &str = include_str!("../fixtures/pr_detail.json");
pub const REST_TIMELINE_FIXTURE: &str = include_str!("../fixtures/timeline_full_lifecycle.json");
pub const DISCOVERY_EMPTY_FIXTURE: &str = include_str!("../fixtures/discovery_empty.json");
pub const DISCOVERY_ONE_AUTHORED_FIXTURE: &str =
    include_str!("../fixtures/discovery_one_authored.json");

#[derive(Default)]
pub struct CapturingEmitter {
    pub events: Mutex<Vec<(String, serde_json::Value)>>,
}

impl CapturingEmitter {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn count(&self, name: &str) -> usize {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|(n, _)| n == name)
            .count()
    }

    pub fn payloads(&self, name: &str) -> Vec<serde_json::Value> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, p)| p.clone())
            .collect()
    }
}

impl EmitSink for CapturingEmitter {
    fn emit(&self, event: &str, payload: &serde_json::Value) {
        self.events
            .lock()
            .unwrap()
            .push((event.to_string(), payload.clone()));
    }
}

#[derive(Default)]
pub struct CountingReauth {
    fired: AtomicUsize,
}

impl CountingReauth {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn count(&self) -> usize {
        self.fired.load(Ordering::Relaxed)
    }
}

impl ReauthNotifier for CountingReauth {
    fn notify(&self, _account: &Account) {
        self.fired.fetch_add(1, Ordering::Relaxed);
    }
}

/// In-process `BadgeSink` that counts refresh calls. The worker invokes this
/// once per cycle after the auto-archive sweep; tests assert the call lands
/// without booting Tauri.
#[derive(Default)]
pub struct CountingBadge {
    refreshed: AtomicUsize,
}

impl CountingBadge {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

impl BadgeSink for CountingBadge {
    fn refresh(&self) {
        self.refreshed.fetch_add(1, Ordering::Relaxed);
    }
}

/// Build a `ClientFactory` that points every account at the mock server. Each
/// account's token is its login, so the server can tell them apart.
pub struct MockServerFactory {
    pub rest: Url,
    pub graphql: Url,
    pub etags: Arc<dyn EtagStore>,
}

impl ClientFactory for MockServerFactory {
    fn build(&self, account: &Account) -> Result<GitHubClient, GitHubError> {
        GitHubClient::builder()
            .account(AccountHandle::new(
                account.id,
                account.host.clone(),
                account.label.clone(),
            ))
            .token_source(Arc::new(StaticTokenSource::new(account.login.as_str())))
            .etag_store(self.etags.clone())
            .base_rest_url(self.rest.clone())
            .base_graphql_url(self.graphql.clone())
            .build()
    }
}

/// Captures every dispatched [`Notification`] so tests can assert on the
/// triggers produced by a sync cycle. Cheap to clone (an `Arc<Self>`).
#[derive(Default)]
pub struct RecordingNotificationSink {
    dispatched: Mutex<Vec<Notification>>,
}

impl RecordingNotificationSink {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn count(&self) -> usize {
        self.dispatched.lock().unwrap().len()
    }

    pub fn snapshot(&self) -> Vec<Notification> {
        self.dispatched.lock().unwrap().clone()
    }
}

impl NotificationSink for RecordingNotificationSink {
    fn dispatch(&self, notification: &Notification) {
        self.dispatched.lock().unwrap().push(notification.clone());
    }
}

pub struct Harness {
    _tmp: TempDir,
    pub db: DbHandle,
    pub accounts: Arc<dyn AccountStore>,
    pub state: SyncStateMap,
    pub emit: Arc<CapturingEmitter>,
    pub reauth: Arc<CountingReauth>,
    pub badge: Arc<CountingBadge>,
    pub config: Arc<SchedulerConfig>,
    pub factory: Arc<MockServerFactory>,
    pub activity: ActivityBuffer,
    pub notify_sink: Arc<RecordingNotificationSink>,
}

impl Harness {
    pub fn ctx(&self) -> WorkerContext {
        let sink: NotificationSinkHandle = self.notify_sink.clone();
        WorkerContext {
            db: self.db.clone(),
            accounts: self.accounts.clone(),
            clients: self.factory.clone(),
            config: self.config.clone(),
            state: self.state.clone(),
            emit: self.emit.clone(),
            reauth: self.reauth.clone(),
            badge: self.badge.clone(),
            activity: self.activity.clone(),
            notify_sink: sink,
        }
    }
}

/// A server for a test that starts a worker, which can still be syncing when the
/// test ends. `MockServer::start` would give the server to another test then, and
/// that one would receive the rest of the requests.
pub async fn server_for_worker() -> MockServer {
    MockServer::builder().start().await
}

pub fn setup_harness(server: &MockServer) -> Harness {
    let tmp = TempDir::new().expect("tempdir");
    let db = open_at(&tmp.path().join("prism.sqlite")).expect("open db");
    let accounts_store: Arc<dyn AccountStore> = Arc::new(SqlAccountStore::new(db.clone()));

    let base = Url::parse(&server.uri()).unwrap();
    Harness {
        _tmp: tmp,
        db,
        accounts: accounts_store,
        state: SyncStateMap::new(),
        emit: CapturingEmitter::new(),
        reauth: CountingReauth::new(),
        badge: CountingBadge::new(),
        config: Arc::new(SchedulerConfig::default()),
        factory: Arc::new(MockServerFactory {
            rest: base.join("/").unwrap(),
            graphql: base.join("/graphql").unwrap(),
            etags: Arc::new(InMemoryEtagStore::new()),
        }),
        activity: new_activity_buffer(),
        notify_sink: RecordingNotificationSink::new(),
    }
}

pub fn seed_account(h: &Harness, id: u64, login: &str) -> Account {
    let account = Account {
        id,
        label: format!("Acct {id}"),
        host: "github.com".into(),
        login: login.into(),
        scopes: vec!["repo".into()],
        expires_at: None,
        avatar_url: None,
    };
    h.accounts.upsert(account.clone()).unwrap();
    account
}

pub fn seed_repo_with_pr(
    h: &Harness,
    repo_id: i64,
    account_id: u64,
    owner: &str,
    name: &str,
    pr_id: i64,
    number: i64,
) {
    let conn = h.db.lock().unwrap();
    conn.execute(
        "INSERT OR IGNORE INTO repos (id, account_id, owner, name, visibility)
           VALUES (?1, ?2, ?3, ?4, 'public')",
        params![repo_id, account_id as i64, owner, name],
    )
    .unwrap();
    conn.execute(
        "INSERT OR IGNORE INTO pull_requests
            (id, repo_id, number, title, state, is_draft, author_login,
             created_at, updated_at, base_ref, head_ref)
            VALUES (?1, ?2, ?3, 'placeholder', 'open', 0, '', 0, 0, 'main', 'feature')",
        params![pr_id, repo_id, number],
    )
    .unwrap();
}

pub fn rate_headers(remaining: u64, limit: u64) -> ResponseTemplate {
    ResponseTemplate::new(200)
        .insert_header("x-ratelimit-limit", limit.to_string())
        .insert_header("x-ratelimit-remaining", remaining.to_string())
        .insert_header(
            "x-ratelimit-used",
            (limit.saturating_sub(remaining)).to_string(),
        )
        .insert_header("x-ratelimit-reset", "9999999999")
}

/// Same as [`rate_headers`], for the budget that `resource` counts against.
pub fn rate_headers_for(resource: &str, remaining: u64, limit: u64) -> ResponseTemplate {
    rate_headers(remaining, limit).insert_header("x-ratelimit-resource", resource)
}

/// Mount an empty `DiscoverPrs` mock that catches every discovery search query.
/// Use this in tests that aren't asserting on discovery behaviour - the cycle's
/// discovery phase still runs three queries, all of which now return zero PRs.
pub async fn mount_empty_discovery(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("DiscoverPrs"))
        .respond_with(rate_headers(5000, 5000).set_body_raw(
            DISCOVERY_EMPTY_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(server)
        .await;
}

/// Answer the search with `qualifier` with pull request 999, number 42 in
/// `owner/repo`, and the other searches with nothing.
pub async fn mount_discovery_of_one(server: &MockServer, qualifier: &str) {
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("DiscoverPrs"))
        .and(body_string_contains(qualifier))
        .respond_with(rate_headers(5000, 5000).set_body_raw(
            DISCOVERY_ONE_AUTHORED_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(server)
        .await;
    mount_empty_discovery(server).await;
}

/// Wait for something that a worker does in the background.
pub async fn wait_until(is_done: impl Fn() -> bool) {
    let waiting = async {
        while !is_done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let waited = tokio::time::timeout(Duration::from_secs(5), waiting).await;
    assert!(waited.is_ok(), "it didn't happen");
}

/// Make the next sync fetch every pull request again, as if they had changed.
pub fn outdate(h: &Harness) {
    let conn = h.db.lock().unwrap();
    conn.execute(
        "UPDATE pull_request_viewer_relations SET detail_updated_at = NULL",
        [],
    )
    .unwrap();
}
