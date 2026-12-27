//! The menu itself, made with AppKit. Tauri's and muda's menus have no grey words
//! at the end of a row, no tooltips and no dots.

use muda::{ContextMenu, Menu};
use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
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

fn plain_row(title: &str, action: Option<Sel>, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let title = NSString::from_str(title);
    let key = NSString::from_str("");
    // SAFETY: the action is one of our own selectors or absent, and an empty
    // key equivalent is valid.
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &title, action, &key)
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
    let row = plain_row(title, None, mtm);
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
    let action = choice.map(|_| sel!(choose:));
    let row = plain_row(text, action, mtm);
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
    let row = plain_row(&entry.title, Some(sel!(choose:)), mtm);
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
    let row = plain_row(&submenu.title, None, mtm);
    if let Some(icon) = submenu.icon {
        set_picture(&row, icon)?;
    }
    if let Some(count) = submenu.count {
        let title = text::columns(&submenu.title, &count.to_string());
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
mod tests {
    use std::sync::{Arc, Mutex};

    use objc2::msg_send;
    use objc2::runtime::NSObjectProtocol;
    use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn};
    use objc2_foundation::{NSInteger, NSString};

    use super::*;
    use crate::tray::content::Detail;
    use crate::tray::samples;

    const LONG_TITLE: &str =
        "Move the settings page to the new form components and make every field clear";

    fn marker() -> MainThreadMarker {
        // SAFETY: AppKit makes menus, pictures and strings on any thread, and
        // nothing here is ever shown.
        unsafe { MainThreadMarker::new_unchecked() }
    }

    fn recorder() -> (ChoiceHandler, Arc<Mutex<Vec<Choice>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let choose: ChoiceHandler = Arc::new(move |choice| {
            sink.lock().unwrap().push(choice);
        });
        (choose, seen)
    }

    fn sample_menu(items: &[MenuItem], choose: ChoiceHandler) -> Retained<NSMenu> {
        let menu = NSMenu::new(marker());
        menu.setAutoenablesItems(false);
        fill_menu(&menu, items, choose, marker()).unwrap();
        menu
    }

    fn row(menu: &NSMenu, index: NSInteger) -> Retained<NSMenuItem> {
        menu.itemAtIndex(index).unwrap()
    }

    fn text(value: &str) -> Option<String> {
        Some(value.to_string())
    }

    fn entry(title: &str, dot: bool, detail: Detail, choice: Choice) -> MenuItem {
        MenuItem::Entry(Entry {
            choice,
            icon: Icon::Eye,
            title: title.to_string(),
            dot,
            detail,
        })
    }

    fn simple_entry(title: &str) -> MenuItem {
        short_entry(title, false, None, None)
    }

    fn short_entry(title: &str, dot: bool, end: Option<&str>, tip: Option<&str>) -> MenuItem {
        entry(
            title,
            dot,
            Detail::Short {
                end: end.map(str::to_string),
                tip: tip.map(str::to_string),
            },
            Choice::SyncNow,
        )
    }

    fn full_entry(title: &str, dot: bool, reason: &str, place: &str) -> MenuItem {
        entry(
            title,
            dot,
            Detail::Full {
                reason: reason.to_string(),
                place: place.to_string(),
            },
            Choice::SyncNow,
        )
    }

    fn plain_text(text: &str, choice: Option<Choice>) -> MenuItem {
        MenuItem::Text {
            text: text.to_string(),
            choice,
        }
    }

    fn submenu(
        title: &str,
        icon: Option<Icon>,
        count: Option<usize>,
        items: Vec<MenuItem>,
    ) -> MenuItem {
        MenuItem::Submenu(Submenu {
            icon,
            title: title.to_string(),
            count,
            items,
        })
    }

    fn label(item: &NSMenuItem) -> Option<String> {
        item.accessibilityLabel().map(|label| label.to_string())
    }

    fn tip(item: &NSMenuItem) -> Option<String> {
        item.toolTip().map(|tip| tip.to_string())
    }

    fn assert_entry_rows(menu: &NSMenu) {
        let short = row(menu, 2);
        assert!(short.isEnabled());
        assert_eq!(
            short.attributedTitle().unwrap().string().to_string(),
            "Keep the order of the columns\tOpen PRism"
        );
        assert_eq!(short.action(), Some(sel!(choose:)));
        assert!(short.target().is_some());
        let represented = short.representedObject().unwrap();
        assert_eq!(
            represented.downcast_ref::<NSString>().unwrap().to_string(),
            Choice::SyncNow.id()
        );
        assert_eq!(short.tag(), images::icon_tag(Icon::Eye));
        assert_eq!(short.image().unwrap().size().width, 16.0);
        assert_eq!(short.image().unwrap().size().height, 16.0);
        if short.respondsToSelector(sel!(preferredImageVisibility)) {
            let visibility: NSInteger = unsafe { msg_send![&*short, preferredImageVisibility] };
            assert_eq!(visibility, 1);
        }
        assert_eq!(short.state(), NSControlStateValueOn);
        assert_eq!(short.onStateImage().unwrap().size().width, 7.0);
        assert_eq!(short.onStateImage().unwrap().size().height, 7.0);

        let full = row(menu, 3);
        assert!(full.isEnabled());
        assert_eq!(
            full.attributedTitle().unwrap().string().to_string(),
            "Fix the cache\nben asked you to review · acme/web #42"
        );
        assert_eq!(full.state(), NSControlStateValueOff);
    }

    fn assert_text_and_submenu_rows(menu: &NSMenu) {
        let text = row(menu, 4);
        assert!(text.isEnabled());
        assert_eq!(text.title().to_string(), "Open PRism");
        assert_eq!(text.action(), Some(sel!(choose:)));
        assert!(text.target().is_some());
        assert!(text.representedObject().is_some());

        let disabled = row(menu, 5);
        assert!(!disabled.isEnabled());
        assert_eq!(disabled.title().to_string(), "Nothing needs you right now");
        assert_eq!(disabled.action(), None);
        assert!(disabled.target().is_none());
        assert!(disabled.representedObject().is_none());

        let section = row(menu, 6);
        assert!(section.isEnabled());
        assert_eq!(
            section.attributedTitle().unwrap().string().to_string(),
            "Ready to merge\t8"
        );
        assert_eq!(section.tag(), images::icon_tag(Icon::CircleCheck));
        assert_ne!(section.action(), Some(sel!(choose:)));
        let submenu = section.submenu().unwrap();
        assert!(!submenu.autoenablesItems());
        assert!(submenu.delegate().is_some());
        assert_eq!(submenu.numberOfItems(), 2);
        assert_eq!(
            submenu.itemAtIndex(0).unwrap().title().to_string(),
            "Add the release notes script"
        );
        assert!(submenu.itemAtIndex(1).unwrap().isSeparatorItem());

        let more = row(menu, 7);
        assert!(more.isEnabled());
        assert_eq!(more.title().to_string(), "More");
        let submenu = more.submenu().unwrap();
        assert!(!submenu.autoenablesItems());
        assert!(submenu.delegate().is_some());
        assert_eq!(submenu.numberOfItems(), 1);
    }

    fn assert_heading(row: &NSMenuItem) {
        if objc2::available!(macos = 14.0) {
            assert!(row.isSectionHeader());
            assert!(row.isEnabled());
            assert_eq!(row.title().to_string(), "New");
        } else {
            assert!(!row.isEnabled());
            assert_eq!(row.attributedTitle().unwrap().string().to_string(), "New");
        }
        assert_eq!(row.action(), None);
    }

    #[test]
    fn every_kind_of_row_is_in_the_menu() {
        let (choose, _) = recorder();
        let items = vec![
            MenuItem::Heading("New".to_string()),
            MenuItem::Separator,
            short_entry(
                "Keep the order of the columns",
                true,
                Some("Open PRism"),
                Some("ada · acme/web #1"),
            ),
            full_entry(
                "Fix the cache",
                false,
                "ben asked you to review",
                "acme/web #42",
            ),
            plain_text("Open PRism", Some(Choice::SyncNow)),
            plain_text("Nothing needs you right now", None),
            submenu(
                "Ready to merge",
                Some(Icon::CircleCheck),
                Some(8),
                vec![
                    simple_entry("Add the release notes script"),
                    MenuItem::Separator,
                ],
            ),
            submenu(
                "More",
                None,
                None,
                vec![plain_text("Nothing needs you right now", None)],
            ),
        ];
        let menu = sample_menu(&items, choose);

        assert_eq!(menu.numberOfItems(), 8);
        assert!(!menu.autoenablesItems());
        assert_heading(&row(&menu, 0));
        let separator = row(&menu, 1);
        assert!(separator.isSeparatorItem());
        assert!(!separator.isEnabled());
        assert_entry_rows(&menu);
        assert_text_and_submenu_rows(&menu);
    }

    #[test]
    fn the_row_keeps_the_whole_title_before_the_attributed_one() {
        let (choose, _) = recorder();
        let items = vec![
            entry(
                LONG_TITLE,
                false,
                Detail::Short {
                    end: Some("Open PRism".to_string()),
                    tip: None,
                },
                Choice::SyncNow,
            ),
            entry(
                LONG_TITLE,
                false,
                Detail::Full {
                    reason: "ada asked you to review".to_string(),
                    place: "acme/web #42".to_string(),
                },
                Choice::SyncNow,
            ),
        ];
        let menu = sample_menu(&items, choose);

        let short = row(&menu, 0);
        assert_ne!(
            short.attributedTitle().unwrap().string().to_string(),
            format!("{LONG_TITLE}\tOpen PRism")
        );
        assert!(
            short
                .attributedTitle()
                .unwrap()
                .string()
                .to_string()
                .starts_with("Move the settings")
        );

        let full = row(&menu, 1);
        assert_ne!(
            full.attributedTitle().unwrap().string().to_string(),
            format!("{LONG_TITLE}\nada asked you to review · acme/web #42")
        );
    }

    fn row_details(item: &MenuItem) -> (Option<String>, Option<String>) {
        let menu = sample_menu(std::slice::from_ref(item), recorder().0);
        let row = row(&menu, 0);
        (tip(&row), label(&row))
    }

    #[test]
    fn tips_and_labels_for_other_rows() {
        let cases: [(MenuItem, Option<&str>, &str); 6] = [
            (MenuItem::Heading("New".to_string()), None, "New"),
            (MenuItem::Separator, None, ""),
            (
                plain_text("Open PRism", Some(Choice::SyncNow)),
                None,
                "Open PRism",
            ),
            (
                plain_text("Nothing needs you right now", None),
                None,
                "Nothing needs you right now",
            ),
            (
                submenu("Ready to merge", None, Some(8), Vec::new()),
                None,
                "Ready to merge, 8",
            ),
            (submenu("More", None, None, Vec::new()), None, "More"),
        ];
        for (item, expected_tip, expected_label) in cases {
            let (tip, accessibility) = row_details(&item);
            assert_eq!(tip, expected_tip.map(str::to_string));
            assert_eq!(accessibility, Some(expected_label.to_string()));
        }
    }

    #[test]
    fn tips_and_labels_for_short_entries() {
        let not_cut = short_entry(
            "Fix the cache",
            true,
            Some("Open PRism"),
            Some("Why · Where"),
        );
        assert_eq!(
            row_details(&not_cut),
            (text("Why · Where"), text("Fix the cache, new, Why, Where"))
        );

        let cut_with_tip = short_entry(LONG_TITLE, false, Some("Open PRism"), Some("Why · Where"));
        assert_eq!(
            row_details(&cut_with_tip),
            (
                text(&format!("{LONG_TITLE}\nWhy · Where")),
                text(&format!("{LONG_TITLE}, Why, Where"))
            )
        );

        let cut_without_tip = short_entry(LONG_TITLE, false, Some("Open PRism"), None);
        assert_eq!(
            row_details(&cut_without_tip),
            (text(LONG_TITLE), text(&format!("{LONG_TITLE}, Open PRism")))
        );
    }

    #[test]
    fn tips_and_labels_for_full_entries() {
        let not_cut = full_entry(
            "Fix the cache",
            false,
            "ada asked you to review",
            "acme/web #42",
        );
        assert_eq!(
            row_details(&not_cut),
            (
                None,
                text("Fix the cache, ada asked you to review, acme/web #42")
            )
        );

        let reason = "ben-okafor replied in worker.rs:142, and there is a lot more to say about it";
        let cut = full_entry("Fix the cache", true, reason, "acme/web #482");
        assert_eq!(
            row_details(&cut),
            (
                text(&format!("Fix the cache\n{reason} · acme/web #482")),
                text(&format!("Fix the cache, new, {reason}, acme/web #482"))
            )
        );
    }

    #[test]
    fn choosing_a_row_hands_over_its_choice() {
        let (choose, seen) = recorder();
        let items = vec![
            entry(
                "Fix the cache",
                false,
                Detail::Short {
                    end: None,
                    tip: None,
                },
                Choice::SyncNow,
            ),
            MenuItem::Text {
                text: "Quit PRism".to_string(),
                choice: Some(Choice::Quit),
            },
            MenuItem::Text {
                text: "Nothing needs you right now".to_string(),
                choice: None,
            },
        ];
        let menu = sample_menu(&items, choose);

        let first = row(&menu, 0);
        let second = row(&menu, 1);
        let without = row(&menu, 2);
        assert_eq!(first.action(), Some(sel!(choose:)));
        assert_eq!(second.action(), Some(sel!(choose:)));
        assert_eq!(without.action(), None);
        assert!(without.target().is_none());

        let target = first.target().unwrap();
        // SAFETY: the target implements the row's own action and the sender is
        // the row it belongs to.
        let _: () = unsafe { msg_send![&*target, choose: &*first] };
        assert_eq!(*seen.lock().unwrap(), vec![Choice::SyncNow]);

        // SAFETY: same as above, with the second row.
        let _: () = unsafe { msg_send![&*target, choose: &*second] };
        assert_eq!(*seen.lock().unwrap(), vec![Choice::SyncNow, Choice::Quit]);

        // SAFETY: the action must hand over nothing for a row without a
        // choice.
        let _: () = unsafe { msg_send![&*target, choose: &*without] };
        assert_eq!(*seen.lock().unwrap(), vec![Choice::SyncNow, Choice::Quit]);
    }

    #[test]
    fn an_open_choice_is_written_as_the_represented_object() {
        let (choose, _) = recorder();
        let choice = Choice::Open(Some(samples::opens(7)));
        let items = vec![entry(
            "Fix the cache",
            false,
            Detail::Short {
                end: None,
                tip: None,
            },
            choice.clone(),
        )];
        let menu = sample_menu(&items, choose);

        let row = row(&menu, 0);
        let represented = row.representedObject().unwrap();
        let id = represented.downcast_ref::<NSString>().unwrap();
        assert_eq!(Choice::from_id(&id.to_string()), Some(choice));
    }

    #[test]
    fn the_older_heading_is_a_row_that_cannot_be_chosen() {
        let row = old_heading("New", marker());
        assert!(!row.isEnabled());
        assert_eq!(row.action(), None);
        assert!(row.target().is_none());
        assert_eq!(row.attributedTitle().unwrap().string().to_string(), "New");
    }
}
