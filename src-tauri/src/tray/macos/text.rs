//! The words of a row, laid out with AppKit's fonts and colours.

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSColor, NSFont, NSFontAttributeName, NSForegroundColorAttributeName, NSMutableParagraphStyle,
    NSParagraphStyle, NSParagraphStyleAttributeName, NSStringDrawing, NSTextAlignment, NSTextTab,
    NSTextTabOptionKey, NSWritingDirection,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringKey, NSDictionary, NSMutableAttributedString,
    NSString,
};

use crate::tray::content::Detail;

pub(super) const ACROSS: f64 = 294.0;
const BEFORE_END: f64 = 14.0;
const SEPARATOR: &str = " · ";
const ELLIPSIS: &str = "…";

pub(super) struct Words {
    pub(super) title: Retained<NSMutableAttributedString>,
    pub(super) tooltip: Option<String>,
    pub(super) label: String,
}

pub(super) struct Cut {
    pub(super) text: String,
    pub(super) cut: bool,
}

pub(super) fn entry(title: &str, dot: bool, detail: &Detail) -> Words {
    let (words, tooltip) = match detail {
        Detail::Short { end, tip } => short(title, end.as_deref(), tip.as_deref()),
        Detail::Full { reason, place } => full(title, reason, place),
    };
    Words {
        title: words,
        tooltip,
        label: label(title, dot, detail),
    }
}

fn short(
    title: &str,
    end: Option<&str>,
    tip: Option<&str>,
) -> (Retained<NSMutableAttributedString>, Option<String>) {
    let (text, was_cut) = columns(title, end);
    let whole_title = was_cut.then_some(title);
    let lines: Vec<&str> = whole_title.into_iter().chain(tip).collect();
    (text, (!lines.is_empty()).then(|| lines.join("\n")))
}

fn full(
    title: &str,
    reason: &str,
    place: &str,
) -> (Retained<NSMutableAttributedString>, Option<String>) {
    let title_font = NSFont::menuFontOfSize(0.0);
    let small_font = NSFont::menuFontOfSize(11.0);
    let style = paragraph_style(false, true);
    let cut_title = cut(title, &title_font, ACROSS);
    let below = below(reason, place, &small_font);
    let first = format!("{}\n", cut_title.text);
    let title_attrs = title_attributes(&title_font, &style);
    let detail_attrs = grey_attributes(&small_font, &style);
    let text = attributed(&[(&first, &title_attrs), (&below.text, &detail_attrs)]);
    let tooltip =
        (cut_title.cut || below.cut).then(|| format!("{title}\n{reason}{SEPARATOR}{place}"));
    (text, tooltip)
}

/// The reason makes room for the place, which tells two pull requests apart.
fn below(reason: &str, place: &str, font: &NSFont) -> Cut {
    let gap = format!("{SEPARATOR}{place}");
    let room = ACROSS - width(&gap, font);
    let reason = cut(reason, font, room);
    let line = format!("{}{gap}", reason.text);
    let mut line = cut(&line, font, ACROSS);
    line.cut |= reason.cut;
    line
}

fn label(title: &str, dot: bool, detail: &Detail) -> String {
    let mut parts = vec![title.to_string()];
    if dot {
        parts.push("new".to_string());
    }
    match detail {
        Detail::Short { end, tip } => {
            let tip = tip.as_deref().unwrap_or_default();
            parts.push(tip.replace(SEPARATOR, ", "));
            // The tip has the place and the person already, and whole, but not
            // the age.
            let is_said = |end: &str| {
                let start = end.split(ELLIPSIS).next().unwrap_or(end);
                tip.contains(start)
            };
            parts.extend(end.clone().filter(|end| !is_said(end)));
        }
        Detail::Full { reason, place } => {
            parts.push(reason.clone());
            parts.push(place.clone());
        }
    }
    parts.retain(|part| !part.is_empty());
    parts.join(", ")
}

/// The title, with a few grey words in the right column of the menu, and
/// whether the title had to be cut for them.
pub(super) fn columns(
    title: &str,
    end: Option<&str>,
) -> (Retained<NSMutableAttributedString>, bool) {
    let title_font = NSFont::menuFontOfSize(0.0);
    let style = paragraph_style(end.is_some(), false);
    let title_attrs = title_attributes(&title_font, &style);
    let Some(end) = end else {
        let title = cut(title, &title_font, ACROSS);
        return (attributed(&[(&title.text, &title_attrs)]), title.cut);
    };
    let small_font = NSFont::menuFontOfSize(11.0);
    let room = ACROSS - width(end, &small_font) - BEFORE_END;
    let title = cut(title, &title_font, room);
    let first = format!("{}\t", title.text);
    let end_attrs = grey_attributes(&small_font, &style);
    (
        attributed(&[(&first, &title_attrs), (end, &end_attrs)]),
        title.cut,
    )
}

