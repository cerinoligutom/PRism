//! Desktop notifications and the `OpenPullRequest` a click hands back.
//!
//! On macOS and Windows PRism makes the notification itself, with a `prism://`
//! link in it, so a click also works in the notification centre and after PRism
//! was quit. The notification plugin only knows for a while what a click opens.
//! PRism still uses it on Linux.

use prism_core::outlet::Notice;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::Notifications;
#[cfg(target_os = "macos")]
pub use macos::Notifications;
#[cfg(target_os = "windows")]
pub use windows::Notifications;

/// Anything that can show a notice. Production shows a system notification;
/// tests record it.
pub trait Notifier: Send + Sync {
    fn show(&self, notice: &Notice);
}
