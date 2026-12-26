use super::*;
use crate::board::{shortlist, wording};
use crate::model::{Inbox, OpenPullRequest, SectionSetting};

fn ask_at(key: &str, kind: AskKind, at: Timestamp, is_new: bool) -> Ask {
    Ask {
        at,
        is_new,
        ..ask(key, kind)
    }
}

fn list_for(rows: Vec<Row>, settings: &Settings) -> Shortlist {
    let inbox = Inbox {
        revision: 1,
        rows,
        new_count: 0,
    };
    shortlist::build(&inbox, settings, BASE).unwrap()
}

fn hidden(section: Section) -> Settings {
    Settings {
        sections: Settings::default()
            .sections
            .into_iter()
            .map(|setting| SectionSetting {
                visible: setting.visible && setting.section != section,
                ..setting
            })
            .collect(),
        ..Settings::default()
    }
}

fn settings_with(order: [Section; 8], hidden: &[Section]) -> Settings {
    Settings {
        sections: order
            .iter()
            .map(|section| SectionSetting {
                section: *section,
                visible: !hidden.contains(section),
            })
            .collect(),
        ..Settings::default()
    }
}

#[test]
fn no_list_when_the_tray_icon_is_off() {
    let settings = Settings {
        tray_icon: false,
        ..Settings::default()
    };
    let inbox = Inbox {
        revision: 1,
        rows: vec![row("PR_1", "Title", vec![ask("a", AskKind::Comment)])],
        new_count: 1,
    };
    assert_eq!(shortlist::build(&inbox, &settings, BASE), None);
}

#[test]
fn new_holds_as_many_as_new_count_says() {
    let visible = row("PR_1", "Visible", vec![ask("a", AskKind::Comment)]);
    let hidden_section = Row {
        section: Some(Section::NeedsAction),
        ..row("PR_2", "Hidden section", vec![ask("b", AskKind::Comment)])
    };
    let no_section = Row {
        section: None,
        ..row("PR_3", "No section", vec![ask("c", AskKind::Comment)])
    };
    let duplicate = Row {
        is_duplicate: true,
        ..row("PR_4", "Duplicate", vec![ask("d", AskKind::Comment)])
    };
    let inbox = Inbox {
        revision: 1,
        rows: vec![visible, hidden_section, no_section, duplicate],
        new_count: 3,
    };
    let settings = hidden(Section::NeedsAction);

    let list = shortlist::build(&inbox, &settings, BASE).unwrap();
    assert_eq!(list.new.items.len() as i64, inbox.new_count);
    assert_eq!(list.new.more, 0);
    let ids: Vec<&str> = list
        .new
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_1", "PR_2", "PR_3"]);

    let first = &list.new.items[0];
    assert_eq!(first.title, "Visible");
    assert_eq!(first.reason, "ben commented");
    assert_eq!(first.place, "acme/web #482");
    assert_eq!(first.kind, AskKind::Comment);
    assert_eq!(
        first.opens,
        OpenPullRequest {
            pull_request: key(1, "PR_1"),
            ask: Some("a".into()),
        }
    );
}

#[test]
fn new_orders_by_the_newest_new_ask_then_number_and_names_the_first_new_ask() {
    let mut first_new = ask_at("first_new", AskKind::Reply, BASE + 100, true);
    first_new.path = Some("src/worker.rs".into());
    first_new.line = Some(142);
    let older = ask_at("older", AskKind::Mention, BASE + 900, false);
    let a = Row {
        number: 10,
        ..row("PR_a", "A", vec![older, first_new])
    };
    let b = Row {
        number: 20,
        ..row(
            "PR_b",
            "B",
            vec![ask_at("b", AskKind::Comment, BASE + 200, true)],
        )
    };
    let c = Row {
        number: 5,
        ..row(
            "PR_c",
            "C",
            vec![ask_at("c", AskKind::Comment, BASE + 200, true)],
        )
    };

    let list = list_for(vec![a, b, c], &Settings::default());
    let ids: Vec<&str> = list
        .new
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_c", "PR_b", "PR_a"]);
    let a_item = &list.new.items[2];
    assert_eq!(a_item.reason, "ben replied in worker.rs:142");
    assert_eq!(a_item.kind, AskKind::Reply);
    assert_eq!(a_item.opens.ask.as_deref(), Some("first_new"));
    assert_eq!(a_item.place, "acme/web #10");
}

