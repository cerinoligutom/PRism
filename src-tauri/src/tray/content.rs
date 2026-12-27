//! What the icon in the menu bar says and lists. Nothing here touches the
//! screen, so every rule has a plain test.

use prism_core::model::{AskKind, Section, SyncPhase, SyncProblem, SyncStatus, Timestamp};
use prism_core::outlet::Shortlist;

use super::Choice;
use super::icons::Icon;

#[cfg(any(target_os = "windows", target_os = "linux", test))]
pub mod labels;
mod layouts;
mod rows;

/// The systems whose menus look different.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "each build constructs its own system; the tests construct them all"
)]
pub enum System {
    MacOs,
    Linux,
    Windows,
}

impl System {
    pub const CURRENT: Self = if cfg!(target_os = "macos") {
        Self::MacOs
    } else if cfg!(target_os = "windows") {
        Self::Windows
    } else {
        Self::Linux
    };
}

/// The order the window gives to the problems accounts can have.
pub const PROBLEM_PRIORITY: [SyncProblem; 6] = [
    SyncProblem::SignedOut,
    SyncProblem::Offline,
    SyncProblem::Outage,
    SyncProblem::RateLimited,
    SyncProblem::Keychain,
    SyncProblem::Unexpected,
];

/// Everything the icon shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// How many pull requests have something new for you.
    pub number: usize,
    pub tooltip: String,
    /// The accessibility label of the icon's button on macOS.
    pub accessibility: String,
    pub items: Vec<MenuItem>,
}

/// A row of the menu. The words are whole and plain here: each system cuts them
/// to what fits, and escapes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    Heading(String),
    Separator,
    Entry(Entry),
    /// Without a choice it only says something, and is greyed out.
    Text {
        text: String,
        choice: Option<Choice>,
    },
    Submenu(Submenu),
}

/// A pull request, or a problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub choice: Choice,
    pub icon: Icon,
    pub title: String,
    /// Marks what's new in a list that also has something else.
    pub dot: bool,
    pub detail: Detail,
}

/// What a row says besides its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    /// A few grey words at its end. macOS shows the tip beside the menu when
    /// someone points at the row, and the other systems can't.
    Short {
        end: Option<String>,
        tip: Option<String>,
    },
    /// Who wants what, and where. macOS puts it on a second line, and the other
    /// systems at the end of the only one.
    Full { reason: String, place: String },
}

/// A row that opens more of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submenu {
    pub icon: Option<Icon>,
    pub title: String,
    /// How many pull requests a section has.
    pub count: Option<usize>,
    pub items: Vec<MenuItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MainProblem {
    problem: SyncProblem,
    only_when_asked: bool,
}

/// Builds the content from what the core sent and the system drawing it.
pub fn build(
    shortlist: &Shortlist,
    statuses: &[SyncStatus],
    system: System,
    now: Timestamp,
) -> Content {
    let number = shortlist.new.len();
    let problem = main_problem(statuses);
    let mut items = Vec::new();
    if let Some(found) = problem {
        push_problem(&mut items, found);
    }
    if shortlist.new.is_empty() && shortlist.waiting.is_empty() {
        items.push(empty_line(statuses, problem.is_some()));
    } else {
        items.extend(layouts::build(shortlist, now));
    }
    push_actions(&mut items);
    Content {
        number,
        tooltip: tooltip(number, problem, system),
        accessibility: accessibility(number, problem),
        items,
    }
}

/// Builds the menu with fewer pull requests when the system has room for fewer
/// rows than the person asked for.
pub fn build_with_room(
    shortlist: &Shortlist,
    statuses: &[SyncStatus],
    system: System,
    now: Timestamp,
    room: Option<usize>,
) -> Content {
    let Some(room) = room else {
        return build(shortlist, statuses, system, now);
    };
    let mut list = shortlist.clone();
    list.look.limit = list.look.limit.max(1);
    let mut content = build(&list, statuses, system, now);
    while content.items.len() > room && list.look.limit > 1 {
        list.look.limit -= 1;
        content = build(&list, statuses, system, now);
    }
    content
}

fn push_actions(items: &mut Vec<MenuItem>) {
    items.push(MenuItem::Separator);
    for (text, choice) in [
        ("Open PRism", Choice::Open(None)),
        ("Sync now", Choice::SyncNow),
        ("Quit PRism", Choice::Quit),
    ] {
        items.push(MenuItem::Text {
            text: text.to_string(),
            choice: Some(choice),
        });
    }
}

fn push_problem(items: &mut Vec<MenuItem>, found: MainProblem) {
    items.push(MenuItem::Entry(Entry {
        choice: Choice::Open(None),
        icon: problem_icon(found.problem),
        title: problem_words(found.problem).to_string(),
        dot: false,
        detail: Detail::Short {
            end: Some(problem_advice(found.problem, found.only_when_asked).to_string()),
            tip: None,
        },
    }));
    items.push(MenuItem::Separator);
}

