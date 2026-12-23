//! Integration tests for the shared GitHub client.
//!
//! The wiremock server stands in for `api.github.com`. We point the client at
//! `mock.uri()` via the builder's URL overrides; nothing in production code
//! hardcodes the host.

use std::sync::Arc;

use prism_lib::github::graphql::PrCoord;
use prism_lib::github::{
    list_pr_timeline, AccountHandle, AuthError, Conditional, EtagStore, GitHubClient, GitHubError,
    InMemoryEtagStore, Renewal, RepoCoord, StaticTokenSource, TokenSource,
};
use prism_lib::sync::{latest_status_change, QualifyingEvent};
use secrecy::{ExposeSecret, SecretString};
use serde_json::json;
use time::macros::datetime;
use time::OffsetDateTime;
use url::Url;
use wiremock::matchers::{header, header_exists, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const PR_DETAIL_FIXTURE: &str = include_str!("fixtures/pr_detail.json");
const PR_TIMELINE_PAGE_1: &str = include_str!("fixtures/pr_timeline_page1.json");
const PR_TIMELINE_PAGE_2: &str = include_str!("fixtures/pr_timeline_page2.json");
const GRAPHQL_ERRORS: &str = include_str!("fixtures/graphql_errors.json");
const REST_TIMELINE_FIXTURE: &str = include_str!("fixtures/timeline_full_lifecycle.json");

async fn client_against(server: &MockServer) -> GitHubClient {
    client_with(server, Arc::new(StaticTokenSource::new("ghp_test_pat")))
}

fn client_with(server: &MockServer, token_source: Arc<dyn TokenSource>) -> GitHubClient {
    let base = Url::parse(&server.uri()).unwrap();
    let rest = base.join("/").unwrap();
    let graphql = base.join("/graphql").unwrap();
    GitHubClient::builder()
        .account(AccountHandle::new(1, "github.com", "tester"))
        .token_source(token_source)
        .etag_store(Arc::new(InMemoryEtagStore::new()))
        .base_rest_url(rest)
        .base_graphql_url(graphql)
        .build()
        .unwrap()
}

#[tokio::test]
async fn graphql_pr_detail_returns_resolved_threads() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header("authorization", "Bearer ghp_test_pat"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-ratelimit-limit", "5000")
                .insert_header("x-ratelimit-remaining", "4999")
                .insert_header("x-ratelimit-used", "1")
                .insert_header("x-ratelimit-reset", "9999999999")
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let pr = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 42,
        })
        .await
        .unwrap()
        .expect("pull request");

    assert_eq!(pr.number, 42);
    assert_eq!(pr.review_threads.nodes.len(), 2);
    assert!(pr.review_threads.nodes[0].is_resolved);
    assert!(!pr.review_threads.nodes[1].is_resolved);

    let snapshot = client.rate().snapshot();
    assert_eq!(snapshot.remaining, 4999);
    assert_eq!(snapshot.limit, 5000);
}

