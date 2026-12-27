use prism_core::model::{Section, TrayLayout};
use prism_core::outlet::Shortlist;

use super::super::*;
use super::support::*;

fn full_fixture(layout: TrayLayout, limit: i64) -> Shortlist {
    shortlist(
        look(layout, limit),
        vec![pr(1, true), pr(2, true), pr(3, true)],
        vec![pr(101, false), pr(102, false)],
        vec![
            section(Section::NeedsReply, vec![pr(1, true), pr(101, false)]),
            section(Section::NeedsReview, vec![pr(2, true), pr(102, false)]),
        ],
    )
}

fn with_actions(mut items: Vec<MenuItem>) -> Vec<MenuItem> {
    items.extend(actions());
    items
}

#[test]
fn folded_with_a_limit_shows_what_is_new_then_every_section() {
    let content = build(
        &full_fixture(TrayLayout::Folded, 2),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("New"),
        row(1, false),
        row(2, false),
        submenu(None, "1 more", None, vec![row(3, false)]),
        MenuItem::Separator,
        submenu(
            Some(Icon::MessageSquareReply),
            "Needs your reply",
            Some(2),
            vec![row(1, true), row(101, false)],
        ),
        submenu(
            Some(Icon::Eye),
            "Needs your review",
            Some(2),
            vec![row(2, true), row(102, false)],
        ),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn folded_without_a_cut_lists_every_new_one_with_no_more_row() {
    let content = build(
        &full_fixture(TrayLayout::Folded, 5),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("New"),
        row(1, false),
        row(2, false),
        row(3, false),
        MenuItem::Separator,
        submenu(
            Some(Icon::MessageSquareReply),
            "Needs your reply",
            Some(2),
            vec![row(1, true), row(101, false)],
        ),
        submenu(
            Some(Icon::Eye),
            "Needs your review",
            Some(2),
            vec![row(2, true), row(102, false)],
        ),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn sections_with_a_limit_shows_the_first_rows_and_says_how_many_are_left() {
    let content = build(
        &full_fixture(TrayLayout::Sections, 3),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("Needs your reply · 2"),
        row(1, true),
        heading("Needs your review · 2"),
        row(2, true),
        heading("Also new"),
        row(3, false),
        submenu(None, "2 more", None, vec![row(101, false), row(102, false)]),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn sections_without_a_cut_shows_everything_in_its_section() {
    let content = build(
        &full_fixture(TrayLayout::Sections, 5),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("Needs your reply · 2"),
        row(1, true),
        row(101, false),
        heading("Needs your review · 2"),
        row(2, true),
        row(102, false),
        heading("Also new"),
        row(3, false),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn list_with_a_limit_splits_new_then_waiting_and_dots_what_is_left() {
    let content = build(
        &full_fixture(TrayLayout::List, 2),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("New"),
        row(1, false),
        row(2, false),
        submenu(
            None,
            "3 more",
            None,
            vec![row(3, true), row(101, false), row(102, false)],
        ),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn list_without_a_cut_shows_new_then_waiting_with_no_dots() {
    let content = build(
        &full_fixture(TrayLayout::List, 5),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    let expected = with_actions(vec![
        heading("New"),
        row(1, false),
        row(2, false),
        row(3, false),
        heading("Waiting for you"),
        row(101, false),
        row(102, false),
    ]);
    assert_eq!(content.items, expected);
}

#[test]
fn layouts_with_nothing_new_show_only_what_waits() {
    let expected = [
        (
            TrayLayout::Folded,
            with_actions(vec![submenu(
                Some(Icon::MessageSquareReply),
                "Needs your reply",
                Some(1),
                vec![row(101, false)],
            )]),
        ),
        (
            TrayLayout::Sections,
            with_actions(vec![heading("Needs your reply · 1"), row(101, false)]),
        ),
        (
            TrayLayout::List,
            with_actions(vec![heading("Waiting for you"), row(101, false)]),
        ),
    ];
    for (layout, expected) in expected {
        let list = shortlist(
            look(layout, 5),
            Vec::new(),
            vec![pr(101, false)],
            vec![section(Section::NeedsReply, vec![pr(101, false)])],
        );
        let content = build(&list, &[idle_status()], System::Linux, NOW);
        assert_eq!(content.items, expected, "{layout:?}");
    }
}

#[test]
fn layouts_with_nothing_that_waits_show_only_what_is_new() {
    let expected = [
        (
            TrayLayout::Folded,
            with_actions(vec![
                heading("New"),
                row(1, false),
                MenuItem::Separator,
                submenu(
                    Some(Icon::MessageSquareReply),
                    "Needs your reply",
                    Some(1),
                    vec![row(1, true)],
                ),
            ]),
        ),
        (
            TrayLayout::Sections,
            with_actions(vec![heading("Needs your reply · 1"), row(1, true)]),
        ),
        (
            TrayLayout::List,
            with_actions(vec![heading("New"), row(1, false)]),
        ),
    ];
    for (layout, expected) in expected {
        let list = shortlist(
            look(layout, 5),
            vec![pr(1, true)],
            Vec::new(),
            vec![section(Section::NeedsReply, vec![pr(1, true)])],
        );
        let content = build(&list, &[idle_status()], System::Linux, NOW);
        assert_eq!(content.items, expected, "{layout:?}");
    }
}

#[test]
fn layouts_with_neither_new_nor_waiting_show_the_special_line() {
    for layout in [TrayLayout::Folded, TrayLayout::Sections, TrayLayout::List] {
        let list = shortlist(look(layout, 5), Vec::new(), Vec::new(), Vec::new());
        let content = build(&list, &[idle_status()], System::Linux, NOW);
        assert_eq!(
            content.items,
            with_actions(vec![text("Nothing needs you right now", None)]),
            "{layout:?}"
        );
    }
}

#[test]
fn sections_with_new_in_no_section_heads_it_new_when_alone() {
    let list = shortlist(
        look(TrayLayout::Sections, 5),
        vec![pr(3, true)],
        Vec::new(),
        Vec::new(),
    );
    let content = build(&list, &[idle_status()], System::Linux, NOW);
    assert_eq!(
        content.items,
        with_actions(vec![heading("New"), row(3, false)])
    );
}

#[test]
fn sections_with_new_in_no_section_put_it_after_the_others_as_also_new() {
    let list = shortlist(
        look(TrayLayout::Sections, 5),
        vec![pr(1, true), pr(3, true)],
        Vec::new(),
        vec![section(Section::NeedsReply, vec![pr(1, true)])],
    );
    let content = build(&list, &[idle_status()], System::Linux, NOW);
    assert_eq!(
        content.items,
        with_actions(vec![
            heading("Needs your reply · 1"),
            row(1, true),
            heading("Also new"),
            row(3, false),
        ])
    );
}

#[test]
fn a_section_with_none_of_the_shown_rows_has_no_heading() {
    let list = shortlist(
        look(TrayLayout::Sections, 1),
        vec![pr(1, true), pr(2, true)],
        Vec::new(),
        vec![
            section(Section::NeedsReply, vec![pr(1, true)]),
            section(Section::NeedsReview, vec![pr(2, true)]),
        ],
    );
    let content = build(&list, &[idle_status()], System::Linux, NOW);
    assert_eq!(
        content.items,
        with_actions(vec![
            heading("Needs your reply · 1"),
            row(1, true),
            submenu(None, "1 more", None, vec![row(2, true)]),
        ])
    );
}

#[test]
fn a_submenu_holds_thirty_rows_and_says_how_many_are_left() {
    for (total_new, rest) in [(31, 30), (32, 31), (43, 42)] {
        let list = shortlist(
            look(TrayLayout::Folded, 1),
            (1..=total_new).map(|number| pr(number, true)).collect(),
            Vec::new(),
            Vec::new(),
        );
        let content = build(&list, &[idle_status()], System::Linux, NOW);
        let mut submenu_items: Vec<MenuItem> = (2..=31).map(|number| row(number, false)).collect();
        if rest > 30 {
            submenu_items.push(text(
                &format!("{} more in PRism", rest - 30),
                Some(Choice::Open(None)),
            ));
        }
        let expected = with_actions(vec![
            heading("New"),
            row(1, false),
            submenu(None, &format!("{rest} more"), None, submenu_items),
        ]);
        assert_eq!(content.items, expected, "{rest}");
    }
}

#[test]
fn a_section_submenu_holds_at_most_thirty_rows() {
    let list = shortlist(
        look(TrayLayout::Folded, 15),
        vec![pr(1, true)],
        Vec::new(),
        vec![section(
            Section::NeedsReply,
            (1..=42).map(|number| pr(number, false)).collect(),
        )],
    );
    let content = build(&list, &[idle_status()], System::Linux, NOW);
    let submenu = content
        .items
        .iter()
        .find_map(|item| match item {
            MenuItem::Submenu(submenu) if submenu.title == "Needs your reply" => Some(submenu),
            _ => None,
        })
        .expect("a section submenu");
    assert_eq!(submenu.count, Some(42));
    assert_eq!(submenu.icon, Some(Icon::MessageSquareReply));
    assert_eq!(submenu.items.len(), 31);
    assert_eq!(
        submenu.items.last(),
        Some(&text("12 more in PRism", Some(Choice::Open(None))))
    );
}

#[test]
fn dots_mark_new_rows_only_where_the_words_do_not() {
    let folded = build(
        &full_fixture(TrayLayout::Folded, 2),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    assert_eq!(
        entry_dots(&folded.items),
        vec![
            ("Pull request 1".to_string(), false),
            ("Pull request 2".to_string(), false),
            ("Pull request 3".to_string(), false),
            ("Pull request 1".to_string(), true),
            ("Pull request 101".to_string(), false),
            ("Pull request 2".to_string(), true),
            ("Pull request 102".to_string(), false),
        ]
    );

    let sections = build(
        &full_fixture(TrayLayout::Sections, 2),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    assert_eq!(
        entry_dots(&sections.items),
        vec![
            ("Pull request 1".to_string(), true),
            ("Pull request 2".to_string(), true),
            ("Pull request 3".to_string(), true),
            ("Pull request 101".to_string(), false),
            ("Pull request 102".to_string(), false),
        ]
    );

    let sections_also_new = build(
        &full_fixture(TrayLayout::Sections, 3),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    assert_eq!(
        entry_dots(&sections_also_new.items),
        vec![
            ("Pull request 1".to_string(), true),
            ("Pull request 2".to_string(), true),
            ("Pull request 3".to_string(), false),
            ("Pull request 101".to_string(), false),
            ("Pull request 102".to_string(), false),
        ]
    );

    let list = build(
        &full_fixture(TrayLayout::List, 2),
        &[idle_status()],
        System::Linux,
        NOW,
    );
    assert_eq!(
        entry_dots(&list.items),
        vec![
            ("Pull request 1".to_string(), false),
            ("Pull request 2".to_string(), false),
            ("Pull request 3".to_string(), true),
            ("Pull request 101".to_string(), false),
            ("Pull request 102".to_string(), false),
        ]
    );
}
