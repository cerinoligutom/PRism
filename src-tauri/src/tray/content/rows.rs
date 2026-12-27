//! The words on a row for one pull request.

use prism_core::model::{Timestamp, TrayMenu, TrayRowEnd};
use prism_core::outlet::ShortlistItem;

use super::super::Choice;
use super::{Detail, Entry, MenuItem, ask_icon};

const END_LENGTH: usize = 20;
const MINUTE: Timestamp = 60;
const HOUR: Timestamp = 60 * MINUTE;
const DAY: Timestamp = 24 * HOUR;
const WEEK: Timestamp = 7 * DAY;
const MONTH: Timestamp = 30 * DAY;
const YEAR: Timestamp = 365 * DAY;

pub(super) fn entry(item: &ShortlistItem, look: TrayMenu, now: Timestamp, dot: bool) -> MenuItem {
    let reason = normalise(&item.reason);
    let place = format!("{}/{} #{}", item.owner, item.repo, item.number);
    let detail = if look.full_rows {
        Detail::Full { reason, place }
    } else {
        Detail::Short {
            end: row_end(item, look.row_end, now),
            tip: Some(format!("{reason} · {place}")),
        }
    };
    MenuItem::Entry(Entry {
        choice: Choice::Open(Some(item.opens.clone())),
        icon: ask_icon(item.kind),
        title: normalise(&item.title),
        dot,
        detail,
    })
}

fn row_end(item: &ShortlistItem, end: TrayRowEnd, now: Timestamp) -> Option<String> {
    match end {
        TrayRowEnd::Place => Some(format!(
            "{} #{}",
            shorten(&item.repo, END_LENGTH),
            item.number
        )),
        TrayRowEnd::Person => item
            .person
            .as_deref()
            .map(|login| shorten(login, END_LENGTH)),
        TrayRowEnd::Age => Some(short_time(item.at, now)),
        TrayRowEnd::Nothing => None,
    }
}

fn short_time(at: Timestamp, now: Timestamp) -> String {
    let elapsed = now.saturating_sub(at).max(0);
    if elapsed < MINUTE {
        "now".to_string()
    } else if elapsed < HOUR {
        format!("{}m", elapsed / MINUTE)
    } else if elapsed < DAY {
        format!("{}h", elapsed / HOUR)
    } else if elapsed < WEEK {
        format!("{}d", elapsed / DAY)
    } else if elapsed < MONTH {
        format!("{}w", elapsed / WEEK)
    } else if elapsed < YEAR {
        format!("{}mo", elapsed / MONTH)
    } else {
        format!("{}y", elapsed / YEAR)
    }
}

fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let head: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", head.trim_end())
}
