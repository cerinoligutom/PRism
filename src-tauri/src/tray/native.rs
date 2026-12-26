//! Puts the content of the icon in the menu bar on the screen.

use std::sync::{Arc, OnceLock};

#[cfg(target_os = "macos")]
use muda::{
    Icon as MudaIcon, IconMenuItem, Menu as MudaMenu, MenuItem as MudaMenuItem, PredefinedMenuItem,
};
use tauri::image::Image;
#[cfg(not(target_os = "macos"))]
use tauri::menu::{IconMenuItem, Menu as TauriMenu, MenuItem as TauriMenuItem, PredefinedMenuItem};
#[cfg(not(target_os = "macos"))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Runtime};

use super::content::{Content, EntryDisplay, Icon, MenuItem};
#[cfg(not(target_os = "macos"))]
use super::{Choice, deliver};
use super::{ChoiceHandler, Surface, TRAY_ID};

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    #[cfg(not(target_os = "macos"))]
    choices: Arc<OnceLock<ChoiceHandler>>,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choices: Arc<OnceLock<ChoiceHandler>>) -> Self {
        #[cfg(target_os = "macos")]
        let _ = choices;
        Self {
            app,
            #[cfg(not(target_os = "macos"))]
            choices,
        }
    }
}

impl<R: Runtime> Surface for Native<R> {
    fn create(&self, content: &Content) -> Result<(), String> {
        let builder = TrayIconBuilder::with_id(TRAY_ID);
        #[cfg(target_os = "macos")]
        let builder = builder
            .icon_templated(tauri::include_image!("icons/tray/menu-bar.png"))
            .title(count_title(content.number).unwrap_or_default())
            .autosave_name("com.zeferinix.prism.tray");
        #[cfg(not(target_os = "macos"))]
        let menu = build_menu(&self.app, &content.items)?;
        #[cfg(not(target_os = "macos"))]
        let builder = builder
            .icon(numbered(&self.app, content.number))
            .show_menu_on_left_click(false)
            .menu(&menu);
        // Windows keeps the tooltip from when the icon appeared and puts it
        // before the current one, so it starts short.
        #[cfg(target_os = "windows")]
        let builder = builder.tooltip("PRism");
        #[cfg(target_os = "linux")]
        let builder = builder.title("PRism").tooltip(content.tooltip.as_str());
        #[cfg(not(target_os = "macos"))]
        let builder = {
            let choices = Arc::clone(&self.choices);
            builder.on_tray_icon_event(move |tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                    && let Some(handler) = choices.get()
                {
                    deliver(tray.app_handle(), handler, Choice::Open(None));
                }
            })
        };
        builder.build(&self.app).map_err(|err| err.to_string())?;
        Ok(())
    }

    fn update(&self, previous: Option<&Content>, next: &Content) -> Result<(), String> {
        let Some(tray) = self.app.tray_by_id(TRAY_ID) else {
            return Err("the icon in the menu bar isn't there".to_string());
        };
        if previous.is_none_or(|content| content.number != next.number) {
            apply_number(&tray, &self.app, next.number)?;
        }
        if previous.is_none_or(|content| content.tooltip != next.tooltip) {
            tray.set_tooltip(Some(next.tooltip.as_str()))
                .map_err(|err| err.to_string())?;
        }
        if previous.is_none_or(|content| content.items != next.items) {
            #[cfg(target_os = "macos")]
            {
                let items = next.items.clone();
                tray.with_inner_tray_icon(move |inner| {
                    let menu = build_menu(&items)?;
                    inner.set_menu(Some(Box::new(menu)));
                    Ok::<(), String>(())
                })
                .map_err(|err| err.to_string())??;
            }
            #[cfg(not(target_os = "macos"))]
            {
                let menu = build_menu(&self.app, &next.items)?;
                tray.set_menu(Some(menu)).map_err(|err| err.to_string())?;
            }
        }
        #[cfg(target_os = "macos")]
        if previous.is_none_or(|content| content.accessibility != next.accessibility) {
            set_accessibility(&tray, &next.accessibility)?;
        }
        Ok(())
    }

    fn remove(&self) {
        let _ = self.app.remove_tray_by_id(TRAY_ID);
    }

    fn menu_is_open(&self) -> bool {
        menu_is_open()
    }
}

#[cfg(target_os = "macos")]
fn count_title(number: usize) -> Option<String> {
    (number != 0).then(|| number.min(999).to_string())
}