#[test]
fn new_keeps_ten_and_waiting_keeps_five_with_the_rest_counted() {
    let mut rows = Vec::new();
    for index in 0..12 {
        rows.push(Row {
            number: index + 1,
            ..row(
                &format!("N_{index}"),
                &format!("New {index}"),
                vec![ask("a", AskKind::Comment)],
            )
        });
    }
    for index in 0..7 {
        rows.push(Row {
            number: 100 + index,
            is_new: false,
            updated_at: BASE,
            ..row(
                &format!("W_{index}"),
                &format!("Waiting {index}"),
                vec![ask_at("a", AskKind::Comment, BASE, false)],
            )
        });
    }

    let list = list_for(rows, &Settings::default());
    assert_eq!(list.new.items.len(), 10);
    assert_eq!(list.new.more, 2);
    assert_eq!(list.waiting.items.len(), 5);
    assert_eq!(list.waiting.more, 2);
    let new_ids: Vec<String> = list
        .new
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.clone())
        .collect();
    let expected: Vec<String> = (0..10).map(|index| format!("N_{index}")).collect();
    assert_eq!(new_ids, expected);
    let waiting_ids: Vec<String> = list
        .waiting
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.clone())
        .collect();
    let expected: Vec<String> = (0..5).map(|index| format!("W_{index}")).collect();
    assert_eq!(waiting_ids, expected);
}

#[test]
fn more_counts_new_asks_in_new_and_all_asks_in_waiting() {
    let reply = |key: &str, at: Timestamp, is_new: bool| {
        let mut ask = ask_at(key, AskKind::Reply, at, is_new);
        ask.path = Some("src/worker.rs".into());
        ask.line = Some(142);
        ask
    };
    let new_row = row(
        "PR_new",
        "New",
        vec![
            reply("n1", BASE + 4, true),
            reply("n2", BASE + 3, true),
            reply("n3", BASE + 2, true),
            ask_at("old", AskKind::Mention, BASE + 10, false),
        ],
    );
    let waiting_row = Row {
        is_new: false,
        updated_at: BASE,
        ..row(
            "PR_wait",
            "Waiting",
            vec![
                reply("w1", BASE + 3, false),
                reply("w2", BASE + 2, false),
                reply("w3", BASE + 1, false),
            ],
        )
    };

    let list = list_for(vec![new_row, waiting_row], &Settings::default());
    assert_eq!(list.new.items.len(), 1);
    assert_eq!(
        list.new.items[0].reason,
        "ben replied in worker.rs:142, and 2 more"
    );
    assert_eq!(list.new.items[0].opens.ask.as_deref(), Some("n1"));
    assert_eq!(list.waiting.items.len(), 1);
    assert_eq!(
        list.waiting.items[0].reason,
        "ben replied in worker.rs:142, and 2 more"
    );
    assert_eq!(list.waiting.items[0].opens.ask.as_deref(), Some("w1"));
}

#[test]
fn waiting_follows_the_section_order_hides_hidden_sections_and_puts_folded_ones_last() {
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
    let mut settings = settings_with(order, &[Section::NeedsReview]);
    let day: Timestamp = 86_400;
    let rows = vec![
        Row {
            number: 1,
            section: Some(Section::NeedsAction),
            is_new: false,
            updated_at: BASE - 31 * day,
            ..row(
                "PR_1",
                "One",
                vec![ask_at("a", AskKind::Comment, BASE + 400, false)],
            )
        },
        Row {
            number: 2,
            section: Some(Section::NeedsReply),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_2",
                "Two",
                vec![ask_at("b", AskKind::Comment, BASE + 50, false)],
            )
        },
        Row {
            number: 3,
            section: Some(Section::NeedsAction),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_3",
                "Three",
                vec![ask_at("c", AskKind::Comment, BASE + 100, false)],
            )
        },
        Row {
            number: 4,
            section: Some(Section::NeedsAction),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_4",
                "Four",
                vec![ask_at("d", AskKind::Comment, BASE + 100, false)],
            )
        },
        Row {
            number: 5,
            section: Some(Section::NeedsReview),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_5",
                "Five",
                vec![ask_at("e", AskKind::Comment, BASE + 1_000, false)],
            )
        },
        Row {
            number: 7,
            section: Some(Section::NeedsReply),
            is_new: false,
            updated_at: BASE - 40 * day,
            ..row(
                "PR_7",
                "Seven",
                vec![ask_at("g", AskKind::Comment, BASE + 900, false)],
            )
        },
    ];

    let list = list_for(rows.clone(), &settings);
    let ids: Vec<&str> = list
        .waiting
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_3", "PR_4", "PR_2", "PR_1", "PR_7"]);
    assert_eq!(list.waiting.more, 0);
    assert!(list.new.items.is_empty());

    settings.recent_days = 0;
    let list = list_for(rows, &settings);
    let ids: Vec<&str> = list
        .waiting
        .items
        .iter()
        .map(|item| item.opens.pull_request.id.as_str())
        .collect();
    assert_eq!(ids, vec!["PR_1", "PR_3", "PR_4", "PR_7", "PR_2"]);
}

