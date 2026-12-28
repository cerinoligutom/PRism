//! The main window: made hidden, shown once the page is ready and the window
//! is wanted, hidden when closed, and brought back when something opens PRism.

#[cfg(target_os = "linux")]
use std::cell::Cell;
#[cfg(target_os = "linux")]
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
#[cfg(any(target_os = "linux", test))]
use std::time::Instant;

use prism_core::model::CommandError;
use serde::Deserialize;
use tauri::plugin::TauriPlugin;
use tauri::window::Color;
use tauri::{AppHandle, Manager, Runtime, Theme, WebviewWindow};
#[cfg(target_os = "linux")]
use tauri_plugin_window_state::WindowExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

pub(crate) const MAIN_WINDOW: &str = "main";

const PAGE_READY_DEADLINE: Duration = Duration::from_secs(3);

/// Shows the main window once, once both the page is ready and the window is
/// wanted. The deadline counts as the page being ready.
pub struct InitialShow {
    ready: AtomicBool,
    wanted: AtomicBool,
    in_front: AtomicBool,
    shown: AtomicBool,
}

impl InitialShow {
    pub fn new() -> Self {
        Self {
            ready: AtomicBool::new(false),
            wanted: AtomicBool::new(false),
            in_front: AtomicBool::new(false),
            shown: AtomicBool::new(false),
        }
    }

    /// Shows the window once the page is ready. At once if it is.
    pub fn want<R: Runtime>(&self, app: &AppHandle<R>) {
        self.wanted.store(true, Ordering::SeqCst);
        self.show_if_ready(app);
    }

    /// The same, and in front of the other windows. Windows leaves it behind
    /// them when an installer starts PRism, as it does after an update.
    pub fn want_in_front<R: Runtime>(&self, app: &AppHandle<R>) {
        self.in_front.store(true, Ordering::SeqCst);
        self.want(app);
    }

    /// The page has its first content, or the wait for it is over.
    pub fn page_is_ready<R: Runtime>(&self, app: &AppHandle<R>) {
        self.ready.store(true, Ordering::SeqCst);
        self.show_if_ready(app);
    }

    pub fn is_shown(&self) -> bool {
        self.shown.load(Ordering::SeqCst)
    }

    /// Whether the window is wanted and only waits for its page.
    pub fn is_coming(&self) -> bool {
        self.wanted.load(Ordering::SeqCst) && !self.is_shown()
    }

    fn show_if_ready<R: Runtime>(&self, app: &AppHandle<R>) {
        if !self.ready.load(Ordering::SeqCst) || !self.wanted.load(Ordering::SeqCst) {
            return;
        }
        let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        if self.shown.swap(true, Ordering::SeqCst) {
            return;
        }
        let focus = cfg!(target_os = "macos") || self.in_front.load(Ordering::SeqCst);
        if let Err(err) = window.show() {
            tracing::warn!(%err, "couldn't show the main window");
        }
        if focus && let Err(err) = window.set_focus() {
            tracing::warn!(%err, "couldn't focus the main window");
        }
    }
}

impl Default for InitialShow {
    fn default() -> Self {
        Self::new()
    }
}

/// Counts the page as ready even if it never reports so.
pub async fn page_ready_after<R: Runtime>(
    app: AppHandle<R>,
    show: Arc<InitialShow>,
    delay: Duration,
) {
    tokio::time::sleep(delay).await;
    show.page_is_ready(&app);
}

pub fn spawn_page_ready_deadline<R: Runtime>(app: AppHandle<R>, show: Arc<InitialShow>) {
    tauri::async_runtime::spawn(page_ready_after(app, show, PAGE_READY_DEADLINE));
}

/// Brings the main window forward, whether it was minimised or buried.
/// Before the first show it wants the window in front, so opening a PRism that
/// started in the background never shows a white page.
pub fn bring_to_front<R: Runtime>(app: &AppHandle<R>, show: &InitialShow) {
    if !show.is_shown() {
        show.want_in_front(app);
        return;
    }
    let handle = app.clone();
    let asked = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(MAIN_WINDOW) {
            show_in_front(&window);
        }
    });
    if let Err(err) = asked {
        tracing::warn!(%err, "couldn't ask the main thread to bring the main window forward");
    }
}

