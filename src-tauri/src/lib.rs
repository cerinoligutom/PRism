//! The desktop app: the window, the commands it can call, notifications, the
//! number on the app icon, and updates. What to show is decided in `prism-core`.

mod app_info;
mod navigation;
mod startup;

use tauri::App;

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(navigation::plugin())
        .setup(|app| {
            // Tauri panics when setup fails, so the failure is reported here.
            let result = set_up(app);
            if let Err(err) = &result {
                startup::report_failure(err.as_ref());
            }
            result
        })
        .invoke_handler(tauri::generate_handler![app_info::get_app_info])
        .run(tauri::generate_context!());

    if let Err(err) = result {
        startup::report_failure(&err);
        std::process::exit(1);
    }
}

fn set_up(_app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    start_logging();
    Ok(())
}

/// Logs go to stdout, warnings and errors only unless `RUST_LOG` says otherwise.
fn start_logging() {
    use tracing_subscriber::{EnvFilter, fmt};
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));
    let _ = fmt().with_env_filter(filter).try_init();
}
