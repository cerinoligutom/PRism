//! The core end to end, against a fake GitHub.

use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use prism_core::auth::keychain::{KeychainBackend, MockFailure, MockKeychain};
use prism_core::auth::oauth::OAuthClient;
use prism_core::clock::Clock;
use prism_core::model::{AccountError, Inbox, SignInTarget, SyncPhase, SyncProblem, SyncStatus};
use prism_core::outlet::{Notice, Outlet};
use prism_core::prism::{GitHubAddresses, Parts, Prism};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use url::Url;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const BASE: i64 = 1_700_000_000;

fn rfc(ts: i64) -> String {
    OffsetDateTime::from_unix_timestamp(ts)
        .unwrap()
        .format(&Rfc3339)
        .unwrap()
}

#[derive(Default)]
struct Recorder {
    inbox: Mutex<Vec<(i64, i64)>>,
    sync: Mutex<Vec<Vec<SyncStatus>>>,
    notices: Mutex<Vec<Notice>>,
}

impl Outlet for Recorder {
    fn inbox_changed(&self, revision: i64, new_count: i64) {
        self.inbox.lock().unwrap().push((revision, new_count));
    }

    fn sync_changed(&self, statuses: &[SyncStatus]) {
        self.sync.lock().unwrap().push(statuses.to_vec());
    }

    fn notify(&self, notices: &[Notice]) {
        self.notices.lock().unwrap().extend_from_slice(notices);
    }
}

impl Recorder {
    fn inbox_changes(&self) -> usize {
        self.inbox.lock().unwrap().len()
    }

    fn sync_changes(&self) -> usize {
        self.sync.lock().unwrap().len()
    }

    /// Whether a round has started and ended after the first `seen` changes.
    fn round_ended_since(&self, seen: usize) -> bool {
        let changes = self.sync.lock().unwrap();
        changes[seen..]
            .iter()
            .filter_map(|statuses| statuses.first())
            .map(|status| status.phase)
            .skip_while(|phase| *phase != SyncPhase::Syncing)
            .any(|phase| phase == SyncPhase::Waiting)
    }

    fn last_new_count(&self) -> Option<i64> {
        self.inbox.lock().unwrap().last().map(|(_, count)| *count)
    }

    fn notices(&self) -> Vec<Notice> {
        self.notices.lock().unwrap().clone()
    }
}

struct ClockHandle {
    now: Arc<AtomicI64>,
}

impl ClockHandle {
    fn new(now: i64) -> Self {
        Self {
            now: Arc::new(AtomicI64::new(now)),
        }
    }

    fn clock(&self) -> Clock {
        let now = Arc::clone(&self.now);
        Arc::new(move || now.load(Ordering::SeqCst))
    }

    fn now(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }

    fn advance(&self, seconds: i64) {
        self.now.fetch_add(seconds, Ordering::SeqCst);
    }
}

struct Catalog {
    pr1_updated: i64,
    comment_at: Option<i64>,
    unauthorized: bool,
    refresh_refused: bool,
}

impl Default for Catalog {
    fn default() -> Self {
        Self {
            pr1_updated: BASE,
            comment_at: None,
            unauthorized: false,
            refresh_refused: false,
        }
    }
}

struct FakeGitHub {
    server: MockServer,
    catalog: Arc<Mutex<Catalog>>,
}

impl FakeGitHub {
    async fn start() -> Self {
        let server = MockServer::start().await;
        let catalog = Arc::new(Mutex::new(Catalog::default()));
        Self::mount(&server, Arc::clone(&catalog)).await;
        Self { server, catalog }
    }

    fn github(&self) -> GitHubAddresses {
        let base = Url::parse(&self.server.uri()).unwrap();
        GitHubAddresses::new(base.join("/").unwrap(), base.join("/graphql").unwrap())
    }

    fn oauth(&self) -> OAuthClient {
        OAuthClient::new("test-client", &self.server.uri(), &self.server.uri()).unwrap()
    }

