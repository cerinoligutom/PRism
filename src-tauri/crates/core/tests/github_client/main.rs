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

mod check;
mod discover;
mod failures;
mod fetch;
mod history;
mod past;
mod requests;

const DETAIL: &str = include_str!("../fixtures/detail.json");
const DETAIL_FORBIDDEN: &str = include_str!("../fixtures/detail_forbidden.json");
const DETAIL_NULLS: &str = include_str!("../fixtures/detail_nulls.json");
const DISCOVER: &str = include_str!("../fixtures/discover.json");
const DISCOVER_EMPTY: &str = include_str!("../fixtures/discover_empty.json");
const DISCOVER_MORE: &str = include_str!("../fixtures/discover_more.json");
const DISCOVER_PAGE2: &str = include_str!("../fixtures/discover_page2.json");
const GRAPHQL_ERRORS: &str = include_str!("../fixtures/graphql_errors.json");
const PULSE: &str = include_str!("../fixtures/pulse.json");
const PAST_REVIEWED: &str = include_str!("../fixtures/past_reviewed.json");
const PAST_YOURS: &str = include_str!("../fixtures/past_yours.json");
const PULSE_FORBIDDEN: &str = include_str!("../fixtures/pulse_forbidden.json");
const PULSE_NULLS: &str = include_str!("../fixtures/pulse_nulls.json");
const REPOSITORIES: &str = include_str!("../fixtures/repositories.json");
const REPOSITORIES_FORBIDDEN: &str = include_str!("../fixtures/repositories_forbidden.json");
const REPOSITORIES_MORE: &str = include_str!("../fixtures/repositories_more.json");
const REPOSITORIES_PAGE2: &str = include_str!("../fixtures/repositories_page2.json");
const REPOSITORIES_TEN: &str = include_str!("../fixtures/repositories_ten.json");
const CONTEXTS_PAGE2: &str = include_str!("../fixtures/contexts_page2.json");
const THREADS_PAGE2: &str = include_str!("../fixtures/threads_page2.json");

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
