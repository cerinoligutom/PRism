//! The desktop app: the window, the commands it can call, notifications, the
//! number on the app icon, the icon in the menu bar, and updates. What to show is
//! decided in `prism-core`.

macro_rules! all_commands {
    () => {
        tauri::generate_handler![
            $crate::app_info::get_app_info,
            $crate::at_login::get_at_login,
            $crate::at_login::set_at_login,
            $crate::at_login::open_login_settings,
            $crate::desktop::page_ready,
            $crate::updates::check_for_update,
            $crate::updates::install_update,
            $crate::links::open_url,
            $crate::window::set_theme,
            $crate::commands::get_inbox,
            $crate::commands::get_pull_request,
            $crate::commands::refresh_pull_request,
            $crate::commands::find_pull_request,
            $crate::commands::mark_seen,
            $crate::commands::mark_all_seen,
            $crate::commands::mark_done,
            $crate::commands::undo_done,
            $crate::commands::archive,
            $crate::commands::unarchive,
            $crate::commands::get_archive,
            $crate::commands::get_activity,
            $crate::commands::get_settings,
            $crate::commands::save_settings,
            $crate::commands::list_accounts,
            $crate::commands::sign_in,
            $crate::commands::cancel_sign_in,
            $crate::commands::rename_account,
            $crate::commands::remove_account,
            $crate::commands::github_access_url,
            $crate::commands::list_repositories,
            $crate::commands::refresh_repositories,
            $crate::commands::track_repository,
            $crate::commands::get_sync_status,
            $crate::commands::sync_now,
            $crate::commands::get_work_stats,
            $crate::commands::load_history,
            $crate::commands::get_history_status,
        ]
    };
}

mod app_info;
mod at_login;
mod badge;
mod commands;
mod desktop;
mod links;
mod logging;
mod navigation;
mod notifications;
#[cfg(target_os = "macos")]
mod relaunch;
#[cfg(target_os = "linux")]
mod rpm;
mod startup;
mod tray;
mod updates;
mod window;

use std::sync::Arc;

use prism_core::auth::keychain::OsKeychain;
use prism_core::auth::oauth::OAuthClient;
use prism_core::clock::system_clock;
use prism_core::outlet::Outlet;
use prism_core::prism::{GitHubAddresses, Parts, Prism};
use tauri::{App, Manager};

pub fn run() {
    logging::start();
    let initial_show = Arc::new(window::InitialShow::new());

    let builder: tauri::Builder<tauri::Wry> = tauri::Builder::default();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let builder = {
        let show = Arc::clone(&initial_show);
        builder.plugin(tauri_plugin_single_instance::init(
            move |app, _args, _cwd| {
                window::bring_to_front(app, &show);
            },
        ))
    };

    let result = builder
        .plugin(window::state_plugin())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(navigation::plugin())
        .setup(move |app| {
            // Tauri panics when setup fails, so the failure is reported here.
            let result = set_up(app, initial_show);
            if let Err(err) = &result {
                startup::report_failure(err.as_ref());
            }
            result
        })
        .invoke_handler(all_commands!())
        .run(tauri::generate_context!());

    if let Err(err) = result {
        startup::report_failure(&err);
        std::process::exit(1);
    }
}

fn set_up(
    app: &mut App,
    initial_show: Arc<window::InitialShow>,
) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let notifications = Arc::new(notifications::Notifications::new(handle.clone()));
    let notifier: Arc<dyn notifications::Notifier> = notifications.clone();
    let tray = Arc::new(tray::SystemTray::new(handle.clone()));
    let desktop = Arc::new(desktop::Desktop::new(
        handle.clone(),
        notifier,
        tray.clone(),
        Arc::clone(&initial_show),
    ));
    let updates = Arc::new(updates::Updates::new(handle.clone()));

    notifications.listen_clicks({
        let desktop = Arc::clone(&desktop);
        move |request| desktop.open(request)
    })?;

    if let Some(main) = app.get_webview_window(window::MAIN_WINDOW) {
        let desktop = Arc::clone(&desktop);
        main.on_window_event(move |event| desktop.on_window_event(event));
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        use tauri_plugin_deep_link::DeepLinkExt;
        if let Err(err) = app.deep_link().register("prism") {
            tracing::warn!(%err, "couldn't register the prism link scheme");
        }
    }

    let prism = open_prism(app, Arc::clone(&desktop))?;
    if is_first_start_of_an_update(&prism) {
        initial_show.in_front();
    }
    desktop.set_on_focus({
        let prism = Arc::clone(&prism);
        move || prism.window_focused()
    });
    tray.listen(chosen(&handle, Arc::clone(&desktop), Arc::clone(&prism)));
    start_links(&handle, Arc::clone(&desktop), Arc::clone(&prism));
    start_updates(Arc::clone(&updates), Arc::clone(&prism));

    app.manage(desktop);
    app.manage(updates);
    app.manage(Arc::new(at_login::SystemLoginItem::new(app.env())) as Arc<dyn at_login::LoginItem>);
    app.manage(Arc::clone(&prism));
    window::spawn_show_deadline(handle, initial_show);
    tauri::async_runtime::spawn(async move { prism.start().await });
    Ok(())
}

