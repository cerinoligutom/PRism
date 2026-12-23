//! Authentication: signing in with GitHub, OS keychain storage, and account
//! lifecycle.
//!
//! See ADR-0034 (OAuth device flow) and the GitHub-client contract
//! (`docs/contracts/github-client.md`). The token is never copied into any
//! long-lived struct; it is fetched fresh from the keychain on every request
//! via the `TokenSource` trait.

pub mod commands;
pub mod keychain;
pub mod oauth;
pub mod sign_in;
pub mod store;
pub mod token_source;
pub mod tokens;

pub use commands::AuthCommandError;
pub use store::{Account, AccountId, AccountStore};
pub use token_source::{AuthError, KeychainTokenSource, TokenSource};
