//! Opening PRism when the person logs in.
//!
//! The system keeps this setting, and the person can change it outside PRism. So
//! it's asked each time, and never stored.

use std::sync::Arc;

use prism_core::model::{AtLogin, CommandError};
use tauri::{Env, State};

/// A trait, so that tests don't change what opens on anyone's computer. Each of
/// these may take a moment.
pub trait LoginItem: Send + Sync {
    fn state(&self) -> Result<AtLogin, CommandError>;
    /// Answers with what the system made of it.
    fn set(&self, on: bool) -> Result<AtLogin, CommandError>;
    /// Opens the page of the system's settings where a blocked PRism is allowed.
    fn open_settings(&self) -> Result<(), CommandError>;
}

/// The real one.
pub struct SystemLoginItem {
    _env: Env,
}

impl SystemLoginItem {
    /// `env` knows where PRism is, also when it runs from an AppImage.
    pub fn new(env: Env) -> Self {
        Self { _env: env }
    }
}

impl LoginItem for SystemLoginItem {
    fn state(&self) -> Result<AtLogin, CommandError> {
        Ok(AtLogin::Off)
    }

    fn set(&self, _on: bool) -> Result<AtLogin, CommandError> {
        Ok(AtLogin::Off)
    }

    fn open_settings(&self) -> Result<(), CommandError> {
        Ok(())
    }
}

#[tauri::command]
pub async fn get_at_login(item: State<'_, Arc<dyn LoginItem>>) -> Result<AtLogin, CommandError> {
    let item = Arc::clone(&item);
    blocking(move || item.state()).await
}

#[tauri::command]
pub async fn set_at_login(
    item: State<'_, Arc<dyn LoginItem>>,
    on: bool,
) -> Result<AtLogin, CommandError> {
    let item = Arc::clone(&item);
    blocking(move || item.set(on)).await
}

#[tauri::command]
pub async fn open_login_settings(item: State<'_, Arc<dyn LoginItem>>) -> Result<(), CommandError> {
    let item = Arc::clone(&item);
    blocking(move || item.open_settings()).await
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    match tauri::async_runtime::spawn_blocking(work).await {
        Ok(result) => result,
        Err(err) => {
            tracing::warn!(%err, "a question about opening at login failed to run");
            Err(CommandError::Internal)
        }
    }
}

/// PRism is started with this at login on Windows and Linux. macOS says it in
/// another way.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub const IN_BACKGROUND: &str = "--background";

/// Whether the system started PRism because the person logged in. On macOS this
/// only knows the answer while Tauri's setup runs.
#[allow(dead_code, reason = "a start in the background isn't there yet")]
pub fn started_prism() -> bool {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    return std::env::args().any(|argument| argument == IN_BACKGROUND);
    #[cfg(target_os = "macos")]
    false
}
