//! The icon in the notification area on Linux, made with `ksni` instead of
//! Tauri.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use ksni::blocking::TrayMethods;
use ksni::menu::{StandardItem, SubMenu};
use tauri::{AppHandle, Runtime};

use super::content::labels::{entry_label, escape, submenu_label};
use super::content::{Content, MenuItem, System};
use super::{Choice, ChoiceHandler, Surface, TRAY_ID, numbered};

/// How long a new icon keeps its first menu. GNOME reads the menu when the icon
/// appears, and shows rows without words if it changes meanwhile.
const FIRST_MENU_STAYS: Duration = Duration::from_secs(3);
const MISSING_ICON: &str = "the icon in the menu bar isn't there";

/// GNOME's menu does not scroll and opens a section inside itself, below its
/// row. A row there is 39 pixels high, with a pixel between rows, 60 pixels are
/// for the bar and the edges, and three rows stay free for an opened section.
const ROW_HEIGHT: f64 = 39.0;
const ROW_STEP: f64 = ROW_HEIGHT + 1.0;
const BAR_AND_EDGES: f64 = 60.0;
const OPEN_SECTION_ROWS: f64 = 3.0;

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    choose: ChoiceHandler,
    handle: Mutex<Option<ksni::blocking::Handle<Item>>>,
    registered: Arc<Mutex<Option<Instant>>>,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choose: ChoiceHandler) -> Self {
        Self {
            app,
            choose,
            handle: Mutex::new(None),
            registered: Arc::new(Mutex::new(None)),
        }
    }
}

impl<R: Runtime> Surface for Native<R> {
    fn create(&self, content: &Content) -> Result<(), String> {
        let item = Item::new(
            content.clone(),
            Arc::clone(&self.choose),
            Arc::clone(&self.registered),
        );
        // At login the panel may start after PRism. And with a name of its own
        // on the bus, GNOME sometimes shows the icon without its menu.
        let handle = item
            .assume_sni_available(true)
            .disable_dbus_name(true)
            .spawn()
            .map_err(|err| err.to_string())?;
        *lock(&self.registered) = Some(Instant::now());
        *lock(&self.handle) = Some(handle);
        Ok(())
    }

    fn update(&self, _previous: Option<&Content>, next: &Content) -> Result<(), String> {
        let handle = lock(&self.handle).clone();
        let Some(handle) = handle else {
            return Err(MISSING_ICON.to_string());
        };
        handle
            .update(|item| item.content = next.clone())
            .ok_or_else(|| MISSING_ICON.to_string())?;
        Ok(())
    }

    fn remove(&self) {
        *lock(&self.registered) = None;
        let handle = lock(&self.handle).take();
        if let Some(handle) = handle {
            handle.shutdown().wait();
        }
    }

    fn must_wait(&self) -> bool {
        lock(&self.registered).is_some_and(|made| made.elapsed() < FIRST_MENU_STAYS)
    }

    fn room(&self) -> Option<usize> {
        let desktops = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
        if !is_gnome(&desktops) {
            return None;
        }
        Some(rows_for_height(screen_height(&self.app)?))
    }
}

fn is_gnome(desktops: &str) -> bool {
    desktops.split(':').any(|desktop| desktop == "GNOME")
}

fn rows_for_height(height: f64) -> usize {
    let rows = ((height - BAR_AND_EDGES) / ROW_STEP - OPEN_SECTION_ROWS).floor();
    if rows <= 0.0 { 0 } else { rows as usize }
}

fn logical_height(monitor: &tauri::Monitor) -> f64 {
    f64::from(monitor.size().height) / monitor.scale_factor()
}

fn screen_height<R: Runtime>(app: &AppHandle<R>) -> Option<f64> {
    if let Some(monitor) = app.primary_monitor().ok().flatten() {
        return Some(logical_height(&monitor));
    }
    app.available_monitors()
        .ok()?
        .iter()
        .map(logical_height)
        .min_by(|a, b| a.total_cmp(b))
}

struct Item {
    content: Content,
    /// Called while `ksni` holds its lock. It must never wait for the main
    /// thread, because `handle.update` waits for that lock.
    choose: ChoiceHandler,
    registered: Arc<Mutex<Option<Instant>>>,
}

impl Item {
    fn new(
        content: Content,
        choose: ChoiceHandler,
        registered: Arc<Mutex<Option<Instant>>>,
    ) -> Self {
        Self {
            content,
            choose,
            registered,
        }
    }

