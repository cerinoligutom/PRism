use std::collections::BTreeMap;

use prism_core::model::{PullRequestKey, SyncStatus};

use super::*;

const SYSTEMS: [System; 4] = [
    System::MacOsNew,
    System::MacOsOld,
    System::Linux,
    System::Windows,
];

fn request(id: &str) -> OpenPullRequest {
    OpenPullRequest {
        pull_request: PullRequestKey {
            account_id: 1,
            id: id.to_string(),
        },
        ask: Some("ask-1".to_string()),
    }
}

fn item(
    title: &str,
    reason: &str,
    place: &str,
    kind: AskKind,
    opens: OpenPullRequest,
) -> ShortlistItem {
    ShortlistItem {
        title: title.to_string(),
        reason: reason.to_string(),
        place: place.to_string(),
        kind,
        opens,
    }
}

fn text_status(
    account_id: i64,
    last_synced_at: Option<i64>,
    next_sync_at: Option<i64>,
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

fn idle_status() -> SyncStatus {
    text_status(1, Some(100), Some(160), None, SyncPhase::Waiting)
}

fn problem_status(problem: SyncProblem) -> SyncStatus {
    text_status(1, Some(100), Some(160), Some(problem), SyncPhase::Waiting)
}

fn open_id(opens: &OpenPullRequest) -> String {
    format!(
        "open:{}",
        serde_json::to_string(opens).expect("a pull request is JSON")
    )
}

fn heading(text: &str) -> MenuItem {
    MenuItem::Heading(text.to_string())
}

fn text(id: &str, text: &str, enabled: bool) -> MenuItem {
    MenuItem::Text {
        id: id.to_string(),
        text: text.to_string(),
        enabled,
    }
}

fn entry(id: String, icon: Icon, title: &str, subtitle: Option<&str>) -> MenuItem {
    MenuItem::Entry {
        id,
        icon,
        display: EntryDisplay {
            title: title.to_string(),
            subtitle: subtitle.map(str::to_string),
        },
    }
}

fn actions() -> [MenuItem; 5] {
    [
        MenuItem::Separator,
        text("open", "Open PRism", true),
        text("sync", "Sync now", true),
        MenuItem::Separator,
        text("quit", "Quit PRism", true),
    ]
}

fn ids(content: &Content) -> Vec<&str> {
    content
        .items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Entry { id, .. } | MenuItem::Text { id, .. } => Some(id.as_str()),
            MenuItem::Heading(_) | MenuItem::Separator => None,
        })
        .collect()
}

#[test]
fn the_whole_menu_lists_new_and_waiting_pull_requests() {
    let first = request("PR_1");
    let second = request("PR_2");
    let shortlist = Shortlist {
        new: Shortlisted {
            items: vec![item(
                "Fix the token refresh & retry",
                "ada replied in auth.rs:42",
                "acme/web #482",
                AskKind::Reply,
                first.clone(),
            )],
            more: 4,
        },
        waiting: Shortlisted {
            items: vec![item(
                "Add a limit to the export",
                "ben asked you to review",
                "acme/api #77",
                AskKind::ReviewRequested,
                second.clone(),
            )],
            more: 0,
        },
    };

    let content = build(&shortlist, &[idle_status()], System::Linux);

    assert_eq!(
        content.items,
        vec![
            heading("New"),
            entry(
                open_id(&first),
                Icon::Reply,
                "Fix the token refresh && retry · ada replied in auth.rs:42 · acme/web #482",
                None,
            ),
            text("open#new-more", "4 more", true),
            heading("Also waiting for you"),
            entry(
                open_id(&second),
                Icon::Eye,
                "Add a limit to the export · ben asked you to review · acme/api #77",
                None,
            ),
            MenuItem::Separator,
            text("open", "Open PRism", true),
            text("sync", "Sync now", true),
            MenuItem::Separator,
            text("quit", "Quit PRism", true),
        ]
    );
}

#[test]
fn the_entries_that_open_the_window_are_known_from_their_ids() {
    let first = request("PR_1");
    let second = request("PR_2");
    let shortlist = Shortlist {
        new: Shortlisted {
            items: vec![item(
                "Fix the token refresh",
                "ada replied in auth.rs:42",
                "acme/web #482",
                AskKind::Reply,
                first.clone(),
            )],
            more: 2,
        },
        waiting: Shortlisted {
            items: vec![item(
                "Add a limit to the export",
                "ben asked you to review",
                "acme/api #77",
                AskKind::ReviewRequested,
                second.clone(),
            )],
            more: 1,
        },
    };
    let content = build(
        &shortlist,
        &[problem_status(SyncProblem::SignedOut)],
        System::Linux,
    );

    let opening: Vec<String> = ids(&content)
        .into_iter()
        .filter(|id| opens_window(id))
        .map(str::to_string)
        .collect();
    assert_eq!(
        opening,
        vec![
            "open#problem".to_string(),
            open_id(&first),
            "open#new-more".to_string(),
            open_id(&second),
            "open#waiting-more".to_string(),
            "open".to_string(),
        ]
    );
    assert!(!opens_window("sync"));
    assert!(!opens_window("quit"));
}

