//! The icon in the notification area of Windows.

use std::sync::Arc;

use tauri::image::Image;
use tauri::menu::{IconMenuItem, IsMenuItem, Menu, MenuItem as PlainItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Runtime};

use super::content::labels::{entry_label, escape, submenu_label};
use super::content::{Content, MenuItem, System};
use super::{Choice, ChoiceHandler, Surface, TRAY_ID, numbered};

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    choose: ChoiceHandler,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choose: ChoiceHandler) -> Self {
        let chosen = Arc::clone(&choose);
        app.on_menu_event(move |_, event| {
            if let Some(choice) = Choice::from_id(event.id().0.as_str()) {
                chosen(choice);
            }
        });
        Self { app, choose }
    }
}

impl<R: Runtime> Surface for Native<R> {
    fn create(&self, content: &Content) -> Result<(), String> {
        let menu = build_menu(&self.app, &content.items).map_err(|err| err.to_string())?;
        let choose = Arc::clone(&self.choose);
        TrayIconBuilder::with_id(TRAY_ID)
            .icon(numbered(strip(&self.app), content.number))
            .show_menu_on_left_click(false)
            .menu(&menu)
            // Screen readers on Windows say the tooltip the icon appeared with
            // and then the current one, so the first has no number.
            .tooltip("PRism")
            .on_tray_icon_event(move |_, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    choose(Choice::Open(None));
                }
            })
            .build(&self.app)
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    fn update(&self, previous: Option<&Content>, next: &Content) -> Result<(), String> {
        let Some(tray) = self.app.tray_by_id(TRAY_ID) else {
            return Err("the icon in the menu bar isn't there".to_string());
        };
        if previous.is_none_or(|content| content.number != next.number) {
            tray.set_icon(Some(numbered(strip(&self.app), next.number)))
                .map_err(|err| err.to_string())?;
        }
        if previous.is_none_or(|content| content.tooltip != next.tooltip) {
            tray.set_tooltip(Some(next.tooltip.as_str()))
                .map_err(|err| err.to_string())?;
        }
        if previous.is_none_or(|content| content.items != next.items) {
            let menu = build_menu(&self.app, &next.items).map_err(|err| err.to_string())?;
            tray.set_menu(Some(menu)).map_err(|err| err.to_string())?;
        }
        Ok(())
    }

    fn remove(&self) {
        let _ = self.app.remove_tray_by_id(TRAY_ID);
    }

    fn must_wait(&self) -> bool {
        menu_is_open()
    }
}

fn build_menu<R: Runtime>(app: &AppHandle<R>, items: &[MenuItem]) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;
    for item in items {
        menu.append(&*native_item(app, item)?)?;
    }
    Ok(menu)
}

fn native_item<R: Runtime>(
    app: &AppHandle<R>,
    item: &MenuItem,
) -> tauri::Result<Box<dyn IsMenuItem<R>>> {
    Ok(match item {
        MenuItem::Heading(text) => Box::new(PredefinedMenuItem::section_header(
            app,
            &escape(System::Windows, text),
        )?),
        MenuItem::Separator => Box::new(PredefinedMenuItem::separator(app)?),
        MenuItem::Entry(entry) => Box::new(IconMenuItem::with_id(
            app,
            entry.choice.id(),
            entry_label(System::Windows, entry),
            true,
            Some(entry.icon.image()),
            None::<&str>,
        )?),
        MenuItem::Text { text, choice } => Box::new(PlainItem::with_id(
            app,
            choice.as_ref().map(Choice::id).unwrap_or_default(),
            escape(System::Windows, text),
            choice.is_some(),
            None::<&str>,
        )?),
        MenuItem::Submenu(submenu) => {
            let native = tauri::menu::Submenu::with_id_and_icon(
                app,
                "",
                submenu_label(System::Windows, submenu),
                true,
                submenu.icon.map(|icon| icon.image()),
            )?;
            for item in &submenu.items {
                native.append(&*native_item(app, item)?)?;
            }
            Box::new(native)
        }
    })
}

/// Windows shows it as it is, so it has to have the size that fits the screen.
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