#[cfg(target_os = "macos")]
fn apply_number<R: Runtime>(
    tray: &TrayIcon<R>,
    _app: &AppHandle<R>,
    number: usize,
) -> Result<(), String> {
    tray.set_title(count_title(number))
        .map_err(|err| err.to_string())
}

#[cfg(not(target_os = "macos"))]
fn apply_number<R: Runtime>(
    tray: &TrayIcon<R>,
    app: &AppHandle<R>,
    number: usize,
) -> Result<(), String> {
    tray.set_icon(Some(numbered(app, number)))
        .map_err(|err| err.to_string())
}

/// The app icon with the number on it, cut out of a strip that has it eleven
/// times: without a number, with 1 to 9, and with `9+`.
#[cfg(not(target_os = "macos"))]
fn numbered<R: Runtime>(app: &AppHandle<R>, count: usize) -> Image<'static> {
    let strip = strip(app);
    let size = strip.height() as usize;
    let left = count.min(10) * size * 4;
    let stride = size * 11 * 4;
    let rgba = strip
        .rgba()
        .chunks_exact(stride)
        .flat_map(|row| &row[left..left + size * 4])
        .copied()
        .collect();
    Image::new_owned(rgba, size as u32, size as u32)
}

/// The panel makes it as small as it likes.
#[cfg(target_os = "linux")]
fn strip<R: Runtime>(_app: &AppHandle<R>) -> Image<'static> {
    tauri::include_image!("icons/tray/numbers-64.png")
}

/// Windows shows it as it is, so it has to have the size that fits the screen.
#[cfg(target_os = "windows")]
fn strip<R: Runtime>(app: &AppHandle<R>) -> Image<'static> {
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |monitor| monitor.scale_factor());
    match (16.0 * scale).round() as u32 {
        ..=16 => tauri::include_image!("icons/tray/numbers-16.png"),
        17..=20 => tauri::include_image!("icons/tray/numbers-20.png"),
        21..=24 => tauri::include_image!("icons/tray/numbers-24.png"),
        25..=32 => tauri::include_image!("icons/tray/numbers-32.png"),
        33..=48 => tauri::include_image!("icons/tray/numbers-48.png"),
        _ => tauri::include_image!("icons/tray/numbers-64.png"),
    }
}

#[cfg(target_os = "macos")]
fn build_menu(items: &[MenuItem]) -> Result<MudaMenu, String> {
    let menu = MudaMenu::new();
    for item in items {
        match item {
            MenuItem::Heading(text) => {
                menu.append(&PredefinedMenuItem::section_header(text))
                    .map_err(|err| err.to_string())?;
            }
            MenuItem::Separator => {
                menu.append(&PredefinedMenuItem::separator())
                    .map_err(|err| err.to_string())?;
            }
            MenuItem::Entry { id, icon, display } => {
                append_entry(&menu, id, *icon, display)?;
                tag_if_opens_window(&menu, id)?;
            }
            MenuItem::Text { id, text, enabled } => {
                menu.append(&MudaMenuItem::with_id(
                    id.as_str(),
                    text.as_str(),
                    *enabled,
                    None,
                ))
                .map_err(|err| err.to_string())?;
                tag_if_opens_window(&menu, id)?;
            }
        }
    }
    Ok(menu)
}

#[cfg(not(target_os = "macos"))]
fn build_menu<R: Runtime>(app: &AppHandle<R>, items: &[MenuItem]) -> Result<TauriMenu<R>, String> {
    let menu = TauriMenu::new(app).map_err(|err| err.to_string())?;
    for item in items {
        match item {
            MenuItem::Heading(text) => {
                let item =
                    PredefinedMenuItem::section_header(app, text).map_err(|err| err.to_string())?;
                menu.append(&item).map_err(|err| err.to_string())?;
            }
            MenuItem::Separator => {
                let item = PredefinedMenuItem::separator(app).map_err(|err| err.to_string())?;
                menu.append(&item).map_err(|err| err.to_string())?;
            }
            MenuItem::Entry { id, icon, display } => {
                append_entry(app, &menu, id, *icon, display)?;
            }
            MenuItem::Text { id, text, enabled } => {
                let item =
                    TauriMenuItem::with_id(app, id.as_str(), text.as_str(), *enabled, None::<&str>)
                        .map_err(|err| err.to_string())?;
                menu.append(&item).map_err(|err| err.to_string())?;
            }
        }
    }
    Ok(menu)
}