    fn menu_item(&self, item: &MenuItem) -> ksni::MenuItem<Self> {
        match item {
            MenuItem::Heading(text) => StandardItem {
                label: escape(System::Linux, text),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator => ksni::MenuItem::Separator,
            MenuItem::Entry(entry) => StandardItem {
                label: entry_label(System::Linux, entry),
                icon_data: entry.icon.png().to_vec(),
                activate: self.choosing(Some(&entry.choice)),
                ..Default::default()
            }
            .into(),
            MenuItem::Text { text, choice } => StandardItem {
                label: escape(System::Linux, text),
                enabled: choice.is_some(),
                activate: self.choosing(choice.as_ref()),
                ..Default::default()
            }
            .into(),
            MenuItem::Submenu(submenu) => SubMenu {
                label: submenu_label(System::Linux, submenu),
                icon_data: submenu
                    .icon
                    .map(|icon| icon.png().to_vec())
                    .unwrap_or_default(),
                submenu: submenu
                    .items
                    .iter()
                    .map(|item| self.menu_item(item))
                    .collect(),
                ..Default::default()
            }
            .into(),
        }
    }

    fn choosing(&self, choice: Option<&Choice>) -> Box<dyn Fn(&mut Self) + Send> {
        let choose = Arc::clone(&self.choose);
        let choice = choice.cloned();
        Box::new(move |_| {
            if let Some(choice) = choice.clone() {
                choose(choice);
            }
        })
    }
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        TRAY_ID.to_string()
    }

