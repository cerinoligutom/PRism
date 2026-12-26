//! The icon in the menu bar: how many pull requests have something new for you,
//! and a menu that lists them. On Windows and Linux it's in the notification
//! area.

mod content;
mod native;

use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use prism_core::model::{OpenPullRequest, SyncStatus};
use prism_core::outlet::Shortlist;
use tauri::{AppHandle, Runtime};

use content::{Content, System};
use native::Native;

const TRAY_ID: &str = "prism";
const RETRY_DELAY: Duration = Duration::from_millis(500);
/// How long a new icon on Linux keeps its first menu. GNOME reads the menu when
/// the icon appears, and shows rows without words if it changes meanwhile.
const FIRST_MENU_STAYS: Duration = Duration::from_secs(3);

/// What someone chose, in the menu or by clicking the icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// `None` opens the window where it was.
    Open(Option<OpenPullRequest>),
    SyncNow,
    Quit,
}

pub(super) type ChoiceHandler = Arc<dyn Fn(Choice) + Send + Sync>;

/// A trait, so that tests don't put an icon on anyone's screen.
///
/// The first two are called while the core holds a lock, so they return quickly
/// and never wait for the main thread.
pub trait Tray: Send + Sync {
    /// Shows the icon with this list. `None` takes the icon away.
    fn show_list(&self, shortlist: Option<&Shortlist>);
    /// Says in the menu why PRism can't look for changes.
    fn show_problems(&self, statuses: &[SyncStatus]);
    /// Whether someone can see the icon, and so open and end PRism without its
    /// window. This may wait for an answer from the desktop.
    fn is_visible(&self) -> bool;
}

/// The icon and its menu, behind something tests can record.
trait Surface: Send + Sync {
    /// Puts the icon on the screen.
    fn create(&self, content: &Content) -> Result<(), String>;
    /// Changes the parts of `next` that differ from `previous`.
    fn update(&self, previous: Option<&Content>, next: &Content) -> Result<(), String>;
    /// Takes the icon away.
    fn remove(&self);
    /// Whether one of PRism's menus is open right now.
    fn menu_is_open(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Done,
    Wait,
}

#[derive(Default)]
struct State {
    list: Option<Shortlist>,
    statuses: Vec<SyncStatus>,
    shown: Option<Content>,
    tray: Option<Instant>,
    requested: bool,
}

impl State {
    fn request(&mut self) -> bool {
        if self.requested {
            false
        } else {
            self.requested = true;
            true
        }
    }

    fn desired(&self, system: System) -> Option<Content> {
        self.list
            .as_ref()
            .map(|list| content::build(list, &self.statuses, system))
    }

    fn unchanged(&self, desired: Option<&Content>) -> bool {
        match (desired, self.tray.is_some()) {
            (None, false) => true,
            (Some(content), true) => self.shown.as_ref() == Some(content),
            _ => false,
        }
    }