#[test]
fn an_empty_list_shows_the_first_special_line_that_fits() {
    let empty = Shortlist::default();

    let sign_in = build(&empty, &[], System::Linux);
    assert_eq!(
        sign_in.items,
        [
            vec![text("open#sign-in", "Sign in with GitHub", true)],
            actions().to_vec(),
        ]
        .concat()
    );

    let getting = build(
        &empty,
        &[text_status(1, None, Some(160), None, SyncPhase::Waiting)],
        System::Linux,
    );
    assert_eq!(
        getting.items,
        [
            vec![text(
                "open#getting",
                "Getting your pull requests from GitHub",
                false
            )],
            actions().to_vec(),
        ]
        .concat()
    );

    let nothing = build(&empty, &[idle_status()], System::Linux);
    assert_eq!(
        nothing.items,
        [
            vec![text("open#nothing", "Nothing needs you right now", false)],
            actions().to_vec(),
        ]
        .concat()
    );
}

#[test]
fn a_problem_with_nothing_else_shows_the_problem_and_nothing_needs_you() {
    let content = build(
        &Shortlist::default(),
        &[problem_status(SyncProblem::SignedOut)],
        System::Linux,
    );

    assert_eq!(
        content.items,
        [
            vec![
                MenuItem::Entry {
                    id: "open#problem".to_string(),
                    icon: Icon::SignedOut,
                    display: EntryDisplay {
                        title: "Signed out · Open PRism to sign in again".to_string(),
                        subtitle: None,
                    },
                },
                MenuItem::Separator,
                text("open#nothing", "Nothing needs you right now", false),
            ],
            actions().to_vec(),
        ]
        .concat()
    );
}

#[test]
fn the_headings_and_more_entries_follow_what_is_in_the_list() {
    let new_item = item(
        "One",
        "ada replied",
        "acme/web #1",
        AskKind::Reply,
        request("PR_1"),
    );
    let waiting_item = item(
        "Two",
        "ben asked you to review",
        "acme/web #2",
        AskKind::ReviewRequested,
        request("PR_2"),
    );

    let only_new = build(
        &Shortlist {
            new: Shortlisted {
                items: vec![new_item.clone()],
                more: 0,
            },
            waiting: Shortlisted::default(),
        },
        &[idle_status()],
        System::Linux,
    );
    assert_eq!(only_new.items[0], heading("New"));
    assert!(
        !only_new
            .items
            .iter()
            .any(|item| matches!(item, MenuItem::Heading(text) if text == "Waiting for you"))
    );

    let only_waiting = build(
        &Shortlist {
            new: Shortlisted::default(),
            waiting: Shortlisted {
                items: vec![waiting_item.clone()],
                more: 0,
            },
        },
        &[idle_status()],
        System::Linux,
    );
    assert_eq!(only_waiting.items[0], heading("Waiting for you"));

    let both = build(
        &Shortlist {
            new: Shortlisted {
                items: vec![new_item],
                more: 2,
            },
            waiting: Shortlisted {
                items: vec![waiting_item],
                more: 5,
            },
        },
        &[idle_status()],
        System::Linux,
    );
    assert!(both.items.contains(&heading("New")));
    assert!(both.items.contains(&heading("Also waiting for you")));
    assert!(both.items.contains(&text("open#new-more", "2 more", true)));
    assert!(
        both.items
            .contains(&text("open#waiting-more", "5 more", true))
    );

    let more_only = build(
        &Shortlist {
            new: Shortlisted {
                items: Vec::new(),
                more: 3,
            },
            waiting: Shortlisted::default(),
        },
        &[idle_status()],
        System::Linux,
    );
    assert_eq!(more_only.items[0], heading("New"));
    assert!(
        more_only
            .items
            .contains(&text("open#new-more", "3 more", true))
    );
    assert_eq!(more_only.number, 3);
}