    async fn mount(server: &MockServer, catalog: Arc<Mutex<Catalog>>) {
        Mock::given(method("POST"))
            .and(path("/login/device/code"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "device_code": "device-secret",
                "user_code": "WDJB-MJHT",
                "verification_uri": "https://github.com/login/device",
                "expires_in": 60,
                "interval": 0,
            })))
            .mount(server)
            .await;
        let token_catalog = Arc::clone(&catalog);
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .respond_with(move |request: &Request| {
                let body = String::from_utf8_lossy(&request.body);
                let refused = body.contains("grant_type=refresh_token")
                    && token_catalog.lock().unwrap().refresh_refused;
                if refused {
                    ResponseTemplate::new(200).set_body_json(json!({"error": "bad_refresh_token"}))
                } else {
                    ResponseTemplate::new(200).set_body_json(json!({
                        "access_token": "gho_new",
                        "token_type": "bearer",
                        "scope": "repo,read:org",
                        "expires_in": 28800,
                        "refresh_token": "ghr_new",
                        "refresh_token_expires_in": 15897600,
                    }))
                }
            })
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "login": "ada",
                "avatar_url": null,
            })))
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user/teams"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user/repos"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"name": "web", "owner": {"login": "acme"}, "private": false},
                {"name": "api", "owner": {"login": "acme"}, "private": false},
            ])))
            .mount(server)
            .await;
        let graphql_catalog = Arc::clone(&catalog);
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(move |request: &Request| {
                let body: Value = request.body_json().unwrap();
                let query = body["query"].as_str().unwrap_or("");
                let vars = &body["variables"];
                let catalog = graphql_catalog.lock().unwrap();
                if catalog.unauthorized {
                    return ResponseTemplate::new(401)
                        .set_body_json(json!({"message": "Bad credentials"}));
                }
                let data = if query.contains("query Discover") {
                    discover(catalog.pr1_updated)
                } else if query.contains("query OpenPullRequests") {
                    repositories(vars, catalog.pr1_updated)
                } else if query.contains("query Details") {
                    details(vars, &catalog)
                } else if query.contains("query Pulse") {
                    pulse(vars, catalog.pr1_updated)
                } else {
                    json!({})
                };
                ResponseTemplate::new(200).set_body_json(json!({"data": data}))
            })
            .mount(server)
            .await;
    }
}

fn search(nodes: Vec<Value>) -> Value {
    json!({"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": nodes})
}

fn pr_ref(id: &str, number: i64, owner: &str, repo: &str, updated: i64) -> Value {
    json!({
        "__typename": "PullRequest",
        "id": id,
        "number": number,
        "updatedAt": rfc(updated),
        "repository": {"name": repo, "owner": {"login": owner}},
    })
}

fn discover(pr1_updated: i64) -> Value {
    json!({
        "viewer": {"login": "ada", "avatarUrl": null},
        "authored": search(vec![pr_ref("PR_1", 1, "acme", "web", pr1_updated)]),
        "asked": search(Vec::new()),
        "team": search(Vec::new()),
        "involved": search(Vec::new()),
        "reviewed": search(Vec::new()),
    })
}

fn repositories(vars: &Value, pr1_updated: i64) -> Value {
    let map = vars.as_object();
    let mut data = serde_json::Map::new();
    let mut index = 0;
    while let Some(owner) = map.and_then(|map| map.get(&format!("owner{index}"))) {
        let Some(name) = map.and_then(|map| map.get(&format!("name{index}"))) else {
            break;
        };
        let owner = owner.as_str().unwrap_or("");
        let name = name.as_str().unwrap_or("");
        let nodes = if owner.eq_ignore_ascii_case("acme") && name.eq_ignore_ascii_case("web") {
            vec![pr_ref("PR_1", 1, "acme", "web", pr1_updated)]
        } else if owner.eq_ignore_ascii_case("acme") && name.eq_ignore_ascii_case("api") {
            vec![pr_ref("PR_2", 2, "acme", "api", BASE)]
        } else {
            Vec::new()
        };
        data.insert(
            format!("repo{index}"),
            json!({"pullRequests": search(nodes)}),
        );
        index += 1;
    }
    Value::Object(data)
}

fn details(vars: &Value, catalog: &Catalog) -> Value {
    let mut nodes = Vec::new();
    for id in vars["ids"].as_array().into_iter().flatten() {
        match id.as_str() {
            Some("PR_1") => nodes.push(pr1_detail(catalog)),
            Some("PR_2") => nodes.push(pr2_detail()),
            _ => {}
        }
    }
    json!({"nodes": nodes})
}