    fn keeps_its_first_menu(&self, system: System) -> bool {
        system == System::Linux
            && self
                .tray
                .is_some_and(|made| made.elapsed() < FIRST_MENU_STAYS)
    }
}

struct Engine {
    state: Mutex<State>,
    surface: Arc<dyn Surface>,
}

impl Engine {
    fn new(surface: Arc<dyn Surface>) -> Self {
        Self {
            state: Mutex::new(State::default()),
            surface,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn note_list(&self, shortlist: Option<&Shortlist>) -> bool {
        let mut state = self.lock();
        state.list = shortlist.cloned();
        state.request()
    }

    fn note_problems(&self, statuses: &[SyncStatus]) -> bool {
        let mut state = self.lock();
        state.statuses = statuses.to_vec();
        state.request()
    }

    fn release_request(&self) {
        self.lock().requested = false;
    }

    fn tray_is_visible(&self) -> bool {
        let state = self.lock();
        state.tray.is_some() && state.shown.is_some()
    }

    fn update(&self, system: System) -> Outcome {
        loop {
            let (desired, shown, tray) = {
                let mut state = self.lock();
                if !state.requested {
                    return Outcome::Done;
                }
                let desired = state.desired(system);
                if state.unchanged(desired.as_ref()) {
                    state.requested = false;
                    return Outcome::Done;
                }
                if state.keeps_its_first_menu(system) {
                    return Outcome::Wait;
                }
                (desired, state.shown.clone(), state.tray)
            };
            if self.surface.menu_is_open() {
                return Outcome::Wait;
            }
            match desired {
                None => {
                    self.surface.remove();
                    let mut state = self.lock();
                    state.tray = None;
                    state.shown = None;
                }
                Some(next) => {
                    if tray.is_none()
                        && let Err(err) = self.surface.create(&next)
                    {
                        tracing::warn!(%err, "couldn't put the icon in the menu bar");
                        self.release_request();
                        return Outcome::Done;
                    }
                    if tray.is_none() {
                        self.lock().tray = Some(Instant::now());
                    }
                    let previous = if tray.is_some() { shown.as_ref() } else { None };
                    if let Err(err) = self.surface.update(previous, &next) {
                        tracing::warn!(%err, "couldn't update the icon in the menu bar");
                        self.release_request();
                        return Outcome::Done;
                    }
                    self.lock().shown = Some(next);
                }
            }
        }
    }
}

/// The real one.
pub struct SystemTray<R: Runtime> {
    app: AppHandle<R>,
    engine: Arc<Engine>,
    choices: Arc<OnceLock<ChoiceHandler>>,
}

impl<R: Runtime> SystemTray<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        let choices = Arc::new(OnceLock::new());
        let native = Arc::new(Native::new(app.clone(), Arc::clone(&choices)));
        Self {
            app,
            engine: Arc::new(Engine::new(native)),
            choices,
        }
    }

    /// Calls `on_choice` on the main thread for everything someone chooses.
    pub fn listen(&self, on_choice: impl Fn(Choice) + Send + Sync + 'static) {
        #[cfg(target_os = "macos")]
        native::watch_menu_choices();
        let handler: ChoiceHandler = Arc::new(on_choice);
        if self.choices.set(Arc::clone(&handler)).is_err() {
            tracing::warn!("the icon in the menu bar was already listening for choices");
        }
        self.app.on_menu_event(move |app, event| {
            if let Some(choice) = content::choice_from_id(event.id().0.as_str()) {
                deliver(app, &handler, choice);
            }
        });
    }

    fn request_update(&self) {
        let engine = Arc::clone(&self.engine);
        let app = self.app.clone();
        let asked = self.app.run_on_main_thread(move || run_update(engine, app));
        if let Err(err) = asked {
            tracing::warn!(%err, "couldn't ask to update the icon in the menu bar");
            self.engine.release_request();
        }
    }
}

fn run_update<R: Runtime>(engine: Arc<Engine>, app: AppHandle<R>) {
    if engine.update(System::current()) == Outcome::Wait {
        wait_and_retry(engine, app);
    }
}

fn wait_and_retry<R: Runtime>(engine: Arc<Engine>, app: AppHandle<R>) {
    std::thread::spawn(move || {
        std::thread::sleep(RETRY_DELAY);
        let retrying = Arc::clone(&engine);
        let next_app = app.clone();
        let asked = app.run_on_main_thread(move || run_update(retrying, next_app));
        if let Err(err) = asked {
            tracing::warn!(%err, "couldn't try to update the icon in the menu bar");
            engine.release_request();
        }
    });
}

pub(super) fn deliver<R: Runtime>(app: &AppHandle<R>, handler: &ChoiceHandler, choice: Choice) {
    let handler = Arc::clone(handler);
    if let Err(err) = app.run_on_main_thread(move || handler(choice)) {
        tracing::warn!(%err, "couldn't hand over a choice from the icon in the menu bar");
    }
}

impl<R: Runtime> Tray for SystemTray<R> {
    fn show_list(&self, shortlist: Option<&Shortlist>) {
        if self.engine.note_list(shortlist) {
            self.request_update();
        }
    }

    fn show_problems(&self, statuses: &[SyncStatus]) {
        if self.engine.note_problems(statuses) {
            self.request_update();
        }
    }