#[test]
fn the_number_counts_new_items_and_what_is_beyond_them() {
    for (items, more, expected) in [(0, 0, 0), (1, 0, 1), (2, 4, 6), (0, 3, 3)] {
        let new = (0..items)
            .map(|index| {
                item(
                    &format!("PR {index}"),
                    "ada replied",
                    "acme/web #1",
                    AskKind::Reply,
                    request(&format!("PR_{index}")),
                )
            })
            .collect();
        let content = build(
            &Shortlist {
                new: Shortlisted { items: new, more },
                waiting: Shortlisted::default(),
            },
            &[],
            System::Linux,
        );
        assert_eq!(content.number, expected, "{items} + {more}");
    }
}

#[test]
fn every_problem_has_its_picture_words_and_second_line() {
    let expected = [
        (
            SyncProblem::SignedOut,
            Icon::SignedOut,
            "Signed out",
            "Open PRism to sign in again",
        ),
        (
            SyncProblem::Offline,
            Icon::Offline,
            "Offline",
            "PRism will try again soon",
        ),
        (
            SyncProblem::Outage,
            Icon::Outage,
            "GitHub has a problem",
            "PRism will try again soon",
        ),
        (
            SyncProblem::RateLimited,
            Icon::RateLimited,
            "Limited by GitHub",
            "PRism will try again soon",
        ),
        (
            SyncProblem::Keychain,
            Icon::Keychain,
            "Can't read the sign-in",
            "Open PRism for details",
        ),
        (
            SyncProblem::Unexpected,
            Icon::Unexpected,
            "Sync failed",
            "Open PRism for details",
        ),
    ];
    for (problem, icon, words, second_line) in expected {
        let content = build(
            &Shortlist::default(),
            &[problem_status(problem)],
            System::MacOsNew,
        );
        assert_eq!(
            content.items[0],
            entry("open#problem".to_string(), icon, words, Some(second_line)),
            "{problem:?}"
        );
        assert_eq!(problem_words(problem), words);
        assert_eq!(icon.name(), problem_icon(problem).name());
    }
}

#[test]
fn the_highest_priority_problem_is_the_one_shown() {
    for (index, problem) in PROBLEM_PRIORITY.iter().enumerate() {
        let statuses: Vec<SyncStatus> = PROBLEM_PRIORITY[index..]
            .iter()
            .map(|problem| problem_status(*problem))
            .collect();
        let content = build(&Shortlist::default(), &statuses, System::MacOsNew);
        let MenuItem::Entry { display, .. } = &content.items[0] else {
            panic!("the first item is the problem");
        };
        assert_eq!(display.title, problem_words(*problem), "{problem:?}");
    }
}

#[test]
fn a_problem_never_tries_again_when_every_account_waits_for_a_manual_sync() {
    let manual = [
        SyncProblem::Offline,
        SyncProblem::Outage,
        SyncProblem::RateLimited,
    ];
    for problem in manual {
        let waiting = text_status(1, Some(100), None, Some(problem), SyncPhase::Waiting);
        let content = build(&Shortlist::default(), &[waiting], System::MacOsNew);
        let MenuItem::Entry { display, .. } = &content.items[0] else {
            panic!("the first item is the problem");
        };
        assert_eq!(display.subtitle.as_deref(), Some("Open PRism for details"));
    }
    for problem in [
        SyncProblem::SignedOut,
        SyncProblem::Keychain,
        SyncProblem::Unexpected,
    ] {
        let waiting = text_status(1, Some(100), None, Some(problem), SyncPhase::Waiting);
        let content = build(&Shortlist::default(), &[waiting], System::MacOsNew);
        let MenuItem::Entry { display, .. } = &content.items[0] else {
            panic!("the first item is the problem");
        };
        let expected = if problem == SyncProblem::SignedOut {
            "Open PRism to sign in again"
        } else {
            "Open PRism for details"
        };
        assert_eq!(display.subtitle.as_deref(), Some(expected), "{problem:?}");
    }
}

#[test]
fn a_problem_tries_again_while_any_account_with_it_is_still_running() {
    for problem in [
        SyncProblem::Offline,
        SyncProblem::Outage,
        SyncProblem::RateLimited,
    ] {
        let waiting = text_status(1, Some(100), None, Some(problem), SyncPhase::Waiting);
        let scheduled = text_status(2, Some(100), Some(160), Some(problem), SyncPhase::Waiting);
        let syncing = text_status(3, Some(100), None, Some(problem), SyncPhase::Syncing);
        for statuses in [vec![waiting.clone(), scheduled], vec![waiting, syncing]] {
            let content = build(&Shortlist::default(), &statuses, System::MacOsNew);
            let MenuItem::Entry { display, .. } = &content.items[0] else {
                panic!("the first item is the problem");
            };
            assert_eq!(
                display.subtitle.as_deref(),
                Some("PRism will try again soon"),
                "{problem:?}"
            );
        }
    }
}