/// Runs on the main thread, because Linux allows `allow_focus` nowhere else.
fn show_in_front<R: Runtime>(window: &WebviewWindow<R>) {
    if let Err(err) = window.unminimize() {
        tracing::warn!(%err, "couldn't unminimise the main window");
    }
    // Tauri's test runtime panics when it's asked for the GTK window.
    #[cfg(all(target_os = "linux", not(test)))]
    allow_focus(window);
    if let Err(err) = window.show() {
        tracing::warn!(%err, "couldn't show the main window");
    }
    if let Err(err) = window.set_focus() {
        tracing::warn!(%err, "couldn't focus the main window");
    }
}

/// GNOME refuses the focus to a window whose last user action is older than the
/// one in the window in front. For PRism that's always so, because the click was
/// on its icon. So the window gets the time of the click. Wayland has no such
/// time and only gives the focus to a new window, so there it's hidden first.
#[cfg(all(target_os = "linux", not(test)))]
fn allow_focus<R: Runtime>(window: &WebviewWindow<R>) {
    use gtk::glib::translate::ToGlibPtr;
    use gtk::prelude::*;
    let Ok(gtk_window) = window.gtk_window() else {
        return;
    };
    let Some(surface) = gtk_window.window() else {
        return;
    };
    match surface.downcast::<gdkx11::X11Window>() {
        Ok(surface) => {
            // SAFETY: the window belongs to this thread and lives through the call.
            let now = unsafe { gdkx11::ffi::gdk_x11_get_server_time(surface.to_glib_none().0) };
            surface.set_user_time(now);
            if gtk_window.is_visible() {
                gtk_window.present_with_time(now);
            }
        }
        Err(_) if gtk_window.is_visible() && !gtk_window.is_active() => gtk_window.hide(),
        Err(_) => {}
    }
}

/// How long after the window appears it asks to be maximised again.
#[cfg(any(target_os = "linux", test))]
const KEEPS_MAXIMISED_FOR: Duration = Duration::from_secs(1);

/// Whether a window that asked to be maximised as it appeared asks again now.
#[cfg(any(target_os = "linux", test))]
fn asks_again(until: Option<Instant>, now: Instant, maximised: bool) -> bool {
    !maximised && until.is_some_and(|until| now < until)
}

#[cfg(target_os = "linux")]
const GNOME_WINDOW_MANAGER: &str = "GNOME Shell";

/// What the GNOME handlers share about the window's maximise request.
#[cfg(target_os = "linux")]
#[derive(Default)]
struct MaximiseState {
    wanted: Cell<bool>,
    waits_for_frame: Cell<bool>,
    until: Cell<Option<Instant>>,
}

/// Keeps a window maximised that asked for it as it appeared. On X11, GNOME has
/// a helper draw the title bar. A window that appears maximised can lose that
/// state a moment later, because the helper says its frame isn't maximised and
/// GNOME takes that for the window. And when GNOME maximises the window before
/// the title bar is attached, it remembers a size without the title bar, so the
/// window is that much shorter once it's unmaximised. So a request to maximise
/// the hidden window is taken away, the window appears in its normal size, and
/// it's maximised once it has its title bar. For a moment after that it asks
/// again whenever it loses the state. Other window managers do none of this, so
/// nothing changes there.
#[cfg(target_os = "linux")]
pub fn keep_maximised<R: Runtime>(window: &WebviewWindow<R>) {
    use gtk::prelude::*;

    let Ok(gtk_window) = window.gtk_window() else {
        return;
    };
    let Some(screen) = gtk::prelude::GtkWindowExt::screen(&gtk_window) else {
        return;
    };
    let Some(screen) = screen.downcast_ref::<gdkx11::X11Screen>() else {
        return;
    };
    if screen.window_manager_name().as_deref() != Some(GNOME_WINDOW_MANAGER) {
        return;
    }
    // Until a window is realised, GTK only remembers a request to maximise and
    // tells nobody. Realised, it reports the request as a state event while the
    // window is still hidden, so the handler can take it away.
    gtk_window.realize();
    gtk_window.add_events(gtk::gdk::EventMask::PROPERTY_CHANGE_MASK);
    let state = Rc::new(MaximiseState::default());
    connect_gnome_handlers(&gtk_window, &state);
}

