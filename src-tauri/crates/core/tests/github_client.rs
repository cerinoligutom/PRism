//! Integration tests for the GitHub client, against a fake GraphQL server.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::github::{
    AccountHandle, AuthError, GitHubClient, GitHubError, Renewal, StaticTokenSource, TokenSource,
};
use prism_core::model::{
    CheckOutcome, CheckState, EventKind, Found, Label, MergeState, Mergeable, Person,
    QueuePosition, ReviewDecision, ReviewState, Reviewer, ReviewerKind, StackPosition, State,
};
use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};
use url::Url;
use wiremock::matchers::{
    body_partial_json, body_string_contains, header, header_exists, method, path,
};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const DETAIL: &str = include_str!("fixtures/detail.json");
const DETAIL_FORBIDDEN: &str = include_str!("fixtures/detail_forbidden.json");
const DETAIL_NULLS: &str = include_str!("fixtures/detail_nulls.json");
const DISCOVER: &str = include_str!("fixtures/discover.json");
const DISCOVER_EMPTY: &str = include_str!("fixtures/discover_empty.json");
const DISCOVER_MORE: &str = include_str!("fixtures/discover_more.json");
const DISCOVER_PAGE2: &str = include_str!("fixtures/discover_page2.json");
const GRAPHQL_ERRORS: &str = include_str!("fixtures/graphql_errors.json");
const PULSE: &str = include_str!("fixtures/pulse.json");
const PULSE_FORBIDDEN: &str = include_str!("fixtures/pulse_forbidden.json");
const PULSE_NULLS: &str = include_str!("fixtures/pulse_nulls.json");
const REPOSITORIES: &str = include_str!("fixtures/repositories.json");
const REPOSITORIES_FORBIDDEN: &str = include_str!("fixtures/repositories_forbidden.json");
const REPOSITORIES_MORE: &str = include_str!("fixtures/repositories_more.json");
const REPOSITORIES_PAGE2: &str = include_str!("fixtures/repositories_page2.json");
const REPOSITORIES_TEN: &str = include_str!("fixtures/repositories_ten.json");
const CONTEXTS_PAGE2: &str = include_str!("fixtures/contexts_page2.json");
const THREADS_PAGE2: &str = include_str!("fixtures/threads_page2.json");

fn client_with(server: &MockServer, token_source: Arc<dyn TokenSource>) -> GitHubClient {
    let base = Url::parse(&server.uri()).unwrap();
    GitHubClient::builder()
        .account(AccountHandle::new(1, "ada"))
        .token_source(token_source)
        .base_rest_url(base.join("/").unwrap())
        .base_graphql_url(base.join("/graphql").unwrap())
        .build()
        .unwrap()
}

fn client_against(server: &MockServer) -> GitHubClient {
    client_with(server, Arc::new(StaticTokenSource::new("ghp_test_pat")))
}

fn json_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.as_bytes().to_vec(), "application/json")
}

fn value_response(value: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(value)
}

async fn mount_query(server: &MockServer, marker: &str, body: &str) {
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains(marker))
        .respond_with(json_response(body))
        .mount(server)
        .await;
}

fn ts(value: &str) -> i64 {
    time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
        .unwrap()
        .unix_timestamp()
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

fn ids_from_body(body: &Value) -> Vec<String> {
    body["variables"]["ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn graphql_response_with_errors_surfaces_as_graphql_error() {
    let server = MockServer::start().await;
    mount_query(&server, "query Pulse", GRAPHQL_ERRORS).await;
    let err = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap_err();
    match err {
        GitHubError::Graphql(errors) => {
            assert_eq!(errors.len(), 1);
            assert!(errors[0].message.contains("doesn't exist"));
        }
        other => panic!("expected Graphql error, got {other:?}"),
    }
}

#[tokio::test]
async fn unauthorized_response_maps_to_unauthorized() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let err = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap_err();
    assert!(matches!(err, GitHubError::Unauthorized));
}

#[tokio::test]
async fn forbidden_with_retry_after_maps_to_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("retry-after", "120")
                .insert_header("x-ratelimit-remaining", "0"),
        )
        .mount(&server)
        .await;
    let client = client_against(&server);
    let err = client.check(&ids(&["PR_1"])).await.unwrap_err();
    match err {
        GitHubError::RateLimited { retry_after } => {
            assert_eq!(retry_after, Some(Duration::from_secs(120)));
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    assert_eq!(client.rate().budget(), None);
}

#[tokio::test]
async fn server_error_status_maps_to_server_variant() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let err = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap_err();
    assert!(matches!(err, GitHubError::Server { status: 503 }));
}