#[test]
fn the_problem_order_and_words_match_the_window() {
    let sync = include_str!("../../../../src/stores/sync.ts");
    let priority = field_block(sync, "export const PROBLEM_PRIORITY");
    let order: Vec<String> = quoted_strings(&priority)
        .into_iter()
        .map(str::to_string)
        .collect();
    let ours: Vec<String> = PROBLEM_PRIORITY
        .iter()
        .map(|problem| problem_key(*problem).to_string())
        .collect();
    assert_eq!(order, ours);
    assert_eq!(
        order,
        vec![
            "signed_out",
            "offline",
            "outage",
            "rate_limited",
            "keychain",
            "unexpected",
        ]
    );

    let problems = include_str!("../../../../src/lib/syncProblems.ts");
    let words = problem_words_from_typescript(problems);
    for problem in PROBLEM_PRIORITY {
        let key = problem_key(problem);
        assert_eq!(
            words.get(key).map(String::as_str),
            Some(problem_words(problem)),
            "{key}"
        );
    }
}

#[test]
fn every_ask_kind_uses_the_picture_the_window_shows() {
    let source = include_str!("../../../../src/lib/askIcons.ts");
    let block = field_block(source, "export const ASK_ICONS");
    let mut expected = BTreeMap::new();
    for line in block.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_end_matches(',').trim_matches('"');
        if !value.is_empty() {
            expected.insert(key.trim().to_string(), value.to_string());
        }
    }
    let kinds = [
        AskKind::Mention,
        AskKind::Reply,
        AskKind::Thread,
        AskKind::Comment,
        AskKind::FollowUp,
        AskKind::ReviewRequested,
        AskKind::ReviewAgain,
        AskKind::UnsubmittedReview,
        AskKind::TeamReview,
        AskKind::ChangesRequested,
        AskKind::ChecksFailed,
        AskKind::Conflicts,
        AskKind::Behind,
        AskKind::Blocked,
        AskKind::Ready,
    ];
    assert_eq!(expected.len(), kinds.len());
    for kind in kinds {
        let key = ask_key(kind);
        assert_eq!(
            expected.get(key).map(String::as_str),
            Some(ask_icon(kind).name()),
            "{key}"
        );
    }
}

fn field_block(source: &str, declaration: &str) -> String {
    let start = source
        .lines()
        .position(|line| line.trim_start().starts_with(declaration))
        .expect("the declaration exists");
    let mut block = Vec::new();
    for line in source.lines().skip(start + 1) {
        if line.trim_start().starts_with("]") || line.trim() == "};" {
            break;
        }
        block.push(line);
    }
    block.join("\n")
}

fn quoted_strings(block: &str) -> Vec<&str> {
    block
        .lines()
        .filter_map(|line| line.split('"').nth(1))
        .filter(|value| !value.is_empty())
        .collect()
}

fn problem_key(problem: SyncProblem) -> &'static str {
    match problem {
        SyncProblem::SignedOut => "signed_out",
        SyncProblem::Offline => "offline",
        SyncProblem::Outage => "outage",
        SyncProblem::RateLimited => "rate_limited",
        SyncProblem::Keychain => "keychain",
        SyncProblem::Unexpected => "unexpected",
    }
}

fn ask_key(kind: AskKind) -> &'static str {
    match kind {
        AskKind::Mention => "mention",
        AskKind::Reply => "reply",
        AskKind::Thread => "thread",
        AskKind::Comment => "comment",
        AskKind::FollowUp => "follow_up",
        AskKind::ReviewRequested => "review_requested",
        AskKind::ReviewAgain => "review_again",
        AskKind::UnsubmittedReview => "unsubmitted_review",
        AskKind::TeamReview => "team_review",
        AskKind::ChangesRequested => "changes_requested",
        AskKind::ChecksFailed => "checks_failed",
        AskKind::Conflicts => "conflicts",
        AskKind::Behind => "behind",
        AskKind::Blocked => "blocked",
        AskKind::Ready => "ready",
    }
}

fn problem_words_from_typescript(source: &str) -> BTreeMap<String, String> {
    let mut words = BTreeMap::new();
    for line in source.lines() {
        let trimmed = line.trim();
        let Some((key, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let Some((_, after)) = rest.split_once("word: \"") else {
            continue;
        };
        let Some((word, _)) = after.split_once('"') else {
            continue;
        };
        words.insert(key.trim().to_string(), word.to_string());
    }
    words
}

mod labels;
