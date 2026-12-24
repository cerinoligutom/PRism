//! Which build this is. `build.rs` fills in the commit and the time.

use prism_core::model::AppInfo;

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        commit: env!("PRISM_GIT_SHA").into(),
        built_at: env!("PRISM_BUILD_DATE").into(),
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
    }
}
