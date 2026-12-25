//! Installs an update on systems that use `.rpm` packages.
//!
//! The updater plugin runs `rpm -U`, which refuses a package without an OpenPGP
//! signature since RPM 6. PRism's packages have none, and an update doesn't
//! need one: the plugin has checked the download against PRism's own key.

use std::io::{self, Write};
use std::process::Command;

use tauri::utils::config::BundleType;
use tauri::utils::platform::bundle_type;
use tempfile::NamedTempFile;

pub fn is_how_prism_was_installed() -> bool {
    bundle_type() == Some(BundleType::Rpm)
}

/// `pkexec` asks for the password in one of the desktop's own windows.
pub fn install(package: &[u8]) -> Result<(), String> {
    let file = write(package).map_err(|err| format!("couldn't save the package: {err}"))?;
    let output = Command::new("pkexec")
        .args(["rpm", "-U", "--nosignature"])
        .arg(file.path())
        .output()
        .map_err(|err| format!("couldn't run pkexec: {err}"))?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(format!("rpm failed, {}: {}", output.status, reason.trim()))
}

fn write(package: &[u8]) -> io::Result<NamedTempFile> {
    let mut file = tempfile::Builder::new()
        .prefix("prism-")
        .suffix(".rpm")
        .tempfile()?;
    file.write_all(package)?;
    Ok(file)
}
