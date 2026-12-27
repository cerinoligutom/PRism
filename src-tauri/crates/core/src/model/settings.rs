//! What the person can choose. Stored as one JSON document, so a new setting
//! needs a default and nothing else.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AskKind, Section};

pub const SYNC_SECONDS: std::ops::RangeInclusive<i64> = 30..=3600;
pub const MAX_DAYS: i64 = 365;
pub const MENU_ROWS: std::ops::RangeInclusive<i64> = 5..=30;
const MAX_VIEWS: usize = 50;
const MAX_TEXT: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Settings {
    /// Each section once, in the order they're shown.
    pub sections: Vec<SectionSetting>,
    /// The inbox folds away pull requests that weren't updated for this many
    /// days. 0 shows all of them.
    pub recent_days: i64,
    pub signals: Signals,
    /// Show a desktop notification for everything in `signals`.
    pub notifications: bool,
    /// Show PRism's icon in the menu bar, or in the notification area on Windows
    /// and Linux.
    pub tray_icon: bool,
    pub tray_menu: TrayMenu,
    /// Windows and Linux: the person was told that closing the window doesn't
    /// end PRism.
    pub told_it_keeps_running: bool,
    pub views: Vec<View>,
    /// Closed and merged pull requests go to the archive after this many days
    /// without an update. 0 turns that off.
    pub archive_after_days: i64,
    /// The pause between two syncs. 0 syncs only when asked to.
    pub sync_seconds: i64,
    pub check_for_updates: bool,
    /// The version whose changes were shown last.
    pub last_seen_version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SectionSetting {
    pub section: Section,
    pub visible: bool,
}

/// What deserves a dot, counts in the badge and sends a notification. What's
/// off still shows in the inbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Signals {
    /// Mentions, replies and comments.
    pub conversations: bool,
    pub reviews: bool,
    pub team_reviews: bool,
    pub changes_requested: bool,
    /// Failed checks, conflicts, and anything else that blocks a merge.
    pub problems: bool,
    pub ready: bool,
}

/// How the menu of PRism's icon lists pull requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct TrayMenu {
    pub layout: TrayLayout,
    /// The row says who wants what and where, too. macOS puts that on a second
    /// line, Windows and Linux at the end of the only one.
    pub full_rows: bool,
    /// What stands at the end of a row while `full_rows` is off.
    pub row_end: TrayRowEnd,
    /// How many pull requests the menu shows at once. The others open from a row
    /// of their own.
    pub limit: i64,
}

/// What the menu is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrayLayout {
    /// What's new, and a row for each section, which opens its pull requests.
    Folded,
    /// The sections of the inbox with their pull requests.
    Sections,
    /// What's new, and then what waits.
    List,
}

/// What stands at the end of a row in the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrayRowEnd {
    /// The repository and the number, such as `web #482`.
    Place,
    /// Who asks.
    Person,
    /// How long ago that was.
    Age,
    Nothing,
}

/// A saved search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct View {
    pub id: String,
    pub name: String,
    pub list: ListName,
    /// What's in the search field. The window works out what it matches.
    pub query: String,
    pub group: Group,
    pub sort: Sort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ListName {
    Authored,
    ReviewRequested,
    Assigned,
    Involved,
    Tracked,
    /// Every open pull request PRism knows.
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    None,
    Repository,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Updated,
    Newest,
    Oldest,
    /// In the same status for the longest time first.
    Longest,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sections: Section::ALL
                .map(|section| SectionSetting {
                    section,
                    visible: true,
                })
                .to_vec(),
            recent_days: 30,
            signals: Signals::default(),
            notifications: true,
            tray_icon: true,
            tray_menu: TrayMenu::default(),
            told_it_keeps_running: false,
            views: Vec::new(),
            archive_after_days: 30,
            sync_seconds: 60,
            check_for_updates: false,
            last_seen_version: None,
        }
    }
}

impl Default for Signals {
    fn default() -> Self {
        Self {
            conversations: true,
            reviews: true,
            team_reviews: false,
            changes_requested: true,
            problems: true,
            ready: true,
        }
    }
}

impl Default for TrayMenu {
    fn default() -> Self {
        Self {
            layout: TrayLayout::Folded,
            full_rows: false,
            row_end: TrayRowEnd::Place,
            limit: 15,
        }
    }
}