#[cfg(target_os = "linux")]
fn connect_gnome_handlers(gtk_window: &gtk::ApplicationWindow, state: &Rc<MaximiseState>) {
    use gtk::prelude::*;

    {
        let state = Rc::clone(state);
        gtk_window.connect_map(move |gtk_window| on_gnome_map(gtk_window, &state));
    }
    {
        let state = Rc::clone(state);
        gtk_window.connect_unmap(move |gtk_window| on_gnome_unmap(gtk_window, &state));
    }
    {
        let state = Rc::clone(state);
        gtk_window.connect_property_notify_event(move |gtk_window, event| {
            on_gnome_property(gtk_window, event, &state)
        });
    }
    // After GTK's own handler, which notes that the window isn't maximised any
    // more.
    {
        let state = Rc::clone(state);
        gtk_window.connect_local("window-state-event", true, move |values| {
            if let Some(gtk_window) = values
                .first()
                .and_then(|value| value.get::<gtk::ApplicationWindow>().ok())
            {
                on_gnome_state(&gtk_window, &state);
            }
            Some(false.to_value())
        });
    }
}

#[cfg(target_os = "linux")]
fn on_gnome_state(gtk_window: &gtk::ApplicationWindow, state: &Rc<MaximiseState>) {
    use gtk::prelude::*;

    let Some(surface) = gtk_window.window() else {
        return;
    };
    let maximised = surface.state().contains(gtk::gdk::WindowState::MAXIMIZED);
    if !gtk_window.is_mapped() {
        if maximised {
            state.wanted.set(true);
            gtk_window.unmaximize();
        } else if state.wanted.get() {
            // A hidden window keeps the size it had, GTK sends the new one only
            // after the window is shown, and GNOME maximises a window by itself
            // that appears as big as the screen.
            let (x, y) = gtk_window.position();
            let (width, height) = gtk_window.size();
            surface.move_resize(x, y, width, height);
        }
    } else if !state.waits_for_frame.get()
        && asks_again(state.until.get(), Instant::now(), maximised)
    {
        maximise(gtk_window);
    }
}

#[cfg(target_os = "linux")]
fn on_gnome_map(gtk_window: &gtk::ApplicationWindow, state: &Rc<MaximiseState>) {
    use gtk::prelude::*;

    if state.wanted.get() {
        state.wanted.set(false);
        state.waits_for_frame.set(true);
        let deadline = Instant::now() + KEEPS_MAXIMISED_FOR;
        state.until.set(Some(deadline));
        let window = gtk_window.clone();
        let shared = Rc::clone(state);
        // A window that never gets a title bar must still be maximised.
        gtk::glib::timeout_add_local_once(KEEPS_MAXIMISED_FOR, move || {
            if shared.waits_for_frame.get() && shared.until.get() == Some(deadline) {
                shared.waits_for_frame.set(false);
                maximise(&window);
            }
        });
        return;
    }
    let maximised = gtk_window
        .window()
        .is_some_and(|surface| surface.state().contains(gtk::gdk::WindowState::MAXIMIZED));
    state
        .until
        .set(maximised.then(|| Instant::now() + KEEPS_MAXIMISED_FOR));
}

#[cfg(target_os = "linux")]
fn on_gnome_property(
    gtk_window: &gtk::ApplicationWindow,
    event: &gtk::gdk::EventProperty,
    state: &Rc<MaximiseState>,
) -> gtk::glib::Propagation {
    use gtk::prelude::*;

    if state.waits_for_frame.get() && gtk_window.is_mapped() {
        // The frame is the title bar, so a taller frame means it's attached.
        let framed = event.atom().name() == "_NET_FRAME_EXTENTS"
            && gtk_window
                .window()
                .is_some_and(|surface| surface.frame_extents().height() > surface.height());
        if framed {
            state.waits_for_frame.set(false);
            maximise(gtk_window);
        }
    }
    gtk::glib::Propagation::Proceed
}

#[cfg(target_os = "linux")]
fn on_gnome_unmap(_gtk_window: &gtk::ApplicationWindow, state: &Rc<MaximiseState>) {
    state.waits_for_frame.set(false);
    state.until.set(None);
}

