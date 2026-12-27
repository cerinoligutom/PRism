use objc2::runtime::NSObjectProtocol;
use objc2_app_kit::{NSAttributedStringNSStringDrawing, NSLineBreakMode};

use super::*;
use crate::tray::content::Detail;

fn title_font() -> Retained<NSFont> {
    NSFont::menuFontOfSize(0.0)
}

fn small_font() -> Retained<NSFont> {
    NSFont::menuFontOfSize(11.0)
}

fn attributes(
    text: &NSAttributedString,
    at: usize,
) -> Retained<NSDictionary<NSAttributedStringKey, AnyObject>> {
    // SAFETY: `at` is always inside the string and a null range pointer is
    // allowed.
    unsafe { text.attributesAtIndex_effectiveRange(at, std::ptr::null_mut()) }
}

fn font(text: &NSAttributedString, at: usize) -> Retained<NSFont> {
    let attrs = attributes(text, at);
    attrs
        .objectForKey(unsafe { NSFontAttributeName })
        .and_then(|object| object.downcast::<NSFont>().ok())
        .unwrap()
}

fn colour(text: &NSAttributedString, at: usize) -> Option<Retained<NSColor>> {
    let attrs = attributes(text, at);
    attrs
        .objectForKey(unsafe { NSForegroundColorAttributeName })
        .map(|object| object.downcast::<NSColor>().unwrap())
}

fn paragraph(text: &NSAttributedString, at: usize) -> Retained<NSParagraphStyle> {
    let attrs = attributes(text, at);
    attrs
        .objectForKey(unsafe { NSParagraphStyleAttributeName })
        .and_then(|object| object.downcast::<NSParagraphStyle>().ok())
        .unwrap()
}

fn lines(text: &NSAttributedString) -> Vec<String> {
    text.string()
        .to_string()
        .split('\n')
        .map(str::to_string)
        .collect()
}

fn cut_title_and_end(text: &NSAttributedString) -> (String, String) {
    let string = text.string().to_string();
    let (title, end) = string.split_once('\t').unwrap();
    (title.to_string(), end.to_string())
}

#[test]
fn short_without_end_keeps_the_title_and_fits() {
    let title = "Fix the time zone in weekly reports";
    let words = entry(
        title,
        false,
        &Detail::Short {
            end: None,
            tip: None,
        },
    );

    assert_eq!(words.title.string().to_string(), title);
    assert_eq!(words.tooltip, None);
    assert_eq!(words.label, title);
    assert!(width(&words.title.string().to_string(), &title_font()) <= ACROSS);
    assert_eq!(font(&words.title, 0).pointSize(), title_font().pointSize());
    assert_eq!(colour(&words.title, 0), None);
    let style = paragraph(&words.title, 0);
    assert_eq!(
        style.baseWritingDirection(),
        NSWritingDirection::LeftToRight
    );
    assert!(!words.title.string().to_string().contains('\t'));
}

#[test]
fn short_with_end_puts_the_end_at_the_tab_stop() {
    let title = "Fix the time zone";
    let end = "Open PRism";
    let words = entry(
        title,
        false,
        &Detail::Short {
            end: Some(end.to_string()),
            tip: None,
        },
    );

    let (shown, shown_end) = cut_title_and_end(&words.title);
    assert_eq!(shown, title);
    assert_eq!(shown_end, end);
    assert_eq!(words.tooltip, None);
    assert_eq!(words.label, format!("{title}, {end}"));

    let style = paragraph(&words.title, 0);
    assert_eq!(
        style.baseWritingDirection(),
        NSWritingDirection::LeftToRight
    );
    let stops = style.tabStops();
    assert_eq!(stops.count(), 1);
    let stop = stops.objectAtIndex(0);
    assert_eq!(stop.location(), ACROSS);
    assert_eq!(stop.alignment(), NSTextAlignment::Right);

    let end_at = title.encode_utf16().count() + 1;
    assert_eq!(font(&words.title, 0).pointSize(), title_font().pointSize());
    assert_eq!(colour(&words.title, 0), None);
    assert_eq!(
        font(&words.title, end_at).pointSize(),
        small_font().pointSize()
    );
    let grey = colour(&words.title, end_at).unwrap();
    assert!(grey.isEqual(Some(&NSColor::secondaryLabelColor())));
    assert!(width(title, &title_font()) + BEFORE_END + width(end, &small_font()) <= ACROSS);
    assert!(words.title.size().width <= ACROSS);
}