#[tokio::test]
async fn graphql_response_with_errors_surfaces_as_graphql_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(GRAPHQL_ERRORS.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let err = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        })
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
async fn timeline_pagination_walks_until_no_next_page() {
    let server = MockServer::start().await;
    // First call: returns hasNextPage = true and a cursor.
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(wiremock::matchers::body_partial_json(json!({
            "variables": { "after": null }
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(PR_TIMELINE_PAGE_1.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    // Second call: cursor present, returns hasNextPage = false.
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(wiremock::matchers::body_partial_json(json!({
            "variables": { "after": "Y2lyY2xlMQ==" }
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(PR_TIMELINE_PAGE_2.as_bytes().to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let events = client
        .pr_timeline_all(
            PrCoord {
                owner: "owner",
                name: "repo",
                number: 42,
            },
            10,
        )
        .await
        .unwrap();

    assert_eq!(events.len(), 4);
}

#[tokio::test]
async fn unauthorized_response_maps_to_unauthorized() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let err = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        })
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

    let client = client_against(&server).await;
    let err = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        })
        .await
        .unwrap_err();

    match err {
        GitHubError::RateLimited { retry_after } => {
            assert_eq!(retry_after, Some(std::time::Duration::from_secs(120)));
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    assert_eq!(client.rate().snapshot().remaining, 0);
}

#[tokio::test]
async fn get_conditional_returns_not_modified_on_304() {
    let server = MockServer::start().await;
    let etags = Arc::new(InMemoryEtagStore::new());
    let base = Url::parse(&server.uri()).unwrap();

    // Pre-seed the ETag store so the request sends If-None-Match.
    etags.put(
        "1:GET:/repos/owner/repo/pulls/42",
        prism_lib::github::EtagEntry::new("W/\"deadbeef\""),
    );

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/pulls/42"))
        .and(header("if-none-match", "W/\"deadbeef\""))
        .respond_with(ResponseTemplate::new(304))
        .mount(&server)
        .await;

    let client = GitHubClient::builder()
        .account(AccountHandle::new(1, "github.com", "tester"))
        .token_source(Arc::new(StaticTokenSource::new("ghp_test_pat")))
        .etag_store(etags.clone() as Arc<dyn prism_lib::github::EtagStore>)
        .base_rest_url(base.join("/").unwrap())
        .base_graphql_url(base.join("/graphql").unwrap())
        .build()
        .unwrap();

    let result = client
        .get_conditional("/repos/owner/repo/pulls/42")
        .await
        .unwrap();
    assert!(matches!(result, Conditional::NotModified));
}

#[tokio::test]
async fn get_conditional_stores_new_etag_on_200() {
    let server = MockServer::start().await;
    let etags = Arc::new(InMemoryEtagStore::new());
    let base = Url::parse(&server.uri()).unwrap();

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/pulls/42"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "W/\"freshfresh\"")
                .set_body_raw(b"{\"number\":42}".to_vec(), "application/json"),
        )
        .mount(&server)
        .await;

    let client = GitHubClient::builder()
        .account(AccountHandle::new(1, "github.com", "tester"))
        .token_source(Arc::new(StaticTokenSource::new("ghp_test_pat")))
        .etag_store(etags.clone() as Arc<dyn prism_lib::github::EtagStore>)
        .base_rest_url(base.join("/").unwrap())
        .base_graphql_url(base.join("/graphql").unwrap())
        .build()
        .unwrap();

    let result = client
        .get_conditional("/repos/owner/repo/pulls/42")
        .await
        .unwrap();
    match result {
        Conditional::Modified { etag, body, .. } => {
            assert_eq!(etag.as_deref(), Some("W/\"freshfresh\""));
            assert_eq!(&body[..], b"{\"number\":42}");
        }
        other => panic!("expected Modified, got {other:?}"),
    }

    let stored = etags.get("1:GET:/repos/owner/repo/pulls/42").unwrap();
    assert_eq!(stored.etag, "W/\"freshfresh\"");
    assert!(stored.body_sha256.is_some());
}

#[tokio::test]
async fn server_error_status_maps_to_server_variant() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let err = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        })
        .await
        .unwrap_err();
    assert!(matches!(err, GitHubError::Server { status: 503 }));
}

#[tokio::test]
async fn authorization_header_is_sent_per_request() {
    // Sanity check that the auth header is being attached on every call.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header_exists("authorization"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PR_DETAIL_FIXTURE))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let _ = client
        .pr_detail(PrCoord {
            owner: "owner",
            name: "repo",
            number: 42,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn rest_timeline_deserialises_full_lifecycle() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .and(query_param("per_page", "100"))
        .and(header("authorization", "Bearer ghp_test_pat"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("etag", "W/\"timeline-v1\"")
                .insert_header("x-ratelimit-limit", "5000")
                .insert_header("x-ratelimit-remaining", "4998")
                .set_body_raw(
                    REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
                    "application/json",
                ),
        )
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let events = list_pr_timeline(
        &client,
        RepoCoord {
            owner: "owner",
            repo: "repo",
        },
        42,
        1,
    )
    .await
    .unwrap();

    // 11 input events; `committed` is dropped as non-status noise. ADR-0027
    // adds `labeled` and `assigned` to the renderable set, so 10 survive.
    let event_names: Vec<&str> = events.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(
        event_names,
        vec![
            "labeled",
            "ready_for_review",
            "review_requested",
            "assigned",
            "reviewed",
            "convert_to_draft",
            "ready_for_review",
            "merged",
            "closed",
            "reopened",
        ],
    );

    // The `reviewed` event must carry submitted_at, not a missing timestamp.
    let reviewed = events.iter().find(|e| e.event == "reviewed").unwrap();
    assert_eq!(reviewed.created_at, datetime!(2026-05-03 10:00:00 UTC));
}

#[tokio::test]
async fn rest_timeline_drives_latest_status_change_to_reopened() {
    // End-to-end: REST -> sync derivation. The fixture's last qualifying
    // event is `reopened` at 2026-05-07T08:30Z, so that must win.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            REST_TIMELINE_FIXTURE.as_bytes().to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let events = list_pr_timeline(
        &client,
        RepoCoord {
            owner: "owner",
            repo: "repo",
        },
        42,
        1,
    )
    .await
    .unwrap();

    let derived = latest_status_change(&events).expect("derived");
    assert_eq!(derived.event_type, QualifyingEvent::Reopened);
    assert_eq!(derived.at, datetime!(2026-05-07 08:30:00 UTC));
}

#[tokio::test]
async fn rest_timeline_404_maps_to_not_found() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/missing/issues/42/timeline"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let err = list_pr_timeline(
        &client,
        RepoCoord {
            owner: "owner",
            repo: "missing",
        },
        42,
        1,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, GitHubError::NotFound));
}

#[tokio::test]
async fn rest_timeline_walks_link_header_to_next_page() {
    // Page 1 advertises a `next` link pointing at page 2; page 2 has none.
    // We should see events from both pages, in order.
    let server = MockServer::start().await;
    let next_link = format!(
        "<{}/repos/owner/repo/issues/42/timeline?per_page=100&page=2>; rel=\"next\", \
         <{}/repos/owner/repo/issues/42/timeline?per_page=100&page=2>; rel=\"last\"",
        server.uri(),
        server.uri(),
    );

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .and(query_param("per_page", "100"))
        .and(wiremock::matchers::query_param_is_missing("page"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("link", next_link.as_str())
                .set_body_raw(
                    br#"[{"event":"ready_for_review","created_at":"2026-05-01T01:00:00Z"}]"#
                        .to_vec(),
                    "application/json",
                ),
        )
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            br#"[{"event":"merged","created_at":"2026-05-02T01:00:00Z"}]"#.to_vec(),
            "application/json",
        ))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let events = list_pr_timeline(
        &client,
        RepoCoord {
            owner: "owner",
            repo: "repo",
        },
        42,
        5,
    )
    .await
    .unwrap();
    let names: Vec<&str> = events.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(names, vec!["ready_for_review", "merged"]);
}