#[cfg(target_os = "macos")]
fn append_entry(
    menu: &MudaMenu,
    id: &str,
    icon: Icon,
    display: &EntryDisplay,
) -> Result<(), String> {
    let image = icon_image(icon);
    let icon = MudaIcon::from_rgba(image.rgba().to_vec(), image.width(), image.height())
        .map_err(|err| err.to_string())?;
    let item = IconMenuItem::with_id(id, display.title.as_str(), true, Some(icon), None);
    menu.append(&item).map_err(|err| err.to_string())?;
    if let Some(subtitle) = &display.subtitle {
        set_subtitle(menu, subtitle)?;
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn append_entry<R: Runtime>(
    app: &AppHandle<R>,
    menu: &TauriMenu<R>,
    id: &str,
    icon: Icon,
    display: &EntryDisplay,
) -> Result<(), String> {
    let item = IconMenuItem::with_id(
        app,
        id,
        display.title.as_str(),
        true,
        Some(icon_image(icon)),
        None::<&str>,
    )
    .map_err(|err| err.to_string())?;
    menu.append(&item).map_err(|err| err.to_string())?;
    Ok(())
}

#[cfg(target_os = "macos")]
const OPENS_WINDOW_TAG: isize = 1;

#[cfg(target_os = "macos")]
fn tag_if_opens_window(menu: &MudaMenu, id: &str) -> Result<(), String> {
    if !super::content::opens_window(id) {
        return Ok(());
    }
    let item = last_item(menu)?;
    item.setTag(OPENS_WINDOW_TAG);
    Ok(())
}

#[cfg(target_os = "macos")]
fn last_item(menu: &MudaMenu) -> Result<objc2::rc::Retained<objc2_app_kit::NSMenuItem>, String> {
    use muda::ContextMenu;
    use objc2_app_kit::NSMenu;
    // SAFETY: muda hands out its own NSMenu, which lives as long as `menu`, and
    // the cast is that same object.
    let Some(menu) = (unsafe { menu.ns_menu().cast::<NSMenu>().as_ref() }) else {
        return Err("the menu isn't an NSMenu".to_string());
    };
    let count = menu.numberOfItems();
    if count == 0 {
        return Err("the menu has no last item".to_string());
    }
    menu.itemAtIndex(count - 1)
        .ok_or_else(|| "the menu has no last item".to_string())
}

#[cfg(target_os = "macos")]
fn set_subtitle(menu: &MudaMenu, text: &str) -> Result<(), String> {
    if !objc2::available!(macos = 14.4) {
        return Ok(());
    }
    let item = last_item(menu)?;
    item.setSubtitle(Some(&objc2_foundation::NSString::from_str(text)));
    Ok(())
}

/// Brings PRism's window in front when a menu choice opens it.
///
/// macOS only lets an app come forward while it handles the click, and Tauri
/// hands the choice over 5 to 35 ms later.
#[cfg(target_os = "macos")]
pub(super) fn watch_menu_choices() {
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{NSApplication, NSMenuItem, NSMenuWillSendActionNotification};
    use objc2_foundation::{NSNotification, NSNotificationCenter, NSString};

    let key: Retained<AnyObject> = NSString::from_str("MenuItem").into();
    let observer = RcBlock::new(move |notification: std::ptr::NonNull<NSNotification>| {
        // SAFETY: the notification is valid while its observers run.
        let Some(user_info) = (unsafe { notification.as_ref() }).userInfo() else {
            return;
        };
        let Some(item) = user_info
            .objectForKey(&key)
            .and_then(|object| object.downcast::<NSMenuItem>().ok())
        else {
            return;
        };
        if item.tag() == OPENS_WINDOW_TAG
            && let Some(mtm) = objc2::MainThreadMarker::new()
        {
            // `activate` only exists from macOS 14, and PRism runs from 13.3.
            #[allow(deprecated)]
            NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        }
    });
    // SAFETY: no queue runs the block in place on the main thread while the
    // menu handles the click.
    unsafe {
        let _ = NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSMenuWillSendActionNotification),
            None,
            None,
            &observer,
        );
    }
}

#[cfg(target_os = "macos")]
fn set_accessibility<R: Runtime>(tray: &TrayIcon<R>, label: &str) -> Result<(), String> {
    use objc2_app_kit::NSAccessibility;
    let label = label.to_string();
    let set = tray
        .with_inner_tray_icon(move |inner| {
            let Some(mtm) = objc2::MainThreadMarker::new() else {
                return false;
            };
            let Some(button) = inner.ns_status_item().and_then(|item| item.button(mtm)) else {
                return false;
            };
            button.setAccessibilityLabel(Some(&objc2_foundation::NSString::from_str(&label)));
            true
        })
        .map_err(|err| err.to_string())?;
    if set {
        Ok(())
    } else {
        Err("the icon has no button to label".to_string())
    }
}

