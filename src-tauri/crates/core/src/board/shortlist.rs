//! The few pull requests that the icon in the menu bar lists.

use crate::board::wording;
use crate::model::{Ask, Inbox, OpenPullRequest, Row, Section, Settings, Timestamp};
use crate::outlet::{Shortlist, ShortlistItem, Shortlisted};

const NEW_LIMIT: usize = 10;
const WAITING_LIMIT: usize = 5;
const DAY: Timestamp = 86_400;
const WAITING_SECTIONS: [Section; 5] = [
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
        new: new_list(inbox),
        waiting: waiting_list(inbox, settings, now),
    })
}

fn new_list(inbox: &Inbox) -> Shortlisted {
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
    let items = rows
        .into_iter()
        .filter_map(|row| item(row, row.asks.iter().filter(|ask| ask.is_new)))
        .collect();
    shortlisted(items, NEW_LIMIT)
}

fn newest_new_ask_at(row: &Row) -> Timestamp {
    row.asks
        .iter()
        .filter(|ask| ask.is_new)
        .map(|ask| ask.at)
        .max()
        .unwrap_or(row.updated_at)
}

fn waiting_list(inbox: &Inbox, settings: &Settings, now: Timestamp) -> Shortlisted {
    let mut rows: Vec<(Section, &Row)> = inbox
        .rows
        .iter()
        .filter(|row| !row.is_new && !row.is_duplicate)
        .filter_map(|row| {
            let section = row.section?;
            let wanted =
                WAITING_SECTIONS.contains(&section) && section_is_visible(settings, section);
            wanted.then_some((section, row))
        })
        .collect();
    rows.sort_by(|(section_a, a), (section_b, b)| {
        is_folded(a, settings.recent_days, now)
            .cmp(&is_folded(b, settings.recent_days, now))
            .then_with(|| {
                section_rank(settings, *section_a).cmp(&section_rank(settings, *section_b))
            })
            .then_with(|| latest_ask_at(b).cmp(&latest_ask_at(a)))
            .then_with(|| a.number.cmp(&b.number))
    });
    let items = rows
        .into_iter()
        .filter_map(|(_, row)| item(row, row.asks.iter()))
        .collect();
    shortlisted(items, WAITING_LIMIT)
}

fn latest_ask_at(row: &Row) -> Timestamp {
    row.asks
        .iter()
        .map(|ask| ask.at)
        .max()
        .unwrap_or(row.updated_at)
}

/// The inbox folds away what nobody touched for a while.
fn is_folded(row: &Row, recent_days: i64, now: Timestamp) -> bool {
    recent_days > 0 && now.saturating_sub(row.updated_at) >= recent_days.saturating_mul(DAY)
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
        place: format!("{}/{} #{}", row.owner, row.repo, row.number),
        kind: first.kind,
        opens: OpenPullRequest {
            pull_request: row.key.clone(),
            ask: Some(first.key.clone()),
        },
    })
}

fn shortlisted(items: Vec<ShortlistItem>, limit: usize) -> Shortlisted {
    let more = items.len().saturating_sub(limit);
    Shortlisted {
        items: items.into_iter().take(limit).collect(),
        more,
    }
}
