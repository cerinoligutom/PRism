//! The icon in the notification area on Linux, made with `ksni` instead of
//! Tauri.

use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use tauri::{AppHandle, Runtime};

use super::content::{Content, Icon, MenuItem, choice_from_id};
use super::{Choice, ChoiceHandler, Surface, TRAY_ID, deliver, numbered};

/// How long a new icon keeps its first menu. GNOME reads the menu when the icon
/// appears, and shows rows without words if it changes meanwhile.
const FIRST_MENU_STAYS: Duration = Duration::from_secs(3);
const MISSING_ICON: &str = "the icon in the menu bar isn't there";

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    choices: Arc<OnceLock<ChoiceHandler>>,
    handle: Mutex<Option<ksni::blocking::Handle<Item>>>,
    registered: Arc<Mutex<Option<Instant>>>,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choices: Arc<OnceLock<ChoiceHandler>>) -> Self {
        Self {
            app,
            choices,
            handle: Mutex::new(None),
            registered: Arc::new(Mutex::new(None)),
        }
    }

    fn choose(&self) -> ChoiceHandler {
        let app = self.app.clone();
        let choices = Arc::clone(&self.choices);
        Arc::new(move |choice| {
            if let Some(handler) = choices.get() {
                deliver(&app, handler, choice);
            }
        })
    }
}

