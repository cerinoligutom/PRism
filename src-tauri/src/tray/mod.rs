//! The icon in the menu bar: how many pull requests have something new for you,
//! and a menu that lists them. On Windows and Linux it's in the notification
//! area.

mod content;
mod icons;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(test)]
mod samples;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::Duration;

use prism_core::clock::{Clock, system_clock};
use prism_core::model::{OpenPullRequest, SyncStatus, Timestamp, TrayRowEnd};
use prism_core::outlet::Shortlist;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};

use self::content::{Content, System};
#[cfg(target_os = "linux")]
use self::linux::Native;
#[cfg(target_os = "macos")]
use self::macos::Native;
#[cfg(target_os = "windows")]
use self::windows::Native;

const TRAY_ID: &str = "prism";
const RETRY_DELAY: Duration = Duration::from_millis(500);
const AGE_UPDATE: Duration = Duration::from_secs(60);

/// What someone chose, in the menu or by clicking the icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    /// `None` opens the window where it was.
    Open(Option<OpenPullRequest>),
    SyncNow,
    Quit,
}

/// A row of a native menu carries its choice as text.
#[cfg(any(target_os = "macos", target_os = "windows", test))]
impl Choice {
    pub fn id(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_id(id: &str) -> Option<Self> {
        serde_json::from_str(id).ok()
    }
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
    /// Whether the menu has to stay as it is for now.
    fn must_wait(&self) -> bool;
    /// How many rows the menu has room for, where it can't scroll.
    fn room(&self) -> Option<usize> {
        None
    }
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
    tray: bool,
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

    fn desired(&self, system: System, now: Timestamp, room: Option<usize>) -> Option<Content> {
        self.list
            .as_ref()
            .map(|list| content::build_with_room(list, &self.statuses, system, now, room))
    }

    fn unchanged(&self, desired: Option<&Content>) -> bool {
        match (desired, self.tray) {
            (None, false) => true,
            (Some(content), true) => self.shown.as_ref() == Some(content),
            _ => false,
        }
    }

    fn shows_ages(&self) -> bool {
        self.list.as_ref().is_some_and(|shortlist| {
            shortlist.look.row_end == TrayRowEnd::Age && !shortlist.look.full_rows
        })
    }
}

struct Engine {
    state: Mutex<State>,
    surface: Arc<dyn Surface>,
    clock: Clock,
}

impl Engine {
    fn new(surface: Arc<dyn Surface>, clock: Clock) -> Self {
        Self {
            state: Mutex::new(State::default()),
            surface,
            clock,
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
        state.tray && state.shown.is_some()
    }

    /// A minute has passed. The menu has to be drawn again only when its rows
    /// end in an age.
    fn minute_passed(&self) -> bool {
        let mut state = self.lock();
        if !state.shows_ages() {
            return false;
        }
        state.request()
    }

    fn update(&self, system: System) -> Outcome {
        loop {
            let room = self.surface.room();
            let (desired, shown, tray) = {
                let mut state = self.lock();
                if !state.requested {
                    return Outcome::Done;
                }
                let desired = state.desired(system, (self.clock)(), room);
                if state.unchanged(desired.as_ref()) {
                    state.requested = false;
                    return Outcome::Done;
                }
                (desired, state.shown.clone(), state.tray)
            };
            if self.surface.must_wait() {
                return Outcome::Wait;
            }
            match desired {
                None => {
                    self.surface.remove();
                    let mut state = self.lock();
                    state.tray = false;
                    state.shown = None;
                }
                Some(next) => {
                    if !tray && let Err(err) = self.surface.create(&next) {
                        tracing::warn!(%err, "couldn't put the icon in the menu bar");
                        self.release_request();
                        return Outcome::Done;
                    }
                    if !tray {
                        self.lock().tray = true;
                    }
                    let previous = if tray { shown.as_ref() } else { None };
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
        let choose = chooser(app.clone(), Arc::clone(&choices));
        let native = Arc::new(Native::new(app.clone(), choose));
        let engine = Arc::new(Engine::new(native, system_clock()));
        start_age_updates(Arc::downgrade(&engine), app.clone());
        Self {
            app,
            engine,
            choices,
        }
    }

    /// Calls `on_choice` on the main thread for everything someone chooses.
    pub fn listen(&self, on_choice: impl Fn(Choice) + Send + Sync + 'static) {
        if self.choices.set(Arc::new(on_choice)).is_err() {
            tracing::warn!("the icon in the menu bar was already listening for choices");
        }
    }

    fn request_update(&self) {
        schedule_update(Arc::clone(&self.engine), self.app.clone());
    }
}

fn schedule_update<R: Runtime>(engine: Arc<Engine>, app: AppHandle<R>) {
    let update_engine = Arc::clone(&engine);
    let update_app = app.clone();
    let asked = app.run_on_main_thread(move || run_update(update_engine, update_app));
    if let Err(err) = asked {
        tracing::warn!(%err, "couldn't ask to update the icon in the menu bar");
        engine.release_request();
    }
}

fn start_age_updates<R: Runtime>(engine: Weak<Engine>, app: AppHandle<R>) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(AGE_UPDATE);
            let Some(engine) = engine.upgrade() else {
                return;
            };
            if engine.minute_passed() {
                schedule_update(engine, app.clone());
            }
        }
    });
}

fn run_update<R: Runtime>(engine: Arc<Engine>, app: AppHandle<R>) {
    if engine.update(System::CURRENT) == Outcome::Wait {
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

/// What a native menu calls for the row someone chose. It never waits for the
/// main thread.
fn chooser<R: Runtime>(app: AppHandle<R>, choices: Arc<OnceLock<ChoiceHandler>>) -> ChoiceHandler {
    Arc::new(move |choice| {
        let Some(handler) = choices.get().cloned() else {
            return;
        };
        if let Err(err) = app.run_on_main_thread(move || handler(choice)) {
            tracing::warn!(%err, "couldn't hand over a choice from the icon in the menu bar");
        }
    })
}

/// The app icon with the number on it, cut out of a strip that has it eleven
/// times: without a number, with 1 to 9, and with `9+`.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn numbered(strip: tauri::image::Image<'static>, count: usize) -> tauri::image::Image<'static> {
    let size = strip.height() as usize;
    let left = count.min(10) * size * 4;
    let stride = size * 11 * 4;
    let rgba = strip
        .rgba()
        .chunks_exact(stride)
        .flat_map(|row| &row[left..left + size * 4])
        .copied()
        .collect();
    tauri::image::Image::new_owned(rgba, size as u32, size as u32)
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
            self.engine.tray_is_visible() && linux::status_notifier_host_registered()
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
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

    use super::samples::shortlist;
    use super::*;

    #[derive(Default)]
    struct FakeSurface {
        creates: AtomicUsize,
        updates: AtomicUsize,
        removes: AtomicUsize,
        wait: AtomicBool,
        fail_create: AtomicBool,
        fail_update: AtomicBool,
        room: Mutex<Option<usize>>,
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

        fn must_wait(&self) -> bool {
            self.wait.load(Ordering::SeqCst)
        }

        fn room(&self) -> Option<usize> {
            *self.room.lock().unwrap()
        }
    }

    fn engine() -> (Arc<Engine>, Arc<FakeSurface>) {
        let surface = Arc::new(FakeSurface::default());
        let engine = Arc::new(Engine::new(surface.clone(), Arc::new(|| samples::NOW)));
        (engine, surface)
    }

    fn aged(mut list: Shortlist, row_end: TrayRowEnd, full_rows: bool) -> Shortlist {
        list.look.row_end = row_end;
        list.look.full_rows = full_rows;
        list
    }

    #[test]
    fn many_calls_ask_for_one_update() {
        let (engine, _) = engine();
        let list = shortlist(1, 0);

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
        let list = shortlist(1, 0);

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
        let list = shortlist(1, 0);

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
    fn a_menu_that_must_wait_is_tried_again() {
        let (engine, surface) = engine();
        let list = shortlist(1, 0);
        surface.wait.store(true, Ordering::SeqCst);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Wait);
        assert_eq!(surface.creates(), 0);

        surface.wait.store(false, Ordering::SeqCst);
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert_eq!(surface.creates(), 1);
        assert_eq!(surface.updates(), 1);
    }

    #[test]
    fn a_failure_tries_again_on_the_next_call() {
        let (engine, surface) = engine();
        let list = shortlist(1, 0);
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
        let changed = shortlist(5, 0);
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
        let first = shortlist(1, 0);
        let second = shortlist(4, 0);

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
    fn an_icon_that_did_not_take_its_content_is_not_visible() {
        let (engine, surface) = engine();
        let list = shortlist(1, 0);
        surface.fail_update.store(true, Ordering::SeqCst);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.lock().tray);
        assert!(!engine.tray_is_visible());

        surface.fail_update.store(false, Ordering::SeqCst);
        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Windows), Outcome::Done);
        assert!(engine.tray_is_visible());
    }

