//! The few pull requests that the icon in the menu bar lists.

use crate::board::wording;
use crate::model::{Ask, AskKind, Inbox, OpenPullRequest, Row, Section, Settings, Timestamp};
use crate::outlet::{Shortlist, ShortlistItem, ShortlistSection};

const DAY: Timestamp = 86_400;
const NEEDS_YOU_SECTIONS: [Section; 5] = [
    Section::NeedsReply,
    Section::NeedsReview,
    Section::NeedsAction,
    Section::ReadyToMerge,
    Section::TeamReview,
];

/// `None` when the settings say not to show the icon.
pub(crate) fn build(inbox: &Inbox, settings: &Settings, now: Timestamp) -> Option<Shortlist> {
    if !settings.tray_icon {
        return None;
    }
    Some(Shortlist {
        look: settings.tray_menu,
        new: new_list(inbox),
        waiting: waiting_list(inbox, settings, now),
        sections: sections(inbox, settings, now),
    })
}

fn new_list(inbox: &Inbox) -> Vec<ShortlistItem> {
    let mut rows: Vec<&Row> = inbox
        .rows
        .iter()
        .filter(|row| row.is_new && !row.is_duplicate)
        .collect();
    rows.sort_by(|a, b| {
        newest_new_ask_at(b)
            .cmp(&newest_new_ask_at(a))
            .then_with(|| a.number.cmp(&b.number))
    });
    rows.into_iter().filter_map(item_for_row).collect()
}

fn newest_new_ask_at(row: &Row) -> Timestamp {
    row.asks
        .iter()
        .filter(|ask| ask.is_new)
        .map(|ask| ask.at)
        .max()
        .unwrap_or(row.updated_at)
}

fn waiting_list(inbox: &Inbox, settings: &Settings, now: Timestamp) -> Vec<ShortlistItem> {
    let mut rows: Vec<(Section, &Row)> = inbox
        .rows
        .iter()
        .filter(|row| !row.is_new && !row.is_duplicate)
        .filter_map(|row| {
            let section = row.section?;
            wanted_section(settings, section).then_some((section, row))
        })
        .collect();
    rows.sort_by(|(section_a, a), (section_b, b)| {
        is_folded(a, settings.recent_days, now)
            .cmp(&is_folded(b, settings.recent_days, now))
            .then_with(|| {
                section_rank(settings, *section_a).cmp(&section_rank(settings, *section_b))
            })
            .then_with(|| latest_ask_first(a, b))
    });
    rows.into_iter()
        .filter_map(|(_, row)| item_for_row(row))
        .collect()
}

fn sections(inbox: &Inbox, settings: &Settings, now: Timestamp) -> Vec<ShortlistSection> {
    let mut built: Vec<ShortlistSection> = Vec::new();
    for setting in &settings.sections {
        let section = setting.section;
        if !setting.visible
            || !NEEDS_YOU_SECTIONS.contains(&section)
            || built.iter().any(|seen| seen.section == section)
        {
            continue;
        }
        let mut rows: Vec<&Row> = inbox
            .rows
            .iter()
            .filter(|row| !row.is_duplicate && row.section == Some(section))
            .collect();
        rows.sort_by(|a, b| {
            is_folded(a, settings.recent_days, now)
                .cmp(&is_folded(b, settings.recent_days, now))
                .then_with(|| latest_ask_first(a, b))
        });
        let items: Vec<ShortlistItem> = rows.into_iter().filter_map(item_for_row).collect();
        if !items.is_empty() {
            built.push(ShortlistSection { section, items });
        }
    }
    built
}

fn latest_ask_first(a: &Row, b: &Row) -> std::cmp::Ordering {
    latest_ask_at(b)
        .cmp(&latest_ask_at(a))
        .then_with(|| a.number.cmp(&b.number))
}

fn latest_ask_at(row: &Row) -> Timestamp {
    row.asks
        .iter()
        .map(|ask| ask.at)
        .max()
        .unwrap_or(row.updated_at)
}

/// The inbox folds away what nobody touched for a while. New rows are never
/// folded away.
fn is_folded(row: &Row, recent_days: i64, now: Timestamp) -> bool {
    !row.is_new
        && recent_days > 0
        && now.saturating_sub(row.updated_at) >= recent_days.saturating_mul(DAY)
}

fn wanted_section(settings: &Settings, section: Section) -> bool {
    NEEDS_YOU_SECTIONS.contains(&section) && section_is_visible(settings, section)
}

fn section_is_visible(settings: &Settings, section: Section) -> bool {
    settings
        .sections
        .iter()
        .find(|setting| setting.section == section)
        .is_none_or(|setting| setting.visible)
}

fn section_rank(settings: &Settings, section: Section) -> usize {
    settings
        .sections
        .iter()
        .position(|setting| setting.section == section)
        .unwrap_or(usize::MAX)
}

/// A new row names its first new ask. Every other row names its first ask.
fn item_for_row(row: &Row) -> Option<ShortlistItem> {
    let asks = row.asks.iter().filter(|ask| !row.is_new || ask.is_new);
    item(row, asks)
}

/// Names the first of the asks and counts the others.
fn item<'a>(row: &Row, mut asks: impl Iterator<Item = &'a Ask>) -> Option<ShortlistItem> {
    let first = asks.next()?;
    let more = asks.count();
    let mut reason = wording::reason(first, &row.base_branch);
    if more > 0 {
        reason.push_str(&format!(", and {more} more"));
    }
    Some(ShortlistItem {
        title: row.title.clone(),
        reason,
        owner: row.owner.clone(),
        repo: row.repo.clone(),
        number: row.number,
        person: ask_person(first),
        at: latest_ask_at(row),
        is_new: row.is_new,
        kind: first.kind,
        opens: OpenPullRequest {
            pull_request: row.key.clone(),
            ask: Some(first.key.clone()),
        },
    })
}

fn ask_person(ask: &Ask) -> Option<String> {
    if ask.kind == AskKind::Ready {
        return ask.names.first().cloned();
    }
    ask.person.as_ref().map(|person| person.login.clone())
}