#[tokio::test]
async fn authorization_header_is_sent_per_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header_exists("authorization"))
        .respond_with(json_response(r#"{"data":{"nodes":[]}}"#))
        .expect(1)
        .mount(&server)
        .await;
    let result = client_against(&server).check(&ids(&["PR_1"])).await;
    assert!(result.unwrap().is_empty());
}

struct ExpiredTokenSource {
    renewal: fn() -> Result<Option<SecretString>, AuthError>,
}

impl TokenSource for ExpiredTokenSource {
    fn token(&self, _account: &AccountHandle) -> Result<SecretString, AuthError> {
        Ok(SecretString::from("gho_expired"))
    }

    fn renew(self: Arc<Self>, _account: &AccountHandle, rejected: SecretString) -> Renewal {
        assert_eq!(rejected.expose_secret(), "gho_expired");
        let renewal = (self.renewal)();
        Box::pin(async move { renewal })
    }
}

async fn mount_rejection_of_expired_token(server: &MockServer) {
    Mock::given(header("authorization", "Bearer gho_expired"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(server)
        .await;
}

fn renewing_source() -> Arc<dyn TokenSource> {
    Arc::new(ExpiredTokenSource {
        renewal: || Ok(Some(SecretString::from("gho_renewed"))),
    })
}

#[tokio::test]
async fn an_expired_token_is_renewed_and_the_request_sent_again() {
    let rest = MockServer::start().await;
    mount_rejection_of_expired_token(&rest).await;
    Mock::given(method("GET"))
        .and(header("authorization", "Bearer gho_renewed"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[]"))
        .expect(1)
        .mount(&rest)
        .await;
    let response = client_with(&rest, renewing_source())
        .get("/user/repos")
        .await;
    assert_eq!(response.unwrap().0.as_ref(), b"[]");

    let graphql = MockServer::start().await;
    mount_rejection_of_expired_token(&graphql).await;
    Mock::given(method("POST"))
        .and(header("authorization", "Bearer gho_renewed"))
        .respond_with(json_response(r#"{"data":{"nodes":[]}}"#))
        .expect(1)
        .mount(&graphql)
        .await;
    let checks = client_with(&graphql, renewing_source())
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert!(checks.is_empty());
}

#[tokio::test]
async fn a_token_that_cannot_be_renewed_is_unauthorized() {
    let server = MockServer::start().await;
    mount_rejection_of_expired_token(&server).await;
    let source = Arc::new(ExpiredTokenSource {
        renewal: || Ok(None),
    });
    let err = client_with(&server, source)
        .get("/user/repos")
        .await
        .unwrap_err();
    assert!(matches!(err, GitHubError::Unauthorized), "got {err:?}");
}

#[tokio::test]
async fn a_renewal_that_fails_is_not_reported_as_unauthorized() {
    let server = MockServer::start().await;
    mount_rejection_of_expired_token(&server).await;
    let source = Arc::new(ExpiredTokenSource {
        renewal: || Err(AuthError::RenewalFailed("offline".into())),
    });
    let err = client_with(&server, source)
        .get("/user/repos")
        .await
        .unwrap_err();
    assert!(
        matches!(err, GitHubError::Auth(AuthError::RenewalFailed(_))),
        "got {err:?}"
    );
}

#[tokio::test]
async fn a_403_is_only_a_rate_limit_when_github_says_so() {
    let cases = [
        (
            "retry-after header",
            ResponseTemplate::new(403).insert_header("retry-after", "60"),
            true,
        ),
        (
            "budget spent",
            ResponseTemplate::new(403).insert_header("x-ratelimit-remaining", "0"),
            true,
        ),
        (
            "secondary limit named only in the message",
            ResponseTemplate::new(403).set_body_json(json!({
                "message": "You have exceeded a secondary rate limit. Please wait a few minutes before you try again.",
            })),
            true,
        ),
        (
            "organisation blocks the app",
            ResponseTemplate::new(403)
                .insert_header("x-ratelimit-remaining", "4998")
                .set_body_json(json!({
                    "message": "Although you appear to have the correct authorization credentials, the `acme` organization has enabled OAuth App access restrictions",
                })),
            false,
        ),
        (
            "organisation needs single sign-on",
            ResponseTemplate::new(403).set_body_json(json!({
                "message": "Resource protected by organization SAML enforcement. You must grant your OAuth token access to this organization.",
            })),
            false,
        ),
    ];
    for (name, reply, is_limited) in cases {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/user/repos"))
            .respond_with(reply)
            .mount(&server)
            .await;
        let err = client_against(&server)
            .get("/user/repos")
            .await
            .unwrap_err();
        let as_expected = match err {
            GitHubError::RateLimited { .. } => is_limited,
            GitHubError::Forbidden => !is_limited,
            _ => false,
        };
        assert!(as_expected, "{name} mapped to {err:?}");
    }
}

#[tokio::test]
async fn a_graphql_rate_limit_is_recognised_although_the_status_is_200() {
    let in_two_minutes = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 120;
    let reply = |message: &str| {
        ResponseTemplate::new(200).set_body_json(json!({ "errors": [{ "message": message }] }))
    };
    let cases = [
        (
            "budget spent",
            reply("Try again later")
                .insert_header("x-ratelimit-remaining", "0")
                .insert_header("x-ratelimit-reset", in_two_minutes.to_string()),
            Some(100..=120),
        ),
        (
            "retry-after header",
            reply("Try again later").insert_header("retry-after", "60"),
            Some(60..=60),
        ),
        (
            "secondary limit named only in the message",
            reply("You have exceeded a secondary rate limit."),
            None,
        ),
    ];
    for (name, reply, expected_wait) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(reply)
            .mount(&server)
            .await;
        let result = client_against(&server).check(&ids(&["PR_1"])).await;
        let Err(GitHubError::RateLimited { retry_after }) = result else {
            panic!("{name} gave {result:?}");
        };
        let waits_as_expected = match (&expected_wait, retry_after) {
            (Some(expected), Some(wait)) => expected.contains(&wait.as_secs()),
            (None, None) => true,
            _ => false,
        };
        assert!(waits_as_expected, "{name}: {retry_after:?}");
    }
}

#[tokio::test]
async fn graphql_data_survives_only_errors_about_unreadable_fields() {
    let error = |kind: &str, path: Value| json!({ "type": kind, "path": path, "message": "x" });
    let nested = json!(["nodes", 0]);
    let cases = [
        (
            "one hidden field",
            vec![error("FORBIDDEN", nested.clone())],
            true,
        ),
        (
            "a missing record",
            vec![error("NOT_FOUND", nested.clone())],
            true,
        ),
        (
            "a refusal of the whole query",
            vec![error("FORBIDDEN", json!(null))],
            false,
        ),
        (
            "a rate limit",
            vec![error("RATE_LIMITED", nested.clone())],
            false,
        ),
        (
            "a hidden field next to a real failure",
            vec![
                error("FORBIDDEN", nested.clone()),
                json!({ "message": "Something went wrong while executing your query." }),
            ],
            false,
        ),
    ];
    for (name, errors, usable) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "nodes": [null] },
                "errors": errors,
            })))
            .mount(&server)
            .await;
        let result = client_against(&server).check(&ids(&["PR_1"])).await;
        match result {
            Ok(checks) => {
                assert!(usable, "{name} should have failed the request");
                assert!(checks.is_empty());
            }
            Err(GitHubError::Graphql(_)) => assert!(!usable, "{name} should be tolerated"),
            other => panic!("{name} gave {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_refresh_leaves_out_only_the_pull_request_the_account_cannot_read() {
    let server = MockServer::start().await;
    mount_query(&server, "query Pulse", PULSE_FORBIDDEN).await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "PR_2");
    assert_eq!(check.mergeable, Mergeable::Conflicting);
    assert_eq!(check.merge_state, MergeState::Dirty);
    assert!(check.threads[0].is_resolved);
}

#[tokio::test]
async fn empty_id_lists_make_no_request() {
    let server = MockServer::start().await;
    let client = client_against(&server);
    assert!(client.check(&[]).await.unwrap().is_empty());
    assert!(client.fetch(&[]).await.unwrap().is_empty());
}

#[tokio::test]
async fn check_maps_pulse_and_updates_the_rate_budget() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(
            json_response(PULSE)
                .insert_header("x-ratelimit-limit", "5000")
                .insert_header("x-ratelimit-remaining", "4999")
                .insert_header("x-ratelimit-used", "1")
                .insert_header("x-ratelimit-reset", "9999999999"),
        )
        .mount(&server)
        .await;
    let client = client_against(&server);
    let checks = client.check(&ids(&["PR_1"])).await.unwrap();
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "PR_1");
    assert_eq!(check.updated_at, ts("2026-05-19T10:00:00Z"));
    assert_eq!(check.state, State::Open);
    assert!(!check.is_draft);
    assert_eq!(check.head_sha, "sha-1");
    assert_eq!(check.review_decision, Some(ReviewDecision::Approved));
    assert_eq!(check.mergeable, Mergeable::Yes);
    assert_eq!(check.merge_state, MergeState::Clean);
    assert!(check.auto_merge);
    assert_eq!(
        check.queue,
        Some(QueuePosition {
            position: 1,
            entered_at: ts("2026-05-19T09:30:00Z"),
            estimated_seconds: Some(120),
        })
    );
    assert_eq!(
        check.stack,
        Some(StackPosition {
            position: 2,
            size: 3,
        })
    );
    assert_eq!(check.checks.state, CheckState::Failed);
    assert_eq!(check.checks.total, 3);
    assert_eq!(check.checks.passed, 1);
    assert_eq!(check.checks.failed, 1);
    assert_eq!(check.checks.running, 1);
    let runs: Vec<(&str, CheckOutcome)> = check
        .checks
        .runs
        .iter()
        .map(|run| (run.name.as_str(), run.outcome))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("build", CheckOutcome::Failed),
            ("deploy", CheckOutcome::Running),
            ("unit", CheckOutcome::Passed),
        ]
    );
    assert_eq!(check.checks.runs[2].workflow.as_deref(), Some("CI"));
    assert_eq!(
        check.checks.runs[2].started_at,
        Some(ts("2026-05-19T09:00:00Z"))
    );
    assert_eq!(check.threads.len(), 2);
    assert_eq!(
        check.threads[0].resolved_by,
        Some(Person {
            login: "ben".into(),
            avatar_url: Some("https://example.test/ben.png".into()),
            is_bot: false,
        })
    );
    assert!(check.threads[1].is_outdated);
    assert_eq!(check.threads[1].resolved_by, None);
    let budget = client.rate().budget().unwrap();
    assert_eq!(budget.remaining, 4999);
    assert_eq!(budget.limit, 5000);
}

