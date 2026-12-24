//! The main window: shown once the page has loaded, or after three seconds,
//! and brought back to the front when a link or a notification asks.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::plugin::TauriPlugin;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Runtime};

pub(crate) const MAIN_WINDOW: &str = "main";

const SHOW_DEADLINE: Duration = Duration::from_secs(3);

/// Shows the main window once, whichever of the page load or the deadline
/// arrives first.
pub struct InitialShow {
    shown: AtomicBool,
}

impl InitialShow {
    pub fn new() -> Self {
        Self {
            shown: AtomicBool::new(false),
        }
    }

    pub fn is_shown(&self) -> bool {
        self.shown.load(Ordering::SeqCst)
    }

    pub fn show<R: Runtime>(&self, app: &AppHandle<R>) {
        let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        if self.shown.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Err(err) = window.show() {
            tracing::warn!(%err, "couldn't show the main window");
        }
    }
}

impl Default for InitialShow {
    fn default() -> Self {
        Self::new()
    }
}

/// Keeps the main window hidden until the page is ready. The webview startup
/// is the usual reason the page load hook is not the first thing to happen.
pub fn handle_page_load<R: Runtime>(
    app: &AppHandle<R>,
    show: &InitialShow,
    label: &str,
    event: PageLoadEvent,
) {
    if label == MAIN_WINDOW && event == PageLoadEvent::Finished {
        show.show(app);
    }
}

/// Shows the window even if the page never reports that it finished loading.
pub async fn show_after<R: Runtime>(app: AppHandle<R>, show: Arc<InitialShow>, delay: Duration) {
    tokio::time::sleep(delay).await;
    show.show(&app);
}

pub fn spawn_show_deadline<R: Runtime>(app: AppHandle<R>, show: Arc<InitialShow>) {
    tauri::async_runtime::spawn(show_after(app, show, SHOW_DEADLINE));
}

/// Brings the main window forward, whether it was minimised or buried.
/// Does nothing until the window has been shown for the first time, so a link
/// or notification that arrives early cannot show a white page.
pub fn bring_to_front<R: Runtime>(app: &AppHandle<R>, show: &InitialShow) {
    if !show.is_shown() {
        return;
    }
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Err(err) = window.unminimize() {
        tracing::warn!(%err, "couldn't unminimise the main window");
    }
    if let Err(err) = window.show() {
        tracing::warn!(%err, "couldn't show the main window");
    }
    if let Err(err) = window.set_focus() {
        tracing::warn!(%err, "couldn't focus the main window");
    }
}

/// The window-state plugin saves size, position and maximised state. It must
/// not restore visibility, because the window is shown once the page is ready.
pub fn state_flags() -> tauri_plugin_window_state::StateFlags {
    use tauri_plugin_window_state::StateFlags;
    StateFlags::all() & !StateFlags::VISIBLE
}

pub fn state_plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_window_state::Builder::new()
        .with_state_flags(state_flags())
        .build()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tauri::test::mock_app;
    use tauri_plugin_window_state::StateFlags;

    use super::*;

    #[test]
    fn the_plugin_restores_size_and_position_but_not_visibility() {
        let flags = state_flags();
        assert!(!flags.contains(StateFlags::VISIBLE));
        assert!(flags.contains(StateFlags::SIZE));
        assert!(flags.contains(StateFlags::POSITION));
        assert!(flags.contains(StateFlags::MAXIMIZED));
    }

    #[test]
    fn a_finished_page_load_shows_the_window() {
        let app = mock_app();
        let window = tauri::WebviewWindowBuilder::new(
            &app,
            MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap();
        let show = InitialShow::new();

        handle_page_load(
            window.app_handle(),
            &show,
            MAIN_WINDOW,
            PageLoadEvent::Started,
        );
        assert!(!show.is_shown());

        handle_page_load(
            window.app_handle(),
            &show,
            MAIN_WINDOW,
            PageLoadEvent::Finished,
        );
        assert!(show.is_shown());
    }

    #[test]
    fn another_webview_finishing_does_not_show_the_main_window() {
        let app = mock_app();
        let show = InitialShow::new();

        handle_page_load(app.handle(), &show, "other", PageLoadEvent::Finished);

        assert!(!show.is_shown());
    }

    #[tokio::test(start_paused = true)]
    async fn the_deadline_shows_the_window_at_three_seconds() {
        let app = mock_app();
        let _window = tauri::WebviewWindowBuilder::new(
            &app,
            MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap();
        let show = Arc::new(InitialShow::new());

        let task = tokio::spawn(show_after(
            app.handle().clone(),
            Arc::clone(&show),
            Duration::from_secs(3),
        ));
        tokio::time::advance(Duration::from_millis(2999)).await;
        tokio::task::yield_now().await;
        assert!(!show.is_shown());

        tokio::time::advance(Duration::from_millis(1)).await;
        task.await.unwrap();
        assert!(show.is_shown());
    }

    #[test]
    fn showing_twice_only_shows_once() {
        let app = mock_app();
        let _window = tauri::WebviewWindowBuilder::new(
            &app,
            MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap();
        let show = InitialShow::new();

        show.show(app.handle());
        show.show(app.handle());

        assert!(show.is_shown());
    }
}
