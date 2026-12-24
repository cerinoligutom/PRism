//! Talks to GitHub. Read-only: PRism never changes anything there.

pub mod auth;
pub mod client;
pub mod error;
pub mod rate_limit;
pub mod repositories;

pub use auth::{AccountHandle, AuthError, Renewal, StaticTokenSource, TokenSource};
pub use client::{GitHubClient, GitHubClientBuilder};
pub use error::{GitHubError, GraphqlError};
pub use rate_limit::{RateBudget, RateResource, RateSnapshot, ResourceSnapshot};
