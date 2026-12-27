//! Desktop notifications and the `OpenPullRequest` a click hands back.
//!
//! macOS and Linux use the notification plugin. On Windows it reports a click
//! only while the notification is on the screen, so there PRism makes the
//! notification itself, with a `prism://` link in it. That also works in the
//! notification centre and after PRism was quit.

use prism_core::outlet::Notice;

#[cfg(target_os = "macos")]
mod banner;
#[cfg(not(target_os = "windows"))]
mod plugin;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(target_os = "windows"))]
pub use plugin::Notifications;
#[cfg(target_os = "windows")]
pub use windows::Notifications;

/// Anything that can show a notice. Production shows a system notification;
/// tests record it.
pub trait Notifier: Send + Sync {
    fn show(&self, notice: &Notice);
}
