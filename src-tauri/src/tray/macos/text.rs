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
    let title_font = NSFont::menuFontOfSize(0.0);
    let small_font = NSFont::menuFontOfSize(11.0);
    let (attributed, tooltip) = match detail {
        Detail::Short { end, tip } => short(
            title,
            end.as_deref(),
            tip.as_deref(),
            &title_font,
            &small_font,
        ),
        Detail::Full { reason, place } => full(title, reason, place, &title_font, &small_font),
    };
    Words {
        title: attributed,
        tooltip,
        label: label(title, dot, detail),
    }
}

fn short(
    title: &str,
    end: Option<&str>,
    tip: Option<&str>,
    title_font: &NSFont,
    small_font: &NSFont,
) -> (Retained<NSMutableAttributedString>, Option<String>) {
    let style = paragraph_style(end.is_some(), false);
    let cut_title = match end {
        Some(end) => cut(
            title,
            title_font,
            ACROSS - width(end, small_font) - BEFORE_END,
        ),
        None => cut(title, title_font, ACROSS),
    };
    let was_cut = cut_title.cut;
    let first = match end {
        Some(_) => format!("{}\t", cut_title.text),
        None => cut_title.text,
    };
    let title_attrs = title_attributes(title_font, &style);
    let text = match end {
        Some(end) => {
            let right_attrs = grey_attributes(small_font, &style);
            attributed(&[(&first, &title_attrs), (end, &right_attrs)])
        }
        None => attributed(&[(&first, &title_attrs)]),
    };
    let tooltip = short_tooltip(title, was_cut, tip);
    (text, tooltip)
}

fn short_tooltip(title: &str, was_cut: bool, tip: Option<&str>) -> Option<String> {
    let mut lines = Vec::new();
    if was_cut {
        lines.push(title.to_string());
    }
    if let Some(tip) = tip {
        lines.push(tip.to_string());
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn full(
    title: &str,
    reason: &str,
    place: &str,
    title_font: &NSFont,
    small_font: &NSFont,
) -> (Retained<NSMutableAttributedString>, Option<String>) {
    let style = paragraph_style(false, true);
    let cut_title = cut(title, title_font, ACROSS);
    let below = below(reason, place, small_font);
    let first = format!("{}\n", cut_title.text);
    let title_attrs = title_attributes(title_font, &style);
    let detail_attrs = grey_attributes(small_font, &style);
    let text = attributed(&[(&first, &title_attrs), (&below.text, &detail_attrs)]);
    let tooltip =
        (cut_title.cut || below.cut).then(|| format!("{title}\n{reason}{SEPARATOR}{place}"));
    (text, tooltip)
}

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
            if let Some(tip) = tip {
                parts.push(tip.replace(SEPARATOR, ", "));
                if let Some(end) = end
                    && !tip.contains(end.as_str())
                {
                    parts.push(end.clone());
                }
            } else if let Some(end) = end {
                parts.push(end.clone());
            }
        }
        Detail::Full { reason, place } => {
            parts.push(reason.clone());
            parts.push(place.clone());
        }
    }
    parts.retain(|part| !part.is_empty());
    parts.join(", ")
}

pub(super) fn columns(title: &str, right: &str) -> Retained<NSMutableAttributedString> {
    let title_font = NSFont::menuFontOfSize(0.0);
    let small_font = NSFont::menuFontOfSize(11.0);
    let style = paragraph_style(true, false);
    let room = ACROSS - width(right, &small_font) - BEFORE_END;
    let cut_title = cut(title, &title_font, room);
    let first = format!("{}\t", cut_title.text);
    let title_attrs = title_attributes(&title_font, &style);
    let right_attrs = grey_attributes(&small_font, &style);
    attributed(&[(&first, &title_attrs), (right, &right_attrs)])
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