#[test]
fn short_long_title_is_cut_before_the_end() {
    let title = "Move the settings page to the new form components and make every field clear";
    let end = "PRism will try again soon";
    let tip = "ben replied in worker.rs · acme/web #482";
    let words = entry(
        title,
        true,
        &Detail::Short {
            end: Some(end.to_string()),
            tip: Some(tip.to_string()),
        },
    );

    let (shown, shown_end) = cut_title_and_end(&words.title);
    assert!(shown.ends_with(ELLIPSIS));
    assert!(!shown.ends_with(&format!(" {ELLIPSIS}")));
    assert_eq!(shown_end, end);
    assert!(width(&shown, &title_font()) + BEFORE_END + width(&shown_end, &small_font()) <= ACROSS);
    assert_eq!(words.tooltip, Some(format!("{title}\n{tip}")));
    assert_eq!(
        words.label,
        format!("{title}, new, ben replied in worker.rs, acme/web #482, {end}")
    );
    assert_eq!(words.title.string().to_string().split('\t').count(), 2);
}

#[test]
fn short_long_title_without_end_uses_all_the_width() {
    let title = "Move the settings page to the new form components and make every field clear";
    let words = entry(
        title,
        false,
        &Detail::Short {
            end: None,
            tip: None,
        },
    );

    let shown = words.title.string().to_string();
    assert!(shown.ends_with(ELLIPSIS));
    assert!(width(&shown, &title_font()) <= ACROSS);
    assert_eq!(words.tooltip, Some(title.to_string()));
    assert_eq!(words.label, title);
}

#[test]
fn short_tooltip_and_label_use_the_tip_or_the_end() {
    let title = "Fix the cache";
    let words = entry(
        title,
        false,
        &Detail::Short {
            end: Some("Open PRism".to_string()),
            tip: Some("Why · Where".to_string()),
        },
    );
    assert_eq!(words.tooltip, Some("Why · Where".to_string()));
    assert_eq!(words.label, format!("{title}, Why, Where, Open PRism"));

    let words = entry(
        title,
        true,
        &Detail::Short {
            end: Some("Open PRism".to_string()),
            tip: None,
        },
    );
    assert_eq!(words.tooltip, None);
    assert_eq!(words.label, format!("{title}, new, Open PRism"));

    let words = entry(
        title,
        true,
        &Detail::Short {
            end: Some("3h".to_string()),
            tip: Some("ben asked you to review · acme/web #482".to_string()),
        },
    );
    assert_eq!(
        words.label,
        format!("{title}, new, ben asked you to review, acme/web #482, 3h")
    );

    let words = entry(
        title,
        true,
        &Detail::Short {
            end: Some("web #482".to_string()),
            tip: Some("ben asked you to review · acme/web #482".to_string()),
        },
    );
    assert_eq!(
        words.label,
        format!("{title}, new, ben asked you to review, acme/web #482")
    );
}

#[test]
fn a_shortened_end_is_not_said_again() {
    for (end, tip) in [
        (
            "a-repository-with-a… #902",
            "ada asked you to review · acme/a-repository-with-a-long-name #902",
        ),
        (
            "a-person-with-a-ver…",
            "a-person-with-a-very-long-name asked you to review · acme/web #900",
        ),
    ] {
        let detail = Detail::Short {
            end: Some(end.to_string()),
            tip: Some(tip.to_string()),
        };
        assert_eq!(
            entry("Fix the cache", false, &detail).label,
            format!("Fix the cache, {}", tip.replace(" · ", ", "))
        );
    }
}

