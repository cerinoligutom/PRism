//! The object AppKit calls when someone chooses a row and when the highlight
//! moves. AppKit holds its target and delegate weakly, so it lives here.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuDelegate, NSMenuItem};
use objc2_foundation::NSString;

use crate::tray::{Choice, ChoiceHandler};

use super::images;

pub(super) struct Ivars {
    choose: RefCell<Option<ChoiceHandler>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub(super) struct Target;

    unsafe impl NSObjectProtocol for Target {}

    unsafe impl NSMenuDelegate for Target {
        #[unsafe(method(menuDidClose:))]
        fn menu_did_close(&self, menu: &NSMenu) {
            restore_menu(menu);
        }

        #[unsafe(method(menu:willHighlightItem:))]
        fn menu_will_highlight_item(&self, menu: &NSMenu, item: Option<&NSMenuItem>) {
            highlight_menu(menu, item);
        }
    }

    impl Target {
        #[unsafe(method(choose:))]
        fn choose(&self, sender: Option<&AnyObject>) {
            let Some(item) = sender.and_then(|sender| sender.downcast_ref::<NSMenuItem>()) else {
                return;
            };
            let Some(choice) = choice_of(item) else {
                return;
            };
            if matches!(choice, Choice::Open(_)) {
                bring_to_front();
            }
            let handler = self.ivars().choose.borrow().clone();
            if let Some(handler) = handler {
                handler(choice);
            }
        }
    }
);

impl Target {
    fn new(mtm: MainThreadMarker, choose: ChoiceHandler) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            choose: RefCell::new(Some(choose)),
        });
        // SAFETY: The superclass is NSObject and the ivars are set.
        unsafe { msg_send![super(this), init] }
    }

    fn set_chooser(&self, choose: ChoiceHandler) {
        *self.ivars().choose.borrow_mut() = Some(choose);
    }
}

thread_local! {
    static TARGET: RefCell<Option<Retained<Target>>> = const { RefCell::new(None) };
}

/// The one object that is the target of every row and the delegate of every
/// menu on this thread.
pub(super) fn shared(mtm: MainThreadMarker, choose: ChoiceHandler) -> Retained<Target> {
    TARGET.with(|target| {
        let mut target = target.borrow_mut();
        if let Some(existing) = target.as_ref() {
            existing.set_chooser(choose);
            return existing.clone();
        }
        let created = Target::new(mtm, choose);
        *target = Some(created.clone());
        created
    })
}

pub(super) fn attach(menu: &NSMenu, target: &Target) {
    menu.setDelegate(Some(ProtocolObject::from_ref(target)));
}

pub(super) fn choose_row(item: &NSMenuItem, choice: &Choice, target: &Target) {
    let id: Retained<AnyObject> = NSString::from_str(&choice.id()).into();
    // SAFETY: the action is our own selector, the target is our own object,
    // and the represented object is the row's choice as an NSString.
    unsafe {
        item.setAction(Some(sel!(choose:)));
        item.setTarget(Some(target));
        item.setRepresentedObject(Some(&id));
    }
}

fn choice_of(item: &NSMenuItem) -> Option<Choice> {
    let represented = item.representedObject()?;
    let id = represented.downcast_ref::<NSString>()?;
    Choice::from_id(&id.to_string())
}

fn bring_to_front() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let application = NSApplication::sharedApplication(mtm);
    if objc2::available!(macos = 14.0) {
        application.activate();
    } else {
        #[allow(deprecated)]
        application.activateIgnoringOtherApps(true);
    }
}

fn highlight_menu(menu: &NSMenu, selected: Option<&NSMenuItem>) {
    for index in 0..menu.numberOfItems() {
        let Some(item) = menu.itemAtIndex(index) else {
            continue;
        };
        let white = selected.is_some_and(|selected| std::ptr::eq(selected, &*item));
        images::set_white_picture(&item, white);
        images::set_white_dot(&item, white);
    }
}

