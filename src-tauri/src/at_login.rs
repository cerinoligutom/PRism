//! Opening PRism when the person logs in.
//!
//! The system keeps this setting, and the person can change it outside PRism. So
//! it's asked each time, and never stored.

use std::sync::Arc;

use prism_core::model::{AtLogin, CommandError};
use tauri::{Env, State};

#[cfg(target_os = "macos")]
use objc2_service_management::{SMAppService, SMAppServiceStatus};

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
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    env: Env,
}

impl SystemLoginItem {
    /// `env` knows where PRism is, also when it runs from an AppImage.
    pub fn new(env: Env) -> Self {
        #[cfg(target_os = "macos")]
        let _ = env;
        Self {
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            env,
        }
    }
}

#[cfg(target_os = "macos")]
impl LoginItem for SystemLoginItem {
    fn state(&self) -> Result<AtLogin, CommandError> {
        Ok(state_of(&main_app_service()))
    }

    fn set(&self, on: bool) -> Result<AtLogin, CommandError> {
        let service = main_app_service();
        let current = state_of(&service);
        if matches!((on, current), (true, AtLogin::On) | (false, AtLogin::Off)) {
            return Ok(current);
        }
        // SAFETY: registers or unregisters this app as a login item. macOS reports
        // a blocked item as an error too, so the state afterwards decides.
        let outcome = if on {
            unsafe { service.registerAndReturnError() }
        } else {
            unsafe { service.unregisterAndReturnError() }
        };
        let next = state_of(&service);
        if let Err(err) = outcome
            && !reached(on, next)
        {
            tracing::warn!(%err, "couldn't change whether PRism opens at login");
            return Err(CommandError::Internal);
        }
        Ok(next)
    }

