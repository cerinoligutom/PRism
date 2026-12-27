//! The icon in the notification area on Linux, made with `ksni` instead of
//! Tauri.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use ksni::blocking::TrayMethods;
use ksni::menu::{StandardItem, Submenu};
use tauri::{AppHandle, Runtime};

use super::content::labels::{entry_label, escape, submenu_label};
use super::content::{Content, MenuItem, Submenu as ContentSubmenu, System};
use super::{Choice, ChoiceHandler, Surface, TRAY_ID, numbered};

/// How long a new icon keeps its first menu. GNOME reads the menu when the icon
/// appears, and shows rows without words if it changes meanwhile.
const FIRST_MENU_STAYS: Duration = Duration::from_secs(3);
const MISSING_ICON: &str = "the icon in the menu bar isn't there";

/// GNOME's menu doesn't scroll, and it opens a section inside itself, below its
/// row. A row takes 40 pixels there, and the bar and the edges take 60. Three
/// rows stay free for an opened section, which does scroll.
const ROW: f64 = 40.0;
const BAR_AND_EDGES: f64 = 60.0;
const OPEN_SECTION_ROWS: f64 = 3.0;

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    choose: ChoiceHandler,
    desktops: String,
    handle: Mutex<Option<ksni::blocking::Handle<Item>>>,
    registered: Arc<Mutex<Option<Instant>>>,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choose: ChoiceHandler) -> Self {
        let desktops = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        Self {
            app,
            choose,
            desktops,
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
            is_desktop(&self.desktops, "KDE"),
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
        if is_desktop(&self.desktops, "GNOME") {
            // On GNOME, the AppIndicator extension leaves a row that moved in its old
            // place and stops the arrow keys working after a closed menu changes. A
            // first update that clears the rows gives the next update new ids, unless
            // the menu is open and only the words change, keeping its sections open.
            handle
                .update(|item| {
                    if item.needs_new_ids(&next.items) {
                        item.content.items.clear();
                    }
                })
                .ok_or_else(|| MISSING_ICON.to_string())?;
        }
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
        if !is_desktop(&self.desktops, "GNOME") {
            return None;
        }
        Some(rows_for_height(screen_height(&self.app)?))
    }
}

fn is_desktop(desktops: &str, name: &str) -> bool {
    desktops.split(':').any(|desktop| desktop == name)
}

fn same_kinds(left: &[MenuItem], right: &[MenuItem]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| match (left, right) {
                (MenuItem::Heading(_), MenuItem::Heading(_))
                | (MenuItem::Separator, MenuItem::Separator)
                | (MenuItem::Entry(_), MenuItem::Entry(_))
                | (MenuItem::Text { .. }, MenuItem::Text { .. }) => true,
                (MenuItem::Submenu(left), MenuItem::Submenu(right)) => {
                    same_kinds(&left.items, &right.items)
                }
                _ => false,
            })
}

fn rows_for_height(height: f64) -> usize {
    // The cast rounds down, and makes 0 of a negative number.
    ((height - BAR_AND_EDGES) / ROW - OPEN_SECTION_ROWS) as usize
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
    kde: bool,
    hidden_row: bool,
    menu_open: bool,
}

type Activate = Box<dyn Fn(&mut Item, Option<String>) + Send>;

impl Item {
    fn new(
        content: Content,
        choose: ChoiceHandler,
        registered: Arc<Mutex<Option<Instant>>>,
        kde: bool,
    ) -> Self {
        Self {
            content,
            choose,
            registered,
            kde,
            hidden_row: false,
            menu_open: false,
        }
    }