impl Signals {
    pub fn includes(&self, kind: AskKind) -> bool {
        match kind {
            AskKind::Mention
            | AskKind::Reply
            | AskKind::Thread
            | AskKind::Comment
            | AskKind::FollowUp => self.conversations,
            AskKind::ReviewRequested | AskKind::ReviewAgain => self.reviews,
            // You started it yourself.
            AskKind::UnsubmittedReview => false,
            AskKind::TeamReview => self.team_reviews,
            AskKind::ChangesRequested => self.changes_requested,
            AskKind::ChecksFailed | AskKind::Conflicts | AskKind::Behind | AskKind::Blocked => {
                self.problems
            }
            AskKind::Ready => self.ready,
        }
    }
}

impl Settings {
    /// The same settings with everything in range. The window sends the whole
    /// document, so nothing in it is trusted.
    pub fn checked(mut self) -> Self {
        let mut sections: Vec<SectionSetting> = Vec::with_capacity(Section::ALL.len());
        for setting in self.sections {
            if !sections.iter().any(|kept| kept.section == setting.section) {
                sections.push(setting);
            }
        }
        for section in Section::ALL {
            if !sections.iter().any(|kept| kept.section == section) {
                sections.push(SectionSetting {
                    section,
                    visible: true,
                });
            }
        }
        self.sections = sections;
        self.recent_days = self.recent_days.clamp(0, MAX_DAYS);
        self.archive_after_days = self.archive_after_days.clamp(0, MAX_DAYS);
        if self.sync_seconds != 0 {
            self.sync_seconds = self
                .sync_seconds
                .clamp(*SYNC_SECONDS.start(), *SYNC_SECONDS.end());
        }
        self.tray_menu.limit = self
            .tray_menu
            .limit
            .clamp(*MENU_ROWS.start(), *MENU_ROWS.end());
        self.views.truncate(MAX_VIEWS);
        for view in &mut self.views {
            shorten(&mut view.name);
            shorten(&mut view.query);
        }
        self
    }
}

fn shorten(text: &mut String) {
    if let Some((end, _)) = text.char_indices().nth(MAX_TEXT) {
        text.truncate(end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_from_an_older_version_gets_the_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"recent_days": 7}"#).unwrap();

        assert_eq!(
            settings,
            Settings {
                recent_days: 7,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn a_document_without_a_tray_menu_gets_its_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"tray_icon": false}"#).unwrap();

        assert_eq!(settings.tray_menu, TrayMenu::default());
    }

    #[test]
    fn every_section_is_kept_exactly_once() {
        let hidden_drafts = SectionSetting {
            section: Section::Drafts,
            visible: false,
        };
        let settings = Settings {
            sections: vec![hidden_drafts, hidden_drafts],
            ..Settings::default()
        }
        .checked();

        assert_eq!(settings.sections.len(), Section::ALL.len());
        assert_eq!(settings.sections[0], hidden_drafts);
    }

    #[test]
    fn numbers_are_kept_in_range() {
        let settings = Settings {
            recent_days: -1,
            archive_after_days: 9000,
            sync_seconds: 1,
            ..Settings::default()
        }
        .checked();

        assert_eq!(settings.recent_days, 0);
        assert_eq!(settings.archive_after_days, 365);
        assert_eq!(settings.sync_seconds, 30);
    }

    #[test]
    fn the_menu_limit_is_kept_in_range() {
        for (limit, expected) in [(-1, 5), (4, 5), (5, 5), (30, 30), (31, 30)] {
            let settings = Settings {
                tray_menu: TrayMenu {
                    limit,
                    ..TrayMenu::default()
                },
                ..Settings::default()
            }
            .checked();

            assert_eq!(settings.tray_menu.limit, expected, "limit {limit}");
        }
    }

    #[test]
    fn syncing_only_on_request_is_allowed() {
        let settings = Settings {
            sync_seconds: 0,
            ..Settings::default()
        }
        .checked();

        assert_eq!(settings.sync_seconds, 0);
    }

    #[test]
    fn long_text_is_cut_between_characters() {
        let settings = Settings {
            views: vec![View {
                id: "1".into(),
                name: "é".repeat(600),
                list: ListName::All,
                query: String::new(),
                group: Group::None,
                sort: Sort::Updated,
            }],
            ..Settings::default()
        }
        .checked();

        assert_eq!(settings.views[0].name, "é".repeat(500));
    }
}