    fn title(&self) -> String {
        "PRism".to_string()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        (self.choose)(Choice::Open(None));
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        strips()
            .into_iter()
            .map(|strip| icon(strip, self.content.number))
            .collect()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            icon_pixmap: self.icon_pixmap(),
            title: "PRism".to_string(),
            description: self.content.tooltip.clone(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        self.content
            .items
            .iter()
            .map(|item| self.menu_item(item))
            .collect()
    }

    fn watcher_online(&self) {
        *lock(&self.registered) = Some(Instant::now());
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn icon(strip: tauri::image::Image<'static>, number: usize) -> ksni::Icon {
    let image = numbered(strip, number);
    let mut data = image.rgba().to_vec();
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: image.width() as i32,
        height: image.height() as i32,
        data,
    }
}

/// The pictures at every size, smallest first, so a panel can pick the one
/// that fits. GNOME shrinks a bigger picture so roughly that a 5 looks like a
/// 6.
fn strips() -> [tauri::image::Image<'static>; 7] {
    [
        tauri::include_image!("icons/tray/numbers-16.png"),
        tauri::include_image!("icons/tray/numbers-20.png"),
        tauri::include_image!("icons/tray/numbers-22.png"),
        tauri::include_image!("icons/tray/numbers-24.png"),
        tauri::include_image!("icons/tray/numbers-32.png"),
        tauri::include_image!("icons/tray/numbers-48.png"),
        tauri::include_image!("icons/tray/numbers-64.png"),
    ]
}

pub(super) fn status_notifier_host_registered() -> bool {
    let registered: zbus::Result<bool> = zbus::block_on(async {
        let connection = zbus::connection::Builder::session()
            .method_timeout(Duration::from_secs(2))
            .build()
            .await?;
        let proxy = zbus::Proxy::new(
            &connection,
            "org.kde.StatusNotifierWatcher",
            "/StatusNotifierWatcher",
            "org.kde.StatusNotifierWatcher",
        )
        .await?;
        proxy
            .get_property::<bool>("IsStatusNotifierHostRegistered")
            .await
    });
    registered.unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use ksni::Tray;
    use prism_core::model::{Section, SyncProblem};
    use prism_core::outlet::{Shortlist, ShortlistSection};

    use super::super::content::build;
    use super::super::icons::Icon;
    use super::super::samples::{self, opens, shortlist, status};
    use super::*;

    fn whole_content() -> Content {
        build(
            &shortlist(1, 1),
            &[status(Some(SyncProblem::SignedOut))],
            System::Linux,
            samples::NOW,
        )
    }

    fn recorded() -> (Arc<Mutex<Vec<Choice>>>, ChoiceHandler) {
        let choices = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&choices);
        let choose: ChoiceHandler = Arc::new(move |choice| lock(&sink).push(choice));
        (choices, choose)
    }

    fn without_icon(content: Content) -> Item {
        let (_, choose) = recorded();
        Item::new(content, choose, Arc::new(Mutex::new(None)))
    }

    fn choose_from(menu: &[ksni::MenuItem<Item>], label: &str, item: &mut Item) {
        let found = menu
            .iter()
            .find_map(|menu_item| match menu_item {
                ksni::MenuItem::Standard(standard) if standard.label == label => Some(standard),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no menu item labelled {label:?}"));
        (found.activate)(item);
    }

    #[test]
    fn a_problem_has_its_picture_and_its_words() {
        let menu = without_icon(whole_content()).menu();
        let Some(ksni::MenuItem::Standard(problem)) = menu.first() else {
            panic!("the first item is a standard item");
        };
        assert_eq!(problem.label, "Signed out · Open PRism to sign in again");
        assert_eq!(problem.icon_data, Icon::SignedOut.png());
        assert!(problem.enabled);
    }

    #[test]
    fn a_line_that_cannot_be_chosen_is_disabled() {
        let content = build(
            &Shortlist::default(),
            &[status(None)],
            System::Linux,
            samples::NOW,
        );
        let menu = without_icon(content).menu();
        let Some(ksni::MenuItem::Standard(standard)) = menu.first() else {
            panic!("the first item is a standard item");
        };
        assert_eq!(standard.label, "Nothing needs you right now");
        assert!(!standard.enabled);
    }

    #[test]
    fn choosing_an_item_or_clicking_the_icon_hands_over_its_choice() {
        let (choices, choose) = recorded();
        let mut item = Item::new(whole_content(), choose, Arc::new(Mutex::new(None)));
        let menu = item.menu();
        let label = "Pull request 1 · web #1";

        choose_from(&menu, label, &mut item);
        choose_from(&menu, "Sync now", &mut item);
        choose_from(&menu, "Quit PRism", &mut item);
        item.activate(0, 0);

        assert_eq!(
            *lock(&choices),
            vec![
                Choice::Open(Some(opens(1))),
                Choice::SyncNow,
                Choice::Quit,
                Choice::Open(None),
            ]
        );
    }

    #[test]
    fn a_submenu_shows_its_icon_label_and_rows_and_hands_over_a_choice() {
        let (choices, choose) = recorded();
        let mut list = shortlist(1, 0);
        list.sections = vec![ShortlistSection {
            section: Section::NeedsReply,
            items: vec![samples::pull_request(7, false)],
        }];
        let content = build(&list, &[status(None)], System::Linux, samples::NOW);
        let mut item = Item::new(content, choose, Arc::new(Mutex::new(None)));
        let menu = item.menu();
        let submenu = menu
            .iter()
            .find_map(|menu_item| match menu_item {
                ksni::MenuItem::SubMenu(submenu) => Some(submenu),
                _ => None,
            })
            .expect("a submenu");

        assert_eq!(submenu.label, "Needs your reply (1)");
        assert_eq!(submenu.icon_data, Icon::MessageSquareReply.png());
        assert_eq!(submenu.submenu.len(), 1);
        let Some(ksni::MenuItem::Standard(row)) = submenu.submenu.first() else {
            panic!("the submenu holds a standard item");
        };
        assert_eq!(row.label, "Pull request 7 · web #7");
        (row.activate)(&mut item);
        assert_eq!(*lock(&choices), vec![Choice::Open(Some(opens(7)))]);
    }

    #[test]
    fn the_icon_is_the_numbered_picture_as_argb() {
        let content = whole_content();
        let number = content.number;
        let item = without_icon(content);
        assert_eq!(item.id(), TRAY_ID);
        assert_eq!(item.title(), "PRism");
        assert_eq!(item.content.number, number);

        let pixmaps = item.icon_pixmap();
        let sizes = [16, 20, 22, 24, 32, 48, 64];
        assert_eq!(pixmaps.len(), sizes.len());
        for (pixmap, (strip, size)) in pixmaps.iter().zip(strips().into_iter().zip(sizes)) {
            assert_eq!(pixmap.width, size);
            assert_eq!(pixmap.height, size);
            let rgba = numbered(strip, number).rgba().to_vec();
            let expected: Vec<u8> = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|pixel| [pixel[3], pixel[0], pixel[1], pixel[2]])
                .collect();
            assert_eq!(pixmap.data, expected, "{size}");
        }

        let tool_tip = item.tool_tip();
        assert_eq!(tool_tip.title, "PRism");
        assert_eq!(tool_tip.description, item.content.tooltip);
        assert_eq!(tool_tip.icon_pixmap.len(), pixmaps.len());
        for (tip, pixmap) in tool_tip.icon_pixmap.iter().zip(&pixmaps) {
            assert_eq!(tip.width, pixmap.width);
            assert_eq!(tip.height, pixmap.height);
            assert_eq!(tip.data, pixmap.data);
        }
    }

    #[test]
    fn a_new_icon_waits_for_its_first_menu() {
        let app = tauri::test::mock_app();
        let native = Native::new(app.handle().clone(), Arc::new(|_| {}));
        assert!(!native.must_wait());

        let item = Item::new(
            whole_content(),
            Arc::new(|_| {}),
            Arc::clone(&native.registered),
        );
        item.watcher_online();
        assert!(native.must_wait());

        let old = Instant::now()
            .checked_sub(FIRST_MENU_STAYS)
            .expect("a time in the past");
        *lock(&native.registered) = Some(old);
        assert!(!native.must_wait());

        item.watcher_online();
        native.remove();
        assert!(!native.must_wait());
    }

    #[test]
    fn the_rows_fit_the_screen() {
        for (height, rows) in [
            (768.0, 14),
            (800.0, 15),
            (864.0, 17),
            (1080.0, 22),
            (1440.0, 31),
        ] {
            assert_eq!(rows_for_height(height), rows, "{height}");
        }
        assert_eq!(rows_for_height(59.0), 0);
        assert_eq!(rows_for_height(0.0), 0);
    }

    #[test]
    fn only_gnome_needs_its_menu_shortened() {
        for desktops in ["GNOME", "ubuntu:GNOME", "GNOME:ubuntu", "KDE:GNOME"] {
            assert!(is_gnome(desktops), "{desktops:?}");
        }
        for desktops in [
            "",
            "KDE",
            "XFCE",
            "ubuntu",
            "gnome",
            "GNOMEX",
            "KDE:XFCE",
            "GNOME2:ubuntu",
        ] {
            assert!(!is_gnome(desktops), "{desktops:?}");
        }
    }
}