fn pr1_detail(catalog: &Catalog) -> Value {
    let mut comments = Vec::new();
    if let Some(at) = catalog.comment_at {
        comments.push(json!({
            "id": "C_1",
            "url": "https://github.com/acme/web/pull/1#issuecomment-1",
            "createdAt": rfc(at),
            "bodyHTML": "<p><a class=\"user-mention notranslate\" href=\"https://github.com/ada\">@ada</a> please look</p>",
            "author": {"__typename": "User", "login": "ben", "avatarUrl": null},
            "reactionGroups": [],
        }));
    }
    json!({
        "id": "PR_1",
        "number": 1,
        "url": "https://github.com/acme/web/pull/1",
        "title": "Add a thing",
        "state": "OPEN",
        "isDraft": false,
        "createdAt": rfc(BASE - 1000),
        "updatedAt": rfc(catalog.pr1_updated),
        "closedAt": null,
        "mergedAt": null,
        "baseRefName": "main",
        "headRefName": "feature",
        "headRefOid": "sha-1",
        "additions": 10,
        "deletions": 2,
        "changedFiles": 1,
        "bodyHTML": "<p>Hello</p>",
        "author": {"__typename": "User", "login": "ada", "avatarUrl": null},
        "repository": {
            "name": "web",
            "owner": {"login": "acme"},
            "viewerPermission": "WRITE",
        },
        "labels": {"nodes": []},
        "assignees": {"nodes": []},
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "REVIEW_REQUIRED",
        "autoMergeRequest": null,
        "mergeQueueEntry": null,
        "stackEntry": null,
        "stack": null,
        "reactionGroups": [],
        "reviewRequests": {"nodes": []},
        "reviews": {"nodes": []},
        "reviewThreads": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [],
        },
        "comments": {"nodes": comments},
        "statusCheckRollup": null,
        "commits": {"nodes": []},
        "events": {"nodes": []},
    })
}

fn pr2_detail() -> Value {
    json!({
        "id": "PR_2",
        "number": 2,
        "url": "https://github.com/acme/api/pull/2",
        "title": "Only tracked",
        "state": "OPEN",
        "isDraft": false,
        "createdAt": rfc(BASE - 1000),
        "updatedAt": rfc(BASE),
        "closedAt": null,
        "mergedAt": null,
        "baseRefName": "main",
        "headRefName": "branch",
        "headRefOid": "sha-2",
        "additions": 1,
        "deletions": 0,
        "changedFiles": 1,
        "bodyHTML": "<p>Hello</p>",
        "author": {"__typename": "User", "login": "ben", "avatarUrl": null},
        "repository": {
            "name": "api",
            "owner": {"login": "acme"},
            "viewerPermission": "READ",
        },
        "labels": {"nodes": []},
        "assignees": {"nodes": []},
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "REVIEW_REQUIRED",
        "autoMergeRequest": null,
        "mergeQueueEntry": null,
        "stackEntry": null,
        "stack": null,
        "reactionGroups": [],
        "reviewRequests": {"nodes": []},
        "reviews": {"nodes": []},
        "reviewThreads": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [],
        },
        "comments": {"nodes": []},
        "statusCheckRollup": null,
        "commits": {"nodes": []},
        "events": {"nodes": []},
    })
}

fn pulse(vars: &Value, pr1_updated: i64) -> Value {
    let mut nodes = Vec::new();
    for id in vars["ids"].as_array().into_iter().flatten() {
        let id = id.as_str().unwrap_or("");
        let updated = if id == "PR_1" { pr1_updated } else { BASE };
        nodes.push(json!({
            "id": id,
            "updatedAt": rfc(updated),
            "state": "OPEN",
            "isDraft": false,
            "headRefOid": "sha-1",
            "mergeable": "MERGEABLE",
            "mergeStateStatus": "CLEAN",
            "reviewDecision": "REVIEW_REQUIRED",
            "autoMergeRequest": null,
            "mergeQueueEntry": null,
            "stackEntry": null,
            "stack": null,
            "statusCheckRollup": null,
            "reviewThreads": null,
        }));
    }
    json!({"nodes": nodes})
}