#[test]
fn full_short_row_has_two_lines_and_no_tooltip() {
    let title = "Fix the cache";
    let reason = "ada asked you to review";
    let place = "acme/web #42";
    let words = entry(
        title,
        false,
        &Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    );

    assert_eq!(
        words.title.string().to_string(),
        format!("{title}\n{reason} · {place}")
    );
    assert_eq!(words.tooltip, None);
    assert_eq!(words.label, format!("{title}, {reason}, {place}"));

    let second = title.encode_utf16().count() + 1;
    assert_eq!(font(&words.title, 0).pointSize(), title_font().pointSize());
    assert_eq!(colour(&words.title, 0), None);
    assert_eq!(
        font(&words.title, second).pointSize(),
        small_font().pointSize()
    );
    let grey = colour(&words.title, second).unwrap();
    assert!(grey.isEqual(Some(&NSColor::secondaryLabelColor())));
    let style = paragraph(&words.title, 0);
    assert_eq!(
        style.baseWritingDirection(),
        NSWritingDirection::LeftToRight
    );
    assert_eq!(style.lineBreakMode(), NSLineBreakMode::ByTruncatingTail);
}

#[test]
fn full_long_title_and_reason_keep_the_place_whole() {
    let title = "Move the settings page to the new form components and make every field clear";
    let reason = "ben-okafor replied in worker.rs:142, and there is a lot more to say about it";
    let place = "acme/web #482";
    let words = entry(
        title,
        false,
        &Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    );

    let shown = lines(&words.title);
    assert_eq!(shown.len(), 2);
    assert!(shown[0].ends_with(ELLIPSIS));
    assert!(width(&shown[0], &title_font()) <= ACROSS);
    assert!(shown[1].ends_with(place));
    assert!(
        shown[1]
            .trim_end_matches(place)
            .ends_with(&format!("{ELLIPSIS} · "))
    );
    assert!(width(&shown[1], &small_font()) <= ACROSS);
    assert_eq!(words.tooltip, Some(format!("{title}\n{reason} · {place}")));
    assert_eq!(words.label, format!("{title}, {reason}, {place}"));
}

#[test]
fn full_title_cut_alone_still_shows_the_tooltip() {
    let title = "Move the settings page to the new form components and make every field clear";
    let reason = "ada asked you to review";
    let place = "acme/web #42";
    let words = entry(
        title,
        false,
        &Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    );

    let shown = lines(&words.title);
    assert_eq!(shown.len(), 2);
    assert!(shown[0].ends_with(ELLIPSIS));
    assert_eq!(shown[1], format!("{reason} · {place}"));
    assert_eq!(words.tooltip, Some(format!("{title}\n{reason} · {place}")));
}

#[test]
fn full_long_reason_alone_still_shows_the_tooltip() {
    let title = "Fix the cache";
    let reason = "ben-okafor replied in worker.rs:142, and there is a lot more to say about it";
    let place = "acme/web #482";
    let words = entry(
        title,
        false,
        &Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    );

    let shown = lines(&words.title);
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[0], title);
    assert!(shown[1].ends_with(place));
    assert!(
        shown[1]
            .trim_end_matches(place)
            .ends_with(&format!("{ELLIPSIS} · "))
    );
    assert_eq!(words.tooltip, Some(format!("{title}\n{reason} · {place}")));
}

