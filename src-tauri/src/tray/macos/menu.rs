//! The menu itself, made with AppKit. Tauri's and muda's menus have no grey words
//! at the end of a row, no tooltips and no dots.

use muda::{ContextMenu, Menu};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSAccessibility, NSControlStateValueOn, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use crate::tray::content::{Entry, MenuItem, Submenu};
use crate::tray::icons::Icon;
use crate::tray::{Choice, ChoiceHandler};

use super::images;
use super::target::{self, Target};
use super::text;

/// muda only holds the menu, because that's what the icon takes. The rows are
/// AppKit's own, so they can have grey words, tooltips, dots and two lines.
pub(super) fn build(items: &[MenuItem], choose: ChoiceHandler) -> Result<Menu, String> {
    let mtm = MainThreadMarker::new()
        .ok_or_else(|| "the menu of the icon has to be built on the main thread".to_string())?;
    let menu = Menu::new();
    // SAFETY: muda's menu is a live NSMenu for as long as `menu` is, and the
    // cast is that same object.
    let ns_menu = unsafe { menu.ns_menu().cast::<NSMenu>().as_ref() }
        .ok_or_else(|| "the menu of the icon isn't an NSMenu".to_string())?;
    fill_menu(ns_menu, items, choose, mtm)?;
    Ok(menu)
}

pub(super) fn fill_menu(
    menu: &NSMenu,
    items: &[MenuItem],
    choose: ChoiceHandler,
    mtm: MainThreadMarker,
) -> Result<(), String> {
    let target = target::shared(mtm, choose);
    target::attach(menu, &target);
    fill(menu, items, &target, mtm)
}

fn fill(
    menu: &NSMenu,
    items: &[MenuItem],
    target: &Target,
    mtm: MainThreadMarker,
) -> Result<(), String> {
    for item in items {
        let row = row(item, target, mtm)?;
        menu.addItem(&row);
    }
    Ok(())
}

fn row(
    item: &MenuItem,
    target: &Target,
    mtm: MainThreadMarker,
) -> Result<Retained<NSMenuItem>, String> {
    match item {
        MenuItem::Heading(title) => Ok(heading(title, mtm)),
        MenuItem::Separator => Ok(NSMenuItem::separatorItem(mtm)),
        MenuItem::Text { text, choice } => Ok(text_row(text, choice.as_ref(), target, mtm)),
        MenuItem::Entry(entry) => entry_row(entry, target, mtm),
        MenuItem::Submenu(submenu) => submenu_row(submenu, target, mtm),
    }
}

fn plain_row(title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let title = NSString::from_str(title);
    let key = NSString::from_str("");
    // SAFETY: no action is set yet, and an empty key equivalent is valid.
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &title, None, &key)
    }
}

fn heading(title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    if objc2::available!(macos = 14.0) {
        NSMenuItem::sectionHeaderWithTitle(&NSString::from_str(title), mtm)
    } else {
        old_heading(title, mtm)
    }
}

fn old_heading(title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let row = plain_row(title, mtm);
    row.setEnabled(false);
    row.setAttributedTitle(Some(&text::heading(title)));
    row
}

fn text_row(
    text: &str,
    choice: Option<&Choice>,
    target: &Target,
    mtm: MainThreadMarker,
) -> Retained<NSMenuItem> {
    let row = plain_row(text, mtm);
    match choice {
        Some(choice) => target::choose_row(&row, choice, target),
        None => row.setEnabled(false),
    }
    row
}

fn entry_row(
    entry: &Entry,
    target: &Target,
    mtm: MainThreadMarker,
) -> Result<Retained<NSMenuItem>, String> {
    let row = plain_row(&entry.title, mtm);
    target::choose_row(&row, &entry.choice, target);
    set_picture(&row, entry.icon)?;
    let words = text::entry(&entry.title, entry.dot, &entry.detail);
    row.setAttributedTitle(Some(&words.title));
    if let Some(tooltip) = &words.tooltip {
        row.setToolTip(Some(&NSString::from_str(tooltip)));
    }
    row.setAccessibilityLabel(Some(&NSString::from_str(&words.label)));
    if entry.dot {
        let dot = images::dot();
        // SAFETY: the dot is a valid on-state picture and the row never clears
        // it.
        unsafe { row.setOnStateImage(Some(&dot)) };
        row.setState(NSControlStateValueOn);
    }
    Ok(row)
}

fn submenu_row(
    submenu: &Submenu,
    target: &Target,
    mtm: MainThreadMarker,
) -> Result<Retained<NSMenuItem>, String> {
    let row = plain_row(&submenu.title, mtm);
    if let Some(icon) = submenu.icon {
        set_picture(&row, icon)?;
    }
    if let Some(count) = submenu.count {
        let (title, _) = text::columns(&submenu.title, Some(&count.to_string()));
        row.setAttributedTitle(Some(&title));
        let label = text::submenu_label(&submenu.title, count);
        row.setAccessibilityLabel(Some(&NSString::from_str(&label)));
    }
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    target::attach(&menu, target);
    fill(&menu, &submenu.items, target, mtm)?;
    row.setSubmenu(Some(&menu));
    Ok(row)
}

fn set_picture(row: &NSMenuItem, icon: Icon) -> Result<(), String> {
    let picture = images::picture(icon)?;
    row.setImage(Some(&picture));
    row.setTag(images::icon_tag(icon));
    images::show_picture(row);
    Ok(())
}

#[cfg(test)]
mod tests;
