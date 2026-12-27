use prism_core::model::{TrayLayout, TrayMenu};
use prism_core::outlet::Shortlist;

use super::super::{Choice, Content, MenuItem, System, build};
use super::support::*;

#[test]
fn an_empty_list_shows_the_first_special_line_that_fits() {
    let empty = Shortlist::default();

    let sign_in = build(&empty, &[], System::Linux, NOW);
    assert_eq!(
        sign_in.items,
        [
            vec![text("Sign in with GitHub", Some(Choice::Open(None)))],
            actions()
        ]
        .concat()
    );

    let getting = build(&empty, &[never_synced_status()], System::Linux, NOW);
    assert_eq!(
        getting.items,
        [
            vec![text("Getting your pull requests from GitHub", None)],
            actions()
        ]
        .concat()
    );

    let nothing = build(&empty, &[idle_status()], System::Linux, NOW);
    assert_eq!(
        nothing.items,
        [vec![text("Nothing needs you right now", None)], actions()].concat()
    );
}

#[test]
fn the_tooltips_and_accessibility_labels_say_the_number_and_problem() {
    let three_new = shortlist(
        TrayMenu::default(),
        vec![pr(1, true), pr(2, true), pr(3, true)],
        Vec::new(),
        Vec::new(),
    );
    let three = build(&three_new, &[idle_status()], System::MacOs, NOW);
    assert_eq!(
        three.tooltip,
        "PRism: 3 pull requests have something new for you"
    );
    assert_eq!(three.accessibility, "PRism, 3 new");

    let one_new = shortlist(
        TrayMenu::default(),
        vec![pr(1, true)],
        Vec::new(),
        Vec::new(),
    );
    let single = build(&one_new, &[idle_status()], System::Windows, NOW);
    assert_eq!(
        single.tooltip,
        "PRism: 1 pull request has something new for you"
    );
    assert_eq!(single.accessibility, "PRism, 1 new");

    let nothing = build(&Shortlist::default(), &[idle_status()], System::MacOs, NOW);
    assert_eq!(nothing.tooltip, "PRism: nothing new");
    assert_eq!(nothing.accessibility, "PRism, nothing new");

    let linux_nothing = build(&Shortlist::default(), &[idle_status()], System::Linux, NOW);
    assert_eq!(linux_nothing.tooltip, "Nothing new");
    let linux_three = build(&three_new, &[idle_status()], System::Linux, NOW);
    assert_eq!(
        linux_three.tooltip,
        "3 pull requests have something new for you"
    );

    let with_problem = build(
        &Shortlist::default(),
        &[problem_status(prism_core::model::SyncProblem::SignedOut)],
        System::MacOs,
        NOW,
    );
    assert_eq!(with_problem.tooltip, "PRism: nothing new. Signed out.");
    assert_eq!(with_problem.accessibility, "PRism, nothing new. Signed out");
    let linux_problem = build(
        &Shortlist::default(),
        &[problem_status(prism_core::model::SyncProblem::SignedOut)],
        System::Linux,
        NOW,
    );
    assert_eq!(linux_problem.tooltip, "Nothing new. Signed out.");
}

#[test]
fn every_choice_comes_back_from_its_id() {
    let choices = [
        Choice::Open(None),
        Choice::Open(Some(request(482))),
        Choice::SyncNow,
        Choice::Quit,
    ];
    for choice in choices {
        let id = choice.id();
        assert_eq!(Choice::from_id(&id), Some(choice), "{id}");
    }
}

#[test]
fn every_choice_in_a_menu_comes_back_from_its_id() {
    let list = shortlist(
        look(TrayLayout::Folded, 1),
        vec![pr(1, true), pr(2, true)],
        vec![pr(101, false)],
        vec![section(
            prism_core::model::Section::NeedsReply,
            vec![pr(1, true), pr(101, false)],
        )],
    );
    let content = build(
        &list,
        &[problem_status(prism_core::model::SyncProblem::SignedOut)],
        System::Linux,
        NOW,
    );
    let mut choices = Vec::new();
    collect_choices(&content.items, &mut choices);
    assert!(!choices.is_empty());
    for choice in choices {
        let id = choice.id();
        assert_eq!(Choice::from_id(&id), Some(choice), "{id}");
    }
}

fn collect_choices(items: &[MenuItem], out: &mut Vec<Choice>) {
    for item in items {
        match item {
            MenuItem::Entry(entry) => out.push(entry.choice.clone()),
            MenuItem::Text {
                choice: Some(choice),
                ..
            } => out.push(choice.clone()),
            MenuItem::Submenu(submenu) => collect_choices(&submenu.items, out),
            MenuItem::Heading(_) | MenuItem::Separator | MenuItem::Text { choice: None, .. } => {}
        }
    }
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
        assert_eq!(Choice::from_id(id), None, "{id:?}");
    }
}

#[test]
fn the_number_counts_every_new_one_even_beyond_the_limit() {
    let list = shortlist(
        look(TrayLayout::Folded, 2),
        vec![
            pr(1, true),
            pr(2, true),
            pr(3, true),
            pr(4, true),
            pr(5, true),
        ],
        Vec::new(),
        Vec::new(),
    );
    let content: Content = build(&list, &[idle_status()], System::Linux, NOW);
    assert_eq!(content.number, 5);
    assert!(content.items.contains(&submenu(
        None,
        "3 more",
        None,
        vec![row(3, false), row(4, false), row(5, false)]
    )));
}
