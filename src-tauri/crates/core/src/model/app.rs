//! What the window needs to know about the app itself.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::PullRequestKey;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct AppInfo {
    pub version: String,
    /// The first characters of the commit it was built from, or `unknown`.
    pub commit: String,
    /// RFC 3339, or `unknown`.
    pub built_at: String,
    /// `macos`, `windows` or `linux`.
    pub os: String,
    pub arch: String,
}

/// A newer version that can be installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Update {
    pub version: String,
    /// Markdown.
    pub notes: Option<String>,
}

/// Whether the system opens PRism when the person logs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AtLogin {
    Off,
    On,
    /// Turned on in PRism, but macOS doesn't allow it until the person does so in
    /// the system's settings.
    Blocked,
}

/// Sent to the window when someone clicks a notification, picks a pull request
/// from the icon in the menu bar, or follows a `prism://` link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct OpenPullRequest {
    pub pull_request: PullRequestKey,
    /// The key of the ask that the notification was about.
    pub ask: Option<String>,
}

/// Why a command failed. The details are in the log, because they mean nothing
/// to the person using PRism.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommandError {
    /// PRism doesn't have it, or no longer has it.
    #[error("not found")]
    NotFound,
    #[error("something went wrong")]
    Internal,
}
