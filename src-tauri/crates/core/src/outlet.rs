//! What leaves the core without being asked for. The app puts the window, the
//! app icon and the system's notifications behind it.

use crate::model::{HistoryStatus, OpenPullRequest, SyncStatus};

/// Functions are called while a lock is held so that everything arrives in
/// order. Implementations must return quickly and must not call back into the
/// core.
pub trait Outlet: Send + Sync {
    /// Something in the inbox, the archive or the activity changed. `new_count`
    /// is the number for the app icon.
    fn inbox_changed(&self, revision: i64, new_count: i64);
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