    fn open_settings(&self) -> Result<(), CommandError> {
        // SAFETY: opens the Login Items page of System Settings and takes no pointers.
        unsafe { SMAppService::openSystemSettingsLoginItems() };
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn main_app_service() -> objc2::rc::Retained<SMAppService> {
    // SAFETY: returns the login item service of this app's main bundle.
    unsafe { SMAppService::mainAppService() }
}

#[cfg(target_os = "macos")]
fn state_of(service: &SMAppService) -> AtLogin {
    // SAFETY: reads the service's current status.
    let status = unsafe { service.status() };
    at_login_from_status(status)
}

#[cfg(target_os = "macos")]
fn at_login_from_status(status: SMAppServiceStatus) -> AtLogin {
    match status {
        SMAppServiceStatus::Enabled => AtLogin::On,
        SMAppServiceStatus::RequiresApproval => AtLogin::Blocked,
        _ => AtLogin::Off,
    }
}

#[cfg(target_os = "macos")]
fn reached(on: bool, state: AtLogin) -> bool {
    if on {
        matches!(state, AtLogin::On | AtLogin::Blocked)
    } else {
        state == AtLogin::Off
    }
}

/// The name the uninstaller on Windows removes from the startup entries.
#[cfg(any(target_os = "linux", target_os = "windows"))]
const LOGIN_ITEM_NAME: &str = "PRism";

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl SystemLoginItem {
    fn auto_launch(&self) -> Result<auto_launch::AutoLaunch, CommandError> {
        let path = tauri::process::current_binary(&self.env).map_err(|err| {
            tracing::warn!(%err, "couldn't find where PRism is");
            CommandError::Internal
        })?;
        #[cfg(target_os = "windows")]
        let path = startup_path(&path);
        let path = path.into_os_string().into_string().map_err(|_| {
            tracing::warn!("PRism's path isn't UTF-8, so opening at login can't be changed");
            CommandError::Internal
        })?;
        #[cfg(target_os = "linux")]
        let item = auto_launch::AutoLaunch::new(
            LOGIN_ITEM_NAME,
            &path,
            auto_launch::LinuxLaunchMode::XdgAutostart,
            &[IN_BACKGROUND],
        );
        #[cfg(target_os = "windows")]
        let item = auto_launch::AutoLaunch::new(
            LOGIN_ITEM_NAME,
            &path,
            auto_launch::WindowsEnableMode::CurrentUser,
            &[IN_BACKGROUND],
        );
        Ok(item)
    }

    fn current_state(&self, item: &auto_launch::AutoLaunch) -> Result<AtLogin, CommandError> {
        let enabled = item.is_enabled().map_err(|err| {
            tracing::warn!(%err, "couldn't read whether PRism opens at login");
            CommandError::Internal
        })?;
        if !enabled {
            return Ok(AtLogin::Off);
        }
        #[cfg(target_os = "linux")]
        if entry_is_hidden() {
            return Ok(AtLogin::Off);
        }
        Ok(AtLogin::On)
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl LoginItem for SystemLoginItem {
    fn state(&self) -> Result<AtLogin, CommandError> {
        let item = self.auto_launch()?;
        self.current_state(&item)
    }

    fn set(&self, on: bool) -> Result<AtLogin, CommandError> {
        let item = self.auto_launch()?;
        let current = self.current_state(&item)?;
        if matches!((on, current), (true, AtLogin::On) | (false, AtLogin::Off)) {
            return Ok(current);
        }
        let outcome = if on { item.enable() } else { item.disable() };
        let next = self.current_state(&item)?;
        if let Err(err) = outcome {
            let done = if on {
                next == AtLogin::On
            } else {
                next == AtLogin::Off
            };
            if !done {
                tracing::warn!(%err, "couldn't change whether PRism opens at login");
                return Err(CommandError::Internal);
            }
        }
        Ok(next)
    }

    fn open_settings(&self) -> Result<(), CommandError> {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn entry_is_hidden() -> bool {
    let Some(home) = std::env::var_os("HOME") else {
        return false;
    };
    let path = std::path::PathBuf::from(home)
        .join(".config")
        .join("autostart")
        .join(format!("{LOGIN_ITEM_NAME}.desktop"));
    match std::fs::read_to_string(path) {
        Ok(text) => hidden_in_entry(&text),
        Err(err) => {
            tracing::debug!(%err, "couldn't read the autostart entry");
            false
        }
    }
}

/// The desktop's own settings can turn an entry off without removing it.
#[cfg(target_os = "linux")]
fn hidden_in_entry(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        line == "Hidden=true" || line == "X-GNOME-Autostart-enabled=false"
    })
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
pub fn started_prism() -> bool {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    return std::env::args().any(|argument| argument == IN_BACKGROUND);
    #[cfg(target_os = "macos")]
    return started_at_login();
}

#[cfg(target_os = "macos")]
fn started_at_login() -> bool {
    use objc2::rc::Retained;
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};

    const EVENT_ID_OPEN_APPLICATION: u32 = u32::from_be_bytes(*b"oapp");
    const PROPERTY_AT_LOGIN: u32 = u32::from_be_bytes(*b"prdt");
    const VALUE_AT_LOGIN: u32 = u32::from_be_bytes(*b"lgit");

    let Some(event) = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent() else {
        return false;
    };
    // SAFETY: reads the event's four-character ID.
    let event_id: u32 = unsafe { objc2::msg_send![&event, eventID] };
    if event_id != EVENT_ID_OPEN_APPLICATION {
        return false;
    }
    // SAFETY: asks the event for a property descriptor; a missing one becomes None.
    let property: Option<Retained<NSAppleEventDescriptor>> =
        unsafe { objc2::msg_send![&event, paramDescriptorForKeyword: PROPERTY_AT_LOGIN] };
    property.is_some_and(|property| property.enumCodeValue() == VALUE_AT_LOGIN)
}

/// Takes the `\\?\` prefix off the running program's path, because Windows
/// runs a startup entry with it but programs that read it may not know that form.
#[cfg(target_os = "windows")]
fn startup_path(path: &std::path::Path) -> std::path::PathBuf {
    dunce::simplified(path).to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn app_service_states_map_to_at_login() {
        assert_eq!(
            at_login_from_status(SMAppServiceStatus::Enabled),
            AtLogin::On
        );
        assert_eq!(
            at_login_from_status(SMAppServiceStatus::RequiresApproval),
            AtLogin::Blocked
        );
        assert_eq!(
            at_login_from_status(SMAppServiceStatus::NotRegistered),
            AtLogin::Off
        );
        assert_eq!(
            at_login_from_status(SMAppServiceStatus::NotFound),
            AtLogin::Off
        );
        assert_eq!(at_login_from_status(SMAppServiceStatus(99)), AtLogin::Off);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_blocked_item_counts_as_opened_at_login() {
        assert!(reached(true, AtLogin::On));
        assert!(reached(true, AtLogin::Blocked));
        assert!(!reached(true, AtLogin::Off));
        assert!(reached(false, AtLogin::Off));
        assert!(!reached(false, AtLogin::On));
        assert!(!reached(false, AtLogin::Blocked));
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    #[test]
    fn the_login_item_name_is_the_product_name() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("valid JSON");
        let name = config["productName"].as_str().expect("a product name");
        assert_eq!(LOGIN_ITEM_NAME, name);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_desktop_entry_can_be_turned_off_without_being_removed() {
        assert!(!hidden_in_entry(
            "[Desktop Entry]\nHidden=false\nX-GNOME-Autostart-enabled=true\n"
        ));
        assert!(hidden_in_entry("[Desktop Entry]\nHidden=true\n"));
        assert!(hidden_in_entry(
            "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"
        ));
        assert!(hidden_in_entry("  Hidden=true  \n"));
        assert!(!hidden_in_entry("Hidden=trueish\n"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn the_startup_entry_has_no_verbatim_prefix() {
        let path = std::path::Path::new(r"\\?\C:\Users\ada\AppData\Local\PRism\prism.exe");
        assert_eq!(
            startup_path(path),
            std::path::Path::new(r"C:\Users\ada\AppData\Local\PRism\prism.exe")
        );
    }
}
