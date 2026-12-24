//! What the client makes of refusals, rate limits and answers with errors.

use super::*;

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
