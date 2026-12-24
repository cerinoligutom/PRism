//! GitHub authentication abstractions.
//!
//! The [`TokenSource`] trait decouples the HTTP client from where tokens are
//! stored. Production uses `KeychainTokenSource`; tests use
//! [`StaticTokenSource`].

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use secrecy::SecretString;
use thiserror::Error;

use crate::model::AccountId;

/// Per-account context passed to a [`TokenSource`].
///
/// Cloneable so it can be carried alongside the client; contains no secret
/// material (the token is fetched on demand from the source).
#[derive(Clone, Debug)]
pub struct AccountHandle {
    pub id: AccountId,
    pub login: String,
}

impl AccountHandle {
    pub fn new(id: AccountId, login: impl Into<String>) -> Self {
        Self {
            id,
            login: login.into(),
        }
    }
}

/// Resolves to a token to retry with, or `None` when the person has to sign
/// in again.
pub type Renewal =
    Pin<Box<dyn Future<Output = Result<Option<SecretString>, AuthError>> + Send + 'static>>;

/// Returns the access token for the given account.
///
/// Implementations should fetch fresh on every call. The token must never be
/// cached on the client struct, written to logs, or surfaced in error messages.
pub trait TokenSource: Send + Sync {
    fn token(&self, account: &AccountHandle) -> Result<SecretString, AuthError>;

    /// Replace a token GitHub has just rejected.
    ///
    /// Taking `rejected` lets an implementation notice that another request
    /// already did the work. The default suits tokens that can't be renewed.
    fn renew(self: Arc<Self>, _account: &AccountHandle, _rejected: SecretString) -> Renewal {
        Box::pin(std::future::ready(Ok(None)))
    }
}

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("no token configured for account {0}")]
    Missing(AccountId),
    /// OS keychain failure. Carries the typed `KeychainError` so the renderer
    /// can route `BackendUnavailable` to a platform-specific install hint and
    /// `AccessDenied` to a permission-denied message. Use `Display` (or the
    /// inner variant directly) for user-facing copy; do not `to_string` the
    /// outer `AuthError` if you care about the specific arm.
    #[error("keychain access failed: {0}")]
    Keychain(#[from] crate::auth::keychain::KeychainError),
    #[error("token is empty for account {0}")]
    Empty(AccountId),
    /// The token expired and GitHub couldn't be asked for a new one. Trying
    /// again later may work, so this must not send the person to sign in.
    #[error("couldn't renew the GitHub sign-in: {0}")]
    RenewalFailed(String),
}

/// The same token for every account. For tests, and for a sync that is run by
/// hand.
pub struct StaticTokenSource {
    token: SecretString,
}

impl StaticTokenSource {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: SecretString::from(token.into()),
        }
    }
}

impl fmt::Debug for StaticTokenSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StaticTokenSource").finish_non_exhaustive()
    }
}

impl TokenSource for StaticTokenSource {
    fn token(&self, _account: &AccountHandle) -> Result<SecretString, AuthError> {
        Ok(self.token.clone())
    }
}