    #[test]
    fn the_picture_is_cut_out_of_the_strip() {
        let strip = tauri::include_image!("icons/tray/numbers-64.png");
        let size = strip.height();
        assert_eq!(size, 64);

        let zero = numbered(strip.clone(), 0);
        let nine = numbered(strip.clone(), 9);
        let ten = numbered(strip.clone(), 10);
        let many = numbered(strip, 250);

        assert_eq!(zero.width(), size);
        assert_eq!(zero.height(), size);
        assert_eq!(ten.width(), size);
        assert_eq!(ten.height(), size);
        assert_eq!(ten.rgba(), many.rgba());
        assert_ne!(zero.rgba(), ten.rgba());
        assert_ne!(nine.rgba(), ten.rgba());
    }

    #[test]
    fn the_minute_asks_for_an_update_only_when_rows_show_ages() {
        let (engine, _) = engine();
        assert!(!engine.minute_passed());

        for (row_end, full_rows, expected) in [
            (TrayRowEnd::Place, false, false),
            (TrayRowEnd::Person, false, false),
            (TrayRowEnd::Nothing, false, false),
            (TrayRowEnd::Age, true, false),
            (TrayRowEnd::Age, false, true),
        ] {
            let list = aged(shortlist(1, 0), row_end, full_rows);
            assert!(engine.note_list(Some(&list)));
            assert_eq!(engine.update(System::MacOs), Outcome::Done);
            assert_eq!(engine.minute_passed(), expected, "{row_end:?} {full_rows}");
            if expected {
                assert_eq!(engine.update(System::MacOs), Outcome::Done);
            }
        }
    }

