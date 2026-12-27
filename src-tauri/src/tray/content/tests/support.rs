use prism_core::model::{
    OpenPullRequest, Section, SyncPhase, SyncProblem, SyncStatus, Timestamp, TrayLayout, TrayMenu,
    TrayRowEnd,
};
use prism_core::outlet::{Shortlist, ShortlistItem, ShortlistSection};

use super::super::{Choice, Detail, Entry, Icon, MenuItem, Submenu};
use crate::tray::samples;

pub const NOW: Timestamp = samples::NOW;

pub fn request(number: i64) -> OpenPullRequest {
    samples::opens(number)
}

pub fn pr(number: i64, is_new: bool) -> ShortlistItem {
    samples::pull_request(number, is_new)
}

pub fn look(layout: TrayLayout, limit: i64) -> TrayMenu {
    TrayMenu {
        layout,
        full_rows: false,
        row_end: TrayRowEnd::Place,
        limit,
    }
}

pub fn shortlist(
    look: TrayMenu,
    new: Vec<ShortlistItem>,
    waiting: Vec<ShortlistItem>,
    sections: Vec<ShortlistSection>,
) -> Shortlist {
    Shortlist {
        look,
        new,
        waiting,
        sections,
    }
}

pub fn section(section: Section, items: Vec<ShortlistItem>) -> ShortlistSection {
    ShortlistSection { section, items }
}

pub fn text_status(
    account_id: i64,
    last_synced_at: Option<Timestamp>,
    next_sync_at: Option<Timestamp>,
    problem: Option<SyncProblem>,
    phase: SyncPhase,
) -> SyncStatus {
    SyncStatus {
        account_id,
        phase,
        last_synced_at,
        next_sync_at,
        progress: None,
        problem,
        unreadable: Vec::new(),
        budget: None,
    }
}

pub fn idle_status() -> SyncStatus {
    text_status(1, Some(NOW - 60), Some(NOW + 60), None, SyncPhase::Waiting)
}

pub fn problem_status(problem: SyncProblem) -> SyncStatus {
    text_status(
        1,
        Some(NOW - 60),
        Some(NOW + 60),
        Some(problem),
        SyncPhase::Waiting,
    )
}

pub fn never_synced_status() -> SyncStatus {
    text_status(1, None, Some(NOW + 60), None, SyncPhase::Waiting)
}

pub fn heading(text: &str) -> MenuItem {
    MenuItem::Heading(text.to_string())
}

pub fn text(text: &str, choice: Option<Choice>) -> MenuItem {
    MenuItem::Text {
        text: text.to_string(),
        choice,
    }
}

pub fn submenu(
    icon: Option<Icon>,
    title: &str,
    count: Option<usize>,
    items: Vec<MenuItem>,
) -> MenuItem {
    MenuItem::Submenu(Submenu {
        icon,
        title: title.to_string(),
        count,
        items,
    })
}

pub fn row(number: i64, dot: bool) -> MenuItem {
    MenuItem::Entry(Entry {
        choice: Choice::Open(Some(request(number))),
        icon: Icon::Reply,
        title: format!("Pull request {number}"),
        dot,
        detail: Detail::Short {
            end: Some(format!("web #{number}")),
            tip: Some(format!("ada replied in auth.rs:42 · acme/web #{number}")),
        },
    })
}

pub fn actions() -> Vec<MenuItem> {
    vec![
        MenuItem::Separator,
        text("Open PRism", Some(Choice::Open(None))),
        text("Sync now", Some(Choice::SyncNow)),
        text("Quit PRism", Some(Choice::Quit)),
    ]
}

pub fn entry_dots(items: &[MenuItem]) -> Vec<(String, bool)> {
    fn walk(items: &[MenuItem], out: &mut Vec<(String, bool)>) {
        for item in items {
            match item {
                MenuItem::Entry(entry) => out.push((entry.title.clone(), entry.dot)),
                MenuItem::Submenu(submenu) => walk(&submenu.items, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(items, &mut out);
    out
}

pub fn field_block(source: &str, declaration: &str) -> String {
    let start = source
        .lines()
        .position(|line| line.trim_start().starts_with(declaration))
        .expect("the declaration exists");
    let mut block = Vec::new();
    for line in source.lines().skip(start + 1) {
        if line.trim_start().starts_with(']') || line.trim() == "};" {
            break;
        }
        block.push(line);
    }
    block.join("\n")
}
