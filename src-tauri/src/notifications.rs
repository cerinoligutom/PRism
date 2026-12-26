//! Desktop notifications and the `OpenPullRequest` a click hands back.
//!
//! macOS and Linux use the notification plugin, which reports clicks only while
//! a notification is on screen. Windows makes its own toast with a `prism://`
//! link, so a click also works in the notification centre and after PRism was
//! quit.

use prism_core::outlet::Notice;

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
