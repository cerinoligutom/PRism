//! The window-side [`Outlet`]: events for the page, notifications, the number on
//! the app icon and the icon in the menu bar, focus and closing, and the slot
//! that holds an open request until the page is listening.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use prism_core::model::{HistoryStatus, OpenPullRequest, SyncStatus};
use prism_core::outlet::{Notice, Outlet, Shortlist};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime, State};

use crate::badge;
use crate::notifications::Notifier;
use crate::tray::Tray;
use crate::window;
use crate::window::{Hider, InitialShow};

pub(crate) const INBOX_CHANGED: &str = "inbox-changed";
pub(crate) const SYNC_CHANGED: &str = "sync-changed";
pub(crate) const HISTORY_CHANGED: &str = "history-changed";
pub(crate) const OPEN_PULL_REQUEST: &str = "open-pull-request";

/// How long to wait for the icon in the notification area to appear before
/// opening the window.
pub const ICON_CHECK_DELAY: Duration = Duration::from_secs(20);

#[derive(Serialize, Clone)]
struct InboxChanged {
    revision: i64,
}

#[derive(Default)]
struct OpenSlot {
    listening: bool,
    pending: Option<OpenPullRequest>,
}

type Callback = Arc<dyn Fn() + Send + Sync>;

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CloseAction {
    Hide,
    End,
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn close_action(tray_visible: bool) -> CloseAction {
    if tray_visible {
        CloseAction::Hide
    } else {
        CloseAction::End
    }
}

pub struct Desktop<R: Runtime> {
    app: AppHandle<R>,
    focused: AtomicBool,
    open: Mutex<OpenSlot>,
    notifier: Arc<dyn Notifier>,
    tray: Arc<dyn Tray>,
    initial_show: Arc<InitialShow>,
    hider: Arc<Hider>,
    on_focus: OnceLock<Callback>,
    on_hidden: OnceLock<Callback>,
}

impl<R: Runtime> Desktop<R> {
    pub fn new(
        app: AppHandle<R>,
        notifier: Arc<dyn Notifier>,
        tray: Arc<dyn Tray>,
        initial_show: Arc<InitialShow>,
    ) -> Self {
        Self {
            app,
            focused: AtomicBool::new(false),
            open: Mutex::new(OpenSlot::default()),
            notifier,
            tray,
            initial_show,
            hider: Arc::new(Hider::new()),
            on_focus: OnceLock::new(),
            on_hidden: OnceLock::new(),
        }
    }

    /// The function called when the window gains focus. Set once the sync can
    /// be told to look for changes.
    pub fn set_on_focus(&self, callback: impl Fn() + Send + Sync + 'static) {
        let _ = self.on_focus.set(Arc::new(callback));
    }

    /// The function called when the window is hidden. Set once PRism can be
    /// told that closing the window doesn't end it.
    pub fn set_on_hidden(&self, callback: impl Fn() + Send + Sync + 'static) {
        let _ = self.on_hidden.set(Arc::new(callback));
    }

    pub fn on_window_event(&self, event: &tauri::WindowEvent) {
        if let tauri::WindowEvent::Focused(focused) = event {
            let was_focused = self.focused.swap(*focused, Ordering::SeqCst);
            if *focused
                && !was_focused
                && let Some(callback) = self.on_focus.get()
            {
                callback();
            }
        }
    }

    /// Brings the window forward and either keeps the open request for the
    /// page's first `page_ready` or sends it now.
    pub fn open(&self, request: Option<OpenPullRequest>) {
        self.hider.forget_close();
        window::bring_to_front(&self.app, &self.initial_show);
        let Some(request) = request else {
            return;
        };
        let to_send = {
            let mut slot = self.lock_open();
            if slot.listening {
                Some(request)
            } else {
                slot.pending = Some(request);
                None
            }
        };
        if let Some(request) = to_send {
            self.emit(OPEN_PULL_REQUEST, request);
        }
    }

    /// Whether the window has the focus, or gets it as soon as its page is
    /// ready. After a start, GitHub can answer before that.
    pub fn has_or_gets_focus(&self) -> bool {
        self.focused.load(Ordering::SeqCst) || self.initial_show.is_coming()
    }

    fn take_open_request(&self) -> Option<OpenPullRequest> {
        let mut slot = self.lock_open();
        slot.listening = true;
        slot.pending.take()
    }

    /// Shows the window now that the page has its first content, then answers
    /// with the request that waited for the page to listen.
    pub fn page_ready(&self) -> Option<OpenPullRequest> {
        self.initial_show.page_is_ready(&self.app);
        self.take_open_request()
    }

    /// Hides the window when the icon can open PRism again, and on Windows and
    /// Linux ends PRism when it cannot. On macOS closing always hides.
    pub fn close(self: &Arc<Self>) {
        #[cfg(target_os = "macos")]
        self.hide();
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            let desktop = Arc::clone(self);
            std::thread::spawn(move || match close_action(desktop.tray.is_visible()) {
                CloseAction::Hide => desktop.hide_on_main_thread(),
                CloseAction::End => desktop.app.exit(0),
            });
        }
    }

    /// Looks again for the icon after the panel had time to start, and opens
    /// the window if there is still no icon to open PRism with. GNOME without
    /// an extension shows no icons at all.
    pub async fn check_icon_after(self: Arc<Self>, delay: Duration) {
        tokio::time::sleep(delay).await;
        if self.initial_show.is_shown() {
            return;
        }
        let tray = Arc::clone(&self.tray);
        let visible = match tokio::task::spawn_blocking(move || tray.is_visible()).await {
            Ok(visible) => visible,
            Err(err) => {
                tracing::warn!(%err, "couldn't ask whether the icon is visible");
                true
            }
        };
        if !visible && !self.initial_show.is_shown() {
            self.open(None);
        }
    }

    /// Watches the window for leaving full screen, once.
    #[cfg(target_os = "macos")]
    pub fn watch_full_screen_exit(&self, window: &tauri::WebviewWindow<R>) {
        self.hider.watch_full_screen_exit(window);
    }

    fn hide(&self) {
        self.hider.hide(&self.app);
        self.focused.store(false, Ordering::SeqCst);
        if let Some(callback) = self.on_hidden.get() {
            callback();
        }
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    fn hide_on_main_thread(self: &Arc<Self>) {
        let desktop = Arc::clone(self);
        if let Err(err) = self.app.run_on_main_thread(move || desktop.hide()) {
            tracing::warn!(%err, "couldn't ask the main thread to hide the main window");
        }
    }

    fn lock_open(&self) -> std::sync::MutexGuard<'_, OpenSlot> {
        self.open
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) {
        if let Err(err) = self.app.emit(event, payload) {
            tracing::warn!(event, %err, "couldn't send an event to the window");
        }
    }
}

impl<R: Runtime> Outlet for Desktop<R> {
    fn inbox_changed(&self, revision: i64, new_count: i64, shortlist: Option<&Shortlist>) {
        self.emit(INBOX_CHANGED, InboxChanged { revision });
        badge::update_badge(&self.app, new_count);
        self.tray.show_list(shortlist);
    }

    fn sync_changed(&self, statuses: &[SyncStatus]) {
        self.emit(SYNC_CHANGED, statuses);
        self.tray.show_problems(statuses);
    }

    fn history_changed(&self, statuses: &[HistoryStatus]) {
        self.emit(HISTORY_CHANGED, statuses);
    }

    fn notify(&self, notices: &[Notice]) {
        if self.has_or_gets_focus() {
            return;
        }
        for notice in notices {
            self.notifier.show(notice);
        }
    }
}

#[tauri::command]
pub fn page_ready<R: Runtime>(
    _app: AppHandle<R>,
    desktop: State<'_, Arc<Desktop<R>>>,
) -> Option<OpenPullRequest> {
    desktop.page_ready()
}

#[cfg(test)]
mod tests;
