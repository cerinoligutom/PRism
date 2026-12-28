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
#[cfg(target_os = "macos")]
mod start_event;
mod startup;
mod tray;
mod updates;
mod window;

use std::sync::Arc;

use prism_core::auth::keychain::OsKeychain;
use prism_core::auth::oauth::OAuthClient;
use prism_core::clock::system_clock;
use prism_core::model::Settings;
use prism_core::outlet::{Notice, Outlet};
use prism_core::prism::{GitHubAddresses, Parts, Prism};
use tauri::{App, Manager};

pub fn run() {
    logging::start();
    let initial_show = Arc::new(window::InitialShow::new());

    let builder: tauri::Builder<tauri::Wry> = tauri::Builder::default();
    // Otherwise PRism would take the keyboard from another app when it starts at
    // login. Its window still comes to the front when the person starts it.
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(false);
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let builder = {
        let show = Arc::clone(&initial_show);
        builder.plugin(tauri_plugin_single_instance::init(
            move |app, args, _cwd| {
                if args
                    .iter()
                    .any(|argument| argument.as_str() == at_login::IN_BACKGROUND)
                {
                    return;
                }
                window::bring_to_front(app, &show);
            },
        ))
    };

    let builder = builder
        .plugin(window::state_plugin())
        .plugin(tauri_plugin_opener::init());
    #[cfg(target_os = "linux")]
    let builder = builder.plugin(tauri_plugin_notification::init());
    let app = builder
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
        .build(tauri::generate_context!());

    let app = match app {
        Ok(app) => app,
        Err(err) => {
            startup::report_failure(&err);
            std::process::exit(1);
        }
    };
    #[cfg(target_os = "macos")]
    start_event::listen();
    app.run(|app, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event
            && let Some(desktop) = app.try_state::<Arc<desktop::Desktop<tauri::Wry>>>()
        {
            desktop.open(None);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app, event);
    });
}

fn set_up(
    app: &mut App,
    initial_show: Arc<window::InitialShow>,
) -> Result<(), Box<dyn std::error::Error>> {
    let main = make_window(app)?;
    let handle = app.handle().clone();
    #[cfg(target_os = "macos")]
    let notifications = Arc::new(notifications::Notifications::default());
    #[cfg(not(target_os = "macos"))]
    let notifications = Arc::new(notifications::Notifications::new(handle.clone()));
    let tray = Arc::new(tray::SystemTray::new(handle.clone()));
    let desktop = Arc::new(desktop::Desktop::new(
        handle.clone(),
        notifications.clone(),
        tray.clone(),
        Arc::clone(&initial_show),
    ));
    let updates = Arc::new(updates::Updates::new(handle.clone()));

    #[cfg(target_os = "macos")]
    notifications.listen(
        {
            let desktop = Arc::clone(&desktop);
            move |request| desktop.open(request)
        },
        {
            let desktop = Arc::clone(&desktop);
            move || desktop.has_or_gets_focus()
        },
    );
    #[cfg(target_os = "linux")]
    notifications.listen_clicks({
        let desktop = Arc::clone(&desktop);
        move |request| desktop.open(request)
    })?;
    watch_window(&main, &desktop);
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        use tauri_plugin_deep_link::DeepLinkExt;
        if let Err(err) = app.deep_link().register("prism") {
            tracing::warn!(%err, "couldn't register the prism link scheme");
        }
    }

    let prism = open_prism(app, Arc::clone(&desktop))?;
    let settings = tauri::async_runtime::block_on(prism.get_settings()).unwrap_or_default();
    at_login::when_known({
        let handle = handle.clone();
        let desktop = Arc::clone(&desktop);
        let initial_show = Arc::clone(&initial_show);
        move |at_login| show_at_start(&handle, at_login, &settings, &desktop, &initial_show)
    });
    desktop.set_on_focus({
        let prism = Arc::clone(&prism);
        move || prism.window_focused()
    });
    desktop.set_on_hidden({
        let prism = Arc::clone(&prism);
        move || say_it_keeps_running(Arc::clone(&prism), notifications.clone())
    });
    tray.listen(chosen(&handle, Arc::clone(&desktop), Arc::clone(&prism)));
    start_links(&handle, Arc::clone(&desktop), Arc::clone(&prism));
    start_updates(Arc::clone(&updates), Arc::clone(&prism));

    app.manage(desktop);
    app.manage(updates);
    app.manage(Arc::new(at_login::SystemLoginItem::new(app.env())) as Arc<dyn at_login::LoginItem>);
    app.manage(Arc::clone(&prism));
    window::spawn_page_ready_deadline(handle, initial_show);
    tauri::async_runtime::spawn(async move { prism.start().await });
    Ok(())
}

/// Makes the main window, hidden. PRism makes it and not Tauri, because Windows
/// gives a window that's made with the focus the keyboard even while it's
/// hidden, so a start in the background would take it from another app. On
/// Linux a window that's made without the focus doesn't get it later either.
fn make_window(app: &App) -> Result<tauri::WebviewWindow, Box<dyn std::error::Error>> {
    let config = app.config().app.windows.first().cloned().ok_or_else(|| {
        std::io::Error::other("the main window is missing from the configuration")
    })?;
    Ok(
        tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?
            .focused(cfg!(target_os = "linux") || !at_login::in_background())
            .build()?,
    )
}