#[cfg(target_os = "macos")]
fn menu_is_open() -> bool {
    use objc2_app_kit::NSEventTrackingRunLoopMode;
    use objc2_foundation::NSRunLoop;
    // SAFETY: NSEventTrackingRunLoopMode is a constant of AppKit.
    let tracking = unsafe { NSEventTrackingRunLoopMode };
    NSRunLoop::currentRunLoop()
        .currentMode()
        .is_some_and(|mode| &*mode == tracking)
}

#[cfg(target_os = "windows")]
fn menu_is_open() -> bool {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GUI_INMENUMODE, GUI_POPUPMENUMODE, GUITHREADINFO, GetGUIThreadInfo,
    };
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the size is set and the pointer is valid for the call.
    let asked = unsafe { GetGUIThreadInfo(GetCurrentThreadId(), &mut info) };
    asked != 0 && info.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE) != 0
}

#[cfg(target_os = "linux")]
fn menu_is_open() -> bool {
    false
}

#[cfg(target_os = "linux")]
pub(super) fn status_notifier_host_registered() -> bool {
    let registered: zbus::Result<bool> = zbus::block_on(async {
        let connection = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(2))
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

fn icon_image(icon: Icon) -> Image<'static> {
    #[cfg(target_os = "windows")]
    {
        match icon {
            Icon::AtSign => tauri::include_image!("icons/tray/small/at-sign.png"),
            Icon::Reply => tauri::include_image!("icons/tray/small/reply.png"),
            Icon::MessageSquare => tauri::include_image!("icons/tray/small/message-square.png"),
            Icon::Eye => tauri::include_image!("icons/tray/small/eye.png"),
            Icon::Pencil => tauri::include_image!("icons/tray/small/pencil.png"),
            Icon::Users => tauri::include_image!("icons/tray/small/users.png"),
            Icon::Hand => tauri::include_image!("icons/tray/small/hand.png"),
            Icon::CircleX => tauri::include_image!("icons/tray/small/circle-x.png"),
            Icon::TriangleAlert => tauri::include_image!("icons/tray/small/triangle-alert.png"),
            Icon::ArrowDownToLine => {
                tauri::include_image!("icons/tray/small/arrow-down-to-line.png")
            }
            Icon::Lock => tauri::include_image!("icons/tray/small/lock.png"),
            Icon::CircleCheck => tauri::include_image!("icons/tray/small/circle-check.png"),
            Icon::Offline => tauri::include_image!("icons/tray/small/offline.png"),
            Icon::Outage => tauri::include_image!("icons/tray/small/outage.png"),
            Icon::RateLimited => tauri::include_image!("icons/tray/small/rate-limited.png"),
            Icon::SignedOut => tauri::include_image!("icons/tray/small/signed-out.png"),
            Icon::Keychain => tauri::include_image!("icons/tray/small/keychain.png"),
            Icon::Unexpected => tauri::include_image!("icons/tray/small/unexpected.png"),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        match icon {
            Icon::AtSign => tauri::include_image!("icons/tray/at-sign.png"),
            Icon::Reply => tauri::include_image!("icons/tray/reply.png"),
            Icon::MessageSquare => tauri::include_image!("icons/tray/message-square.png"),
            Icon::Eye => tauri::include_image!("icons/tray/eye.png"),
            Icon::Pencil => tauri::include_image!("icons/tray/pencil.png"),
            Icon::Users => tauri::include_image!("icons/tray/users.png"),
            Icon::Hand => tauri::include_image!("icons/tray/hand.png"),
            Icon::CircleX => tauri::include_image!("icons/tray/circle-x.png"),
            Icon::TriangleAlert => tauri::include_image!("icons/tray/triangle-alert.png"),
            Icon::ArrowDownToLine => tauri::include_image!("icons/tray/arrow-down-to-line.png"),
            Icon::Lock => tauri::include_image!("icons/tray/lock.png"),
            Icon::CircleCheck => tauri::include_image!("icons/tray/circle-check.png"),
            Icon::Offline => tauri::include_image!("icons/tray/offline.png"),
            Icon::Outage => tauri::include_image!("icons/tray/outage.png"),
            Icon::RateLimited => tauri::include_image!("icons/tray/rate-limited.png"),
            Icon::SignedOut => tauri::include_image!("icons/tray/signed-out.png"),
            Icon::Keychain => tauri::include_image!("icons/tray/keychain.png"),
            Icon::Unexpected => tauri::include_image!("icons/tray/unexpected.png"),
        }
    }
}