pub(super) fn submenu_label(title: &str, count: usize) -> String {
    format!("{title}, {count}")
}

pub(super) fn heading(text: &str) -> Retained<NSMutableAttributedString> {
    let font = NSFont::menuFontOfSize(11.0);
    let colour = NSColor::secondaryLabelColor();
    let font: &AnyObject = font.as_ref();
    let colour: &AnyObject = colour.as_ref();
    let attrs = NSDictionary::from_slices(
        &[unsafe { NSFontAttributeName }, unsafe {
            NSForegroundColorAttributeName
        }],
        &[font, colour],
    );
    attributed(&[(text, &attrs)])
}

pub(super) fn width(text: &str, font: &NSFont) -> f64 {
    let attrs = font_attributes(font);
    measure(text, &attrs)
}

fn measure(text: &str, attrs: &NSDictionary<NSAttributedStringKey, AnyObject>) -> f64 {
    // SAFETY: the dictionary holds the font that sizeWithAttributes: expects.
    unsafe { NSString::from_str(text).sizeWithAttributes(Some(attrs)) }.width
}

pub(super) fn cut(text: &str, font: &NSFont, room: f64) -> Cut {
    let attrs = font_attributes(font);
    if measure(text, &attrs) <= room {
        return Cut {
            text: text.to_string(),
            cut: false,
        };
    }
    let string = NSString::from_str(text);
    let ends = cluster_ends(&string);
    let fits = |end: usize| -> bool {
        let prefix = string.substringToIndex(end).to_string();
        let kept = prefix.trim_end();
        measure(&format!("{kept}{ELLIPSIS}"), &attrs) <= room
    };
    let index = ends.partition_point(|&end| fits(end));
    let prefix = string
        .substringToIndex(ends[index.saturating_sub(1)])
        .to_string();
    Cut {
        text: format!("{}{ELLIPSIS}", prefix.trim_end()),
        cut: true,
    }
}

fn cluster_ends(string: &NSString) -> Vec<usize> {
    let length = string.length();
    let mut ends = vec![0];
    let mut index = 0;
    while index < length {
        let range = string.rangeOfComposedCharacterSequenceAtIndex(index);
        if range.length == 0 {
            break;
        }
        index += range.length;
        ends.push(index);
    }
    ends
}

fn paragraph_style(tab: bool, truncates: bool) -> Retained<NSMutableParagraphStyle> {
    let style = NSMutableParagraphStyle::new();
    style.setBaseWritingDirection(NSWritingDirection::LeftToRight);
    if tab {
        let options = NSDictionary::<NSTextTabOptionKey, AnyObject>::new();
        // SAFETY: the alignment, location and empty options are valid for a
        // right-aligned tab stop.
        let stop = unsafe {
            NSTextTab::initWithTextAlignment_location_options(
                NSTextTab::alloc(),
                NSTextAlignment::Right,
                ACROSS,
                &options,
            )
        };
        let stops = NSArray::from_slice(&[&*stop]);
        style.setTabStops(Some(&stops));
    }
    if truncates {
        style.setLineBreakMode(objc2_app_kit::NSLineBreakMode::ByTruncatingTail);
    }
    style
}

fn font_attributes(font: &NSFont) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
    let font: &AnyObject = font.as_ref();
    NSDictionary::from_slices(&[unsafe { NSFontAttributeName }], &[font])
}

fn title_attributes(
    font: &NSFont,
    style: &NSParagraphStyle,
) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
    let font: &AnyObject = font.as_ref();
    let style: &AnyObject = style.as_ref();
    NSDictionary::from_slices(
        &[unsafe { NSFontAttributeName }, unsafe {
            NSParagraphStyleAttributeName
        }],
        &[font, style],
    )
}

fn grey_attributes(
    font: &NSFont,
    style: &NSParagraphStyle,
) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
    let colour = NSColor::secondaryLabelColor();
    let font: &AnyObject = font.as_ref();
    let colour: &AnyObject = colour.as_ref();
    let style: &AnyObject = style.as_ref();
    NSDictionary::from_slices(
        &[
            unsafe { NSFontAttributeName },
            unsafe { NSForegroundColorAttributeName },
            unsafe { NSParagraphStyleAttributeName },
        ],
        &[font, colour, style],
    )
}

fn attributed(
    pieces: &[(&str, &NSDictionary<NSAttributedStringKey, AnyObject>)],
) -> Retained<NSMutableAttributedString> {
    let text = NSMutableAttributedString::new();
    for &(piece, attrs) in pieces {
        // SAFETY: the attributes dictionary has the types AppKit expects.
        let part = unsafe {
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &NSString::from_str(piece),
                Some(attrs),
            )
        };
        text.appendAttributedString(&part);
    }
    text
}

#[cfg(test)]
mod tests;
