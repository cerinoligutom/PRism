//! Talks to GitHub. Read-only: PRism never changes anything there.

pub mod auth;
pub mod check;
pub mod client;
pub(crate) mod connection;
pub mod discover;
pub mod error;
pub mod fetch;
pub mod past;
pub mod rate_limit;
pub mod repositories;

mod checks;
mod fields;
mod people;
mod queries;
mod text;
mod timestamps;
mod wire;

pub use auth::{AccountHandle, AuthError, Renewal, StaticTokenSource, TokenSource};
pub use check::{Check, ThreadCheck};
pub use client::{GitHubClient, GitHubClientBuilder};
pub use discover::{Discovered, Discovery};
pub use error::{GitHubError, GraphqlError};
pub use past::{Listed, Whose};
pub use rate_limit::RateBudget;