    fn needs_new_ids(&self, next: &[MenuItem]) -> bool {
        self.content.items != next && !(self.menu_open && same_kinds(&self.content.items, next))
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
            MenuItem::Submenu(submenu) => self.submenu_item(submenu),
        }
    }

    fn submenu_item(&self, submenu: &ContentSubmenu) -> ksni::MenuItem<Self> {
        let mut rows: Vec<ksni::MenuItem<Self>> = submenu
            .items
            .iter()
            .map(|item| self.menu_item(item))
            .collect();
        if self.kde && self.hidden_row {
            // Plasma asks for a submenu's rows only after placing it on the
            // first opening. The hidden row changes the rows as the menu opens,
            // so Plasma asks in time: https://bugs.kde.org/show_bug.cgi?id=442877
            rows.push(
                StandardItem {
                    visible: false,
                    ..Default::default()
                }
                .into(),
            );
        }
        Submenu {
            label: submenu_label(System::Linux, submenu),
            icon_data: submenu
                .icon
                .map(|icon| icon.png().to_vec())
                .unwrap_or_default(),
            submenu: rows,
            ..Default::default()
        }
        .into()
    }

    fn choosing(&self, choice: Option<&Choice>) -> Activate {
        let choose = Arc::clone(&self.choose);
        let choice = choice.cloned();
        Box::new(move |_, _| {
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

    fn activate(&mut self, _x: i32, _y: i32, _xdg_token: Option<String>) {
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

    fn menu_about_to_show(&mut self) {
        if self.kde {
            self.hidden_row = !self.hidden_row;
        }
    }

    fn menu_open(&mut self) {
        self.menu_open = true;
    }

    fn menu_close(&mut self) {
        self.menu_open = false;
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        self.content
            .items
            .iter()
            .map(|item| self.menu_item(item))
            .collect()
    }

    fn tray_available(&self) {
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
        item_with(content, false)
    }

    fn item_with(content: Content, kde: bool) -> Item {
        let (_, choose) = recorded();
        Item::new(content, choose, Arc::new(Mutex::new(None)), kde)
    }

    fn content_with_submenus() -> Content {
        let mut list = shortlist(7, 0);
        list.look.limit = 2;
        list.sections = vec![ShortlistSection {
            section: Section::NeedsReply,
            items: vec![samples::pull_request(20, false)],
        }];
        build(&list, &[status(None)], System::Linux, samples::NOW)
    }

    fn submenus(item: &Item) -> Vec<(String, Vec<(String, bool)>)> {
        item.menu()
            .into_iter()
            .filter_map(|menu_item| match menu_item {
                ksni::MenuItem::Submenu(submenu) => Some((
                    submenu.label,
                    submenu
                        .submenu
                        .into_iter()
                        .map(|row| match row {
                            ksni::MenuItem::Standard(row) => (row.label, row.visible),
                            _ => panic!("a submenu holds standard rows"),
                        })
                        .collect(),
                )),
                _ => None,
            })
            .collect()
    }

    fn choose_from(menu: &[ksni::MenuItem<Item>], label: &str, item: &mut Item) {
        let found = menu
            .iter()
            .find_map(|menu_item| match menu_item {
                ksni::MenuItem::Standard(standard) if standard.label == label => Some(standard),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no menu item labelled {label:?}"));
        (found.activate)(item, None);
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
        let mut item = Item::new(whole_content(), choose, Arc::new(Mutex::new(None)), false);
        let menu = item.menu();
        let label = "Pull request 1 · web #1";

        choose_from(&menu, label, &mut item);
        choose_from(&menu, "Sync now", &mut item);
        choose_from(&menu, "Quit PRism", &mut item);
        item.activate(0, 0, None);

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
        let mut item = Item::new(content, choose, Arc::new(Mutex::new(None)), false);
        let menu = item.menu();
        let submenu = menu
            .iter()
            .find_map(|menu_item| match menu_item {
                ksni::MenuItem::Submenu(submenu) => Some(submenu),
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
        (row.activate)(&mut item, None);
        assert_eq!(*lock(&choices), vec![Choice::Open(Some(opens(7)))]);
    }

    #[test]
    fn kde_submenus_add_one_hidden_row_when_the_menu_opens() {
        let mut item = item_with(content_with_submenus(), true);
        let before = submenus(&item);
        let labels: Vec<&str> = before.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(labels, ["5 more", "Needs your reply (1)"]);
        let root_rows = item.menu().len();

        item.menu_about_to_show();
        let mut expected = before.clone();
        for (_, rows) in &mut expected {
            rows.push((String::new(), false));
        }
        assert_eq!(submenus(&item), expected);
        assert_eq!(item.menu().len(), root_rows);

        item.menu_about_to_show();
        assert_eq!(submenus(&item), before);
        assert_eq!(item.menu().len(), root_rows);
    }

    #[test]
    fn elsewhere_submenus_do_not_change_when_the_menu_opens() {
        let mut item = item_with(content_with_submenus(), false);
        let before = submenus(&item);
        let labels: Vec<&str> = before.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(labels, ["5 more", "Needs your reply (1)"]);

        item.menu_about_to_show();
        assert_eq!(submenus(&item), before);
        item.menu_about_to_show();
        assert_eq!(submenus(&item), before);
    }

    #[test]
    fn gnome_rows_need_new_ids_unless_the_open_menu_keeps_the_same_kinds() {
        fn text(label: &str) -> MenuItem {
            MenuItem::Text {
                text: label.to_string(),
                choice: None,
            }
        }
        fn submenu(title: &str, items: Vec<MenuItem>) -> MenuItem {
            MenuItem::Submenu(ContentSubmenu {
                icon: None,
                title: title.to_string(),
                count: None,
                items,
            })
        }
        let rows = || vec![text("one"), text("two")];
        let cases = [
            ("same rows, closed", rows(), rows(), false, false),
            ("same rows, open", rows(), rows(), true, false),
            (
                "other words, closed",
                rows(),
                vec![text("one"), text("three")],
                false,
                true,
            ),
            (
                "other words, open",
                rows(),
                vec![text("one"), text("three")],
                true,
                false,
            ),
            (
                "row more at the top, closed",
                rows(),
                vec![text("new"), text("one"), text("two")],
                false,
                true,
            ),
            (
                "row more at the top, open",
                rows(),
                vec![text("new"), text("one"), text("two")],
                true,
                true,
            ),
            (
                "row less in a submenu only, closed",
                vec![text("top"), submenu("section", rows())],
                vec![text("top"), submenu("section", vec![text("one")])],
                false,
                true,
            ),
            (
                "row less in a submenu only, open",
                vec![text("top"), submenu("section", rows())],
                vec![text("top"), submenu("section", vec![text("one")])],
                true,
                true,
            ),
            (
                "other kinds in other places, closed",
                rows(),
                vec![MenuItem::Separator, MenuItem::Separator],
                false,
                true,
            ),
            (
                "other kinds in other places, open",
                rows(),
                vec![MenuItem::Separator, MenuItem::Separator],
                true,
                true,
            ),
        ];
        for (name, shown, next, open, expected) in cases {
            let content = Content {
                number: 0,
                tooltip: String::new(),
                accessibility: String::new(),
                items: shown,
            };
            let mut item = item_with(content, false);
            item.menu_open();
            if !open {
                item.menu_close();
            }
            assert_eq!(item.needs_new_ids(&next), expected, "{name}");
        }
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
            false,
        );
        item.tray_available();
        assert!(native.must_wait());

        let old = Instant::now()
            .checked_sub(FIRST_MENU_STAYS)
            .expect("a time in the past");
        *lock(&native.registered) = Some(old);
        assert!(!native.must_wait());

        item.tray_available();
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
    fn a_desktop_is_a_colon_separated_part_of_the_name() {
        for (desktops, gnome, kde) in [
            ("GNOME", true, false),
            ("ubuntu:GNOME", true, false),
            ("GNOME:ubuntu", true, false),
            ("KDE:GNOME", true, true),
            ("KDE", false, true),
            ("ubuntu:KDE", false, true),
            ("", false, false),
            ("XFCE", false, false),
            ("ubuntu", false, false),
            ("gnome", false, false),
            ("GNOMEX", false, false),
            ("kde", false, false),
            ("KDEX", false, false),
            ("KDE:XFCE", false, true),
            ("GNOME2:ubuntu", false, false),
        ] {
            assert_eq!(is_desktop(desktops, "GNOME"), gnome, "{desktops:?} GNOME");
            assert_eq!(is_desktop(desktops, "KDE"), kde, "{desktops:?} KDE");
        }
    }
}