#[tokio::test]
async fn check_keeps_null_fields_as_defaults_and_skips_null_nodes() {
    let server = MockServer::start().await;
    mount_query(&server, "query Pulse", PULSE_NULLS).await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "PR_2");
    assert_eq!(check.updated_at, 0);
    assert!(!check.is_draft);
    assert_eq!(check.head_sha, "");
    assert_eq!(check.review_decision, None);
    assert_eq!(check.mergeable, Mergeable::Unknown);
    assert_eq!(check.merge_state, MergeState::Unknown);
    assert!(!check.auto_merge);
    assert_eq!(check.queue, None);
    assert_eq!(check.stack, None);
    assert_eq!(check.checks.state, CheckState::None);
    assert_eq!(check.checks.total, 0);
    assert!(check.checks.runs.is_empty());
    assert_eq!(check.threads.len(), 1);
    assert!(!check.threads[0].is_resolved);
    assert!(!check.threads[0].is_outdated);
    assert_eq!(check.threads[0].resolved_by, None);
}

#[tokio::test]
async fn check_fetches_failed_checks_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    let passed: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "__typename": "CheckRun",
                "name": format!("pass-{index:03}"),
                "status": "COMPLETED",
                "conclusion": "SUCCESS",
            })
        })
        .collect();
    contexts["checkRunCountsByState"] =
        json!([{ "state": "SUCCESS", "count": 100 }, { "state": "FAILURE", "count": 1 }]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!(passed);
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "check-2" });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "check-2" }
        })))
        .respond_with(json_response(CONTEXTS_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &checks[0].checks;
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 101);
    assert_eq!(checks.passed, 100);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs.len(), 100);
    assert_eq!(checks.runs[0].name, "failure");
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Failed);
    assert_eq!(
        checks
            .runs
            .iter()
            .filter(|run| run.outcome == CheckOutcome::Failed)
            .count(),
        1
    );
}