    #[test]
    fn the_minute_does_not_double_an_open_request() {
        let (engine, surface) = engine();
        let list = aged(shortlist(1, 0), TrayRowEnd::Age, false);
        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::MacOs), Outcome::Done);
        let updates = surface.updates();

        assert!(engine.minute_passed());
        assert!(!engine.minute_passed());
        assert_eq!(engine.update(System::MacOs), Outcome::Done);
        assert_eq!(surface.updates(), updates);
        assert!(engine.minute_passed());
    }

    #[test]
    fn an_age_that_changed_is_drawn_again() {
        let now = Arc::new(AtomicI64::new(samples::NOW));
        let clock_now = Arc::clone(&now);
        let clock: Clock = Arc::new(move || clock_now.load(Ordering::SeqCst));
        let surface = Arc::new(FakeSurface::default());
        let engine = Arc::new(Engine::new(surface.clone(), clock));
        let list = aged(shortlist(1, 0), TrayRowEnd::Age, false);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::MacOs), Outcome::Done);
        assert_eq!(surface.updates(), 1);

        now.store(samples::NOW + 3600, Ordering::SeqCst);
        assert!(engine.minute_passed());
        assert_eq!(engine.update(System::MacOs), Outcome::Done);
        assert_eq!(surface.updates(), 2);
    }

    #[test]
    fn a_room_shortens_the_menu_and_a_new_room_draws_it_again() {
        let (engine, surface) = engine();
        let list = shortlist(15, 0);
        *surface.room.lock().unwrap() = Some(10);

        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Linux), Outcome::Done);
        let next = surface.last_next.lock().unwrap().clone().unwrap();
        assert_eq!(next.items.len(), 10);
        assert_eq!(surface.updates(), 1);

        *surface.room.lock().unwrap() = Some(20);
        assert!(engine.note_list(Some(&list)));
        assert_eq!(engine.update(System::Linux), Outcome::Done);
        let next = surface.last_next.lock().unwrap().clone().unwrap();
        assert_eq!(next.items.len(), 20);
        assert_eq!(surface.updates(), 2);
    }
}
