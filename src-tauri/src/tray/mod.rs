//! The icon in the menu bar: how many pull requests have something new for you,
//! and a menu that lists them. On Windows and Linux it's in the notification
//! area.

use prism_core::model::{OpenPullRequest, SyncStatus};
use prism_core::outlet::Shortlist;
use tauri::{AppHandle, Runtime};

/// What someone chose, in the menu or by clicking the icon.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(dead_code, reason = "the icon isn't there yet")]
pub enum Choice {
    /// `None` opens the window where it was.
    Open(Option<OpenPullRequest>),
    SyncNow,
    Quit,
}

/// A trait, so that tests don't put an icon on anyone's screen.
///
/// The first two are called while the core holds a lock, so they return quickly
/// and never wait for the main thread.
pub trait Tray: Send + Sync {
    /// Shows the icon with this list. `None` takes the icon away.
    fn show_list(&self, shortlist: Option<&Shortlist>);
    /// Says in the menu why PRism can't look for changes.
    fn show_problems(&self, statuses: &[SyncStatus]);
    /// Whether someone can see the icon, and so open and end PRism without its
    /// window. This may wait for an answer from the desktop.
    #[expect(dead_code, reason = "closing the window doesn't ask yet")]
    fn is_visible(&self) -> bool;
}

/// The real one.
pub struct SystemTray<R: Runtime> {
    _app: AppHandle<R>,
}

impl<R: Runtime> SystemTray<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { _app: app }
    }

    /// Calls `on_choice` on the main thread for everything someone chooses.
    pub fn listen(&self, _on_choice: impl Fn(Choice) + Send + Sync + 'static) {}
}

impl<R: Runtime> Tray for SystemTray<R> {
    fn show_list(&self, _shortlist: Option<&Shortlist>) {}

    fn show_problems(&self, _statuses: &[SyncStatus]) {}

    fn is_visible(&self) -> bool {
        false
    }
}

#[cfg(test)]
pub struct NoTray;

#[cfg(test)]
impl Tray for NoTray {
    fn show_list(&self, _shortlist: Option<&Shortlist>) {}
    fn show_problems(&self, _statuses: &[SyncStatus]) {}
    fn is_visible(&self) -> bool {
        false
    }
}