#[tokio::test]
async fn discover_combines_searches_and_tracked_repositories() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER).await;
    mount_query(&server, "query OpenPullRequests", REPOSITORIES).await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    assert!(discovery.unreadable.is_empty());
    assert_eq!(discovery.pull_requests.len(), 6);
    assert_eq!(
        discovery.viewer,
        Person {
            login: "ada".into(),
            avatar_url: Some("https://example.test/ada.png".into()),
            is_bot: false,
        }
    );
    let by_id = |id: &str| {
        discovery
            .pull_requests
            .iter()
            .find(|pull| pull.id == id)
            .unwrap()
    };
    let first = by_id("PR_1");
    assert_eq!(first.owner, "acme");
    assert_eq!(first.repo, "web");
    assert_eq!(first.number, 1);
    assert_eq!(first.updated_at, ts("2026-01-02T00:00:00Z"));
    assert_eq!(
        first.found,
        Found {
            involved: true,
            tracked: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_4").found,
        Found {
            team_review: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_2").found,
        Found {
            involved: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_9").found,
        Found {
            tracked: true,
            ..Found::default()
        }
    );
    assert_eq!(by_id("PR_6").owner, "acme");
    assert_eq!(by_id("PR_6").repo, "api");
    assert_eq!(
        by_id("PR_6").found,
        Found {
            involved: true,
            ..Found::default()
        }
    );
}

#[tokio::test]
async fn discover_follows_more_pages_with_search_variables() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_MORE).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .and(body_partial_json(json!({
            "variables": {
                "query": "is:pr state:open archived:false author:@me sort:updated-desc",
                "after": "authored-2"
            }
        })))
        .respond_with(json_response(DISCOVER_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(discovery.is_complete);
    assert_eq!(
        discovery.viewer,
        Person {
            login: "ada".into(),
            avatar_url: None,
            is_bot: false,
        }
    );
    let mut found: Vec<&str> = discovery
        .pull_requests
        .iter()
        .map(|pull| pull.id.as_str())
        .collect();
    found.sort();
    assert_eq!(found, vec!["PR_1", "PR_2"]);
}

#[tokio::test]
async fn discover_marks_incomplete_beyond_five_search_pages() {
    let server = MockServer::start().await;
    let initial = json!({
        "data": {
            "authored": {
                "pageInfo": { "hasNextPage": true, "endCursor": "c1" },
                "nodes": [{
                    "__typename": "PullRequest",
                    "id": "PR_1",
                    "number": 1,
                    "updatedAt": "2026-01-02T00:00:00Z",
                    "repository": { "name": "web", "owner": { "login": "acme" } }
                }]
            },
            "asked": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "team": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "involved": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "reviewed": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Discover"))
        .respond_with(value_response(&initial))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "search": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "c1" },
                    "nodes": []
                }
            }
        })))
        .expect(4)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(!discovery.is_complete);
    assert_eq!(discovery.pull_requests.len(), 1);
}

#[tokio::test]
async fn discover_ignores_a_count_without_matching_results() {
    let server = MockServer::start().await;
    let empty = json!({ "issueCount": 0, "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] });
    let initial = json!({
        "data": {
            "viewer": { "login": "ada", "avatarUrl": null },
            "authored": {
                "issueCount": 999,
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "nodes": [{
                    "__typename": "PullRequest",
                    "id": "PR_1",
                    "number": 1,
                    "updatedAt": "2026-01-02T00:00:00Z",
                    "repository": { "name": "web", "owner": { "login": "acme" } }
                }]
            },
            "asked": empty,
            "team": empty,
            "involved": empty,
            "reviewed": empty
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Discover"))
        .respond_with(value_response(&initial))
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(discovery.is_complete);
    assert_eq!(discovery.pull_requests.len(), 1);
}

#[tokio::test]
async fn discover_follows_tracked_repository_pages() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": null }
        })))
        .respond_with(json_response(REPOSITORIES_MORE))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": "repo-2" }
        })))
        .respond_with(json_response(REPOSITORIES_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    let mut found: Vec<(&str, bool)> = discovery
        .pull_requests
        .iter()
        .map(|pull| (pull.id.as_str(), pull.found.tracked))
        .collect();
    found.sort();
    assert_eq!(found, vec![("PR_1", true), ("PR_10", true)]);
}

#[tokio::test]
async fn discover_reports_an_unreadable_repository_and_keeps_the_others() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(json_response(REPOSITORIES_FORBIDDEN))
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[
            ("acme".into(), "web".into()),
            ("secret".into(), "repo".into()),
        ])
        .await
        .unwrap();
    assert_eq!(discovery.unreadable, vec!["secret/repo"]);
    assert_eq!(discovery.pull_requests.len(), 1);
    assert_eq!(discovery.pull_requests[0].id, "PR_1");
    assert!(discovery.pull_requests[0].found.tracked);
}

#[tokio::test]
async fn discover_sends_ten_repositories_in_one_request_with_variables() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    let tracked: Vec<(String, String)> = (0..10)
        .map(|index| (format!("acme{index}"), format!("project{index}")))
        .collect();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&bodies);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(move |request: &Request| {
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8(request.body.clone()).unwrap());
            json_response(REPOSITORIES_TEN)
        })
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&tracked).await.unwrap();
    assert!(discovery.unreadable.is_empty());
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 1);
    let body: Value = serde_json::from_str(&bodies[0]).unwrap();
    let query = body["query"].as_str().unwrap();
    assert!(!query.to_ascii_lowercase().contains("mutation"));
    assert!(!query.contains("acme0"));
    assert!(!query.contains("project0"));
    for index in 0..10 {
        assert_eq!(
            body["variables"][format!("owner{index}")],
            json!(format!("acme{index}"))
        );
        assert_eq!(
            body["variables"][format!("name{index}")],
            json!(format!("project{index}"))
        );
        assert_eq!(body["variables"][format!("after{index}")], Value::Null);
    }
}

#[tokio::test]
async fn request_bodies_use_ids_as_variables_and_never_mutate() {
    let server = MockServer::start().await;
    let bodies = Arc::new(Mutex::new(Vec::new()));
    for (marker, fixture) in [
        ("query Pulse", PULSE),
        ("query Details", DETAIL),
        ("query Discover", DISCOVER_EMPTY),
        ("query OpenPullRequests", REPOSITORIES),
    ] {
        let captured = Arc::clone(&bodies);
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(marker))
            .respond_with(move |request: &Request| {
                captured
                    .lock()
                    .unwrap()
                    .push(String::from_utf8(request.body.clone()).unwrap());
                json_response(fixture)
            })
            .mount(&server)
            .await;
    }
    let client = client_against(&server);
    let _ = client.check(&ids(&["PR_1", "PR_2"])).await.unwrap();
    let _ = client.fetch(&ids(&["PR_1", "PR_2"])).await.unwrap();
    let _ = client
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 4);
    for raw in bodies.iter() {
        let body: Value = serde_json::from_str(raw).unwrap();
        let query = body["query"].as_str().unwrap();
        assert!(!query.to_ascii_lowercase().contains("mutation"));
        if query.contains("query Pulse") || query.contains("query Details") {
            assert_eq!(ids_from_body(&body), vec!["PR_1", "PR_2"]);
            assert!(!query.contains("PR_1"));
        }
        if query.contains("query OpenPullRequests") {
            assert_eq!(body["variables"]["owner0"], json!("acme"));
            assert_eq!(body["variables"]["name0"], json!("web"));
        }
    }
}

