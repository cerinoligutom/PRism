use std::collections::BTreeSet;

use super::*;

#[test]
fn entries_look_right_on_every_system() {
    let title = "Fix  the\t\ntoken & retry_now";
    let reason = "ada  replied\tin R&D.rs:42";
    let place = "acme/web #482";
    for system in SYSTEMS {
        let display = entry_display(system, title, reason, place);
        match system {
            System::MacOsNew => assert_eq!(
                display,
                EntryDisplay {
                    title: "Fix the token && retry_now".to_string(),
                    subtitle: Some("ada replied in R&D.rs:42 · acme/web #482".to_string()),
                }
            ),
            System::MacOsOld => assert_eq!(
                display,
                EntryDisplay {
                    title: "Fix the token && retry_now · ada replied in R&&D.rs:42 · acme/web #482"
                        .to_string(),
                    subtitle: None,
                }
            ),
            System::Linux => assert_eq!(
                display,
                EntryDisplay {
                    title: "Fix the token & retry__now · ada replied in R&D.rs:42 · acme/web #482"
                        .to_string(),
                    subtitle: None,
                }
            ),
            System::Windows => assert_eq!(
                display,
                EntryDisplay {
                    title: "Fix the token && retry_now\tada replied in R&&D.rs:42 · acme/web #482"
                        .to_string(),
                    subtitle: None,
                }
            ),
        }
    }
}

#[test]
fn ampersands_and_underscores_look_right_on_every_system() {
    let title = "Fix R&D totals & _round_ them";
    let cases = [
        (
            System::MacOsNew,
            EntryDisplay {
                title: "Fix R&&D totals && _round_ them".to_string(),
                subtitle: Some("ada replied · acme/web #482".to_string()),
            },
        ),
        (
            System::MacOsOld,
            EntryDisplay {
                title: "Fix R&&D totals && _round_ them · ada replied · acme/web #482".to_string(),
                subtitle: None,
            },
        ),
        (
            System::Linux,
            EntryDisplay {
                title: "Fix R&D totals & __round__ them · ada replied · acme/web #482".to_string(),
                subtitle: None,
            },
        ),
        (
            System::Windows,
            EntryDisplay {
                title: "Fix R&&D totals && _round_ them\tada replied · acme/web #482".to_string(),
                subtitle: None,
            },
        ),
    ];
    for (system, expected) in cases {
        let display = entry_display(system, title, "ada replied", "acme/web #482");
        assert_eq!(display, expected, "{system:?}");
    }
}

#[test]
fn titles_and_reasons_are_cut_at_sixty_characters_and_places_are_not() {
    let title = "t".repeat(70);
    let reason = "r".repeat(70);
    let place = "p".repeat(80);
    let cut_title = format!("{}…", "t".repeat(59));
    let cut_reason = format!("{}…", "r".repeat(59));
    for system in SYSTEMS {
        let display = entry_display(system, &title, &reason, &place);
        match system {
            System::MacOsNew => {
                assert_eq!(display.title, cut_title, "{system:?}");
                assert_eq!(
                    display.subtitle,
                    Some(format!("{cut_reason} · {place}")),
                    "{system:?}"
                );
            }
            System::MacOsOld | System::Linux => assert_eq!(
                display.title,
                format!("{cut_title} · {cut_reason} · {place}"),
                "{system:?}"
            ),
            System::Windows => assert_eq!(
                display.title,
                format!("{cut_title}\t{cut_reason} · {place}"),
                "{system:?}"
            ),
        }
        assert_eq!(cut_title.chars().count(), 60);
        assert_eq!(cut_reason.chars().count(), 60);
    }
}

#[test]
fn exactly_sixty_characters_are_not_cut() {
    let title = "a".repeat(60);
    let display = entry_display(System::MacOsNew, &title, "b", "c");
    assert_eq!(display.title, title);
    let longer = "a".repeat(61);
    let display = entry_display(System::MacOsNew, &longer, "b", "c");
    assert_eq!(display.title, format!("{}…", "a".repeat(59)));
    let at_a_space = format!("{} and more", "a".repeat(58));
    let display = entry_display(System::MacOsNew, &at_a_space, "b", "c");
    assert_eq!(display.title, format!("{}…", "a".repeat(58)));
}

