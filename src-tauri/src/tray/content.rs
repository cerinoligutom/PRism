//! What the icon in the menu bar says and lists. Nothing here touches the
//! screen, so every rule has a plain test.

use prism_core::model::{AskKind, OpenPullRequest, SyncPhase, SyncProblem, SyncStatus};
use prism_core::outlet::{Shortlist, ShortlistItem, Shortlisted};

use super::Choice;

const TITLE_LENGTH: usize = 60;

const OPEN_ID: &str = "open";
const SYNC_ID: &str = "sync";
const QUIT_ID: &str = "quit";
const PROBLEM_ID: &str = "open#problem";
const NEW_MORE_ID: &str = "open#new-more";
const WAITING_MORE_ID: &str = "open#waiting-more";
const SIGN_IN_ID: &str = "open#sign-in";
const GETTING_ID: &str = "open#getting";
const NOTHING_ID: &str = "open#nothing";

/// The systems whose menus look different.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "each build constructs its own systems; the tests construct them all"
)]
pub enum System {
    /// macOS 14.4 and newer, which puts the second line under the title.
    MacOsNew,
    MacOsOld,
    Linux,
    Windows,
}

impl System {
    pub fn current() -> Self {
        #[cfg(target_os = "macos")]
        {
            if objc2::available!(macos = 14.4) {
                Self::MacOsNew
            } else {
                Self::MacOsOld
            }
        }
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "linux")]
        {
            Self::Linux
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        {
            Self::Linux
        }
    }
}

/// The pictures in `icons/tray`, named after the files without `.png`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    AtSign,
    Reply,
    MessageSquare,
    Eye,
    Pencil,
    Users,
    Hand,
    CircleX,
    TriangleAlert,
    ArrowDownToLine,
    Lock,
    CircleCheck,
    Offline,
    Outage,
    RateLimited,
    SignedOut,
    Keychain,
    Unexpected,
}

impl Icon {
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Self::AtSign => "at-sign",
            Self::Reply => "reply",
            Self::MessageSquare => "message-square",
            Self::Eye => "eye",
            Self::Pencil => "pencil",
            Self::Users => "users",
            Self::Hand => "hand",
            Self::CircleX => "circle-x",
            Self::TriangleAlert => "triangle-alert",
            Self::ArrowDownToLine => "arrow-down-to-line",
            Self::Lock => "lock",
            Self::CircleCheck => "circle-check",
            Self::Offline => "offline",
            Self::Outage => "outage",
            Self::RateLimited => "rate-limited",
            Self::SignedOut => "signed-out",
            Self::Keychain => "keychain",
            Self::Unexpected => "unexpected",
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    Heading(String),
    Separator,
    Entry {
        id: String,
        icon: Icon,
        display: EntryDisplay,
    },
    Text {
        id: String,
        text: String,
        enabled: bool,
    },
}

/// The title of an entry, and its second line where the system puts one below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryDisplay {
    pub title: String,
    pub subtitle: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MainProblem {
    problem: SyncProblem,
    only_when_asked: bool,
}

/// Builds the content from what the core sent and the system drawing it.
pub fn build(shortlist: &Shortlist, statuses: &[SyncStatus], system: System) -> Content {
    let number = shortlist.new.items.len() + shortlist.new.more;
    let problem = main_problem(statuses);
    let mut items = Vec::new();
    if let Some(found) = problem {
        push_problem(&mut items, found, system);
    }
    let has_new = !shortlist.new.items.is_empty() || shortlist.new.more != 0;
    let has_waiting = !shortlist.waiting.items.is_empty() || shortlist.waiting.more != 0;
    if has_new {
        push_section(&mut items, "New", &shortlist.new, NEW_MORE_ID, system);
    }
    if has_waiting {
        let heading = if has_new {
            "Also waiting for you"
        } else {
            "Waiting for you"
        };
        push_section(
            &mut items,
            heading,
            &shortlist.waiting,
            WAITING_MORE_ID,
            system,
        );
    }
    if !has_new && !has_waiting {
        items.push(empty_line(statuses, problem.is_some()));
    }
    push_actions(&mut items);
    Content {
        number,
        tooltip: tooltip(number, problem, system),
        accessibility: accessibility(number, problem),
        items,
    }
}

fn push_actions(items: &mut Vec<MenuItem>) {
    items.push(MenuItem::Separator);
    for (id, text) in [(OPEN_ID, "Open PRism"), (SYNC_ID, "Sync now")] {
        items.push(MenuItem::Text {
            id: id.to_string(),
            text: text.to_string(),
            enabled: true,
        });
    }
    items.push(MenuItem::Separator);
    items.push(MenuItem::Text {
        id: QUIT_ID.to_string(),
        text: "Quit PRism".to_string(),
        enabled: true,
    });
}

