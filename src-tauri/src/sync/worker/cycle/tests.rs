//! `CycleError` auth routing (issue #236).
//!
//! A missing or empty keychain entry surfaces as `GitHubError::Auth(...)`
//! from `GitHubClient::send`, which the worker must route through the same
//! `Unauthorized` path as a 401 so the reauth dialog opens. An OS-level
//! keychain failure (`AuthError::Keychain`) stays on the generic-failure
//! path so a transient libsecret blip doesn't trigger reauth.
//!
//! Auth routing is independent of the resource bucket, so the tests pass an
//! arbitrary one.

use super::*;
use crate::auth::keychain::MockKeychain;
use crate::auth::oauth::OAuthClient;
use crate::auth::token_source::KeychainTokenSource;
use crate::github::auth::{AccountHandle, AuthError, TokenSource};

#[test]
fn cycle_error_routes_auth_missing_to_unauthorized() {
    let err = GitHubError::Auth(AuthError::Missing(1));
    let mapped = CycleError::from_github(err, RateResource::Core);
    assert!(matches!(mapped, CycleError::Unauthorized));
}

#[test]
fn cycle_error_routes_auth_empty_to_unauthorized() {
    let err = GitHubError::Auth(AuthError::Empty(1));
    let mapped = CycleError::from_github(err, RateResource::Core);
    assert!(matches!(mapped, CycleError::Unauthorized));
}

#[test]
fn cycle_error_keeps_auth_keychain_on_generic_failure_path() {
    let err = GitHubError::Auth(AuthError::Keychain(
        crate::auth::keychain::KeychainError::BackendUnavailable {
            hint: "libsecret unavailable".into(),
        },
    ));
    let mapped = CycleError::from_github(err, RateResource::Core);
    assert!(matches!(mapped, CycleError::Other(_)));
}

#[test]
fn mock_keychain_none_chains_to_unauthorized() {
    // Reproduces the worker-level discovery flow: `KeychainTokenSource`
    // wrapping a `MockKeychain` that returns `Ok(None)` produces
    // `AuthError::Missing`, which `GitHubClient::send` wraps in
    // `GitHubError::Auth(...)`. The `CycleError` conversion must
    // funnel that into the `Unauthorized` arm.
    let oauth = OAuthClient::github().unwrap();
    let src = KeychainTokenSource::new(std::sync::Arc::new(MockKeychain::new()), oauth);
    let handle = AccountHandle::new(1, "github.com", "me");

    let auth_err = src.token(&handle).expect_err("missing keychain entry");
    assert!(matches!(auth_err, AuthError::Missing(1)));

    let github_err = GitHubError::Auth(auth_err);
    let mapped = CycleError::from_github(github_err, RateResource::Core);
    assert!(matches!(mapped, CycleError::Unauthorized));
}