fn open_prism(
    app: &mut App,
    desktop: Arc<desktop::Desktop<tauri::Wry>>,
) -> Result<Arc<Prism>, Box<dyn std::error::Error>> {
    let directory = app.path().app_data_dir()?;
    let oauth = OAuthClient::github().map_err(std::io::Error::other)?;
    let runtime = tauri::async_runtime::handle().inner().clone();
    Ok(Prism::open(Parts {
        directory,
        keychain: Arc::new(OsKeychain::new()),
        oauth,
        outlet: desktop as Arc<dyn Outlet>,
        clock: system_clock(),
        runtime,
        github: GitHubAddresses::github(),
    })?)
}

/// The page saves the version once "What's new" was closed, so until then the
/// last one is still there.
fn is_first_start_of_an_update(prism: &Prism) -> bool {
    tauri::async_runtime::block_on(prism.get_settings())
        .ok()
        .and_then(|settings| settings.last_seen_version)
        .is_some_and(|version| version != env!("CARGO_PKG_VERSION"))
}

/// What happens when someone chooses something from the icon in the menu bar.
fn chosen(
    handle: &tauri::AppHandle<tauri::Wry>,
    desktop: Arc<desktop::Desktop<tauri::Wry>>,
    prism: Arc<Prism>,
) -> impl Fn(tray::Choice) + Send + Sync + 'static {
    let handle = handle.clone();
    move |choice| match choice {
        tray::Choice::Open(request) => desktop.open(request),
        tray::Choice::SyncNow => {
            let prism = Arc::clone(&prism);
            tauri::async_runtime::spawn(async move { prism.sync_now().await });
        }
        tray::Choice::Quit => handle.exit(0),
    }
}

fn start_links(
    handle: &tauri::AppHandle<tauri::Wry>,
    desktop: Arc<desktop::Desktop<tauri::Wry>>,
    prism: Arc<Prism>,
) {
    links::listen(handle, desktop, move |owner, repo, number| {
        let prism = Arc::clone(&prism);
        async move {
            prism
                .find_pull_request(owner, repo, number)
                .await
                .ok()
                .flatten()
        }
    });
}

fn start_updates(updates: Arc<updates::Updates<tauri::Wry>>, prism: Arc<Prism>) {
    tauri::async_runtime::spawn(updates::run_loop(updates, move || {
        let prism = Arc::clone(&prism);
        async move {
            prism
                .get_settings()
                .await
                .is_ok_and(|settings| settings.check_for_updates)
        }
    }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_main_window_starts_hidden() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let window = &config["app"]["windows"][0];
        assert_eq!(window["label"], "main");
        assert_eq!(window["visible"], false);
    }

    #[test]
    fn the_content_security_policy_blocks_inline_scripts_but_not_highlight_styles() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let csp = config["app"]["security"]["csp"].as_str().unwrap();
        let directive = |name: &str| {
            csp.split(';')
                .map(str::trim)
                .find(|part| part.starts_with(&format!("{name} ")))
                .unwrap_or("")
        };

        assert!(!directive("script-src").contains("'unsafe-inline'"));
        assert!(directive("style-src").contains("'unsafe-inline'"));
        assert!(directive("img-src").contains("https://github.githubassets.com"));
        assert!(directive("media-src").contains("https://*.githubusercontent.com"));
        assert!(directive("media-src").contains("https://github.com"));
    }

    #[test]
    fn capabilities_allow_only_events_and_no_plugin_javascript() {
        let capabilities: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        let permissions: Vec<&str> = capabilities["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|permission| permission.as_str().unwrap())
            .collect();
        assert_eq!(
            permissions,
            vec!["core:event:allow-listen", "core:event:allow-unlisten",]
        );
    }
}
