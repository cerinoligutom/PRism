use super::shortlist::{ask_at, list_for, settings_with};
use super::*;
use crate::board::shortlist;
use crate::model::Inbox;

fn row_in(section: Section, id: &str, number: i64, is_new: bool, at: Timestamp) -> Row {
    Row {
        number,
        section: Some(section),
        is_new,
        updated_at: BASE,
        ..row(id, id, vec![ask_at("a", AskKind::Comment, at, is_new)])
    }
}

#[test]
fn sections_follow_the_settings_order_and_leave_out_hidden_empty_and_unlisted_ones() {
    let order = [
        Section::ReadyToMerge,
        Section::NeedsAction,
        Section::NeedsReview,
        Section::NeedsReply,
        Section::TeamReview,
        Section::Waiting,
        Section::Drafts,
        Section::Merging,
    ];
    let settings = settings_with(order, &[Section::NeedsReview]);
    let rows = vec![
        row_in(Section::ReadyToMerge, "PR_ready", 1, false, BASE),
        row_in(Section::NeedsAction, "PR_action", 2, false, BASE),
        row_in(Section::NeedsReview, "PR_hidden", 3, false, BASE),
        row_in(Section::NeedsReply, "PR_reply", 4, false, BASE),
        row_in(Section::Waiting, "PR_waiting", 5, false, BASE),
        row_in(Section::Drafts, "PR_draft", 6, false, BASE),
        row_in(Section::Merging, "PR_merging", 7, false, BASE),
    ];

    let list = list_for(rows, &settings);
    let sections: Vec<Section> = list
        .sections
        .iter()
        .map(|section| section.section)
        .collect();
    assert_eq!(
        sections,
        vec![
            Section::ReadyToMerge,
            Section::NeedsAction,
            Section::NeedsReply
        ]
    );
    let ids: Vec<&str> = list
        .sections
        .iter()
        .flat_map(|section| section.items.iter())
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_ready", "PR_action", "PR_reply"]);
}

#[test]
fn a_section_orders_unfolded_rows_by_latest_ask_then_number_and_puts_folded_rows_last() {
    let day: Timestamp = 86_400;
    let row_with =
        |id: &str, number: i64, is_new: bool, updated_at: Timestamp, at: Timestamp| Row {
            number,
            is_new,
            updated_at,
            section: Some(Section::NeedsAction),
            ..row(id, id, vec![ask_at("a", AskKind::Comment, at, is_new)])
        };
    let rows = vec![
        row_with("PR_new_old", 40, true, BASE - 100 * day, BASE + 50),
        row_with("PR_high", 10, false, BASE - day, BASE + 200),
        row_with("PR_same_a", 20, false, BASE - 2 * day, BASE + 100),
        row_with("PR_same_b", 15, false, BASE - 2 * day, BASE + 100),
        row_with("PR_folded_late", 30, false, BASE - 31 * day, BASE + 900),
        row_with("PR_folded_early", 5, false, BASE - 40 * day, BASE + 5),
    ];

    let list = list_for(rows, &Settings::default());
    assert_eq!(list.sections.len(), 1);
    let ids: Vec<&str> = list.sections[0]
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "PR_high",
            "PR_same_b",
            "PR_same_a",
            "PR_new_old",
            "PR_folded_late",
            "PR_folded_early"
        ]
    );
}

#[test]
fn a_duplicate_is_in_no_section() {
    let rows = vec![
        row_in(Section::NeedsReview, "PR_1", 1, true, BASE),
        Row {
            is_duplicate: true,
            ..row_in(Section::NeedsReview, "PR_2", 2, true, BASE)
        },
        Row {
            is_duplicate: true,
            ..row_in(Section::NeedsAction, "PR_3", 3, false, BASE)
        },
        row_in(Section::NeedsAction, "PR_4", 4, false, BASE),
    ];

    let list = list_for(rows, &Settings::default());
    let ids: Vec<&str> = list
        .sections
        .iter()
        .flat_map(|section| section.items.iter())
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_1", "PR_4"]);
}