fn empty_line(statuses: &[SyncStatus], has_problem: bool) -> MenuItem {
    if statuses.is_empty() {
        return MenuItem::Text {
            text: "Sign in with GitHub".to_string(),
            choice: Some(Choice::Open(None)),
        };
    }
    let never_synced = statuses
        .iter()
        .all(|status| status.last_synced_at.is_none());
    let text = if never_synced && !has_problem {
        "Getting your pull requests from GitHub"
    } else {
        "Nothing needs you right now"
    };
    MenuItem::Text {
        text: text.to_string(),
        choice: None,
    }
}

fn main_problem(statuses: &[SyncStatus]) -> Option<MainProblem> {
    PROBLEM_PRIORITY.iter().copied().find_map(|problem| {
        let matching: Vec<&SyncStatus> = statuses
            .iter()
            .filter(|status| status.problem == Some(problem))
            .collect();
        if matching.is_empty() {
            return None;
        }
        let only_when_asked = matching
            .iter()
            .all(|status| status.phase == SyncPhase::Waiting && status.next_sync_at.is_none());
        Some(MainProblem {
            problem,
            only_when_asked,
        })
    })
}

/// The few words the menu shows for a problem.
pub fn problem_words(problem: SyncProblem) -> &'static str {
    match problem {
        SyncProblem::Offline => "Offline",
        SyncProblem::Outage => "GitHub has a problem",
        SyncProblem::RateLimited => "Limited by GitHub",
        SyncProblem::SignedOut => "Signed out",
        SyncProblem::Keychain => "Can't read the sign-in",
        SyncProblem::Unexpected => "Sync failed",
    }
}

fn problem_advice(problem: SyncProblem, only_when_asked: bool) -> &'static str {
    match problem {
        SyncProblem::SignedOut => "Open PRism to sign in again",
        SyncProblem::Keychain | SyncProblem::Unexpected => "Open PRism for details",
        _ if only_when_asked => "Open PRism for details",
        _ => "PRism will try again soon",
    }
}

fn problem_icon(problem: SyncProblem) -> Icon {
    match problem {
        SyncProblem::Offline => Icon::Offline,
        SyncProblem::Outage => Icon::Outage,
        SyncProblem::RateLimited => Icon::RateLimited,
        SyncProblem::SignedOut => Icon::SignedOut,
        SyncProblem::Keychain => Icon::Keychain,
        SyncProblem::Unexpected => Icon::Unexpected,
    }
}

/// The picture of each kind of ask, matching `ASK_ICONS` in the window.
pub fn ask_icon(kind: AskKind) -> Icon {
    match kind {
        AskKind::Mention => Icon::AtSign,
        AskKind::Reply => Icon::Reply,
        AskKind::Thread | AskKind::Comment | AskKind::FollowUp => Icon::MessageSquare,
        AskKind::ReviewRequested | AskKind::ReviewAgain => Icon::Eye,
        AskKind::UnsubmittedReview => Icon::Pencil,
        AskKind::TeamReview => Icon::Users,
        AskKind::ChangesRequested => Icon::Hand,
        AskKind::ChecksFailed => Icon::CircleX,
        AskKind::Conflicts => Icon::TriangleAlert,
        AskKind::Behind => Icon::ArrowDownToLine,
        AskKind::Blocked => Icon::Lock,
        AskKind::Ready => Icon::CircleCheck,
    }
}

/// The name of an inbox section, matching `SECTION_INFO` in the window.
pub fn section_name(section: Section) -> &'static str {
    match section {
        Section::NeedsReply => "Needs your reply",
        Section::NeedsReview => "Needs your review",
        Section::NeedsAction => "Needs action",
        Section::ReadyToMerge => "Ready to merge",
        Section::TeamReview => "Needs your teams' review",
        Section::Waiting => "Waiting for review or checks",
        Section::Drafts => "Your drafts",
        Section::Merging => "Merging",
    }
}

/// The picture of a section that needs you, matching `SectionIcon.vue`. The
/// shortlist lists only those five.
pub fn section_icon(section: Section) -> Option<Icon> {
    match section {
        Section::NeedsReply => Some(Icon::MessageSquareReply),
        Section::NeedsReview => Some(Icon::Eye),
        Section::NeedsAction => Some(Icon::TriangleAlert),
        Section::ReadyToMerge => Some(Icon::CircleCheck),
        Section::TeamReview => Some(Icon::Users),
        Section::Waiting | Section::Drafts | Section::Merging => None,
    }
}

fn tooltip(number: usize, problem: Option<MainProblem>, system: System) -> String {
    let base = match number {
        0 => "nothing new".to_string(),
        1 => "1 pull request has something new for you".to_string(),
        count => format!("{count} pull requests have something new for you"),
    };
    let mut text = match system {
        System::Linux if number == 0 => "Nothing new".to_string(),
        System::Linux => base,
        _ => format!("PRism: {base}"),
    };
    if let Some(found) = problem {
        text.push_str(". ");
        text.push_str(problem_words(found.problem));
        text.push('.');
    }
    text
}

fn accessibility(number: usize, problem: Option<MainProblem>) -> String {
    let mut text = if number == 0 {
        "PRism, nothing new".to_string()
    } else {
        format!("PRism, {number} new")
    };
    if let Some(found) = problem {
        text.push_str(". ");
        text.push_str(problem_words(found.problem));
    }
    text
}

#[cfg(test)]
mod tests;