#[test]
fn full_place_that_is_too_long_is_cut_too() {
    let title = "Fix the cache";
    let reason = "2 checks failed";
    let place = "acme/a-very-long-repository-name-that-does-not-fit-into-a-menu-row #1234567890";
    assert!(width(place, &small_font()) > ACROSS);
    let words = entry(
        title,
        false,
        &Detail::Full {
            reason: reason.to_string(),
            place: place.to_string(),
        },
    );

    let shown = lines(&words.title);
    assert_eq!(shown.len(), 2);
    assert!(width(&shown[1], &small_font()) <= ACROSS);
    assert!(shown[1].ends_with(ELLIPSIS));
    assert!(shown[1].starts_with(&format!("{ELLIPSIS} · ")));
    assert_ne!(shown[1], place);
    assert_eq!(words.tooltip, Some(format!("{title}\n{reason} · {place}")));
    assert_eq!(words.label, format!("{title}, {reason}, {place}"));
}

#[test]
fn cutting_keeps_a_flag_and_an_accent_whole() {
    let font = title_font();

    assert_eq!(cut("", &font, ACROSS).text, "");
    assert!(!cut("", &font, ACROSS).cut);

    let flags = "🇦🇺🇳🇿🇦🇺";
    let room = width("🇦🇺…", &font);
    let cut_flags = cut(flags, &font, room);
    assert!(cut_flags.cut);
    assert_eq!(cut_flags.text, "🇦🇺…");

    let accents = "re\u{301}sume\u{301}s";
    let room = width("re\u{301}…", &font);
    let cut_accents = cut(accents, &font, room);
    assert!(cut_accents.cut);
    assert_eq!(cut_accents.text, "re\u{301}…");
}

#[test]
fn cutting_trims_spaces_before_the_ellipsis() {
    let font = title_font();
    let text = "Fix the cache on startup";
    let room = width("Fix the cache…", &font);
    let cut_text = cut(text, &font, room);
    assert!(cut_text.cut);
    assert_eq!(cut_text.text, "Fix the cache…");
    assert!(!cut_text.text.contains(" …"));
}

#[test]
fn submenu_count_lines_up_at_the_end() {
    let (text, _) = columns("Ready to merge", Some("8"));
    let (title, right) = cut_title_and_end(&text);
    assert_eq!(title, "Ready to merge");
    assert_eq!(right, "8");
    let style = paragraph(&text, 0);
    assert_eq!(style.tabStops().objectAtIndex(0).location(), ACROSS);
    assert_eq!(
        style.tabStops().objectAtIndex(0).alignment(),
        NSTextAlignment::Right
    );
    assert_eq!(font(&text, 0).pointSize(), title_font().pointSize());
    let end_at = "Ready to merge".encode_utf16().count() + 1;
    assert_eq!(font(&text, end_at).pointSize(), small_font().pointSize());
    let grey = colour(&text, end_at).unwrap();
    assert!(grey.isEqual(Some(&NSColor::secondaryLabelColor())));
    assert_eq!(
        submenu_label("Needs your review", 8),
        "Needs your review, 8"
    );
}

#[test]
fn the_older_heading_is_small_and_grey() {
    let heading = heading("New");
    assert_eq!(heading.string().to_string(), "New");
    assert_eq!(font(&heading, 0).pointSize(), small_font().pointSize());
    let grey = colour(&heading, 0).unwrap();
    assert!(grey.isEqual(Some(&NSColor::secondaryLabelColor())));
}

#[test]
fn attributed_titles_fit_into_across() {
    let long = "Move the settings page to the new form components and make every field clear";
    let details = [
        Detail::Short {
            end: None,
            tip: None,
        },
        Detail::Short {
            end: Some("Open PRism".to_string()),
            tip: None,
        },
        Detail::Full {
            reason: "ada asked you to review".to_string(),
            place: "acme/web #42".to_string(),
        },
        Detail::Full {
            reason: "ben-okafor replied in worker.rs:142, and there is a lot more to say about it"
                .to_string(),
            place: "acme/web #482".to_string(),
        },
    ];
    for detail in details {
        let words = entry(long, false, &detail);
        assert!(
            words.title.size().width <= ACROSS,
            "{detail:?} is {} wide",
            words.title.size().width
        );
    }
}