#[cfg(target_os = "linux")]
fn maximise(gtk_window: &gtk::ApplicationWindow) {
    use gtk::prelude::*;

    // A window that was hidden while maximised still has that size, and GTK
    // holds back the size it should have while it believes the window is
    // maximised. GNOME must get that size first, or it goes back to the wrong
    // one when the window is unmaximised.
    gtk_window.check_resize();
    gtk_window.maximize();
}

/// Hides the main window, and on macOS waits for it to leave full screen first.
#[derive(Default)]
pub struct Hider {
    #[cfg(target_os = "macos")]
    closed_in_full_screen: AtomicBool,
}

impl Hider {
    pub fn new() -> Self {
        Self::default()
    }

    /// Hides the main window and saves its place. Runs on the main thread, for
    /// the reason in `save_state`.
    pub fn hide<R: Runtime>(&self, app: &AppHandle<R>) {
        let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
            return;
        };
        #[cfg(target_os = "macos")]
        if window.is_fullscreen().unwrap_or(false) {
            self.closed_in_full_screen.store(true, Ordering::SeqCst);
            if let Err(err) = window.set_fullscreen(false) {
                tracing::warn!(%err, "couldn't leave full screen");
            }
            return;
        }
        hide_window(&window);
    }

    /// Forgets a close that waited for full screen to end, when PRism opens
    /// again in between.
    pub fn forget_close(&self) {
        #[cfg(target_os = "macos")]
        self.closed_in_full_screen.store(false, Ordering::SeqCst);
    }

    /// Hides the main window when it leaves full screen, if it was closed
    /// there. macOS shows a window again if it was hidden before that.
    #[cfg(target_os = "macos")]
    pub fn watch_full_screen_exit<R: Runtime>(self: &Arc<Self>, window: &WebviewWindow<R>) {
        use objc2_app_kit::NSWindowDidExitFullScreenNotification;
        use objc2_foundation::{NSNotification, NSNotificationCenter};

        let Ok(ns_window) = window.ns_window() else {
            return;
        };
        let window = window.clone();
        let hider = Arc::clone(self);
        let left = block2::RcBlock::new(move |_: std::ptr::NonNull<NSNotification>| {
            if hider.closed_in_full_screen.swap(false, Ordering::SeqCst) {
                hide_window(&window);
            }
        });
        // SAFETY: the window lives as long as the app, and the block runs on the main thread.
        unsafe {
            let object = ns_window.cast::<objc2::runtime::AnyObject>().as_ref();
            let _ = NSNotificationCenter::defaultCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(NSWindowDidExitFullScreenNotification),
                    object,
                    None,
                    &left,
                );
        }
    }
}

fn hide_window<R: Runtime>(window: &WebviewWindow<R>) {
    #[cfg(target_os = "linux")]
    let maximised = window.is_maximized().unwrap_or(false);
    save_state(window.app_handle());
    if let Err(err) = window.hide() {
        tracing::warn!(%err, "couldn't hide the main window");
    }
    // Linux puts a hidden window wherever it likes when it's shown again, and
    // forgets that it was maximised. So it's given its place now, as at a
    // start. GNOME ignores that once the window is about to be shown.
    #[cfg(target_os = "linux")]
    if let Err(err) = window.restore_state(hide_flags(maximised)) {
        tracing::warn!(%err, "couldn't restore the window's place");
    }
}

/// Ends PRism. Linux doesn't know the place of a hidden window, and the
/// window-state plugin would save a wrong one at a normal exit. The right one
/// was saved when it was hidden.
pub fn quit<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(target_os = "linux")]
    if let Some(window) = app.get_webview_window(MAIN_WINDOW)
        && !window.is_visible().unwrap_or(true)
    {
        app.cleanup_before_exit();
        std::process::exit(0);
    }
    app.exit(0);
}

/// The theme chosen in PRism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowTheme {
    System,
    Light,
    Dark,
}

// `--bg-1` from src/assets/styles/tokens.css: #0c0c10 in the dark theme and
// #ffffff in the light theme.
const DARK_BACKGROUND: (u8, u8, u8) = (0x0c, 0x0c, 0x10);
const LIGHT_BACKGROUND: (u8, u8, u8) = (0xff, 0xff, 0xff);

