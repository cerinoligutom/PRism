//! Turning GitHub's failures into what the sync status and plans use.

use std::time::Duration;

use crate::github::{AuthError, GitHubError};
use crate::model::SyncProblem;

fn network_problem(error: &reqwest::Error) -> SyncProblem {
    if error.is_timeout() && !error.is_connect() {
        SyncProblem::Outage
    } else {
        SyncProblem::Offline
    }
}

pub(crate) fn problem(error: &GitHubError) -> SyncProblem {
    match error {
        GitHubError::Unauthorized => SyncProblem::SignedOut,
        GitHubError::Auth(err) => match err {
            AuthError::Missing(_) | AuthError::Empty(_) => SyncProblem::SignedOut,
            AuthError::Keychain(_) => SyncProblem::Keychain,
            AuthError::RenewalFailed(_) => SyncProblem::Offline,
        },
        GitHubError::RateLimited { .. } => SyncProblem::RateLimited,
        GitHubError::Network(err) => network_problem(err),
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
    match error {
        GitHubError::Unauthorized | GitHubError::Auth(_) | GitHubError::RateLimited { .. } => true,
        GitHubError::Network(err) => network_problem(err) == SyncProblem::Offline,
        _ => false,
    }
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::net::TcpListener;

    use super::*;

    fn client() -> reqwest::ClientBuilder {
        reqwest::Client::builder().no_proxy()
    }

    async fn silent_server() -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _listener = listener;
            std::future::pending::<()>().await;
        });
        address
    }

    /// Windows takes about two seconds to refuse a closed local port.
    async fn refused() -> reqwest::Error {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        client()
            .connect_timeout(Duration::from_secs(10))
            .build()
            .unwrap()
            .get(format!("http://{address}/"))
            .send()
            .await
            .unwrap_err()
    }

    async fn connect_timeout() -> reqwest::Error {
        let address = silent_server().await;
        client()
            .connect_timeout(Duration::from_millis(100))
            .timeout(Duration::from_secs(1))
            .build()
            .unwrap()
            .get(format!("https://{address}/"))
            .send()
            .await
            .unwrap_err()
    }

    async fn response_timeout() -> reqwest::Error {
        let address = silent_server().await;
        client()
            .connect_timeout(Duration::from_millis(500))
            .timeout(Duration::from_millis(100))
            .build()
            .unwrap()
            .get(format!("http://{address}/"))
            .send()
            .await
            .unwrap_err()
    }

    #[tokio::test]
    async fn network_errors_map_by_where_the_connection_failed() {
        let cases = [
            (
                "refused port",
                refused().await,
                true,
                false,
                SyncProblem::Offline,
            ),
            (
                "connect timeout",
                connect_timeout().await,
                true,
                true,
                SyncProblem::Offline,
            ),
            (
                "response timeout",
                response_timeout().await,
                false,
                true,
                SyncProblem::Outage,
            ),
        ];
        for (name, error, is_connect, is_timeout, expected) in cases {
            assert_eq!(error.is_connect(), is_connect, "{name}: is_connect");
            assert_eq!(error.is_timeout(), is_timeout, "{name}: is_timeout");
            let error = GitHubError::Network(error);
            assert_eq!(problem(&error), expected, "{name}");
            assert_eq!(
                ends_round(&error),
                expected == SyncProblem::Offline,
                "{name}"
            );
        }
    }
}
