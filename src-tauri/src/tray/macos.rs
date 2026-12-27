//! The icon in the menu bar of macOS.

mod images;
mod menu;
mod target;
#[cfg(test)]
mod tests;
mod text;

use std::sync::Arc;

use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Runtime};

use super::content::Content;
use super::{ChoiceHandler, Surface, TRAY_ID};

pub(super) struct Native<R: Runtime> {
    app: AppHandle<R>,
    choose: ChoiceHandler,
}

impl<R: Runtime> Native<R> {
    pub(super) fn new(app: AppHandle<R>, choose: ChoiceHandler) -> Self {
        Self { app, choose }
    }
}

impl<R: Runtime> Surface for Native<R> {
    fn create(&self, content: &Content) -> Result<(), String> {
        TrayIconBuilder::with_id(TRAY_ID)
            .icon_templated(tauri::include_image!("icons/tray/menu-bar.png"))
            .title(count_title(content.number).unwrap_or_default())
            .autosave_name("com.zeferinix.prism.tray")
            .build(&self.app)
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    fn update(&self, previous: Option<&Content>, next: &Content) -> Result<(), String> {
        let Some(tray) = self.app.tray_by_id(TRAY_ID) else {
            return Err("the icon in the menu bar isn't there".to_string());
        };
        if previous.is_none_or(|content| content.number != next.number) {
            tray.set_title(count_title(next.number))
                .map_err(|err| err.to_string())?;
        }
        if previous.is_none_or(|content| content.tooltip != next.tooltip) {
            tray.set_tooltip(Some(next.tooltip.as_str()))
                .map_err(|err| err.to_string())?;
        }
        if previous.is_none_or(|content| content.items != next.items) {
            let items = next.items.clone();
            let choose = Arc::clone(&self.choose);
            tray.with_inner_tray_icon(move |inner| {
                let menu = menu::build(&items, choose)?;
                inner.set_menu(Some(Box::new(menu)));
                Ok::<(), String>(())
            })
            .map_err(|err| err.to_string())??;
        }
        if previous.is_none_or(|content| content.accessibility != next.accessibility) {
            set_accessibility(&tray, &next.accessibility)?;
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

fn count_title(number: usize) -> Option<String> {
    (number != 0).then(|| number.min(999).to_string())
}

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

fn menu_is_open() -> bool {
    use objc2_app_kit::NSEventTrackingRunLoopMode;
    use objc2_foundation::NSRunLoop;
    // SAFETY: NSEventTrackingRunLoopMode is a constant of AppKit.
    let tracking = unsafe { NSEventTrackingRunLoopMode };
    NSRunLoop::currentRunLoop()
        .currentMode()
        .is_some_and(|mode| &*mode == tracking)
}