#[tokio::test]
async fn fetch_maps_a_pull_request_in_full() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    let fetched = &fetched[0];
    let pull = &fetched.pull_request;
    let bodies = &fetched.bodies;
    assert_eq!(pull.id, "PR_1");
    assert_eq!(pull.owner, "acme");
    assert_eq!(pull.repo, "web");
    assert_eq!(pull.number, 42);
    assert_eq!(pull.url, "https://github.com/acme/web/pull/42");
    assert_eq!(pull.title, "Add a thing");
    assert_eq!(
        pull.author,
        Some(Person {
            login: "ada".into(),
            avatar_url: Some("https://example.test/ada.png".into()),
            is_bot: false,
        })
    );
    assert_eq!(pull.state, State::Open);
    assert!(!pull.is_draft);
    assert_eq!(pull.base_branch, "main");
    assert_eq!(pull.head_branch, "feature/thing");
    assert_eq!(pull.head_sha, "sha-1");
    assert_eq!(pull.opened_at, ts("2026-05-01T00:00:00Z"));
    assert_eq!(pull.updated_at, ts("2026-05-19T10:00:00Z"));
    assert_eq!(pull.closed_at, None);
    assert_eq!(pull.additions, 10);
    assert_eq!(pull.deletions, 2);
    assert_eq!(pull.changed_files, 3);
    assert_eq!(
        pull.labels,
        vec![Label {
            name: "bug".into(),
            color: "d73a4a".into(),
        }]
    );
    assert_eq!(pull.assignees.len(), 2);
    assert_eq!(pull.assignees[0].login, "ben");
    assert!(pull.assignees[1].is_bot);
    assert!(pull.viewer_can_merge);
    assert_eq!(pull.review_decision, Some(ReviewDecision::Approved));
    assert_eq!(pull.mergeable, Mergeable::Yes);
    assert_eq!(pull.merge_state, MergeState::Clean);
    assert!(pull.auto_merge);
    assert_eq!(
        pull.queue,
        Some(QueuePosition {
            position: 2,
            entered_at: ts("2026-05-19T09:30:00Z"),
            estimated_seconds: Some(300),
        })
    );
    assert_eq!(
        pull.stack,
        Some(StackPosition {
            position: 1,
            size: 2,
        })
    );
    assert_eq!(pull.checks.state, CheckState::Failed);
    assert_eq!(pull.checks.total, 4);
    assert_eq!(pull.checks.passed, 1);
    assert_eq!(pull.checks.failed, 1);
    assert_eq!(pull.checks.running, 2);
    let runs: Vec<(&str, CheckOutcome)> = pull
        .checks
        .runs
        .iter()
        .map(|run| (run.name.as_str(), run.outcome))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("legacy", CheckOutcome::Failed),
            ("lint", CheckOutcome::Running),
            ("wait", CheckOutcome::Queued),
            ("unit", CheckOutcome::Passed),
        ]
    );
    assert_eq!(pull.review_requests.len(), 5);
    assert_eq!(
        pull.review_requests[1].reviewer,
        Reviewer {
            kind: ReviewerKind::Team,
            name: "acme/platform".into(),
            avatar_url: Some("https://example.test/team.png".into()),
        }
    );
    assert!(pull.review_requests[1].as_code_owner);
    assert_eq!(
        pull.review_requests[2].reviewer.kind,
        ReviewerKind::Bot,
        "dependabot"
    );
    assert_eq!(
        pull.review_requests[3].reviewer.kind,
        ReviewerKind::Person,
        "mannequin"
    );
    assert_eq!(
        pull.review_requests[4].reviewer,
        Reviewer {
            kind: ReviewerKind::Hidden,
            name: String::new(),
            avatar_url: None,
        }
    );
    assert_eq!(pull.reviews.len(), 3);
    assert_eq!(pull.reviews[0].id, "R_1");
    assert_eq!(pull.reviews[0].state, ReviewState::Approved);
    assert_eq!(pull.reviews[0].at, ts("2026-05-18T10:00:00Z"));
    assert_eq!(pull.reviews[0].excerpt, "Looks good @ada");
    assert!(pull.reviews[0].mentions_you);
    assert_eq!(pull.reviews[0].commit.as_deref(), Some("sha-0"));
    assert_eq!(pull.reviews[1].id, "R_3");
    assert_eq!(pull.reviews[1].author, None);
    assert_eq!(pull.reviews[1].excerpt, "");
    assert_eq!(pull.reviews[2].id, "R_2");
    assert_eq!(pull.reviews[2].state, ReviewState::Unsubmitted);
    assert_eq!(pull.reviews[2].at, ts("2026-05-19T09:00:00Z"));
    assert!(pull.reviews[2].you_reacted);
    assert_eq!(pull.threads.len(), 2);
    let first_thread = &pull.threads[0];
    assert_eq!(first_thread.id, "T_1");
    assert_eq!(first_thread.line, Some(12));
    let thread_comments: Vec<&str> = first_thread
        .comments
        .iter()
        .map(|comment| comment.id.as_str())
        .collect();
    assert_eq!(thread_comments, vec!["C_1", "C_2"]);
    assert_eq!(first_thread.comments[1].excerpt, "Reply @ada");
    assert!(first_thread.comments[1].mentions_you);
    let second_thread = &pull.threads[1];
    assert_eq!(second_thread.id, "T_2");
    assert_eq!(second_thread.line, None);
    assert_eq!(
        second_thread.resolved_by,
        Some(Person {
            login: "dependabot[bot]".into(),
            avatar_url: None,
            is_bot: true,
        })
    );
    assert_eq!(
        second_thread.comments[0].author.as_ref().unwrap().login,
        "ghost"
    );
    assert!(!second_thread.comments[0].author.as_ref().unwrap().is_bot);
    assert_eq!(bodies.hunks["T_1"], "hunk-first");
    assert_eq!(bodies.hunks["T_2"], "@@ -5 +5 @@");
    assert!(!bodies.hunks.contains_key("T_3"));
    assert!(bodies.comments.contains_key("C_1"));
    assert!(bodies.comments.contains_key("C_2"));
    assert!(!bodies.comments.contains_key("C_hidden"));
    assert!(!bodies.comments.contains_key("C_pending"));
    assert_eq!(pull.comments.len(), 2);
    assert_eq!(pull.comments[0].id, "IC_1");
    assert_eq!(pull.comments[0].author, None);
    assert!(pull.comments[0].you_reacted);
    assert_eq!(pull.comments[1].id, "IC_2");
    assert_eq!(pull.comments[1].excerpt, "Later @ada");
    assert!(pull.comments[1].mentions_you);
    assert!(!bodies.comments.contains_key("IC_hidden"));
    assert_eq!(pull.description.excerpt, "Hi @ada, please check.");
    assert!(pull.description.mentions_you);
    assert!(pull.description.you_reacted);
    assert_eq!(
        bodies.description,
        serde_json::from_str::<Value>(DETAIL).unwrap()["data"]["nodes"][0]["bodyHTML"]
            .as_str()
            .unwrap()
    );
    assert_eq!(pull.events.len(), 15);
    let kinds: Vec<EventKind> = pull.events.iter().map(|event| event.kind).collect();
    assert_eq!(
        kinds,
        vec![
            EventKind::MarkedReady,
            EventKind::MarkedDraft,
            EventKind::ReviewRequested,
            EventKind::ReviewRequestRemoved,
            EventKind::ReviewDismissed,
            EventKind::ForcePushed,
            EventKind::Committed,
            EventKind::Committed,
            EventKind::Reopened,
            EventKind::Merged,
            EventKind::Closed,
            EventKind::Queued,
            EventKind::Dequeued,
            EventKind::AutoMergeEnabled,
            EventKind::AutoMergeDisabled,
        ]
    );
    assert_eq!(pull.events[0].actor.as_ref().unwrap().login, "ada");
    assert_eq!(pull.events[1].actor, None);
    assert!(pull.events[2].actor.as_ref().unwrap().is_bot);
    assert_eq!(
        pull.events[2].reviewer,
        Some(Reviewer {
            kind: ReviewerKind::Team,
            name: "acme/platform".into(),
            avatar_url: None,
        })
    );
    assert_eq!(
        pull.events[3].reviewer.as_ref().unwrap().kind,
        ReviewerKind::Hidden
    );
    assert_eq!(pull.events[4].text.as_deref(), Some("Stale approval"));
    assert_eq!(pull.events[6].text.as_deref(), Some("First commit"));
    assert_eq!(
        pull.events[6].actor,
        Some(Person {
            login: "Ben Git".into(),
            avatar_url: None,
            is_bot: false,
        })
    );
    assert_eq!(pull.events[7].text.as_deref(), Some("Second commit"));
    assert_eq!(pull.events[7].actor.as_ref().unwrap().login, "ada");
    assert_eq!(pull.events[12].text.as_deref(), Some("Failed checks"));
    assert_eq!(pull.events[12].at, ts("2026-05-19T09:03:00Z"));
    assert_eq!(pull.observed, Default::default());
    assert!(bodies.comments.contains_key("R_1"));
    assert!(bodies.comments.contains_key("R_2"));
    assert!(!bodies.comments.contains_key("R_3"));
}