#[test]
fn a_row_says_the_same_in_its_section_as_in_new_or_waiting() {
    let new_row = Row {
        number: 1,
        section: Some(Section::NeedsReply),
        is_new: true,
        updated_at: BASE,
        ..row(
            "PR_new",
            "New",
            vec![
                ask_at("n1", AskKind::Reply, BASE + 5, true),
                ask_at("n2", AskKind::Reply, BASE + 4, true),
                ask_at("old", AskKind::Mention, BASE + 10, false),
            ],
        )
    };
    let waiting_row = Row {
        number: 2,
        section: Some(Section::NeedsReply),
        is_new: false,
        updated_at: BASE,
        ..row(
            "PR_waiting",
            "Waiting",
            vec![
                ask_at("w1", AskKind::Comment, BASE + 3, false),
                ask_at("w2", AskKind::Mention, BASE + 2, false),
            ],
        )
    };

    let list = list_for(vec![new_row, waiting_row], &Settings::default());
    let new_item = list.new.iter().find(|item| item.title == "New").unwrap();
    let section_new = list.sections[0]
        .items
        .iter()
        .find(|item| item.title == "New")
        .unwrap();
    assert_eq!(section_new, new_item);
    assert_eq!(section_new.reason, "ben replied, and 1 more");

    let waiting_item = list
        .waiting
        .iter()
        .find(|item| item.title == "Waiting")
        .unwrap();
    let section_waiting = list.sections[0]
        .items
        .iter()
        .find(|item| item.title == "Waiting")
        .unwrap();
    assert_eq!(section_waiting, waiting_item);
    assert_eq!(section_waiting.reason, "ben commented, and 1 more");
}

#[test]
fn a_sections_count_includes_the_new_rows() {
    let rows = vec![
        row_in(Section::NeedsReview, "PR_new_1", 1, true, BASE),
        row_in(Section::NeedsReview, "PR_new_2", 2, true, BASE),
        row_in(Section::NeedsReview, "PR_waiting", 3, false, BASE),
    ];
    let inbox = Inbox {
        revision: 1,
        rows,
        new_count: 2,
    };

    let list = shortlist::build(&inbox, &Settings::default(), BASE).unwrap();
    let section = &list.sections[0];
    let inbox_count = inbox
        .rows
        .iter()
        .filter(|row| !row.is_duplicate && row.section == Some(Section::NeedsReview))
        .count();
    assert_eq!(section.items.len(), inbox_count);
    assert_eq!(list.new.len(), 2);
    assert_eq!(list.waiting.len(), 1);
}

#[test]
fn person_is_the_login_of_the_named_ask_and_the_first_approver_for_ready() {
    struct Case {
        name: &'static str,
        kind: AskKind,
        person: Option<Person>,
        names: &'static [&'static str],
        expected: Option<&'static str>,
    }
    let cases = [
        Case {
            name: "comment",
            kind: AskKind::Comment,
            person: Some(person("ada")),
            names: &[],
            expected: Some("ada"),
        },
        Case {
            name: "ready with two names",
            kind: AskKind::Ready,
            person: None,
            names: &["ada", "ben"],
            expected: Some("ada"),
        },
        Case {
            name: "ready without names",
            kind: AskKind::Ready,
            person: None,
            names: &[],
            expected: None,
        },
        Case {
            name: "failed checks",
            kind: AskKind::ChecksFailed,
            person: None,
            names: &["build", "lint"],
            expected: None,
        },
        Case {
            name: "conflicts",
            kind: AskKind::Conflicts,
            person: None,
            names: &[],
            expected: None,
        },
    ];

    for case in cases {
        let mut ask = ask_at("a", case.kind, BASE, false);
        ask.person = case.person;
        ask.names = case.names.iter().map(|name| (*name).to_string()).collect();
        let row = Row {
            section: Some(Section::NeedsReview),
            is_new: false,
            ..row("PR_1", "Title", vec![ask])
        };

        let list = list_for(vec![row], &Settings::default());
        assert_eq!(
            list.sections[0].items[0].person.as_deref(),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn at_is_the_time_of_the_latest_ask_even_when_that_one_is_not_new() {
    let row = Row {
        section: Some(Section::NeedsReview),
        is_new: true,
        ..row(
            "PR_1",
            "Title",
            vec![
                ask_at("new", AskKind::Comment, BASE + 100, true),
                ask_at("old", AskKind::Mention, BASE + 500, false),
            ],
        )
    };

    let list = list_for(vec![row], &Settings::default());
    assert_eq!(list.new[0].at, BASE + 500);
    assert_eq!(list.sections[0].items[0].at, BASE + 500);
    assert_eq!(list.new[0].opens.ask.as_deref(), Some("new"));
}