    fn is_visible(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.engine.tray_is_visible() && native::status_notifier_host_registered()
        }
        #[cfg(not(target_os = "linux"))]
        {
            self.engine.tray_is_visible()
        }
    }
}

#[cfg(test)]
pub struct NoTray;

#[cfg(test)]
impl Tray for NoTray {
    fn show_list(&self, _shortlist: Option<&Shortlist>) {}
    fn show_problems(&self, _statuses: &[SyncStatus]) {}
    fn is_visible(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use prism_core::outlet::{ShortlistItem, Shortlisted};

    use super::*;

    #[derive(Default)]
    struct FakeSurface {
        creates: AtomicUsize,
        updates: AtomicUsize,
        removes: AtomicUsize,
        open: AtomicBool,
        fail_create: AtomicBool,
        fail_update: AtomicBool,
        last_previous: Mutex<Option<Option<Content>>>,
        last_next: Mutex<Option<Content>>,
    }

    impl FakeSurface {
        fn creates(&self) -> usize {
            self.creates.load(Ordering::SeqCst)
        }

        fn updates(&self) -> usize {
            self.updates.load(Ordering::SeqCst)
        }

        fn removes(&self) -> usize {
            self.removes.load(Ordering::SeqCst)
        }
    }

    impl Surface for FakeSurface {
        fn create(&self, _content: &Content) -> Result<(), String> {
            if self.fail_create.load(Ordering::SeqCst) {
                return Err("no icon".to_string());
            }
            self.creates.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }

        fn update(&self, previous: Option<&Content>, next: &Content) -> Result<(), String> {
            if self.fail_update.load(Ordering::SeqCst) {
                return Err("no change".to_string());
            }
            self.updates.fetch_add(1, Ordering::SeqCst);
            *self.last_previous.lock().unwrap() = Some(previous.cloned());
            *self.last_next.lock().unwrap() = Some(next.clone());
            Ok(())
        }

        fn remove(&self) {
            self.removes.fetch_add(1, Ordering::SeqCst);
        }

        fn menu_is_open(&self) -> bool {
            self.open.load(Ordering::SeqCst)
        }
    }

    fn sample() -> Shortlist {
        Shortlist {
            new: Shortlisted {
                items: vec![ShortlistItem {
                    title: "Fix the token refresh".to_string(),
                    reason: "ada replied in auth.rs:42".to_string(),
                    place: "acme/web #482".to_string(),
                    kind: prism_core::model::AskKind::Reply,
                    opens: OpenPullRequest {
                        pull_request: prism_core::model::PullRequestKey {
                            account_id: 1,
                            id: "PR_1".to_string(),
                        },
                        ask: None,
                    },
                }],
                more: 0,
            },
            waiting: Shortlisted::default(),
        }
    }

    fn engine() -> (Arc<Engine>, Arc<FakeSurface>) {
        let surface = Arc::new(FakeSurface::default());
        let engine = Arc::new(Engine::new(surface.clone()));
        (engine, surface)
    }

    #[test]
    fn many_calls_ask_for_one_update() {
        let (engine, _) = engine();
        let list = sample();

        assert!(engine.note_list(Some(&list)));
        for _ in 0..20 {
            assert!(!engine.note_list(Some(&list)));
            assert!(!engine.note_problems(&[]));
        }
        assert_eq!(engine.update(System::Linux), Outcome::Done);
        assert!(engine.note_list(Some(&list)));
        assert!(!engine.note_list(Some(&list)));
    }

    #[test]
    fn the_same_content_asks_for_nothing_on_the_icon() {
        let (engine, surface) = engine();
        let list = sample();

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.creates(), 1);
        assert_eq!(surface.updates(), 1);

        for _ in 0..5 {
            assert!(engine.note_list(Some(&list)));
            assert_eq!(engine.update(System::Windows), Outcome::Done);
        }
        assert_eq!(surface.creates(), 1);
        assert_eq!(surface.updates(), 1);
    }