#[tokio::test]
async fn fetch_handles_nulls_and_a_missing_node() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL_NULLS).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    let fetched = &fetched[0];
    let pull = &fetched.pull_request;
    assert_eq!(pull.id, "PR_2");
    assert_eq!(pull.number, 2);
    assert_eq!(pull.url, "");
    assert_eq!(pull.title, "");
    assert_eq!(pull.state, State::Open);
    assert_eq!(pull.author, None);
    assert!(!pull.is_draft);
    assert_eq!(pull.head_sha, "");
    assert_eq!(pull.opened_at, 0);
    assert_eq!(pull.updated_at, 0);
    assert_eq!(pull.closed_at, None);
    assert_eq!(pull.additions, 0);
    assert!(pull.labels.is_empty());
    assert!(pull.assignees.is_empty());
    assert!(!pull.viewer_can_merge);
    assert_eq!(pull.review_decision, None);
    assert_eq!(pull.mergeable, Mergeable::Unknown);
    assert_eq!(pull.merge_state, MergeState::Unknown);
    assert!(!pull.auto_merge);
    assert_eq!(pull.queue, None);
    assert_eq!(pull.stack, None);
    assert_eq!(pull.checks.state, CheckState::None);
    assert_eq!(pull.checks.total, 0);
    assert!(pull.checks.runs.is_empty());
    assert_eq!(pull.review_requests.len(), 2);
    assert_eq!(pull.review_requests[0].reviewer.kind, ReviewerKind::Hidden);
    assert_eq!(pull.review_requests[1].reviewer.kind, ReviewerKind::Hidden);
    assert!(pull.reviews.is_empty());
    assert_eq!(pull.threads.len(), 1);
    assert_eq!(pull.threads[0].id, "T_null");
    assert_eq!(pull.threads[0].line, None);
    assert_eq!(pull.threads[0].resolved_by, None);
    assert_eq!(pull.threads[0].comments[0].id, "C_null");
    assert_eq!(pull.threads[0].comments[0].excerpt, "");
    assert!(pull.comments.is_empty());
    assert_eq!(pull.description.excerpt, "");
    assert!(!pull.description.mentions_you);
    assert!(!pull.description.you_reacted);
    assert_eq!(pull.events.len(), 1);
    assert_eq!(pull.events[0].kind, EventKind::Closed);
    assert_eq!(pull.events[0].at, 0);
    assert_eq!(pull.events[0].actor, None);
    assert_eq!(pull.observed, Default::default());
    assert_eq!(fetched.bodies.description, "");
    assert_eq!(
        fetched.bodies.comments.get("C_null").map(String::as_str),
        Some("")
    );
    assert_eq!(
        fetched.bodies.hunks.get("T_null").map(String::as_str),
        Some("")
    );
}