#[test]
fn every_id_comes_back_as_its_choice_and_is_unique() {
    let new_item = item(
        "Fix the token refresh & retry",
        "ada replied in auth.rs:42",
        "acme/web #482",
        AskKind::Reply,
        request("PR_1"),
    );
    let waiting_item = item(
        "Add a limit to the export",
        "ben asked you to review",
        "acme/api #77",
        AskKind::ReviewRequested,
        request("PR_2"),
    );
    let shortlist = Shortlist {
        new: Shortlisted {
            items: vec![new_item.clone()],
            more: 4,
        },
        waiting: Shortlisted {
            items: vec![waiting_item.clone()],
            more: 2,
        },
    };
    let content = build(
        &shortlist,
        &[problem_status(SyncProblem::SignedOut)],
        System::Linux,
    );

    let all_ids = ids(&content);
    let unique: BTreeSet<&str> = all_ids.iter().copied().collect();
    assert_eq!(unique.len(), all_ids.len(), "{all_ids:?}");

    for id in all_ids {
        assert!(choice_from_id(id).is_some(), "{id}");
    }
    assert_eq!(
        choice_from_id(&open_id(&new_item.opens)),
        Some(Choice::Open(Some(new_item.opens)))
    );
    assert_eq!(
        choice_from_id(&open_id(&waiting_item.opens)),
        Some(Choice::Open(Some(waiting_item.opens)))
    );
    assert_eq!(choice_from_id("open#problem"), Some(Choice::Open(None)));
    assert_eq!(choice_from_id("open#new-more"), Some(Choice::Open(None)));
    assert_eq!(
        choice_from_id("open#waiting-more"),
        Some(Choice::Open(None))
    );
    assert_eq!(choice_from_id("open#sign-in"), Some(Choice::Open(None)));
    assert_eq!(choice_from_id("open#getting"), Some(Choice::Open(None)));
    assert_eq!(choice_from_id("open#nothing"), Some(Choice::Open(None)));
    assert_eq!(choice_from_id("open"), Some(Choice::Open(None)));
    assert_eq!(choice_from_id("sync"), Some(Choice::SyncNow));
    assert_eq!(choice_from_id("quit"), Some(Choice::Quit));
}

#[test]
fn strangers_and_malformed_ids_are_ignored() {
    for id in [
        "",
        "0",
        "Item-0",
        "open:",
        "open:not json",
        "open#",
        "prism:tray",
        "__tauri_menu",
    ] {
        assert_eq!(choice_from_id(id), None, "{id:?}");
    }
}

#[test]
fn the_tooltips_and_accessibility_labels_say_the_number_and_problem() {
    let mut with_new = Shortlist::default();
    with_new.new.items = vec![
        item(
            "One",
            "ada replied",
            "acme/web #1",
            AskKind::Reply,
            request("PR_1"),
        ),
        item(
            "Two",
            "ben asked",
            "acme/web #2",
            AskKind::Reply,
            request("PR_2"),
        ),
    ];
    with_new.new.more = 1;
    let three = build(&with_new, &[idle_status()], System::MacOsOld);
    assert_eq!(
        three.tooltip,
        "PRism: 3 pull requests have something new for you"
    );
    assert_eq!(three.accessibility, "PRism, 3 new");

    let mut one = Shortlist::default();
    one.new.items = vec![item(
        "One",
        "ada replied",
        "acme/web #1",
        AskKind::Reply,
        request("PR_1"),
    )];
    let single = build(&one, &[idle_status()], System::Windows);
    assert_eq!(
        single.tooltip,
        "PRism: 1 pull request has something new for you"
    );
    assert_eq!(single.accessibility, "PRism, 1 new");

    let nothing = build(&Shortlist::default(), &[idle_status()], System::MacOsOld);
    assert_eq!(nothing.tooltip, "PRism: nothing new");
    assert_eq!(nothing.accessibility, "PRism, nothing new");

    let linux_nothing = build(&Shortlist::default(), &[idle_status()], System::Linux);
    assert_eq!(linux_nothing.tooltip, "Nothing new");
    let linux_three = build(&with_new, &[idle_status()], System::Linux);
    assert_eq!(
        linux_three.tooltip,
        "3 pull requests have something new for you"
    );

    let with_problem = build(
        &Shortlist::default(),
        &[problem_status(SyncProblem::SignedOut)],
        System::MacOsOld,
    );
    assert_eq!(with_problem.tooltip, "PRism: nothing new. Signed out.");
    assert_eq!(with_problem.accessibility, "PRism, nothing new. Signed out");
    let linux_problem = build(
        &Shortlist::default(),
        &[problem_status(SyncProblem::SignedOut)],
        System::Linux,
    );
    assert_eq!(linux_problem.tooltip, "Nothing new. Signed out.");
}