fn push_problem(items: &mut Vec<MenuItem>, found: MainProblem, system: System) {
    let words = problem_words(found.problem);
    let second_line = problem_second_line(found.problem, found.only_when_asked);
    items.push(MenuItem::Entry {
        id: PROBLEM_ID.to_string(),
        icon: problem_icon(found.problem),
        display: line_display(system, words, second_line),
    });
    items.push(MenuItem::Separator);
}

fn push_section(
    items: &mut Vec<MenuItem>,
    heading: &str,
    section: &Shortlisted,
    more_id: &str,
    system: System,
) {
    items.push(MenuItem::Heading(heading.to_string()));
    for item in &section.items {
        items.push(entry_item(item, system));
    }
    if section.more != 0 {
        items.push(MenuItem::Text {
            id: more_id.to_string(),
            text: format!("{} more", section.more),
            enabled: true,
        });
    }
}

fn entry_item(item: &ShortlistItem, system: System) -> MenuItem {
    MenuItem::Entry {
        id: opens_id(&item.opens),
        icon: ask_icon(item.kind),
        display: entry_display(system, &item.title, &item.reason, &item.place),
    }
}

fn empty_line(statuses: &[SyncStatus], has_problem: bool) -> MenuItem {
    if statuses.is_empty() {
        return MenuItem::Text {
            id: SIGN_IN_ID.to_string(),
            text: "Sign in with GitHub".to_string(),
            enabled: true,
        };
    }
    let never_synced = statuses
        .iter()
        .all(|status| status.last_synced_at.is_none());
    if never_synced && !has_problem {
        MenuItem::Text {
            id: GETTING_ID.to_string(),
            text: "Getting your pull requests from GitHub".to_string(),
            enabled: false,
        }
    } else {
        MenuItem::Text {
            id: NOTHING_ID.to_string(),
            text: "Nothing needs you right now".to_string(),
            enabled: false,
        }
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

fn problem_second_line(problem: SyncProblem, only_when_asked: bool) -> &'static str {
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

/// How an entry's title, reason and place look on the system.
pub fn entry_display(system: System, title: &str, reason: &str, place: &str) -> EntryDisplay {
    let title = shorten(&normalise(title));
    let reason = shorten(&normalise(reason));
    line_display(system, &title, &format!("{reason} · {place}"))
}

fn line_display(system: System, title: &str, detail: &str) -> EntryDisplay {
    match system {
        System::MacOsNew => EntryDisplay {
            title: escape(system, title),
            // It goes to macOS as it is, and not through muda.
            subtitle: Some(detail.to_string()),
        },
        System::MacOsOld | System::Linux => EntryDisplay {
            title: escape(system, &format!("{title} · {detail}")),
            subtitle: None,
        },
        System::Windows => EntryDisplay {
            title: escape(system, &format!("{title}\t{detail}")),
            subtitle: None,
        },
    }
}

fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shorten(text: &str) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(TITLE_LENGTH).collect();
    if chars.next().is_none() {
        return head;
    }
    let cut: String = head.chars().take(TITLE_LENGTH - 1).collect();
    format!("{}…", cut.trim_end())
}

/// For muda a single `&` marks a shortcut key, and for ksni a single `_` does.
/// GNOME's extension turns only the first `__` of a line back into `_`, so a
/// title with two underscores shows one too many there; that's a bug in the
/// extension, and what PRism writes is right by the specification.
fn escape(system: System, text: &str) -> String {
    match system {
        System::Linux => text.replace('_', "__"),
        System::MacOsNew | System::MacOsOld | System::Windows => text.replace('&', "&&"),
    }
}

fn opens_id(request: &OpenPullRequest) -> String {
    match serde_json::to_string(request) {
        Ok(json) => format!("open:{json}"),
        Err(_) => "open#unreadable".to_string(),
    }
}

/// The choice a menu id stands for, or `None` for an id PRism doesn't use.
pub fn choice_from_id(id: &str) -> Option<Choice> {
    match id {
        OPEN_ID => Some(Choice::Open(None)),
        SYNC_ID => Some(Choice::SyncNow),
        QUIT_ID => Some(Choice::Quit),
        _ => {
            if let Some(json) = id.strip_prefix("open:") {
                serde_json::from_str(json)
                    .ok()
                    .map(|request| Choice::Open(Some(request)))
            } else if id
                .strip_prefix("open#")
                .is_some_and(|suffix| !suffix.is_empty())
            {
                Some(Choice::Open(None))
            } else {
                None
            }
        }
    }
}

/// Whether choosing this menu id opens PRism's window.
#[cfg_attr(
    not(any(target_os = "macos", test)),
    allow(dead_code, reason = "macOS tags the menu items that open the window")
)]
pub fn opens_window(id: &str) -> bool {
    matches!(choice_from_id(id), Some(Choice::Open(_)))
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