#[tokio::test]
async fn fetch_omits_a_forbidden_pull_request() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL_FORBIDDEN).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0].pull_request.id, "PR_2");
    assert_eq!(fetched[0].pull_request.title, "Readable");
    assert!(!fetched[0].pull_request.viewer_can_merge);
}

#[tokio::test]
async fn fetch_follows_more_than_one_hundred_threads() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let threads: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "id": format!("T_{index}"),
                "isResolved": false,
                "isOutdated": false,
                "path": format!("src/{index}.rs"),
                "line": index,
                "originalLine": index,
                "subjectType": "LINE",
                "resolvedBy": null,
                "comments": {
                    "nodes": [{
                        "id": format!("C_{index}"),
                        "url": format!("https://example.test/c{index}"),
                        "state": "SUBMITTED",
                        "createdAt": "2026-05-19T10:00:00Z",
                        "bodyHTML": "<p>thread</p>",
                        "diffHunk": "@@ -1 +1 @@",
                        "isMinimized": false,
                        "author": null,
                        "reactionGroups": []
                    }]
                }
            })
        })
        .collect();
    body["data"]["nodes"][0]["reviewThreads"] = json!({
        "pageInfo": { "hasNextPage": true, "endCursor": "threads-2" },
        "nodes": threads
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Threads"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "threads-2" }
        })))
        .respond_with(json_response(THREADS_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let threads = &fetched[0].pull_request.threads;
    assert_eq!(threads.len(), 101);
    assert_eq!(threads[0].id, "T_0");
    assert_eq!(threads[100].id, "T_101");
    assert_eq!(fetched[0].bodies.hunks["T_101"], "@@ -3 +3 @@");
}

#[tokio::test]
async fn fetch_fetches_failed_checks_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    let passed: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "__typename": "CheckRun",
                "name": format!("pass-{index:03}"),
                "status": "COMPLETED",
                "conclusion": "SUCCESS",
            })
        })
        .collect();
    contexts["checkRunCountsByState"] =
        json!([{ "state": "SUCCESS", "count": 100 }, { "state": "FAILURE", "count": 1 }]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!(passed);
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "check-2" });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "check-2" }
        })))
        .respond_with(json_response(CONTEXTS_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &fetched[0].pull_request.checks;
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 101);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs.len(), 100);
    assert_eq!(checks.runs[0].name, "failure");
}

