use prism_core::model::{AskKind, Timestamp, TrayLayout, TrayMenu, TrayRowEnd};
use prism_core::outlet::ShortlistItem;

use super::super::*;
use super::support::*;

fn pull(number: i64, is_new: bool) -> ShortlistItem {
    ShortlistItem {
        title: format!("Pull request {number}"),
        reason: "ada replied in auth.rs:42".to_string(),
        owner: "acme".to_string(),
        repo: "web".to_string(),
        number,
        person: Some("ada".to_string()),
        at: NOW - 3600,
        is_new,
        kind: AskKind::Reply,
        opens: request(number),
    }
}

fn custom_look(row_end: TrayRowEnd, full_rows: bool) -> TrayMenu {
    TrayMenu {
        layout: TrayLayout::Folded,
        full_rows,
        row_end,
        limit: 15,
    }
}

fn entry_for(look: TrayMenu, item: ShortlistItem, now: Timestamp) -> Entry {
    let list = shortlist(look, vec![item], Vec::new(), Vec::new());
    let content = build(&list, &[idle_status()], System::MacOs, now);
    content
        .items
        .into_iter()
        .find_map(|item| match item {
            MenuItem::Entry(entry) => Some(entry),
            _ => None,
        })
        .expect("an entry")
}

fn end_of(entry: &Entry) -> Option<String> {
    match &entry.detail {
        Detail::Short { end, .. } => end.clone(),
        Detail::Full { .. } => panic!("the row has a short detail"),
    }
}

#[test]
fn a_row_has_its_choice_picture_and_normalised_title() {
    let mut item = pull(482, true);
    item.title = "Fix  the\t\ntoken  refresh".to_string();
    item.reason = "ada  replied\tin auth.rs:42".to_string();
    item.kind = AskKind::Mention;

    let entry = entry_for(custom_look(TrayRowEnd::Place, false), item, NOW);
    assert_eq!(
        entry,
        Entry {
            choice: Choice::Open(Some(request(482))),
            icon: Icon::AtSign,
            title: "Fix the token refresh".to_string(),
            dot: false,
            detail: Detail::Short {
                end: Some("web #482".to_string()),
                tip: Some("ada replied in auth.rs:42 · acme/web #482".to_string()),
            },
        }
    );
}

#[test]
fn full_rows_show_the_reason_and_place_instead() {
    let mut item = pull(482, true);
    item.title = "Fix  the token".to_string();
    item.reason = "ada  replied\tin auth.rs:42".to_string();

    let entry = entry_for(custom_look(TrayRowEnd::Nothing, true), item, NOW);
    assert_eq!(
        entry,
        Entry {
            choice: Choice::Open(Some(request(482))),
            icon: Icon::Reply,
            title: "Fix the token".to_string(),
            dot: false,
            detail: Detail::Full {
                reason: "ada replied in auth.rs:42".to_string(),
                place: "acme/web #482".to_string(),
            },
        }
    );
}

#[test]
fn every_row_end_says_what_it_should() {
    let cases = [
        (TrayRowEnd::Place, Some("web #482")),
        (TrayRowEnd::Person, Some("ada")),
        (TrayRowEnd::Age, Some("1h")),
        (TrayRowEnd::Nothing, None),
    ];
    for (row_end, expected) in cases {
        let entry = entry_for(custom_look(row_end, false), pull(482, true), NOW);
        assert_eq!(
            entry.detail,
            Detail::Short {
                end: expected.map(str::to_string),
                tip: Some("ada replied in auth.rs:42 · acme/web #482".to_string()),
            },
            "{row_end:?}"
        );
    }
}

#[test]
fn a_person_end_is_nothing_when_nobody_asks() {
    let mut item = pull(482, true);
    item.person = None;
    let entry = entry_for(custom_look(TrayRowEnd::Person, false), item, NOW);
    assert_eq!(end_of(&entry), None);
}

#[test]
fn a_long_repository_or_login_is_cut_at_twenty() {
    let mut item = pull(123_456_789, true);
    item.repo = "abcdefghijklmnopqrstuvwxyz".to_string();
    let entry = entry_for(custom_look(TrayRowEnd::Place, false), item, NOW);
    let cut = format!("{}… #123456789", &"abcdefghijklmnopqrstuvwxyz"[..19]);
    assert_eq!(end_of(&entry), Some(cut));

    let mut item = pull(7, true);
    item.repo = "abcdefghijklmnopqrst".to_string();
    let entry = entry_for(custom_look(TrayRowEnd::Place, false), item, NOW);
    assert_eq!(end_of(&entry), Some("abcdefghijklmnopqrst #7".to_string()));

    let mut item = pull(7, true);
    item.person = Some("user-with-a-very-long-login".to_string());
    let entry = entry_for(custom_look(TrayRowEnd::Person, false), item, NOW);
    assert_eq!(
        end_of(&entry),
        Some(format!("{}…", &"user-with-a-very-long-login"[..19]))
    );

    let mut item = pull(7, true);
    item.person = Some("abcdefghijklmnopqrst".to_string());
    let entry = entry_for(custom_look(TrayRowEnd::Person, false), item, NOW);
    assert_eq!(end_of(&entry), Some("abcdefghijklmnopqrst".to_string()));
}

#[test]
fn ages_follow_the_short_time_table() {
    let cases = [
        (0, "now"),
        (59, "now"),
        (60, "1m"),
        (38 * 60, "38m"),
        (4 * 3600, "4h"),
        (2 * 86_400, "2d"),
        (3 * 7 * 86_400, "3w"),
        (5 * 30 * 86_400, "5mo"),
        (2 * 365 * 86_400, "2y"),
    ];
    for (elapsed, expected) in cases {
        let mut item = pull(1, true);
        item.at = NOW - elapsed;
        let entry = entry_for(custom_look(TrayRowEnd::Age, false), item, NOW);
        assert_eq!(end_of(&entry).as_deref(), Some(expected), "{elapsed}");
    }

    let mut item = pull(1, true);
    item.at = NOW + 500;
    let entry = entry_for(custom_look(TrayRowEnd::Age, false), item, NOW);
    assert_eq!(end_of(&entry).as_deref(), Some("now"));
}

#[test]
fn ages_change_their_unit_at_the_boundaries() {
    let cases = [
        (3599, "59m"),
        (3600, "1h"),
        (86_400, "1d"),
        (7 * 86_400, "1w"),
        (30 * 86_400, "1mo"),
        (365 * 86_400, "1y"),
    ];
    for (elapsed, expected) in cases {
        let mut item = pull(1, true);
        item.at = NOW - elapsed;
        let entry = entry_for(custom_look(TrayRowEnd::Age, false), item, NOW);
        assert_eq!(end_of(&entry).as_deref(), Some(expected), "{elapsed}");
    }
}
