//! The pictures in the menu, kept per icon and made once per thread.

use std::cell::RefCell;
use std::collections::HashMap;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObjectProtocol};
use objc2::{AnyThread, msg_send, sel};
use objc2_app_kit::{NSBezierPath, NSColor, NSControlStateValueOn, NSImage, NSMenuItem};
use objc2_foundation::{NSCopying, NSData, NSInteger, NSRect, NSSize};

use crate::tray::icons::Icon;

const ICONS: [Icon; 19] = [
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
    Icon::MessageSquareReply,
    Icon::Offline,
    Icon::Outage,
    Icon::RateLimited,
    Icon::SignedOut,
    Icon::Keychain,
    Icon::Unexpected,
];

thread_local! {
    static PICTURES: RefCell<HashMap<Icon, Retained<NSImage>>> = RefCell::new(HashMap::new());
    static DOT: RefCell<Option<Retained<NSImage>>> = const { RefCell::new(None) };
}

/// The row's tag is the icon's place in `ICONS`, counting from one, so that
/// zero means the row has no picture.
pub(super) fn icon_tag(icon: Icon) -> NSInteger {
    ICONS
        .iter()
        .position(|&candidate| candidate == icon)
        .map_or(0, |index| index as NSInteger + 1)
}

fn icon_from_tag(tag: NSInteger) -> Option<Icon> {
    let index = tag.checked_sub(1)?;
    usize::try_from(index)
        .ok()
        .and_then(|index| ICONS.get(index).copied())
}

/// 16 by 16 points, made from the 36 by 36 pixel picture of the icon.
pub(super) fn picture(icon: Icon) -> Result<Retained<NSImage>, String> {
    PICTURES.with(|pictures| {
        if let Some(picture) = pictures.borrow().get(&icon) {
            return Ok(picture.clone());
        }
        let data = NSData::with_bytes(icon.png());
        let Some(picture) = NSImage::initWithData(NSImage::alloc(), &data) else {
            return Err("a picture in the menu couldn't be read".to_string());
        };
        picture.setSize(NSSize::new(16.0, 16.0));
        pictures.borrow_mut().insert(icon, picture.clone());
        Ok(picture)
    })
}

/// The dot of a new pull request: a circle, 7 by 7 points.
pub(super) fn dot() -> Retained<NSImage> {
    DOT.with(|dot| {
        if let Some(image) = dot.borrow().as_ref() {
            return image.clone();
        }
        let drawing = RcBlock::new(|rect: NSRect| -> Bool {
            NSColor::colorWithRed_green_blue_alpha(0.62, 0.31, 0.70, 1.0).setFill();
            NSBezierPath::bezierPathWithOvalInRect(rect).fill();
            Bool::YES
        });
        let image =
            NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(7.0, 7.0), false, &drawing);
        *dot.borrow_mut() = Some(image.clone());
        image
    })
}

/// macOS 27 hides the pictures of menu rows unless they ask to be seen.
pub(super) fn show_picture(item: &NSMenuItem) {
    let selector = sel!(setPreferredImageVisibility:);
    if !item.respondsToSelector(selector) {
        return;
    }
    let visibility: NSInteger = 1;
    // SAFETY: the row responds to the setter, which takes an NSInteger.
    let _: () = unsafe { msg_send![item, setPreferredImageVisibility: visibility] };
}

/// Whether the row's picture is the white copy macOS draws on a selected row.
fn is_white(item: &NSMenuItem) -> bool {
    item.image().is_some_and(|image| image.isTemplate())
}

/// Makes the row's picture white, or coloured again. Only changes it when the
/// row doesn't already have the picture it should have.
pub(super) fn set_white_picture(item: &NSMenuItem, white: bool) {
    if is_white(item) == white {
        return;
    }
    let Some(icon) = icon_from_tag(item.tag()) else {
        return;
    };
    let Ok(picture) = picture(icon) else {
        return;
    };
    let image = if white {
        let copy = picture.copy();
        copy.setTemplate(true);
        copy
    } else {
        picture
    };
    item.setImage(Some(&image));
}

fn is_white_dot(item: &NSMenuItem) -> bool {
    item.onStateImage().is_some_and(|image| image.isTemplate())
}

pub(super) fn set_white_dot(item: &NSMenuItem, white: bool) {
    if item.state() != NSControlStateValueOn || is_white_dot(item) == white {
        return;
    }
    let image = if white {
        let copy = dot().copy();
        copy.setTemplate(true);
        copy
    } else {
        dot()
    };
    // SAFETY: the row has its dot state on, and the argument is a valid image.
    unsafe { item.setOnStateImage(Some(&image)) };
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_icon_has_a_tag_and_one_picture() {
        let mut tags = HashSet::new();
        for &icon in Icon::ALL {
            let tag = icon_tag(icon);
            assert_ne!(tag, 0);
            assert!(tags.insert(tag));
            assert_eq!(icon_from_tag(tag), Some(icon));
            let first = picture(icon).unwrap();
            let second = picture(icon).unwrap();
            assert_eq!(Retained::as_ptr(&first), Retained::as_ptr(&second));
            assert_eq!(first.size().width, 16.0);
            assert_eq!(first.size().height, 16.0);
        }
        assert_eq!(icon_from_tag(0), None);
        assert_eq!(icon_from_tag(64), None);
    }

    #[test]
    fn the_dot_is_one_seven_point_picture() {
        let first = dot();
        let second = dot();
        assert_eq!(first.size().width, 7.0);
        assert_eq!(first.size().height, 7.0);
        assert_eq!(Retained::as_ptr(&first), Retained::as_ptr(&second));
    }
}