#[tokio::test]
async fn discover_stops_at_two_hundred_pull_requests_per_repository() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": null }
        })))
        .respond_with(json_response(REPOSITORIES_MORE))
        .expect(1)
        .mount(&server)
        .await;
    let page2 = json!({
        "data": {
            "repo0": {
                "pullRequests": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "repo-3" },
                    "nodes": [{
                        "__typename": "PullRequest",
                        "id": "PR_10",
                        "number": 10,
                        "updatedAt": "2026-01-10T00:00:00Z",
                        "repository": { "name": "web", "owner": { "login": "acme" } }
                    }]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": "repo-2" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(page2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    let mut found: Vec<&str> = discovery
        .pull_requests
        .iter()
        .map(|pull| pull.id.as_str())
        .collect();
    found.sort();
    assert_eq!(found, vec!["PR_1", "PR_10"]);
}

#[tokio::test]
async fn check_fetches_at_most_five_further_check_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    let passed: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "__typename": "CheckRun",
                "name": format!("pass-{index:03}"),
                "status": "COMPLETED",
                "conclusion": "SUCCESS",
            })
        })
        .collect();
    contexts["checkRunCountsByState"] =
        json!([{ "state": "SUCCESS", "count": 100 }, { "state": "FAILURE", "count": 1 }]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!(passed);
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "more" });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let next_page = json!({
        "data": {
            "node": {
                "statusCheckRollup": {
                    "contexts": {
                        "pageInfo": { "hasNextPage": true, "endCursor": "more" },
                        "nodes": [{
                            "__typename": "CheckRun",
                            "name": "still-passing",
                            "status": "COMPLETED",
                            "conclusion": "SUCCESS"
                        }]
                    }
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .respond_with(ResponseTemplate::new(200).set_body_json(next_page))
        .expect(5)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(checks[0].checks.state, CheckState::Failed);
    assert_eq!(checks[0].checks.failed, 1);
    assert_eq!(checks[0].checks.total, 101);
    assert_eq!(checks[0].checks.runs.len(), 100);
}

#[tokio::test]
async fn fetch_fetches_at_most_ten_further_thread_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    body["data"]["nodes"][0]["reviewThreads"] = json!({
        "pageInfo": { "hasNextPage": true, "endCursor": "more" },
        "nodes": [{
            "id": "T_start",
            "isResolved": false,
            "isOutdated": false,
            "path": "src/start.rs",
            "line": 1,
            "originalLine": 1,
            "subjectType": "LINE",
            "resolvedBy": null,
            "comments": {
                "nodes": [{
                    "id": "C_start",
                    "url": "https://example.test/cstart",
                    "state": "SUBMITTED",
                    "createdAt": "2026-05-19T10:00:00Z",
                    "bodyHTML": "<p>start</p>",
                    "diffHunk": "@@ -1 +1 @@",
                    "isMinimized": false,
                    "author": null,
                    "reactionGroups": []
                }]
            }
        }]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let next_page = json!({
        "data": {
            "node": {
                "reviewThreads": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "more" },
                    "nodes": [{
                        "id": "T_more",
                        "isResolved": false,
                        "isOutdated": false,
                        "path": "src/more.rs",
                        "line": 2,
                        "originalLine": 2,
                        "subjectType": "LINE",
                        "resolvedBy": null,
                        "comments": {
                            "nodes": [{
                                "id": "C_more",
                                "url": "https://example.test/cmore",
                                "state": "SUBMITTED",
                                "createdAt": "2026-05-19T10:00:00Z",
                                "bodyHTML": "<p>more</p>",
                                "diffHunk": "@@ -2 +2 @@",
                                "isMinimized": false,
                                "author": null,
                                "reactionGroups": []
                            }]
                        }
                    }]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Threads"))
        .respond_with(ResponseTemplate::new(200).set_body_json(next_page))
        .expect(10)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(fetched[0].pull_request.threads.len(), 11);
}

fn history_comment(id: &str, at: &str) -> Value {
    json!({
        "id": id,
        "url": format!("https://example.test/{id}"),
        "createdAt": at,
        "bodyHTML": format!("<p>{id}</p>"),
        "isMinimized": false,
        "author": null,
        "reactionGroups": []
    })
}

fn history_review(id: &str, at: &str) -> Value {
    json!({
        "id": id,
        "url": format!("https://example.test/{id}"),
        "state": "COMMENTED",
        "submittedAt": at,
        "createdAt": at,
        "bodyHTML": format!("<p>{id}</p>"),
        "author": null,
        "commit": { "oid": "sha-1" },
        "reactionGroups": []
    })
}

#[tokio::test]
async fn fetch_follows_earlier_comments_and_reviews_in_one_request() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-18T09:00:00Z")]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let first_page = json!({
        "data": {
            "node": {
                "comments": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_comment("C_old", "2026-05-17T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_review("R_old", "2026-05-17T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": "comments-2",
                "reviewsBefore": "reviews-2",
                "includeComments": true,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&first_page))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    let comment_ids: Vec<&str> = pull
        .comments
        .iter()
        .map(|comment| comment.id.as_str())
        .collect();
    assert_eq!(comment_ids, vec!["C_old", "C_new"]);
    let review_ids: Vec<&str> = pull
        .reviews
        .iter()
        .map(|review| review.id.as_str())
        .collect();
    assert_eq!(review_ids, vec!["R_old", "R_new"]);
}

#[tokio::test]
async fn fetch_leaves_a_complete_history_connection_out_with_include() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-19T09:00:00Z")]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let first_page = json!({
        "data": {
            "node": {
                "comments": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_comment("C_old", "2026-05-17T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-3" },
                    "nodes": [history_review("R_mid", "2026-05-18T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": "comments-2",
                "reviewsBefore": "reviews-2",
                "includeComments": true,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&first_page))
        .expect(1)
        .mount(&server)
        .await;
    let second_page = json!({
        "data": {
            "node": {
                "reviews": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_review("R_old", "2026-05-17T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": null,
                "reviewsBefore": "reviews-3",
                "includeComments": false,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&second_page))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    let review_ids: Vec<&str> = pull
        .reviews
        .iter()
        .map(|review| review.id.as_str())
        .collect();
    assert_eq!(review_ids, vec!["R_old", "R_mid", "R_new"]);
    assert_eq!(pull.comments.len(), 2);
    assert_eq!(pull.comments[0].id, "C_old");
    let requests = server.received_requests().await.unwrap();
    let history = requests
        .iter()
        .filter(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            body["query"]
                .as_str()
                .is_some_and(|query| query.contains("query DetailHistory"))
        })
        .count();
    assert_eq!(history, 2);
}

#[tokio::test]
async fn fetch_fetches_at_most_four_further_history_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-19T09:00:00Z")]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let next_page = json!({
        "data": {
            "node": {
                "comments": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "more" },
                    "nodes": [history_comment("C_more", "2026-05-16T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "more" },
                    "nodes": [history_review("R_more", "2026-05-16T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .respond_with(value_response(&next_page))
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    assert_eq!(pull.comments.len(), 5);
    assert_eq!(pull.reviews.len(), 5);
    let requests = server.received_requests().await.unwrap();
    let history = requests
        .iter()
        .filter(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            body["query"]
                .as_str()
                .is_some_and(|query| query.contains("query DetailHistory"))
        })
        .count();
    assert_eq!(history, 4);
}

#[tokio::test]
async fn discover_queries_only_the_repositories_it_tracks() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&bodies);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(move |request: &Request| {
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8(request.body.clone()).unwrap());
            json_response(REPOSITORIES)
        })
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.unreadable.is_empty());
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 1);
    let body: Value = serde_json::from_str(&bodies[0]).unwrap();
    let query = body["query"].as_str().unwrap();
    assert!(query.contains("repo0:"));
    assert!(query.contains("fragment OpenPrs on PullRequestConnection"));
    assert!(!query.contains("repo1:"));
    assert!(!query.contains("$owner1"));
    assert!(!query.contains("$name1"));
    assert!(!query.contains("$after1"));
    assert!(!query.contains("acme"));
    assert!(!query.contains("web"));
    assert_eq!(body["variables"]["owner0"], json!("acme"));
    assert_eq!(body["variables"]["name0"], json!("web"));
    assert_eq!(body["variables"]["after0"], Value::Null);
    assert!(body["variables"].get("owner1").is_none());
    assert!(body["variables"].get("name1").is_none());
    assert!(body["variables"].get("after1").is_none());
}

#[tokio::test]
async fn check_uses_the_latest_workflow_run_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "runs-2" });
    contexts["checkRunCountsByState"] = json!([
        { "state": "CANCELLED", "count": 1 },
        { "state": "SUCCESS", "count": 1 }
    ]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!([{
        "__typename": "CheckRun",
        "name": "build",
        "status": "COMPLETED",
        "conclusion": "CANCELLED",
        "checkSuite": {
            "workflowRun": {
                "runNumber": 412,
                "event": "push",
                "workflow": { "name": "CI" }
            }
        }
    }]);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let second_page = json!({
        "data": {
            "node": {
                "statusCheckRollup": {
                    "contexts": {
                        "pageInfo": { "hasNextPage": false, "endCursor": null },
                        "nodes": [{
                            "__typename": "CheckRun",
                            "name": "build",
                            "status": "COMPLETED",
                            "conclusion": "SUCCESS",
                            "checkSuite": {
                                "workflowRun": {
                                    "runNumber": 413,
                                    "event": "push",
                                    "workflow": { "name": "CI" }
                                }
                            }
                        }]
                    }
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "runs-2" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(second_page))
        .expect(1)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &checks[0].checks;
    assert_eq!(checks.state, CheckState::Passed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.passed, 1);
    assert_eq!(checks.failed, 0);
    assert_eq!(checks.runs.len(), 1);
    assert_eq!(checks.runs[0].name, "build");
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Passed);
    assert_eq!(checks.runs[0].workflow.as_deref(), Some("CI"));
}