fn restore_menu(menu: &NSMenu) {
    for index in 0..menu.numberOfItems() {
        let Some(item) = menu.itemAtIndex(index) else {
            continue;
        };
        images::set_white_picture(&item, false);
        images::set_white_dot(&item, false);
        if let Some(submenu) = item.submenu() {
            restore_menu(&submenu);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use objc2_app_kit::NSMenu;

    use super::super::menu;
    use super::*;
    use crate::tray::content::{Detail, Entry, MenuItem, Submenu};
    use crate::tray::icons::Icon;

    fn marker() -> MainThreadMarker {
        // SAFETY: AppKit makes menus and pictures on any thread, and nothing
        // here is ever shown.
        unsafe { MainThreadMarker::new_unchecked() }
    }

    fn chooser() -> ChoiceHandler {
        Arc::new(|_| {})
    }

    fn entry(title: &str, dot: bool) -> MenuItem {
        MenuItem::Entry(Entry {
            choice: Choice::SyncNow,
            icon: Icon::Eye,
            title: title.to_string(),
            dot,
            detail: Detail::Short {
                end: None,
                tip: None,
            },
        })
    }

    fn menu(items: &[MenuItem]) -> Retained<NSMenu> {
        let menu = NSMenu::new(marker());
        menu.setAutoenablesItems(false);
        menu::fill_menu(&menu, items, chooser(), marker()).unwrap();
        menu
    }

    fn rows(menu: &NSMenu) -> Vec<Retained<NSMenuItem>> {
        (0..menu.numberOfItems())
            .map(|index| menu.itemAtIndex(index).unwrap())
            .collect()
    }

    fn assert_picture(row: &NSMenuItem, white: bool) {
        assert_eq!(row.image().unwrap().isTemplate(), white);
    }

    fn assert_dot(row: &NSMenuItem, white: bool) {
        assert_eq!(row.onStateImage().unwrap().isTemplate(), white);
    }

    fn same_image(first: &objc2_app_kit::NSImage, second: &objc2_app_kit::NSImage) -> bool {
        std::ptr::eq(first, second)
    }

    #[test]
    fn the_delegate_whitens_the_selected_row_and_restores_the_others() {
        let menu = menu(&[
            entry("First row", true),
            entry("Second row", true),
            entry("Third row", false),
        ]);
        let rows = rows(&menu);
        let delegate = menu.delegate().unwrap();
        let first_picture = rows[0].image().unwrap();
        let first_dot = rows[0].onStateImage().unwrap();
        let second_picture = rows[1].image().unwrap();
        let second_dot = rows[1].onStateImage().unwrap();

        delegate.menu_willHighlightItem(&menu, Some(&rows[0]));
        let first_white = rows[0].image().unwrap();
        assert!(first_white.isTemplate());
        assert!(!same_image(&first_white, &first_picture));
        assert_picture(&rows[1], false);
        assert_picture(&rows[2], false);
        assert_dot(&rows[0], true);
        assert_dot(&rows[1], false);
        assert_eq!(rows[2].state(), 0);

        delegate.menu_willHighlightItem(&menu, Some(&rows[0]));
        assert!(same_image(&rows[0].image().unwrap(), &first_white));

        delegate.menu_willHighlightItem(&menu, Some(&rows[1]));
        assert_picture(&rows[0], false);
        assert_dot(&rows[0], false);
        assert!(same_image(&rows[0].image().unwrap(), &first_picture));
        assert!(same_image(&rows[0].onStateImage().unwrap(), &first_dot));
        assert_picture(&rows[1], true);
        assert_dot(&rows[1], true);
        assert!(!same_image(&rows[1].onStateImage().unwrap(), &second_dot));

        delegate.menuDidClose(&menu);
        for row in &rows {
            assert_picture(row, false);
        }
        assert_dot(&rows[0], false);
        assert_dot(&rows[1], false);
        assert!(same_image(&rows[0].image().unwrap(), &first_picture));
        assert!(same_image(&rows[1].image().unwrap(), &second_picture));
        assert!(same_image(&rows[1].onStateImage().unwrap(), &second_dot));
    }

    #[test]
    fn each_menu_gets_its_own_highlight() {
        let menu = menu(&[MenuItem::Submenu(Submenu {
            icon: Some(Icon::Eye),
            title: "Ready to merge".to_string(),
            count: Some(8),
            items: vec![entry("Child row", false)],
        })]);
        let parent_rows = rows(&menu);
        let parent = &parent_rows[0];
        let submenu = parent.submenu().unwrap();
        let child_rows = rows(&submenu);
        let child = &child_rows[0];
        let parent_delegate = menu.delegate().unwrap();
        let child_delegate = submenu.delegate().unwrap();

        parent_delegate.menu_willHighlightItem(&menu, Some(parent));
        assert!(parent.image().unwrap().isTemplate());
        assert!(!child.image().unwrap().isTemplate());

        child_delegate.menu_willHighlightItem(&submenu, Some(child));
        assert!(parent.image().unwrap().isTemplate());
        assert!(child.image().unwrap().isTemplate());

        child_delegate.menuDidClose(&submenu);
        assert!(parent.image().unwrap().isTemplate());
        assert!(!child.image().unwrap().isTemplate());

        parent_delegate.menuDidClose(&menu);
        assert!(!parent.image().unwrap().isTemplate());
        assert!(!child.image().unwrap().isTemplate());
    }
}