#[test]
fn waiting_drafts_and_merging_are_in_neither_list() {
    let rows = vec![
        Row {
            section: Some(Section::Waiting),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_1",
                "Waiting",
                vec![ask_at("a", AskKind::Comment, BASE, false)],
            )
        },
        Row {
            section: Some(Section::Drafts),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_2",
                "Drafts",
                vec![ask_at("b", AskKind::Comment, BASE, false)],
            )
        },
        Row {
            section: Some(Section::Merging),
            is_new: false,
            updated_at: BASE,
            ..row(
                "PR_3",
                "Merging",
                vec![ask_at("c", AskKind::Comment, BASE, false)],
            )
        },
    ];

    let list = list_for(rows, &Settings::default());
    assert!(list.new.items.is_empty());
    assert!(list.waiting.items.is_empty());
    assert_eq!(list.new.more, 0);
    assert_eq!(list.waiting.more, 0);
}

#[test]
fn reason_has_words_for_every_ask_kind() {
    struct Case {
        kind: AskKind,
        person: Option<Person>,
        path: Option<&'static str>,
        line: Option<i64>,
        count: i64,
        names: &'static [&'static str],
        expected: &'static str,
    }
    let cases = [
        Case {
            kind: AskKind::Mention,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            expected: "ben mentioned you in worker.rs:142",
        },
        Case {
            kind: AskKind::Reply,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            expected: "ben replied in worker.rs:142",
        },
        Case {
            kind: AskKind::Thread,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            expected: "ben commented on worker.rs:142",
        },
        Case {
            kind: AskKind::Comment,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "ben commented",
        },
        Case {
            kind: AskKind::FollowUp,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "ben commented",
        },
        Case {
            kind: AskKind::ReviewRequested,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "ben asked you to review",
        },
        Case {
            kind: AskKind::ReviewRequested,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "You were asked to review",
        },
        Case {
            kind: AskKind::ReviewAgain,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "ben asked you to review again",
        },
        Case {
            kind: AskKind::ReviewAgain,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "You were asked to review again",
        },
        Case {
            kind: AskKind::UnsubmittedReview,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "You haven't submitted your review",
        },
        Case {
            kind: AskKind::TeamReview,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &["acme/platform"],
            expected: "ben asked acme/platform to review",
        },
        Case {
            kind: AskKind::ChangesRequested,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "ben requested changes",
        },
        Case {
            kind: AskKind::ChecksFailed,
            person: None,
            path: None,
            line: None,
            count: 2,
            names: &["build", "test"],
            expected: "2 checks failed",
        },
        Case {
            kind: AskKind::Conflicts,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "Conflicts with develop",
        },
        Case {
            kind: AskKind::Behind,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "Out of date with develop",
        },
        Case {
            kind: AskKind::Blocked,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "A branch rule blocks the merge",
        },
        Case {
            kind: AskKind::Ready,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &["ada", "ben"],
            expected: "Approved by ada and ben",
        },
        Case {
            kind: AskKind::Ready,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            expected: "Ready to merge",
        },
    ];

    for case in cases {
        let mut ask = ask("a", case.kind);
        ask.person = case.person;
        ask.path = case.path.map(str::to_string);
        ask.line = case.line;
        ask.count = case.count;
        ask.names = case.names.iter().map(|name| (*name).to_string()).collect();
        assert_eq!(
            wording::reason(&ask, "develop"),
            case.expected,
            "{:?}",
            case.kind
        );
    }
}

#[test]
fn marking_a_pull_request_seen_moves_it_from_new_to_waiting() {
    let harness = Harness::new();
    let ada = harness.synced_account("ada");
    harness.board.publish().unwrap();
    harness.outlet.take();
    harness.save(ada.id, mention_pr("PR_1", YOU, BASE - 10, "hello"));
    harness.board.publish().unwrap();

    let list = harness.outlet.last_shortlist().unwrap();
    assert_eq!(list.new.items.len(), 1);
    assert!(list.waiting.items.is_empty());
    let ask_key = harness.board.inbox().rows[0].asks[0].key.clone();
    assert_eq!(
        list.new.items[0].reason,
        "ben mentioned you in worker.rs:142"
    );
    assert_eq!(
        list.new.items[0].opens.ask.as_deref(),
        Some(ask_key.as_str())
    );

    harness
        .board
        .mark_seen(&key(ada.id, "PR_1"), std::slice::from_ref(&ask_key))
        .unwrap();
    let list = harness.outlet.last_shortlist().unwrap();
    assert!(list.new.items.is_empty());
    assert_eq!(list.waiting.items.len(), 1);
    assert_eq!(
        list.waiting.items[0].opens.pull_request,
        key(ada.id, "PR_1")
    );
    assert_eq!(
        list.waiting.items[0].opens.ask.as_deref(),
        Some(ask_key.as_str())
    );
    assert_eq!(list.waiting.items[0].title, "Add a thing");
    assert_eq!(
        list.waiting.items[0].reason,
        "ben mentioned you in worker.rs:142"
    );
}
