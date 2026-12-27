//! The middle of the menu, in the layout the person chose.

use prism_core::model::{Timestamp, TrayLayout, TrayMenu};
use prism_core::outlet::{Shortlist, ShortlistItem, ShortlistSection};

use super::rows::entry;
use super::{MenuItem, Submenu, section_icon, section_name};
use crate::tray::Choice;

const SUBMENU_LIMIT: usize = 30;

pub(super) fn build(shortlist: &Shortlist, now: Timestamp) -> Vec<MenuItem> {
    match shortlist.look.layout {
        TrayLayout::Folded => folded(shortlist, now),
        TrayLayout::Sections => sections(shortlist, now),
        TrayLayout::List => list(shortlist, now),
    }
}

fn folded(shortlist: &Shortlist, now: Timestamp) -> Vec<MenuItem> {
    let look = shortlist.look;
    let mut items = Vec::new();
    if !shortlist.new.is_empty() {
        items.push(MenuItem::Heading("New".to_string()));
        let shown = limit(look).min(shortlist.new.len());
        for item in &shortlist.new[..shown] {
            items.push(entry(item, look, now, false));
        }
        if shortlist.new.len() > shown {
            let rest: Vec<&ShortlistItem> = shortlist.new[shown..].iter().collect();
            items.push(more(&rest, look, now, false));
        }
    }
    let sections: Vec<&ShortlistSection> = shortlist
        .sections
        .iter()
        .filter(|section| !section.items.is_empty())
        .collect();
    if !sections.is_empty() {
        if !shortlist.new.is_empty() {
            items.push(MenuItem::Separator);
        }
        for section in sections {
            items.push(section_menu(section, look, now));
        }
    }
    items
}

fn sections(shortlist: &Shortlist, now: Timestamp) -> Vec<MenuItem> {
    let look = shortlist.look;
    let combined: Vec<&ShortlistItem> = shortlist.new.iter().chain(&shortlist.waiting).collect();
    let shown_count = limit(look).min(combined.len());
    let (shown, rest) = combined.split_at(shown_count);
    let mut items = Vec::new();
    let mut any_section = false;
    for section in &shortlist.sections {
        let matching: Vec<&ShortlistItem> = section
            .items
            .iter()
            .filter(|item| shown.iter().any(|shown| same_pull_request(shown, item)))
            .collect();
        if matching.is_empty() {
            continue;
        }
        any_section = true;
        items.push(MenuItem::Heading(format!(
            "{} · {}",
            section_name(section.section),
            section.items.len()
        )));
        for item in matching {
            items.push(entry(item, look, now, item.is_new));
        }
    }
    let unmatched_new: Vec<&ShortlistItem> = shown
        .iter()
        .copied()
        .filter(|item| item.is_new)
        .filter(|item| {
            !shortlist.sections.iter().any(|section| {
                section
                    .items
                    .iter()
                    .any(|section_item| same_pull_request(section_item, item))
            })
        })
        .collect();
    if !unmatched_new.is_empty() {
        let heading = if any_section { "Also new" } else { "New" };
        items.push(MenuItem::Heading(heading.to_string()));
        for item in unmatched_new {
            items.push(entry(item, look, now, false));
        }
    }
    if !rest.is_empty() {
        items.push(more(rest, look, now, true));
    }
    items
}

fn list(shortlist: &Shortlist, now: Timestamp) -> Vec<MenuItem> {
    let look = shortlist.look;
    let combined: Vec<(&ShortlistItem, bool)> = shortlist
        .new
        .iter()
        .map(|item| (item, true))
        .chain(shortlist.waiting.iter().map(|item| (item, false)))
        .collect();
    let shown_count = limit(look).min(combined.len());
    let (shown, rest) = combined.split_at(shown_count);
    let mut items = Vec::new();
    let new_shown: Vec<&ShortlistItem> = shown
        .iter()
        .filter(|(_, is_new)| *is_new)
        .map(|(item, _)| *item)
        .collect();
    let waiting_shown: Vec<&ShortlistItem> = shown
        .iter()
        .filter(|(_, is_new)| !*is_new)
        .map(|(item, _)| *item)
        .collect();
    if !new_shown.is_empty() {
        items.push(MenuItem::Heading("New".to_string()));
        for item in new_shown {
            items.push(entry(item, look, now, false));
        }
    }
    if !waiting_shown.is_empty() {
        items.push(MenuItem::Heading("Waiting for you".to_string()));
        for item in waiting_shown {
            items.push(entry(item, look, now, false));
        }
    }
    if !rest.is_empty() {
        let rest_items: Vec<&ShortlistItem> = rest.iter().map(|(item, _)| *item).collect();
        items.push(more(&rest_items, look, now, true));
    }
    items
}

fn section_menu(section: &ShortlistSection, look: TrayMenu, now: Timestamp) -> MenuItem {
    let mut items = Vec::new();
    for item in section.items.iter().take(SUBMENU_LIMIT) {
        items.push(entry(item, look, now, item.is_new));
    }
    push_overflow(&mut items, section.items.len());
    MenuItem::Submenu(Submenu {
        icon: section_icon(section.section),
        title: section_name(section.section).to_string(),
        count: Some(section.items.len()),
        items,
    })
}

fn more(items: &[&ShortlistItem], look: TrayMenu, now: Timestamp, dots: bool) -> MenuItem {
    let mut submenu_items = Vec::new();
    for item in items.iter().take(SUBMENU_LIMIT) {
        submenu_items.push(entry(item, look, now, dots && item.is_new));
    }
    push_overflow(&mut submenu_items, items.len());
    MenuItem::Submenu(Submenu {
        icon: None,
        title: format!("{} more", items.len()),
        count: None,
        items: submenu_items,
    })
}

fn push_overflow(items: &mut Vec<MenuItem>, total: usize) {
    if total > SUBMENU_LIMIT {
        items.push(MenuItem::Text {
            text: format!("{} more in PRism", total - SUBMENU_LIMIT),
            choice: Some(Choice::Open(None)),
        });
    }
}

fn same_pull_request(a: &ShortlistItem, b: &ShortlistItem) -> bool {
    a.opens.pull_request == b.opens.pull_request
        || (a.owner == b.owner && a.repo == b.repo && a.number == b.number)
}

fn limit(look: TrayMenu) -> usize {
    usize::try_from(look.limit).unwrap_or(0)
}
