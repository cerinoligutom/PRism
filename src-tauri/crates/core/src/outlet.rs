//! What leaves the core without being asked for. The app puts the window, the
//! app icon and the system's notifications behind it.

use crate::model::{
    AskKind, HistoryStatus, OpenPullRequest, Section, SyncStatus, Timestamp, TrayMenu,
};

/// Functions are called while a lock is held so that everything arrives in
/// order. Implementations must return quickly and must not call back into the
/// core.
pub trait Outlet: Send + Sync {
    /// Something in the inbox, the archive, the activity or the settings
    /// changed. `new_count` is the number for the app icon. `shortlist` is
    /// `None` when the settings say not to show the icon that lists it.
    fn inbox_changed(&self, revision: i64, new_count: i64, shortlist: Option<&Shortlist>);
    /// One for each account.
    fn sync_changed(&self, statuses: &[SyncStatus]);
    /// More of your past pull requests is there. One for each account.
    fn history_changed(&self, statuses: &[HistoryStatus]);
    /// Something new needs you, and the settings say to tell you.
    fn notify(&self, notices: &[Notice]);
}

/// A desktop notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    /// What a click opens. `None` opens the inbox.
    pub opens: Option<OpenPullRequest>,
}

/// What the icon in the menu bar lists. On Windows and Linux it's in the
/// notification area. Everything is here, in its order, and the app only decides
/// how much of it fits on the screen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shortlist {
    /// How the person wants to see it.
    pub look: TrayMenu,
    /// Something about them is new for you. They're the ones that the number on
    /// the app icon counts, so some may be in a section that's hidden, or in
    /// none.
    pub new: Vec<ShortlistItem>,
    /// They wait for you, and nothing about them is new.
    pub waiting: Vec<ShortlistItem>,
    /// The sections that need you, as the inbox shows them: with everything in
    /// them, new or not, and without the hidden and the empty ones.
    pub sections: Vec<ShortlistSection>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortlistSection {
    pub section: Section,
    pub items: Vec<ShortlistItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortlistItem {
    /// The title of the pull request.
    pub title: String,
    /// What it asks of you and where, such as `ada replied in auth.rs:42`.
    pub reason: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    /// Who asks. `None` when nobody does, such as for a failed check.
    pub person: Option<String>,
    /// When the latest thing it asks of you came up, as the inbox shows it.
    pub at: Timestamp,
    pub is_new: bool,
    pub kind: AskKind,
    pub opens: OpenPullRequest,
}