fn background_colour(theme: Theme) -> Color {
    let (red, green, blue) = match theme {
        Theme::Light => LIGHT_BACKGROUND,
        _ => DARK_BACKGROUND,
    };
    Color(red, green, blue, 0xff)
}

#[tauri::command]
pub fn set_theme<R: Runtime>(
    window: WebviewWindow<R>,
    theme: WindowTheme,
) -> Result<(), CommandError> {
    let chosen = match theme {
        WindowTheme::System => None,
        WindowTheme::Light => Some(Theme::Light),
        WindowTheme::Dark => Some(Theme::Dark),
    };
    window.set_theme(chosen).map_err(|err| {
        tracing::warn!(%err, "couldn't set the window theme");
        CommandError::Internal
    })?;
    let effective = match theme {
        WindowTheme::System => window.theme().map_err(|err| {
            tracing::warn!(%err, "couldn't read the window theme");
            CommandError::Internal
        })?,
        WindowTheme::Light => Theme::Light,
        WindowTheme::Dark => Theme::Dark,
    };
    window
        .set_background_color(Some(background_colour(effective)))
        .map_err(|err| {
            tracing::warn!(%err, "couldn't set the window background");
            CommandError::Internal
        })?;
    Ok(())
}

/// The window-state plugin saves size, position and maximised state. It must
/// not restore visibility, because the window is shown once the page is ready.
pub fn state_flags() -> StateFlags {
    StateFlags::all() & !StateFlags::VISIBLE
}

/// The flags that give the window its place back after hiding it on Linux. On
/// Wayland the size it saved includes the title bar and the shadow GTK draws,
/// and the size it sets doesn't, so the window grows
/// (https://github.com/tauri-apps/tao/issues/1464). GTK remembers the size of a
/// hidden window by itself, except when it was maximised.
#[cfg(any(target_os = "linux", test))]
fn hide_flags(maximised: bool) -> StateFlags {
    if maximised {
        state_flags()
    } else {
        state_flags() & !StateFlags::SIZE
    }
}

pub fn state_plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_window_state::Builder::new()
        .with_state_flags(state_flags())
        .build()
}