fn parts(
    directory: &Path,
    keychain: Arc<dyn KeychainBackend>,
    oauth: OAuthClient,
    outlet: Arc<dyn Outlet>,
    clock: Clock,
    github: GitHubAddresses,
) -> Parts {
    Parts {
        directory: directory.to_path_buf(),
        keychain,
        oauth,
        outlet,
        clock,
        runtime: tokio::runtime::Handle::current(),
        github,
    }
}

async fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if condition() {
            return;
        }
        assert!(Instant::now() < deadline, "condition never became true");
        tokio::task::yield_now().await;
    }
}

async fn wait_inbox(prism: &Prism, mut condition: impl FnMut(&Inbox) -> bool) -> Inbox {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let inbox = prism.get_inbox().await;
        if condition(&inbox) {
            return inbox;
        }
        assert!(Instant::now() < deadline, "the inbox never matched");
        tokio::task::yield_now().await;
    }
}

async fn wait_sync(prism: &Prism, mut condition: impl FnMut(&[SyncStatus]) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let statuses = prism.get_sync_status().await;
        if condition(&statuses) {
            return;
        }
        assert!(Instant::now() < deadline, "the sync status never matched");
        tokio::task::yield_now().await;
    }
}

/// Tracks one of acme's repositories and waits for the round that follows.
/// A sync that's asked for during a round doesn't start another one, so the
/// next step has to wait for the end of this one.
async fn track(prism: &Prism, outlet: &Recorder, account_id: i64, name: &str) {
    let seen = outlet.sync_changes();
    prism
        .track_repository(account_id, "acme".into(), name.into(), true)
        .await
        .unwrap();
    wait_for(|| outlet.round_ended_since(seen)).await;
}

