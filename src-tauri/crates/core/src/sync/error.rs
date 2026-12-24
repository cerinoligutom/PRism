//! Turning GitHub's failures into what the sync status and plans use.

use std::time::Duration;

use crate::github::{AuthError, GitHubError};
use crate::model::SyncProblem;

pub(crate) fn problem(error: &GitHubError) -> SyncProblem {
    match error {
        GitHubError::Unauthorized => SyncProblem::SignedOut,
        GitHubError::Auth(err) => match err {
            AuthError::Missing(_) | AuthError::Empty(_) => SyncProblem::SignedOut,
            AuthError::Keychain(_) => SyncProblem::Keychain,
            AuthError::RenewalFailed(_) => SyncProblem::Offline,
        },
        GitHubError::RateLimited { .. } => SyncProblem::RateLimited,
        GitHubError::Network(err) if err.is_timeout() => SyncProblem::Outage,
        GitHubError::Network(_) => SyncProblem::Offline,
        GitHubError::Server { .. } => SyncProblem::Outage,
        GitHubError::Forbidden
        | GitHubError::NotFound
        | GitHubError::Graphql(_)
        | GitHubError::Deserialize(_)
        | GitHubError::InvalidHeader(_)
        | GitHubError::InvalidUrl(_) => SyncProblem::Unexpected,
    }
}

/// The failures that end a round immediately, even in a batch step.
pub(crate) fn ends_round(error: &GitHubError) -> bool {
    matches!(
        error,
        GitHubError::Unauthorized | GitHubError::Auth(_) | GitHubError::RateLimited { .. }
    ) || matches!(error, GitHubError::Network(err) if !err.is_timeout())
}

pub(crate) fn retry_after(error: &GitHubError) -> Option<Duration> {
    match error {
        GitHubError::RateLimited { retry_after } => *retry_after,
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Failure {
    pub problem: SyncProblem,
    pub retry_after: Option<Duration>,
}

impl Failure {
    pub(crate) fn github(error: &GitHubError) -> Self {
        Self {
            problem: problem(error),
            retry_after: retry_after(error),
        }
    }

    pub(crate) fn outage() -> Self {
        Self {
            problem: SyncProblem::Outage,
            retry_after: None,
        }
    }

    pub(crate) fn unexpected() -> Self {
        Self {
            problem: SyncProblem::Unexpected,
            retry_after: None,
        }
    }
}