impl<R: Runtime> Surface for Native<R> {
    fn create(&self, content: &Content) -> Result<(), String> {
        let item = Item::new(content.clone(), self.choose(), Arc::clone(&self.registered));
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
}

struct Item {
    content: Content,
    /// Called while `ksni` holds its lock. It must never wait for the main
    /// thread, because `handle.update` waits for that lock; `deliver` only
    /// posts to it.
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
                label: text.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator => ksni::MenuItem::Separator,
            MenuItem::Entry { id, icon, display } => StandardItem {
                label: display.title.clone(),
                icon_data: icon_png(*icon).to_vec(),
                activate: self.activate_item(id),
                ..Default::default()
            }
            .into(),
            MenuItem::Text { id, text, enabled } => StandardItem {
                label: text.clone(),
                enabled: *enabled,
                activate: self.activate_item(id),
                ..Default::default()
            }
            .into(),
        }
    }

    fn activate_item(&self, id: &str) -> Box<dyn Fn(&mut Self) + Send> {
        let choose = Arc::clone(&self.choose);
        let choice = choice_from_id(id);
        Box::new(move |_| {
            if let Some(choice) = choice.clone() {
                (choose)(choice);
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

fn icon_png(icon: Icon) -> &'static [u8] {
    match icon {
        Icon::AtSign => include_bytes!("../../icons/tray/at-sign.png"),
        Icon::Reply => include_bytes!("../../icons/tray/reply.png"),
        Icon::MessageSquare => include_bytes!("../../icons/tray/message-square.png"),
        Icon::Eye => include_bytes!("../../icons/tray/eye.png"),
        Icon::Pencil => include_bytes!("../../icons/tray/pencil.png"),
        Icon::Users => include_bytes!("../../icons/tray/users.png"),
        Icon::Hand => include_bytes!("../../icons/tray/hand.png"),
        Icon::CircleX => include_bytes!("../../icons/tray/circle-x.png"),
        Icon::TriangleAlert => include_bytes!("../../icons/tray/triangle-alert.png"),
        Icon::ArrowDownToLine => include_bytes!("../../icons/tray/arrow-down-to-line.png"),
        Icon::Lock => include_bytes!("../../icons/tray/lock.png"),
        Icon::CircleCheck => include_bytes!("../../icons/tray/circle-check.png"),
        Icon::Offline => include_bytes!("../../icons/tray/offline.png"),
        Icon::Outage => include_bytes!("../../icons/tray/outage.png"),
        Icon::RateLimited => include_bytes!("../../icons/tray/rate-limited.png"),
        Icon::SignedOut => include_bytes!("../../icons/tray/signed-out.png"),
        Icon::Keychain => include_bytes!("../../icons/tray/keychain.png"),
        Icon::Unexpected => include_bytes!("../../icons/tray/unexpected.png"),
    }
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
    use std::sync::OnceLock;

    use ksni::Tray;
    use prism_core::model::{
        AskKind, OpenPullRequest, PullRequestKey, SyncPhase, SyncProblem, SyncStatus,
    };
    use prism_core::outlet::{Shortlist, ShortlistItem, Shortlisted};
    use tauri::test::mock_app;

    use super::super::content::{System, build};
    use super::*;

    fn request(id: &str) -> OpenPullRequest {
        OpenPullRequest {
            pull_request: PullRequestKey {
                account_id: 1,
                id: id.to_string(),
            },
            ask: Some("ask-1".to_string()),
        }
    }

    fn item(
        title: &str,
        reason: &str,
        place: &str,
        kind: AskKind,
        opens: OpenPullRequest,
    ) -> ShortlistItem {
        ShortlistItem {
            title: title.to_string(),
            reason: reason.to_string(),
            place: place.to_string(),
            kind,
            opens,
        }
    }

    fn idle_status() -> SyncStatus {
        SyncStatus {
            account_id: 1,
            phase: SyncPhase::Waiting,
            last_synced_at: Some(100),
            next_sync_at: Some(160),
            progress: None,
            problem: None,
            unreadable: Vec::new(),
            budget: None,
        }
    }

    fn problem_status(problem: SyncProblem) -> SyncStatus {
        SyncStatus {
            problem: Some(problem),
            ..idle_status()
        }
    }

    fn whole_shortlist() -> Shortlist {
        Shortlist {
            new: Shortlisted {
                items: vec![item(
                    "Fix the token refresh & retry",
                    "ada replied in auth.rs:42",
                    "acme/web #482",
                    AskKind::Reply,
                    request("PR_1"),
                )],
                more: 4,
            },
            waiting: Shortlisted {
                items: vec![item(
                    "Add a limit to the export",
                    "ben asked you to review",
                    "acme/api #77",
                    AskKind::ReviewRequested,
                    request("PR_2"),
                )],
                more: 0,
            },
        }
    }

    fn whole_content() -> Content {
        build(
            &whole_shortlist(),
            &[problem_status(SyncProblem::SignedOut)],
            System::Linux,
        )
    }

    fn png(icon: Icon) -> Vec<u8> {
        let path = format!(
            "{}/icons/tray/{}.png",
            env!("CARGO_MANIFEST_DIR"),
            icon.name()
        );
        std::fs::read(path).expect("the icon file")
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

    #[derive(Debug)]
    enum Expected {
        Standard {
            label: &'static str,
            enabled: bool,
            icon: Option<Icon>,
        },
        Separator,
    }

    impl Expected {
        fn standard(label: &'static str, enabled: bool, icon: Option<Icon>) -> Self {
            Self::Standard {
                label,
                enabled,
                icon,
            }
        }
    }

    #[test]
    fn the_menu_shows_a_whole_content_in_order() {
        let content = whole_content();
        let item = without_icon(content);
        let menu = item.menu();
        let expected = [
            Expected::standard(
                "Signed out · Open PRism to sign in again",
                true,
                Some(Icon::SignedOut),
            ),
            Expected::Separator,
            Expected::standard("New", false, None),
            Expected::standard(
                "Fix the token refresh & retry · ada replied in auth.rs:42 · acme/web #482",
                true,
                Some(Icon::Reply),
            ),
            Expected::standard("4 more", true, None),
            Expected::standard("Also waiting for you", false, None),
            Expected::standard(
                "Add a limit to the export · ben asked you to review · acme/api #77",
                true,
                Some(Icon::Eye),
            ),
            Expected::Separator,
            Expected::standard("Open PRism", true, None),
            Expected::standard("Sync now", true, None),
            Expected::Separator,
            Expected::standard("Quit PRism", true, None),
        ];
        assert_eq!(menu.len(), expected.len());
        for (index, (actual, wanted)) in menu.iter().zip(expected).enumerate() {
            match (actual, wanted) {
                (
                    ksni::MenuItem::Standard(standard),
                    Expected::Standard {
                        label,
                        enabled,
                        icon,
                    },
                ) => {
                    assert_eq!(standard.label, label, "item {index}");
                    assert_eq!(standard.enabled, enabled, "item {index}");
                    match icon {
                        Some(icon) => assert_eq!(standard.icon_data, png(icon), "item {index}"),
                        None => assert!(standard.icon_data.is_empty(), "item {index}"),
                    }
                }
                (ksni::MenuItem::Separator, Expected::Separator) => {}
                _ => panic!("unexpected menu item {index}"),
            }
        }
    }

    #[test]
    fn a_line_that_cannot_be_chosen_is_disabled() {
        let content = build(&Shortlist::default(), &[idle_status()], System::Linux);
        let menu = without_icon(content).menu();
        let Some(ksni::MenuItem::Standard(standard)) = menu.first() else {
            panic!("the first item is a standard item");
        };
        assert_eq!(standard.label, "Nothing needs you right now");
        assert!(!standard.enabled);
    }

    #[test]
    fn every_menu_picture_is_the_png_of_its_name() {
        let icons = [
            Icon::AtSign,
            Icon::Reply,
            Icon::MessageSquare,
            Icon::Eye,
            Icon::Pencil,
            Icon::Users,
            Icon::Hand,
            Icon::CircleX,
            Icon::TriangleAlert,
            Icon::ArrowDownToLine,
            Icon::Lock,
            Icon::CircleCheck,
            Icon::Offline,
            Icon::Outage,
            Icon::RateLimited,
            Icon::SignedOut,
            Icon::Keychain,
            Icon::Unexpected,
        ];
        for icon in icons {
            assert_eq!(icon_png(icon), png(icon), "{icon:?}");
        }
    }

    #[test]
    fn choosing_an_item_or_clicking_the_icon_hands_over_its_choice() {
        let first = request("PR_1");
        let content = whole_content();
        let (choices, choose) = recorded();
        let mut item = Item::new(content, choose, Arc::new(Mutex::new(None)));
        let menu = item.menu();

        choose_from(
            &menu,
            "Fix the token refresh & retry · ada replied in auth.rs:42 · acme/web #482",
            &mut item,
        );
        choose_from(&menu, "4 more", &mut item);
        choose_from(&menu, "Sync now", &mut item);
        choose_from(&menu, "Quit PRism", &mut item);
        item.activate(0, 0);

        assert_eq!(
            *lock(&choices),
            vec![
                Choice::Open(Some(first)),
                Choice::Open(None),
                Choice::SyncNow,
                Choice::Quit,
                Choice::Open(None),
            ]
        );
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
        let app = mock_app();
        let native = Native::new(app.handle().clone(), Arc::new(OnceLock::new()));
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
}