#[tokio::test]
async fn prism_end_to_end() {
    let fake = FakeGitHub::start().await;
    let dir = tempfile::tempdir().unwrap();
    let keychain = Arc::new(MockKeychain::new());
    let clock = ClockHandle::new(BASE);
    let outlet = Arc::new(Recorder::default());
    let prism = Prism::open(parts(
        dir.path(),
        keychain.clone(),
        fake.oauth(),
        outlet.clone(),
        clock.clock(),
        fake.github(),
    ))
    .unwrap();

    let mut settings = prism.get_settings().await.unwrap();
    settings.sync_seconds = 0;
    settings.notifications = true;
    prism.save_settings(settings).await.unwrap();

    let prompted = Arc::new(Mutex::new(None));
    let captured = Arc::clone(&prompted);
    let account = prism
        .sign_in(
            SignInTarget::New {
                label: "Work".into(),
            },
            move |prompt| {
                *captured.lock().unwrap() = Some(prompt);
            },
        )
        .await
        .unwrap();
    assert_eq!(account.login, "ada");
    assert_eq!(
        prompted.lock().unwrap().as_ref().unwrap().verification_uri,
        "https://github.com/login/device"
    );
    assert!(outlet.notices().is_empty());

    prism.start().await;
    wait_sync(&prism, |statuses| {
        statuses.first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at.is_some()
        })
    })
    .await;
    let inbox = wait_inbox(&prism, |inbox| inbox.rows.len() == 1).await;
    assert_eq!(inbox.new_count, 0);
    assert!(!inbox.rows[0].is_new);
    assert!(outlet.notices().is_empty());

    clock.advance(5);
    {
        let mut catalog = fake.catalog.lock().unwrap();
        catalog.pr1_updated = clock.now();
        catalog.comment_at = Some(clock.now());
    }
    prism.sync_now().await;
    let inbox = wait_inbox(&prism, |inbox| {
        inbox.rows.len() == 1 && inbox.rows[0].is_new && inbox.new_count == 1
    })
    .await;
    wait_sync(&prism, |statuses| {
        statuses.first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting && status.last_synced_at == Some(clock.now())
        })
    })
    .await;
    assert!(!outlet.notices().is_empty());
    let row = inbox.rows[0].clone();
    assert!(!row.asks.is_empty());

    let asks: Vec<String> = row.asks.iter().map(|ask| ask.key.clone()).collect();
    prism.mark_seen(row.key.clone(), asks).await.unwrap();
    let inbox = prism.get_inbox().await;
    assert_eq!(inbox.new_count, 0);
    assert!(!inbox.rows[0].is_new);
    assert_eq!(inbox.rows[0].asks.len(), row.asks.len());
    assert_eq!(outlet.last_new_count(), Some(0));

    let inbox_before = prism.get_inbox().await;
    drop(prism);
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }

    let dead = "http://127.0.0.1:1";
    let offline_outlet = Arc::new(Recorder::default());
    let offline_github = GitHubAddresses::new(
        Url::parse(&format!("{dead}/")).unwrap(),
        Url::parse(&format!("{dead}/graphql")).unwrap(),
    );
    let offline_oauth = OAuthClient::new("test-client", dead, dead).unwrap();
    let reopened = Prism::open(parts(
        dir.path(),
        keychain.clone() as Arc<dyn KeychainBackend>,
        offline_oauth,
        offline_outlet.clone(),
        clock.clock(),
        offline_github,
    ))
    .unwrap();
    let inbox_after = reopened.get_inbox().await;
    assert_eq!(inbox_after.rows, inbox_before.rows);
    assert_eq!(inbox_after.new_count, inbox_before.new_count);
    assert_eq!(offline_outlet.inbox_changes(), 1);
    assert_eq!(
        offline_outlet.last_new_count(),
        Some(inbox_before.new_count)
    );
    drop(reopened);

    let outlet = Arc::new(Recorder::default());
    let prism = Prism::open(parts(
        dir.path(),
        keychain.clone() as Arc<dyn KeychainBackend>,
        fake.oauth(),
        outlet.clone(),
        clock.clock(),
        fake.github(),
    ))
    .unwrap();
    prism.start().await;
    wait_for(|| outlet.round_ended_since(0)).await;

    let repositories = prism.refresh_repositories(account.id).await.unwrap();
    assert_eq!(repositories.len(), 2);
    assert!(repositories.iter().all(|repo| !repo.is_tracked));
    assert!(
        prism
            .track_repository(account.id, "acme".into(), "bad name".into(), true)
            .await
            .is_err()
    );
    track(&prism, &outlet, account.id, "web.js").await;
    let listed = prism.list_repositories(account.id).await.unwrap();
    assert!(
        listed
            .iter()
            .any(|repo| repo.name == "web.js" && repo.is_tracked)
    );
    prism
        .track_repository(account.id, "acme".into(), "web.js".into(), false)
        .await
        .unwrap();

    track(&prism, &outlet, account.id, "web").await;
    let inbox = prism.get_inbox().await;
    assert!(
        inbox
            .rows
            .iter()
            .any(|row| row.key.id == "PR_1" && row.lists.tracked)
    );

    track(&prism, &outlet, account.id, "api").await;
    let inbox = prism.get_inbox().await;
    assert!(
        inbox
            .rows
            .iter()
            .any(|row| row.key.id == "PR_2" && row.lists.tracked)
    );

    let listed = prism.list_repositories(account.id).await.unwrap();
    assert!(
        listed
            .iter()
            .all(|repo| repo.is_tracked && matches!(repo.name.as_str(), "web" | "api"))
    );

    prism
        .track_repository(account.id, "acme".into(), "api".into(), false)
        .await
        .unwrap();
    let inbox = prism.get_inbox().await;
    assert!(inbox.rows.iter().all(|row| row.key.id != "PR_2"));
    assert!(
        inbox
            .rows
            .iter()
            .any(|row| row.key.id == "PR_1" && row.lists.tracked)
    );
    let listed = prism.list_repositories(account.id).await.unwrap();
    let api = listed.iter().find(|repo| repo.name == "api").unwrap();
    assert!(!api.is_tracked);

    prism
        .track_repository(account.id, "acme".into(), "web".into(), false)
        .await
        .unwrap();
    let inbox = prism.get_inbox().await;
    assert!(
        inbox
            .rows
            .iter()
            .any(|row| row.key.id == "PR_1" && !row.lists.tracked)
    );

    track(&prism, &outlet, account.id, "secret").await;
    let listed = prism.refresh_repositories(account.id).await.unwrap();
    let secret = listed.iter().find(|repo| repo.name == "secret").unwrap();
    assert!(secret.is_tracked);
    assert!(
        listed
            .iter()
            .filter(|repo| repo.name != "secret")
            .all(|repo| !repo.is_tracked)
    );
    prism
        .track_repository(account.id, "acme".into(), "secret".into(), false)
        .await
        .unwrap();
    let listed = prism.list_repositories(account.id).await.unwrap();
    assert!(listed.iter().all(|repo| repo.name != "secret"));

    {
        let mut catalog = fake.catalog.lock().unwrap();
        catalog.unauthorized = true;
        catalog.refresh_refused = true;
    }
    prism.sync_now().await;
    wait_sync(&prism, |statuses| {
        statuses
            .first()
            .is_some_and(|status| status.problem == Some(SyncProblem::SignedOut))
    })
    .await;

    {
        let mut catalog = fake.catalog.lock().unwrap();
        catalog.unauthorized = false;
        catalog.refresh_refused = false;
    }
    let again = prism
        .sign_in(
            SignInTarget::Existing {
                account_id: account.id,
            },
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(again.id, account.id);
    wait_sync(&prism, |statuses| {
        statuses.first().is_some_and(|status| {
            status.problem.is_none()
                && status.phase == SyncPhase::Waiting
                && status.last_synced_at.is_some()
        })
    })
    .await;
    assert!(
        prism
            .get_inbox()
            .await
            .rows
            .iter()
            .any(|row| row.key.id == "PR_1")
    );

    keychain.inject_failure(MockFailure::AccessDenied);
    let failed = prism.remove_account(account.id).await;
    keychain.clear_failure();
    assert!(matches!(
        failed,
        Err(AccountError::KeychainDenied | AccountError::Internal)
    ));
    assert_eq!(prism.list_accounts().await.unwrap().len(), 1);
    assert!(keychain.get(&account.id).unwrap().is_some());
    wait_sync(&prism, |statuses| {
        statuses
            .iter()
            .any(|status| status.account_id == account.id)
    })
    .await;

    prism.remove_account(account.id).await.unwrap();
    assert!(prism.get_inbox().await.rows.is_empty());
    assert!(prism.list_accounts().await.unwrap().is_empty());
    assert!(prism.get_sync_status().await.is_empty());
    assert!(keychain.get(&account.id).unwrap().is_none());
}