/// Saves the window's size and place now. The plugin does that when PRism
/// exits, but the updater ends the process on Windows without such an exit.
///
/// It runs on the main thread, because the plugin holds a lock while it asks
/// the window for its place, and takes the same lock there on every move.
pub fn save_state<R: Runtime>(app: &AppHandle<R>) {
    let (done, saved) = std::sync::mpsc::channel();
    let handle = app.clone();
    let asked = app.run_on_main_thread(move || {
        if let Err(err) = handle.save_window_state(state_flags()) {
            tracing::warn!(%err, "couldn't save the window's place");
        }
        let _ = done.send(());
    });
    if asked.is_ok() {
        let _ = saved.recv();
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use serde_json::json;
    use tauri::test::mock_app;

    use super::*;

    fn main_window(
        app: &tauri::App<tauri::test::MockRuntime>,
    ) -> WebviewWindow<tauri::test::MockRuntime> {
        tauri::WebviewWindowBuilder::new(
            app,
            MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap()
    }

    #[test]
    fn the_plugin_restores_size_and_position_but_not_visibility() {
        let flags = state_flags();
        assert!(!flags.contains(StateFlags::VISIBLE));
        assert!(flags.contains(StateFlags::SIZE));
        assert!(flags.contains(StateFlags::POSITION));
        assert!(flags.contains(StateFlags::MAXIMIZED));
    }

    #[test]
    fn hiding_leaves_out_the_size_unless_the_window_is_maximised() {
        let maximised = hide_flags(true);
        assert!(maximised.contains(StateFlags::SIZE));
        assert!(maximised.contains(StateFlags::POSITION));
        assert!(maximised.contains(StateFlags::MAXIMIZED));
        assert!(!maximised.contains(StateFlags::VISIBLE));

        let normal = hide_flags(false);
        assert!(!normal.contains(StateFlags::SIZE));
        assert!(normal.contains(StateFlags::POSITION));
        assert!(normal.contains(StateFlags::MAXIMIZED));
        assert!(!normal.contains(StateFlags::VISIBLE));
    }

    #[test]
    fn the_window_asks_to_be_maximised_again_only_inside_the_time() {
        let now = Instant::now();
        let inside = Some(now + KEEPS_MAXIMISED_FOR);
        let cases = [
            ("maximised inside the time", inside, true, false),
            ("not maximised inside the time", inside, false, true),
            ("not maximised at the time", Some(now), false, false),
            (
                "not maximised after the time",
                Some(now - Duration::from_millis(1)),
                false,
                false,
            ),
            ("never asked", None, false, false),
        ];
        for (case, until, maximised, expected) in cases {
            assert_eq!(asks_again(until, now, maximised), expected, "{case}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_deadline_counts_as_the_page_being_ready() {
        let app = mock_app();
        let _window = main_window(&app);
        let show = Arc::new(InitialShow::new());

        let task = tokio::spawn(page_ready_after(
            app.handle().clone(),
            Arc::clone(&show),
            Duration::from_secs(3),
        ));
        tokio::time::advance(Duration::from_millis(2999)).await;
        tokio::task::yield_now().await;
        assert!(!show.is_shown());

        tokio::time::advance(Duration::from_millis(1)).await;
        task.await.unwrap();
        assert!(!show.is_shown(), "the deadline alone does not show it");

        show.want(app.handle());
        assert!(show.is_shown());
    }

    #[test]
    fn the_page_being_ready_alone_does_not_show_the_window() {
        let app = mock_app();
        let _window = main_window(&app);
        let show = InitialShow::new();

        show.page_is_ready(app.handle());
        assert!(!show.is_shown());

        show.want(app.handle());
        assert!(show.is_shown());
    }

    #[test]
    fn ready_then_wanted_shows_the_window_once() {
        let app = mock_app();
        let _window = main_window(&app);
        let show = InitialShow::new();

        show.page_is_ready(app.handle());
        assert!(!show.is_shown());
        show.want(app.handle());
        assert!(show.is_shown());

        show.want_in_front(app.handle());
        show.page_is_ready(app.handle());
        assert!(show.is_shown());
    }

    #[test]
    fn wanted_then_ready_shows_the_window_once() {
        let app = mock_app();
        let _window = main_window(&app);
        let show = InitialShow::new();

        show.want(app.handle());
        assert!(!show.is_shown());
        show.page_is_ready(app.handle());
        assert!(show.is_shown());

        show.page_is_ready(app.handle());
        show.want_in_front(app.handle());
        assert!(show.is_shown());
    }

    #[test]
    fn bringing_the_window_forward_before_it_is_shown_wants_it() {
        let app = mock_app();
        let _window = main_window(&app);
        let show = InitialShow::new();

        bring_to_front(app.handle(), &show);
        assert!(!show.is_shown());
        show.page_is_ready(app.handle());
        assert!(show.is_shown());
    }

    #[test]
    fn the_background_matches_the_page_colour_in_both_themes() {
        assert_eq!(
            background_colour(Theme::Dark),
            Color(0x0c, 0x0c, 0x10, 0xff)
        );
        assert_eq!(
            background_colour(Theme::Light),
            Color(0xff, 0xff, 0xff, 0xff)
        );
    }

    #[test]
    fn theme_choices_parse_from_the_contract() {
        assert_eq!(
            serde_json::from_value::<WindowTheme>(json!("system")).unwrap(),
            WindowTheme::System
        );
        assert_eq!(
            serde_json::from_value::<WindowTheme>(json!("light")).unwrap(),
            WindowTheme::Light
        );
        assert_eq!(
            serde_json::from_value::<WindowTheme>(json!("dark")).unwrap(),
            WindowTheme::Dark
        );
        assert!(serde_json::from_value::<WindowTheme>(json!("other")).is_err());
    }

    #[test]
    fn setting_each_theme_updates_the_window() {
        let app = mock_app();
        let window = tauri::WebviewWindowBuilder::new(
            &app,
            MAIN_WINDOW,
            tauri::WebviewUrl::App("index.html".into()),
        )
        .build()
        .unwrap();
        for theme in [WindowTheme::System, WindowTheme::Light, WindowTheme::Dark] {
            assert!(set_theme(window.clone(), theme).is_ok());
        }
    }
}