#[tokio::test]
async fn rest_timeline_pagination_respects_max_pages_cap() {
    // Page 1 → page 2 → page 3 (infinite cycle if max_pages were unbounded).
    // With max_pages = 2, we must stop after page 2 and not request page 3.
    let server = MockServer::start().await;
    let link_to_2 = format!(
        "<{}/repos/owner/repo/issues/42/timeline?per_page=100&page=2>; rel=\"next\"",
        server.uri(),
    );
    let link_to_3 = format!(
        "<{}/repos/owner/repo/issues/42/timeline?per_page=100&page=3>; rel=\"next\"",
        server.uri(),
    );

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .and(wiremock::matchers::query_param_is_missing("page"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("link", link_to_2.as_str())
                .set_body_raw(b"[]".to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .and(query_param("page", "2"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("link", link_to_3.as_str())
                .set_body_raw(b"[]".to_vec(), "application/json"),
        )
        .mount(&server)
        .await;
    // No mock for page=3: if the loop walks past the cap, the request 404s
    // (no matching mock) and the test would surface that as a failure.

    let client = client_against(&server).await;
    let events = list_pr_timeline(
        &client,
        RepoCoord {
            owner: "owner",
            repo: "repo",
        },
        42,
        2,
    )
    .await
    .unwrap();
    assert!(events.is_empty());
}

/// Serve a timeline of `pages` pages, whose events are labelled with the number
/// of their page. Like GitHub, link to the next page and to the last one.
async fn serve_timeline(server: &MockServer, pages: usize) {
    let timeline = format!("{}/repos/owner/repo/issues/42/timeline", server.uri());
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/issues/42/timeline"))
        .respond_with(move |request: &Request| {
            let page = request.url.query_pairs().find(|(name, _)| name == "page");
            let page: usize = page.map_or(1, |(_, number)| number.parse().unwrap());
            assert!(page <= pages, "there's no page {page}");
            let answer = ResponseTemplate::new(200).set_body_json(json!([{
                "event": "labeled",
                "created_at": "2026-05-01T01:00:00Z",
                "label": { "name": page.to_string() },
            }]));
            if page == pages {
                return answer;
            }
            let link = |page, rel| format!("<{timeline}?per_page=100&page={page}>; rel=\"{rel}\"");
            answer.insert_header(
                "link",
                [link(page + 1, "next"), link(pages, "last")].join(", "),
            )
        })
        .mount(server)
        .await;
}

#[tokio::test]
async fn rest_timeline_reads_the_newest_pages_of_a_long_one() {
    for (pages, expected) in [
        (1, &["1"][..]),
        (5, &["1", "2", "3", "4", "5"]),
        (6, &["1", "3", "4", "5", "6"]),
        (17, &["1", "14", "15", "16", "17"]),
    ] {
        let server = MockServer::start().await;
        serve_timeline(&server, pages).await;
        let repo = RepoCoord {
            owner: "owner",
            repo: "repo",
        };

        let client = client_against(&server).await;
        let events = list_pr_timeline(&client, repo, 42, 5).await.unwrap();

        let read: Vec<&str> = events
            .iter()
            .filter_map(|event| event.subject.as_deref())
            .collect();
        assert_eq!(read, expected, "{pages} pages");
    }
}

/// Hands out `gho_expired`, then whatever `renewal` says once it's rejected.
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

#[tokio::test]
async fn an_expired_token_is_renewed_and_the_request_sent_again() {
    let renewing = || {
        Arc::new(ExpiredTokenSource {
            renewal: || Ok(Some(SecretString::from("gho_renewed"))),
        })
    };

    let rest = MockServer::start().await;
    mount_rejection_of_expired_token(&rest).await;
    Mock::given(method("GET"))
        .and(header("authorization", "Bearer gho_renewed"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&rest)
        .await;
    let response = client_with(&rest, renewing())
        .get_conditional("/repos/owner/repo/pulls/42")
        .await;
    assert!(response.unwrap().is_modified());

    let graphql = MockServer::start().await;
    mount_rejection_of_expired_token(&graphql).await;
    Mock::given(method("POST"))
        .and(header("authorization", "Bearer gho_renewed"))
        .and(wiremock::matchers::body_partial_json(json!({
            "variables": { "number": 42 }
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(PR_DETAIL_FIXTURE.as_bytes().to_vec(), "application/json"),
        )
        .expect(1)
        .mount(&graphql)
        .await;
    let coord = PrCoord {
        owner: "owner",
        name: "repo",
        number: 42,
    };
    let detail = client_with(&graphql, renewing()).pr_detail(coord).await;
    assert_eq!(detail.unwrap().expect("pull request").number, 42);
}

#[tokio::test]
async fn a_token_that_cannot_be_renewed_is_unauthorized() {
    let server = MockServer::start().await;
    mount_rejection_of_expired_token(&server).await;
    let source = ExpiredTokenSource {
        renewal: || Ok(None),
    };

    let err = client_with(&server, Arc::new(source))
        .get_conditional("/user/repos")
        .await
        .unwrap_err();

    assert!(matches!(err, GitHubError::Unauthorized), "got {err:?}");
}

#[tokio::test]
async fn a_renewal_that_fails_is_not_reported_as_unauthorized() {
    let server = MockServer::start().await;
    mount_rejection_of_expired_token(&server).await;
    let source = ExpiredTokenSource {
        renewal: || Err(AuthError::RenewalFailed("offline".into())),
    };

    let err = client_with(&server, Arc::new(source))
        .get_conditional("/user/repos")
        .await
        .unwrap_err();

    assert!(
        matches!(err, GitHubError::Auth(AuthError::RenewalFailed(_))),
        "got {err:?}"
    );
}

#[tokio::test]
async fn a_403_is_only_a_rate_limit_when_github_says_so() {
    let (limited, refused) = (true, false);
    let cases = [
        (
            "retry-after header",
            ResponseTemplate::new(403).insert_header("retry-after", "60"),
            limited,
        ),
        (
            "budget spent",
            ResponseTemplate::new(403).insert_header("x-ratelimit-remaining", "0"),
            limited,
        ),
        (
            "secondary limit named only in the message",
            ResponseTemplate::new(403).set_body_json(json!({
                "message": "You have exceeded a secondary rate limit. Please wait a few minutes before you try again.",
            })),
            limited,
        ),
        (
            "organisation blocks the app",
            ResponseTemplate::new(403)
                .insert_header("x-ratelimit-remaining", "4998")
                .set_body_json(json!({
                    "message": "Although you appear to have the correct authorization credentials, the `acme` organization has enabled OAuth App access restrictions",
                })),
            refused,
        ),
        (
            "organisation needs single sign-on",
            ResponseTemplate::new(403).set_body_json(json!({
                "message": "Resource protected by organization SAML enforcement. You must grant your OAuth token access to this organization.",
            })),
            refused,
        ),
    ];

    for (name, reply, is_limited) in cases {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(reply)
            .mount(&server)
            .await;

        let err = client_against(&server)
            .await
            .get_conditional("/user/repos")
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
    let in_two_minutes = OffsetDateTime::now_utc().unix_timestamp() + 120;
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
            .respond_with(reply)
            .mount(&server)
            .await;

        let coord = PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        };
        let result = client_against(&server).await.pr_detail(coord).await;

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
    let error =
        |kind: &str, path: serde_json::Value| json!({ "type": kind, "path": path, "message": "x" });
    let nested = json!(["repository", "pullRequest"]);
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
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "repository": null },
                "errors": errors,
            })))
            .mount(&server)
            .await;

        let coord = PrCoord {
            owner: "owner",
            name: "repo",
            number: 1,
        };
        let result = client_against(&server).await.pr_detail(coord).await;

        match result {
            Ok(None) => assert!(usable, "{name} should have failed the request"),
            Err(GitHubError::Graphql(_)) => assert!(!usable, "{name} should be tolerated"),
            other => panic!("{name} gave {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_refresh_leaves_out_only_the_pull_request_the_account_cannot_read() {
    let readable = json!({
        "mergeable": "CONFLICTING",
        "commits": { "nodes": [{ "commit": { "statusCheckRollup": null } }] },
        "reviewThreads": { "nodes": [{ "id": "PRRT_1", "isResolved": true }] },
    });
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "nodes": [null, readable] },
            "errors": [{ "type": "NOT_FOUND", "path": ["nodes", 0], "message": "Not Found" }],
        })))
        .mount(&server)
        .await;

    let client = client_against(&server).await;
    let answers = client.pr_refresh(&["PR_1", "PR_2"]).await.unwrap();

    assert_eq!(answers.len(), 2);
    assert!(answers[0].is_none());
    let second = answers[1].as_ref().unwrap();
    assert_eq!(second.mergeable, "CONFLICTING");
    assert!(second.review_threads.nodes[0].is_resolved);
}