#[tokio::test]
async fn saving_settings_recalculates_the_pause_only_for_sync_seconds() {
    let fake = FakeGitHub::start().await;
    let dir = tempfile::tempdir().unwrap();
    let keychain = Arc::new(MockKeychain::new());
    let clock = ClockHandle::new(BASE);
    let outlet = Arc::new(Recorder::default());
    let prism = Prism::open(parts(
        dir.path(),
        keychain.clone() as Arc<dyn KeychainBackend>,
        fake.oauth(),
        outlet,
        clock.clock(),
        fake.github(),
    ))
    .unwrap();
    let mut settings = prism.get_settings().await.unwrap();
    settings.sync_seconds = 3600;
    let settings = prism.save_settings(settings).await.unwrap();
    let account = prism
        .sign_in(
            SignInTarget::New {
                label: "Work".into(),
            },
            |_| {},
        )
        .await
        .unwrap();
    prism.start().await;
    wait_sync(&prism, |statuses| {
        statuses.first().is_some_and(|status| {
            status.phase == SyncPhase::Waiting
                && status.last_synced_at.is_some()
                && status.next_sync_at.is_some()
        })
    })
    .await;
    let first = prism.get_sync_status().await[0].next_sync_at;
    assert!(first.is_some());

    let mut quiet = settings.clone();
    quiet.notifications = !settings.notifications;
    prism.save_settings(quiet).await.unwrap();
    assert_eq!(prism.get_sync_status().await[0].next_sync_at, first);

    let mut changed = settings.clone();
    changed.sync_seconds = 300;
    prism.save_settings(changed).await.unwrap();
    wait_sync(&prism, |statuses| {
        statuses
            .first()
            .is_some_and(|status| status.next_sync_at != first)
    })
    .await;
    let next = prism.get_sync_status().await[0].next_sync_at.unwrap();
    assert!(next >= BASE + 300 * 90 / 100);
    assert!(next <= BASE + 300 * 110 / 100);
    prism.remove_account(account.id).await.unwrap();
}
