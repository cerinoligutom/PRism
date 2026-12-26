//! The window-side [`Outlet`]: events for the page, notifications, the number on
//! the app icon and the icon in the menu bar, focus tracking, and the slot that
//! holds an open request until the page is listening.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use prism_core::model::{HistoryStatus, OpenPullRequest, SyncStatus};
use prism_core::outlet::{Notice, Outlet, Shortlist};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime, State};

use crate::badge;
use crate::notifications::Notifier;
use crate::tray::Tray;
use crate::window;
use crate::window::InitialShow;

pub(crate) const INBOX_CHANGED: &str = "inbox-changed";
pub(crate) const SYNC_CHANGED: &str = "sync-changed";
pub(crate) const HISTORY_CHANGED: &str = "history-changed";
pub(crate) const OPEN_PULL_REQUEST: &str = "open-pull-request";

#[derive(Serialize, Clone)]
struct InboxChanged {
    revision: i64,
}

#[derive(Default)]
struct OpenSlot {
    listening: bool,
    pending: Option<OpenPullRequest>,
}

type FocusCallback = Arc<dyn Fn() + Send + Sync>;

pub struct Desktop<R: Runtime> {
    app: AppHandle<R>,
    focused: AtomicBool,
    open: Mutex<OpenSlot>,
    notifier: Arc<dyn Notifier>,
    tray: Arc<dyn Tray>,
    initial_show: Arc<InitialShow>,
    on_focus: OnceLock<FocusCallback>,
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
            on_focus: OnceLock::new(),
        }
    }

    /// The function called when the window gains focus. Set once the sync can
    /// be told to look for changes.
    pub fn set_on_focus(&self, callback: impl Fn() + Send + Sync + 'static) {
        let _ = self.on_focus.set(Arc::new(callback));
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

    fn take_open_request(&self) -> Option<OpenPullRequest> {
        let mut slot = self.lock_open();
        slot.listening = true;
        slot.pending.take()
    }

    /// Shows the window now that the page has its first content, then answers
    /// with the request that waited for the page to listen.
    pub fn page_ready(&self) -> Option<OpenPullRequest> {
        self.initial_show.show(&self.app);
        self.take_open_request()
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
        if self.focused.load(Ordering::SeqCst) {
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
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use prism_core::model::{PullRequestKey, SyncPhase};
    use tauri::Listener;
    use tauri::test::{MockRuntime, mock_app};

    use super::*;
    use crate::notifications::Notifier;
    use crate::updates::UPDATE_AVAILABLE;

    #[derive(Default)]
    struct RecordingNotifier {
        notices: Mutex<Vec<Notice>>,
    }

    impl Notifier for RecordingNotifier {
        fn show(&self, notice: &Notice) {
            self.notices.lock().unwrap().push(notice.clone());
        }
    }

    #[derive(Default)]
    struct RecordingTray {
        lists: Mutex<Vec<Option<Shortlist>>>,
        problems: Mutex<Vec<Vec<SyncStatus>>>,
    }

    impl Tray for RecordingTray {
        fn show_list(&self, shortlist: Option<&Shortlist>) {
            self.lists.lock().unwrap().push(shortlist.cloned());
        }

        fn show_problems(&self, statuses: &[SyncStatus]) {
            self.problems.lock().unwrap().push(statuses.to_vec());
        }

        fn is_visible(&self) -> bool {
            true
        }
    }

    fn request(id: &str) -> OpenPullRequest {
        OpenPullRequest {
            pull_request: PullRequestKey {
                account_id: 1,
                id: id.into(),
            },
            ask: None,
        }
    }

    fn capture(
        app: &AppHandle<MockRuntime>,
        event: &'static str,
    ) -> Arc<Mutex<Vec<serde_json::Value>>> {
        let payloads = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&payloads);
        app.listen(event, move |event| {
            sink.lock()
                .unwrap()
                .push(serde_json::from_str(event.payload()).unwrap());
        });
        payloads
    }

    fn desktop(app: &AppHandle<MockRuntime>) -> Desktop<MockRuntime> {
        Desktop::new(
            app.clone(),
            Arc::new(RecordingNotifier::default()),
            Arc::new(RecordingTray::default()),
            Arc::new(InitialShow::new()),
        )
    }

    #[test]
    fn inbox_changed_sends_only_the_revision() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), INBOX_CHANGED);

        desktop.inbox_changed(7, 3, None);

        assert_eq!(
            *events.lock().unwrap(),
            vec![serde_json::json!({ "revision": 7 })]
        );
    }

    #[test]
    fn the_icon_in_the_menu_bar_gets_the_list_and_the_problems() {
        let app = mock_app();
        let tray = Arc::new(RecordingTray::default());
        let desktop = Desktop::new(
            app.handle().clone(),
            Arc::new(RecordingNotifier::default()),
            tray.clone(),
            Arc::new(InitialShow::new()),
        );

        desktop.inbox_changed(1, 0, Some(&Shortlist::default()));
        desktop.inbox_changed(2, 0, None);
        desktop.sync_changed(&[]);

        assert_eq!(
            *tray.lists.lock().unwrap(),
            vec![Some(Shortlist::default()), None]
        );
        assert_eq!(*tray.problems.lock().unwrap(), vec![Vec::new()]);
    }

    #[test]
    fn sync_changed_sends_the_status_list() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), SYNC_CHANGED);
        let statuses = vec![SyncStatus {
            account_id: 1,
            phase: SyncPhase::Waiting,
            last_synced_at: None,
            next_sync_at: None,
            progress: None,
            problem: None,
            unreadable: Vec::new(),
            budget: None,
        }];

        desktop.sync_changed(&statuses);

        assert_eq!(
            *events.lock().unwrap(),
            vec![serde_json::to_value(&statuses).unwrap()]
        );
    }

    #[test]
    fn history_changed_sends_the_status_list() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), HISTORY_CHANGED);
        let statuses = vec![HistoryStatus {
            account_id: 1,
            known_since: Some(100),
            refreshed_at: Some(200),
            progress: None,
            problem: None,
        }];

        desktop.history_changed(&statuses);

        assert_eq!(
            *events.lock().unwrap(),
            vec![serde_json::to_value(&statuses).unwrap()]
        );
    }

    #[test]
    fn an_open_request_before_the_first_take_keeps_the_last_one() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), OPEN_PULL_REQUEST);

        desktop.open(Some(request("first")));
        desktop.open(Some(request("last")));
        assert!(events.lock().unwrap().is_empty());

        assert_eq!(desktop.take_open_request(), Some(request("last")));
        assert_eq!(desktop.take_open_request(), None);
        assert_eq!(desktop.take_open_request(), None);
        assert!(events.lock().unwrap().is_empty());
    }

    #[test]
    fn an_open_request_after_the_first_take_is_sent_every_time() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), OPEN_PULL_REQUEST);

        assert_eq!(desktop.take_open_request(), None);
        desktop.open(Some(request("one")));
        desktop.open(Some(request("two")));

        assert_eq!(
            *events.lock().unwrap(),
            vec![
                serde_json::to_value(request("one")).unwrap(),
                serde_json::to_value(request("two")).unwrap(),
            ]
        );
        assert_eq!(desktop.take_open_request(), None);
    }

    #[test]
    fn page_ready_shows_the_window_and_gives_the_waiting_request_once() {
        let app = mock_app();
        let _window = tauri::WebviewWindowBuilder::new(
            &app,
            crate::window::MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap();
        let show = Arc::new(InitialShow::new());
        let desktop = Desktop::new(
            app.handle().clone(),
            Arc::new(RecordingNotifier::default()),
            Arc::new(RecordingTray::default()),
            Arc::clone(&show),
        );
        let events = capture(app.handle(), OPEN_PULL_REQUEST);

        desktop.open(Some(request("waiting")));
        assert!(!show.is_shown());
        assert!(events.lock().unwrap().is_empty());

        assert_eq!(desktop.page_ready(), Some(request("waiting")));
        assert!(show.is_shown());
        assert_eq!(desktop.page_ready(), None);
        assert_eq!(desktop.page_ready(), None);
        assert!(events.lock().unwrap().is_empty());

        desktop.open(Some(request("later")));
        assert_eq!(
            *events.lock().unwrap(),
            vec![serde_json::to_value(request("later")).unwrap()]
        );
    }

    #[test]
    fn opening_without_a_request_only_brings_the_window_forward() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let events = capture(app.handle(), OPEN_PULL_REQUEST);

        desktop.open(None);
        assert_eq!(desktop.take_open_request(), None);
        desktop.open(None);

        assert!(events.lock().unwrap().is_empty());
    }

    #[test]
    fn the_focus_callback_runs_when_focus_is_gained() {
        let app = mock_app();
        let desktop = desktop(app.handle());
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        desktop.set_on_focus(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });

        desktop.on_window_event(&tauri::WindowEvent::Focused(true));
        desktop.on_window_event(&tauri::WindowEvent::Focused(true));
        desktop.on_window_event(&tauri::WindowEvent::Focused(false));
        desktop.on_window_event(&tauri::WindowEvent::Focused(true));

        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn opening_works_from_another_thread() {
        let app = mock_app();
        let desktop = Arc::new(desktop(app.handle()));
        let events = capture(app.handle(), OPEN_PULL_REQUEST);
        desktop.take_open_request();

        let from_thread = Arc::clone(&desktop);
        std::thread::spawn(move || from_thread.open(Some(request("thread"))))
            .join()
            .unwrap();

        assert_eq!(
            *events.lock().unwrap(),
            vec![serde_json::to_value(request("thread")).unwrap()]
        );
    }

    fn notice(title: &str) -> Notice {
        Notice {
            title: title.into(),
            body: "acme/web #1".into(),
            opens: None,
        }
    }

    #[test]
    fn notifications_are_shown_only_while_the_window_is_not_focused() {
        let app = mock_app();
        let notifier = Arc::new(RecordingNotifier::default());
        let desktop = Desktop::new(
            app.handle().clone(),
            notifier.clone(),
            Arc::new(RecordingTray::default()),
            Arc::new(InitialShow::new()),
        );

        desktop.notify(&[notice("one"), notice("two")]);
        assert_eq!(notifier.notices.lock().unwrap().len(), 2);

        desktop.on_window_event(&tauri::WindowEvent::Focused(true));
        desktop.notify(&[notice("three")]);
        assert_eq!(notifier.notices.lock().unwrap().len(), 2);

        desktop.on_window_event(&tauri::WindowEvent::Focused(false));
        desktop.notify(&[notice("four")]);
        assert_eq!(notifier.notices.lock().unwrap().len(), 3);
    }

    #[test]
    fn the_events_match_the_backend_contract() {
        let source = include_str!("../../src/api/backend.ts");
        let lines: Vec<&str> = source.lines().collect();
        let start = lines
            .iter()
            .position(|line| {
                line.trim_start()
                    .starts_with("export interface BackendEvents")
            })
            .expect("BackendEvents is declared");
        let block: Vec<&str> = lines[start + 1..]
            .iter()
            .take_while(|line| line.trim() != "}")
            .copied()
            .collect();
        let names: Vec<String> = block
            .iter()
            .filter_map(|line| {
                line.trim()
                    .strip_prefix('"')
                    .and_then(|rest| rest.split('"').next())
                    .map(str::to_string)
            })
            .collect();

        assert_eq!(
            names,
            vec![
                INBOX_CHANGED.to_string(),
                SYNC_CHANGED.to_string(),
                HISTORY_CHANGED.to_string(),
                OPEN_PULL_REQUEST.to_string(),
                UPDATE_AVAILABLE.to_string(),
            ]
        );
        let block = block
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(block.contains("\"inbox-changed\": { readonly revision: number };"));
        assert!(block.contains("\"sync-changed\": readonly SyncStatus[];"));
        assert!(block.contains("\"history-changed\": readonly HistoryStatus[];"));
        assert!(block.contains("\"open-pull-request\": OpenPullRequest;"));
        assert!(block.contains("\"update-available\": Update;"));
    }
}