fn watch_window(main: &tauri::WebviewWindow, desktop: &Arc<desktop::Desktop<tauri::Wry>>) {
    main.on_window_event({
        let desktop = Arc::clone(desktop);
        move |event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                desktop.close();
            }
            event => desktop.on_window_event(event),
        }
    });
    #[cfg(target_os = "macos")]
    desktop.watch_full_screen_exit(main);
    #[cfg(target_os = "windows")]
    badge::keep_on_taskbar(main);
    #[cfg(target_os = "linux")]
    window::keep_maximised(main);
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
fn is_first_start_of_an_update(settings: &Settings) -> bool {
    settings
        .last_seen_version
        .as_deref()
        .is_some_and(|version| version != env!("CARGO_PKG_VERSION"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartSystem {
    MacOs,
    WindowsOrLinux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartAction {
    Want,
    WantInFront,
    WaitForIcon,
    Hidden,
}

fn show_at_start(
    handle: &tauri::AppHandle,
    at_login: bool,
    settings: &Settings,
    desktop: &Arc<desktop::Desktop<tauri::Wry>>,
    initial_show: &window::InitialShow,
) {
    let system = if cfg!(target_os = "macos") {
        StartSystem::MacOs
    } else {
        StartSystem::WindowsOrLinux
    };
    let first_start_of_an_update = is_first_start_of_an_update(settings);
    match start_action(
        system,
        at_login,
        settings.tray_icon,
        first_start_of_an_update,
    ) {
        StartAction::Want => initial_show.want(handle),
        StartAction::WantInFront => initial_show.want_in_front(handle),
        StartAction::WaitForIcon => {
            tauri::async_runtime::spawn(
                Arc::clone(desktop).check_icon_after(desktop::ICON_CHECK_DELAY),
            );
        }
        StartAction::Hidden => {}
    }
}

/// What to do with the main window when PRism starts.
fn start_action(
    system: StartSystem,
    started_at_login: bool,
    tray_icon: bool,
    first_start_of_an_update: bool,
) -> StartAction {
    if first_start_of_an_update {
        if system == StartSystem::MacOs && started_at_login {
            StartAction::Hidden
        } else {
            StartAction::WantInFront
        }
    } else if !started_at_login {
        StartAction::Want
    } else if system == StartSystem::MacOs {
        StartAction::Hidden
    } else if tray_icon {
        StartAction::WaitForIcon
    } else {
        StartAction::Want
    }
}

/// Says once, after the first closing, where PRism went.
fn say_it_keeps_running(prism: Arc<Prism>, notifier: Arc<dyn notifications::Notifier>) {
    let Some(notice) = keeps_running_notice(std::env::consts::OS) else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        if prism.tell_it_keeps_running().await {
            notifier.show(&notice);
        }
    });
}

/// Nothing on macOS, where apps keep running without a window anyway.
fn keeps_running_notice(system: &str) -> Option<Notice> {
    let body = match system {
        "windows" => {
            "It goes on looking for changes. To open or quit it, use its icon next to the clock. It may be behind the arrow."
        }
        // GNOME cuts it off after one line, so where to find the icon comes first.
        "linux" => {
            "To open or quit it, use its icon in the top bar or panel. It goes on looking for changes."
        }
        _ => return None,
    };
    Some(Notice {
        title: "PRism keeps running".into(),
        body: body.into(),
        opens: None,
    })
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
        tray::Choice::Quit => window::quit(&handle),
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
    use super::*;

    #[test]
    fn the_main_window_is_made_hidden_by_prism() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let window = &config["app"]["windows"][0];
        assert_eq!(window["label"], "main");
        assert_eq!(window["create"], false);
        assert_eq!(window["visible"], false);
    }

    #[test]
    fn the_startup_show_follows_the_table() {
        use StartAction::{Hidden, WaitForIcon, Want, WantInFront};
        use StartSystem::{MacOs, WindowsOrLinux};
        let cases = [
            ("started by the person", MacOs, false, true, false, Want),
            (
                "started by the person",
                WindowsOrLinux,
                false,
                true,
                false,
                Want,
            ),
            (
                "started at login on macOS",
                MacOs,
                true,
                true,
                false,
                Hidden,
            ),
            (
                "started at login with an icon",
                WindowsOrLinux,
                true,
                true,
                false,
                WaitForIcon,
            ),
            (
                "started at login without an icon",
                WindowsOrLinux,
                true,
                false,
                false,
                Want,
            ),
            (
                "first start of an update at login",
                WindowsOrLinux,
                true,
                false,
                true,
                WantInFront,
            ),
            (
                "first start of an update by the person",
                WindowsOrLinux,
                false,
                true,
                true,
                WantInFront,
            ),
            (
                "first start of an update on macOS by the person",
                MacOs,
                false,
                true,
                true,
                WantInFront,
            ),
            (
                "first start of an update on macOS at login",
                MacOs,
                true,
                false,
                true,
                Hidden,
            ),
        ];

        for (name, system, at_login, tray_icon, update, expected) in cases {
            assert_eq!(
                start_action(system, at_login, tray_icon, update),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn the_keeps_running_notice_says_where_to_find_the_icon() {
        let cases = [
            (
                "windows",
                Some(
                    "It goes on looking for changes. To open or quit it, use its icon next to the clock. It may be behind the arrow.",
                ),
            ),
            (
                "linux",
                Some(
                    "To open or quit it, use its icon in the top bar or panel. It goes on looking for changes.",
                ),
            ),
            ("macos", None),
            ("freebsd", None),
        ];

        for (system, body) in cases {
            let notice = keeps_running_notice(system);
            assert_eq!(
                notice.as_ref().map(|notice| notice.title.as_str()),
                body.map(|_| "PRism keeps running")
            );
            assert_eq!(notice.as_ref().map(|notice| notice.body.as_str()), body);
            assert_eq!(notice.and_then(|notice| notice.opens), None);
        }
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
