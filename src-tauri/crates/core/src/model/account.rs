//! Who is signed in, and which repositories they track.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Names an account in the database and in the keychain, so it never changes.
pub type AccountId = i64;

/// A connected GitHub account. Its tokens are in the keychain and never here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Account {
    pub id: AccountId,
    pub login: String,
    /// What the person calls it, such as "Work". The login if they didn't say.
    pub label: String,
    pub avatar_url: Option<String>,
    pub scopes: Vec<String>,
}

/// The account from the point of view of the rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Viewer {
    pub login: String,
    /// Such as `acme/platform`. Empty when GitHub won't say.
    pub teams: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Repository {
    pub owner: String,
    pub name: String,
    pub is_private: bool,
    /// Every open pull request in it is shown, not only yours.
    pub is_tracked: bool,
}

/// What a sign-in is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SignInTarget {
    /// Connect an account. An empty label becomes the login.
    New { label: String },
    /// Sign in again to an account that's already connected.
    Existing { account_id: AccountId },
}

/// What the person needs to approve the sign-in on GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SignInPrompt {
    pub user_code: String,
    pub verification_uri: String,
}

/// Why signing in or removing an account didn't work.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AccountError {
    #[error("couldn't reach GitHub")]
    Network,
    /// The person, or a newer sign-in, stopped this one.
    #[error("the sign-in was cancelled")]
    Cancelled,
    #[error("the request was declined on GitHub")]
    Declined,
    #[error("the code expired before it was approved")]
    CodeExpired,
    /// The client ID in this build is missing or wrong, so only a new build
    /// helps. Also when the device flow is off for the OAuth app.
    #[error("GitHub doesn't accept this build of PRism")]
    BuildNotAccepted,
    /// Any other refusal. `code` is GitHub's own.
    #[error("GitHub refused the sign-in ({code})")]
    Refused { code: String },
    #[error("GitHub didn't grant {}", missing.join(", "))]
    MissingScopes { missing: Vec<String> },
    /// Someone signed in again, but as a different person.
    #[error("signed in as {actual}, but this account is {expected}")]
    DifferentLogin { expected: String, actual: String },
    #[error("{login} is already connected")]
    AlreadyConnected { login: String, label: String },
    #[error("no such account")]
    NotFound,
    /// `hint` says what to do about it on this system.
    #[error("the keychain isn't available: {hint}")]
    KeychainUnavailable { hint: String },
    #[error("the keychain refused access")]
    KeychainDenied,
    #[error("something went wrong")]
    Internal,
}
