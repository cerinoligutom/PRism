//! The middle of the menu, in the layout the person chose.

use prism_core::model::{Timestamp, TrayLayout, TrayMenu};
use prism_core::outlet::{Shortlist, ShortlistItem};

use super::rows::entry;
use super::{Icon, MenuItem, Submenu, section_icon, section_name};
use crate::tray::Choice;

/// A longer submenu wouldn't fit on a small screen.
const SUBMENU_LIMIT: usize = 30;

pub(super) fn build(shortlist: &Shortlist, now: Timestamp) -> Vec<MenuItem> {
    let layout = Layout {
        look: shortlist.look,
        now,
    };
    match shortlist.look.layout {
        TrayLayout::Folded => layout.folded(shortlist),
        TrayLayout::Sections => layout.sections(shortlist),
        TrayLayout::List => layout.list(shortlist),
    }
}

/// Which rows get a dot. Where the heading says that all of them are new, a dot
/// would only repeat it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dots {
    None,
    OnNew,
}

struct Layout {
    look: TrayMenu,
    now: Timestamp,
}

impl Layout {
    fn folded(&self, shortlist: &Shortlist) -> Vec<MenuItem> {
        let new: Vec<&ShortlistItem> = shortlist.new.iter().collect();
        let (shown, others) = self.cut(&new);
        let mut items = self.group("New", shown, Dots::None);
        items.extend(self.more(others, Dots::None));
        if !items.is_empty() && !shortlist.sections.is_empty() {
            items.push(MenuItem::Separator);
        }
        items.extend(shortlist.sections.iter().map(|section| {
            let rows: Vec<&ShortlistItem> = section.items.iter().collect();
            self.submenu(
                section_icon(section.section),
                section_name(section.section).to_string(),
                Some(rows.len()),
                &rows,
                Dots::OnNew,
            )
        }));
        items
    }

    fn sections(&self, shortlist: &Shortlist) -> Vec<MenuItem> {
        let all: Vec<&ShortlistItem> = shortlist.new.iter().chain(&shortlist.waiting).collect();
        let (shown, others) = self.cut(&all);
        let mut items = Vec::new();
        for section in &shortlist.sections {
            let rows: Vec<&ShortlistItem> = section
                .items
                .iter()
                .filter(|item| contains(shown, item))
                .collect();
            let count = section.items.len();
            let heading = format!("{} · {count}", section_name(section.section));
            items.extend(self.group(&heading, &rows, Dots::OnNew));
        }
        // What's new in a section that's hidden, or in none.
        let elsewhere: Vec<&ShortlistItem> = shown
            .iter()
            .copied()
            .filter(|item| {
                !shortlist
                    .sections
                    .iter()
                    .any(|section| section.items.iter().any(|other| is_same(other, item)))
            })
            .collect();
        let heading = if items.is_empty() { "New" } else { "Also new" };
        items.extend(self.group(heading, &elsewhere, Dots::None));
        items.extend(self.more(others, Dots::OnNew));
        items
    }

    fn list(&self, shortlist: &Shortlist) -> Vec<MenuItem> {
        let all: Vec<&ShortlistItem> = shortlist.new.iter().chain(&shortlist.waiting).collect();
        let (shown, others) = self.cut(&all);
        let (new, waiting) = shown.split_at(shown.len().min(shortlist.new.len()));
        let mut items = self.group("New", new, Dots::None);
        items.extend(self.group("Waiting for you", waiting, Dots::None));
        items.extend(self.more(others, Dots::OnNew));
        items
    }

    /// As many as the person wants to see at once, and the others.
    fn cut<'a, 'b>(
        &self,
        all: &'a [&'b ShortlistItem],
    ) -> (&'a [&'b ShortlistItem], &'a [&'b ShortlistItem]) {
        let limit = usize::try_from(self.look.limit).unwrap_or_default();
        all.split_at(limit.min(all.len()))
    }

    fn rows(&self, items: &[&ShortlistItem], dots: Dots) -> Vec<MenuItem> {
        items
            .iter()
            .map(|item| {
                entry(
                    item,
                    self.look,
                    self.now,
                    dots == Dots::OnNew && item.is_new,
                )
            })
            .collect()
    }

    /// Nothing at all for a group without rows.
    fn group(&self, heading: &str, items: &[&ShortlistItem], dots: Dots) -> Vec<MenuItem> {
        if items.is_empty() {
            return Vec::new();
        }
        let mut group = vec![MenuItem::Heading(heading.to_string())];
        group.extend(self.rows(items, dots));
        group
    }

    /// The row that opens the others.
    fn more(&self, others: &[&ShortlistItem], dots: Dots) -> Option<MenuItem> {
        let title = format!("{} more", others.len());
        (!others.is_empty()).then(|| self.submenu(None, title, None, others, dots))
    }

    fn submenu(
        &self,
        icon: Option<Icon>,
        title: String,
        count: Option<usize>,
        items: &[&ShortlistItem],
        dots: Dots,
    ) -> MenuItem {
        let (shown, others) = items.split_at(items.len().min(SUBMENU_LIMIT));
        let mut rows = self.rows(shown, dots);
        if !others.is_empty() {
            rows.push(MenuItem::Text {
                text: format!("{} more in PRism", others.len()),
                choice: Some(Choice::Open(None)),
            });
        }
        MenuItem::Submenu(Submenu {
            icon,
            title,
            count,
            items: rows,
        })
    }
}

fn is_same(a: &ShortlistItem, b: &ShortlistItem) -> bool {
    a.opens.pull_request == b.opens.pull_request
}

fn contains(items: &[&ShortlistItem], wanted: &ShortlistItem) -> bool {
    items.iter().any(|item| is_same(item, wanted))
}
