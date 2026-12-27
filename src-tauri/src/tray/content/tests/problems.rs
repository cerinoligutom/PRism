use std::collections::BTreeMap;

use prism_core::model::{SyncPhase, SyncProblem, SyncStatus};
use prism_core::outlet::Shortlist;

use super::super::*;
use super::support::*;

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
            System::MacOs,
            NOW,
        );
        assert_eq!(
            content.items[0],
            MenuItem::Entry(Entry {
                choice: Choice::Open(None),
                icon,
                title: words.to_string(),
                dot: false,
                detail: Detail::Short {
                    end: Some(second_line.to_string()),
                    tip: None,
                },
            }),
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
        let content = build(&Shortlist::default(), &statuses, System::MacOs, NOW);
        let MenuItem::Entry(entry) = &content.items[0] else {
            panic!("the first item is the problem");
        };
        assert_eq!(entry.title, problem_words(*problem), "{problem:?}");
    }
}

#[test]
fn a_problem_with_nothing_else_shows_the_problem_and_nothing_needs_you() {
    let content = build(
        &Shortlist::default(),
        &[problem_status(SyncProblem::SignedOut)],
        System::Linux,
        NOW,
    );
    assert_eq!(
        content.items,
        [
            vec![
                MenuItem::Entry(Entry {
                    choice: Choice::Open(None),
                    icon: Icon::SignedOut,
                    title: "Signed out".to_string(),
                    dot: false,
                    detail: Detail::Short {
                        end: Some("Open PRism to sign in again".to_string()),
                        tip: None,
                    },
                }),
                MenuItem::Separator,
                text("Nothing needs you right now", None),
            ],
            actions(),
        ]
        .concat()
    );
}

#[test]
fn a_problem_never_tries_again_when_every_account_waits_for_a_manual_sync() {
    let manual = [
        SyncProblem::Offline,
        SyncProblem::Outage,
        SyncProblem::RateLimited,
    ];
    for problem in manual {
        let waiting = text_status(1, Some(NOW - 60), None, Some(problem), SyncPhase::Waiting);
        let content = build(&Shortlist::default(), &[waiting], System::MacOs, NOW);
        let MenuItem::Entry(entry) = &content.items[0] else {
            panic!("the first item is the problem");
        };
        assert_eq!(
            problem_end(entry).as_deref(),
            Some("Open PRism for details")
        );
    }
    for problem in [
        SyncProblem::SignedOut,
        SyncProblem::Keychain,
        SyncProblem::Unexpected,
    ] {
        let waiting = text_status(1, Some(NOW - 60), None, Some(problem), SyncPhase::Waiting);
        let content = build(&Shortlist::default(), &[waiting], System::MacOs, NOW);
        let MenuItem::Entry(entry) = &content.items[0] else {
            panic!("the first item is the problem");
        };
        let expected = if problem == SyncProblem::SignedOut {
            "Open PRism to sign in again"
        } else {
            "Open PRism for details"
        };
        assert_eq!(problem_end(entry).as_deref(), Some(expected), "{problem:?}");
    }
}

#[test]
fn a_problem_tries_again_while_any_account_with_it_is_still_running() {
    for problem in [
        SyncProblem::Offline,
        SyncProblem::Outage,
        SyncProblem::RateLimited,
    ] {
        let waiting = text_status(1, Some(NOW - 60), None, Some(problem), SyncPhase::Waiting);
        let scheduled = text_status(
            2,
            Some(NOW - 60),
            Some(NOW + 60),
            Some(problem),
            SyncPhase::Waiting,
        );
        let syncing = text_status(3, Some(NOW - 60), None, Some(problem), SyncPhase::Syncing);
        for statuses in [vec![waiting.clone(), scheduled], vec![waiting, syncing]] {
            let content = build(&Shortlist::default(), &statuses, System::MacOs, NOW);
            let MenuItem::Entry(entry) = &content.items[0] else {
                panic!("the first item is the problem");
            };
            assert_eq!(
                problem_end(entry).as_deref(),
                Some("PRism will try again soon"),
                "{problem:?}"
            );
        }
    }
}

fn problem_end(entry: &Entry) -> Option<String> {
    match &entry.detail {
        Detail::Short { end, .. } => end.clone(),
        Detail::Full { .. } => panic!("a problem has a short detail"),
    }
}

#[test]
fn the_problem_order_and_words_match_the_window() {
    let sync = include_str!("../../../../../src/stores/sync.ts");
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

    let problems = include_str!("../../../../../src/lib/syncProblems.ts");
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
