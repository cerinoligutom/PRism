use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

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

struct IconTray {
    visible: bool,
    asks: AtomicUsize,
}

impl IconTray {
    fn new(visible: bool) -> Self {
        Self {
            visible,
            asks: AtomicUsize::new(0),
        }
    }

    fn asks(&self) -> usize {
        self.asks.load(Ordering::SeqCst)
    }
}

impl Tray for IconTray {
    fn show_list(&self, _shortlist: Option<&Shortlist>) {}

    fn show_problems(&self, _statuses: &[SyncStatus]) {}

    fn is_visible(&self) -> bool {
        self.asks.fetch_add(1, Ordering::SeqCst);
        self.visible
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

fn main_window(app: &tauri::App<MockRuntime>) -> tauri::WebviewWindow<MockRuntime> {
    tauri::WebviewWindowBuilder::new(
        app,
        crate::window::MAIN_WINDOW,
        tauri::WebviewUrl::App("index.html".into()),
    )
    .build()
    .unwrap()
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
    let _window = main_window(&app);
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
fn no_notification_is_shown_while_the_window_waits_for_its_page() {
    let app = mock_app();
    let _window = main_window(&app);
    let notifier = Arc::new(RecordingNotifier::default());
    let show = Arc::new(InitialShow::new());
    let desktop = Desktop::new(
        app.handle().clone(),
        notifier.clone(),
        Arc::new(RecordingTray::default()),
        Arc::clone(&show),
    );

    show.want(app.handle());
    desktop.notify(&[notice("while the page loads")]);
    assert!(notifier.notices.lock().unwrap().is_empty());

    show.page_is_ready(app.handle());
    desktop.notify(&[notice("without the focus")]);
    assert_eq!(notifier.notices.lock().unwrap().len(), 1);
}

#[test]
fn closing_hides_and_notifications_are_shown_again() {
    let app = mock_app();
    let notifier = Arc::new(RecordingNotifier::default());
    let desktop = Arc::new(Desktop::new(
        app.handle().clone(),
        notifier.clone(),
        Arc::new(IconTray::new(true)),
        Arc::new(InitialShow::new()),
    ));
    desktop.on_window_event(&tauri::WindowEvent::Focused(true));
    desktop.notify(&[notice("while focused")]);
    assert!(notifier.notices.lock().unwrap().is_empty());

    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let (hidden, ran) = mpsc::channel();
    desktop.set_on_hidden(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        let _ = hidden.send(());
    });

    desktop.close();
    ran.recv_timeout(Duration::from_secs(2))
        .expect("the window was hidden");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    desktop.notify(&[notice("after closing")]);
    assert_eq!(notifier.notices.lock().unwrap().len(), 1);
}

#[cfg(target_os = "macos")]
#[test]
fn closing_hides_on_macos_even_without_an_icon() {
    let app = mock_app();
    let desktop = Arc::new(Desktop::new(
        app.handle().clone(),
        Arc::new(RecordingNotifier::default()),
        Arc::new(IconTray::new(false)),
        Arc::new(InitialShow::new()),
    ));
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    desktop.set_on_hidden(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });

    desktop.close();

    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn closing_hides_with_an_icon_and_ends_prism_without_one() {
    assert_eq!(close_action(true), CloseAction::Hide);
    assert_eq!(close_action(false), CloseAction::End);
}

#[tokio::test(start_paused = true)]
async fn after_twenty_seconds_the_window_opens_without_a_visible_icon() {
    let app = mock_app();
    let _window = main_window(&app);
    let show = Arc::new(InitialShow::new());
    let desktop = Arc::new(Desktop::new(
        app.handle().clone(),
        Arc::new(RecordingNotifier::default()),
        Arc::new(IconTray::new(false)),
        Arc::clone(&show),
    ));
    desktop.page_ready();
    assert!(!show.is_shown());

    let task = tokio::spawn(Arc::clone(&desktop).check_icon_after(ICON_CHECK_DELAY));
    tokio::time::advance(Duration::from_millis(19_999)).await;
    tokio::task::yield_now().await;
    assert!(!show.is_shown());

    tokio::time::advance(Duration::from_millis(1)).await;
    task.await.unwrap();
    assert!(show.is_shown());
}

#[tokio::test(start_paused = true)]
async fn after_twenty_seconds_the_window_stays_hidden_with_a_visible_icon() {
    let app = mock_app();
    let _window = main_window(&app);
    let show = Arc::new(InitialShow::new());
    let desktop = Arc::new(Desktop::new(
        app.handle().clone(),
        Arc::new(RecordingNotifier::default()),
        Arc::new(IconTray::new(true)),
        Arc::clone(&show),
    ));
    desktop.page_ready();

    let task = tokio::spawn(Arc::clone(&desktop).check_icon_after(ICON_CHECK_DELAY));
    tokio::time::advance(ICON_CHECK_DELAY).await;
    task.await.unwrap();

    assert!(!show.is_shown());
}

#[tokio::test(start_paused = true)]
async fn after_twenty_seconds_the_window_does_not_check_when_it_was_shown() {
    let app = mock_app();
    let _window = main_window(&app);
    let show = Arc::new(InitialShow::new());
    let tray = Arc::new(IconTray::new(false));
    let desktop = Arc::new(Desktop::new(
        app.handle().clone(),
        Arc::new(RecordingNotifier::default()),
        Arc::clone(&tray) as Arc<dyn Tray>,
        Arc::clone(&show),
    ));
    desktop.page_ready();
    show.want(app.handle());
    assert!(show.is_shown());

    let task = tokio::spawn(Arc::clone(&desktop).check_icon_after(ICON_CHECK_DELAY));
    tokio::time::advance(ICON_CHECK_DELAY).await;
    task.await.unwrap();

    assert!(show.is_shown());
    assert_eq!(tray.asks(), 0);
}

#[test]
fn the_events_match_the_backend_contract() {
    let source = include_str!("../../../src/api/backend.ts");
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