    #[test]
    fn none_takes_the_icon_away() {
        let (engine, surface) = engine();
        let list = sample();

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.tray_is_visible());

        assert!(engine.note_list(None));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(!engine.tray_is_visible());
        assert_eq!(surface.removes(), 1);

        assert!(engine.note_list(None));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.removes(), 1);
    }

    #[test]
    fn nothing_appears_before_the_first_list() {
        let (engine, surface) = engine();

        assert!(engine.note_problems(&[]));
        assert_eq!(engine.update(System::Linux), Outcome::Done);

        assert_eq!(surface.creates(), 0);
        assert_eq!(surface.updates(), 0);
        assert_eq!(surface.removes(), 0);
        assert!(!engine.tray_is_visible());
    }

    #[test]
    fn an_open_menu_waits_and_tries_again() {
        let (engine, surface) = engine();
        let list = sample();
        surface.open.store(true, Ordering::SeqCst);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Wait);
        assert_eq!(surface.creates(), 0);

        surface.open.store(false, Ordering::SeqCst);
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.creates(), 1);
        assert_eq!(surface.updates(), 1);
    }

    #[test]
    fn a_failure_tries_again_on_the_next_call() {
        let (engine, surface) = engine();
        let list = sample();
        surface.fail_create.store(true, Ordering::SeqCst);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(!engine.tray_is_visible());
        assert_eq!(surface.creates(), 0);

        surface.fail_create.store(false, Ordering::SeqCst);
        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.tray_is_visible());
        assert_eq!(surface.creates(), 1);

        surface.fail_update.store(true, Ordering::SeqCst);
        let changed = sample_with_more(4);
        assert!(engine.note_list(Some(&changed)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.updates(), 1);

        surface.fail_update.store(false, Ordering::SeqCst);
        assert!(engine.note_list(Some(&changed)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.updates(), 2);
    }

    #[test]
    fn an_update_only_changes_what_is_different_from_the_shown_content() {
        let (engine, surface) = engine();
        let first = sample();
        let second = sample_with_more(3);

        assert!(engine.note_list(Some(&first)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.note_list(Some(&second)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);

        let previous = surface.last_previous.lock().unwrap().clone();
        let next = surface.last_next.lock().unwrap().clone();
        assert_eq!(previous.flatten().map(|content| content.number), Some(1));
        assert_eq!(next.map(|content| content.number), Some(4));
    }

    #[test]
    fn a_new_linux_icon_waits_before_it_changes() {
        let (engine, surface) = engine();
        let first = sample();
        let second = sample_with_more(3);

        assert!(engine.note_list(Some(&first)));
        assert_eq!(engine.update(System::Linux), Outcome::Done);
        assert_eq!(surface.creates(), 1);
        assert_eq!(surface.updates(), 1);

        assert!(engine.note_list(Some(&second)));
        assert_eq!(engine.update(System::Linux), Outcome::Wait);
        assert_eq!(surface.updates(), 1);

        let old = Instant::now()
            .checked_sub(FIRST_MENU_STAYS)
            .expect("a time in the past");
        engine.lock().tray = Some(old);
        assert_eq!(engine.update(System::Linux), Outcome::Done);
        assert_eq!(surface.updates(), 2);
        let next = surface.last_next.lock().unwrap().clone();
        assert_eq!(next.map(|content| content.number), Some(4));
    }

    #[test]
    fn a_new_windows_icon_changes_at_once() {
        let (engine, surface) = engine();
        let first = sample();
        let second = sample_with_more(3);

        assert!(engine.note_list(Some(&first)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.note_list(Some(&second)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.updates(), 2);
    }

    #[test]
    fn an_icon_that_did_not_take_its_content_is_not_visible() {
        let (engine, surface) = engine();
        let list = sample();
        surface.fail_update.store(true, Ordering::SeqCst);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.lock().tray.is_some());
        assert!(!engine.tray_is_visible());

        surface.fail_update.store(false, Ordering::SeqCst);
        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.tray_is_visible());
    }

    fn sample_with_more(more: usize) -> Shortlist {
        let mut list = sample();
        list.new.more = more;
        list
    }
}
