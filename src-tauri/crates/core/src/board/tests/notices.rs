use std::collections::HashSet;

use super::*;
use crate::board::notices;
use crate::model::{CheckCounts, Inbox, Lists, Row, Section, Status, ThreadCounts};
use crate::store::Raised;

fn row(id: &str, title: &str, asks: Vec<Ask>) -> Row {
    Row {
        key: key(1, id),
        owner: "acme".into(),
        repo: "web".into(),
        number: 482,
        url: "https://github.com/acme/web/pull/482".into(),
        title: title.into(),
        author: None,
        is_yours: false,
        section: Some(Section::NeedsReview),
        asks,
        is_new: true,
        waiting: Vec::new(),
        state: State::Open,
        status: Status::InReview,
        status_since: 0,
        lists: Lists::default(),
        reviewers: Vec::new(),
        threads: ThreadCounts::default(),
        checks: CheckCounts {
            state: crate::model::CheckState::None,
            total: 0,
            passed: 0,
            failed: 0,
            running: 0,
        },
        has_conflicts: false,
        auto_merge: false,
        queue: None,
        stack: None,
        labels: Vec::new(),
        assignees: Vec::new(),
        base_branch: "main".into(),
        head_branch: "branch".into(),
        additions: 0,
        deletions: 0,
        changed_files: 0,
        comments: 0,
        opened_at: 0,
        updated_at: 0,
        closed_at: None,
        archived_at: None,
        is_duplicate: false,
    }
}

fn one(ask: Ask, title: &str) -> Vec<Notice> {
    one_with_row(row("PR_1", title, vec![ask.clone()]), ask)
}

fn one_with_row(row: Row, ask: Ask) -> Vec<Notice> {
    let inbox = Inbox {
        revision: 1,
        rows: vec![row],
        new_count: 1,
    };
    let raised = [Raised {
        pull_request: key(1, "PR_1"),
        ask,
    }];
    notices::build(&inbox, &raised, &Settings::default(), &HashSet::new(), BASE)
}

#[test]
fn every_kind_formats_its_title_and_body() {
    struct Case {
        kind: AskKind,
        person: Option<Person>,
        path: Option<&'static str>,
        line: Option<i64>,
        count: i64,
        names: &'static [&'static str],
        title: &'static str,
        body_tail: Option<&'static str>,
    }
    let cases = [
        Case {
            kind: AskKind::Mention,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            title: "ben mentioned you in worker.rs:142",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Mention,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben mentioned you",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Reply,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            title: "ben replied in worker.rs:142",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Thread,
            person: Some(person("ben")),
            path: Some("src/worker.rs"),
            line: Some(142),
            count: 1,
            names: &[],
            title: "ben commented on worker.rs:142",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Comment,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben commented",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::FollowUp,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben commented",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::ReviewRequested,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben asked you to review",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::ReviewRequested,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "You were asked to review",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::ReviewAgain,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben asked you to review again",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::TeamReview,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &["acme/platform"],
            title: "ben asked acme/platform to review",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::ChangesRequested,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "ben requested changes",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::ChecksFailed,
            person: None,
            path: None,
            line: None,
            count: 2,
            names: &["build", "test"],
            title: "2 checks failed",
            body_tail: Some("build, test"),
        },
        Case {
            kind: AskKind::Conflicts,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "Conflicts with main",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Behind,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "Out of date with main",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Blocked,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "A branch rule blocks the merge",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Ready,
            person: Some(person("ben")),
            path: None,
            line: None,
            count: 1,
            names: &["ada", "ben"],
            title: "Approved by ada and ben",
            body_tail: Some("An excerpt"),
        },
        Case {
            kind: AskKind::Ready,
            person: None,
            path: None,
            line: None,
            count: 1,
            names: &[],
            title: "Ready to merge",
            body_tail: Some("An excerpt"),
        },
    ];
    for case in cases {
        let mut ask = ask("a", case.kind);
        ask.person = case.person;
        ask.path = case.path.map(str::to_string);
        ask.line = case.line;
        ask.count = case.count;
        ask.names = case.names.iter().map(|name| (*name).to_string()).collect();
        let notices = one(ask.clone(), "Cache GraphQL answers by cursor pair");
        assert_eq!(notices.len(), 1, "{}", case.title);
        let notice = &notices[0];
        assert_eq!(notice.title, case.title);
        let expected = match case.body_tail {
            Some(tail) => format!("Cache GraphQL answers by cursor pair (acme/web #482)\n{tail}"),
            None => "Cache GraphQL answers by cursor pair (acme/web #482)".into(),
        };
        assert_eq!(notice.body, expected);
        assert_eq!(
            notice.opens,
            Some(crate::model::OpenPullRequest {
                pull_request: key(1, "PR_1"),
                ask: Some("a".into()),
            })
        );
    }
}

#[test]
fn a_missing_person_in_a_conversation_is_someone() {
    for kind in [
        AskKind::Mention,
        AskKind::Reply,
        AskKind::Thread,
        AskKind::Comment,
        AskKind::FollowUp,
    ] {
        let mut ask = ask("a", kind);
        ask.person = None;
        let notices = one(ask, "Title");
        assert!(
            notices[0].title.starts_with("Someone"),
            "{:?}: {}",
            kind,
            notices[0].title
        );
    }
}

#[test]
fn the_excerpt_is_at_most_140_characters() {
    let mut ask = ask("a", AskKind::Comment);
    ask.excerpt = Some("x".repeat(200));
    let notices = one(ask, "Title");
    let line = notices[0].body.split('\n').nth(1).unwrap();
    assert_eq!(line.chars().count(), 140);
    assert_eq!(line, format!("{}…", "x".repeat(139)));
}

#[test]
fn more_than_one_ask_on_a_pull_request_says_how_many_more() {
    let mut first = ask("a", AskKind::Reply);
    first.path = Some("src/worker.rs".into());
    first.line = Some(142);
    let second = ask("b", AskKind::Mention);
    let third = ask("c", AskKind::Conflicts);
    let inbox = Inbox {
        revision: 1,
        rows: vec![row(
            "PR_1",
            "Title",
            vec![first.clone(), second.clone(), third.clone()],
        )],
        new_count: 1,
    };
    let raised = [
        Raised {
            pull_request: key(1, "PR_1"),
            ask: first,
        },
        Raised {
            pull_request: key(1, "PR_1"),
            ask: second,
        },
        Raised {
            pull_request: key(1, "PR_1"),
            ask: third,
        },
    ];
    let notices = notices::build(&inbox, &raised, &Settings::default(), &HashSet::new(), BASE);
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "ben replied in worker.rs:142, and 2 more");
}

#[test]
fn more_than_three_pull_requests_make_one_summary_notice() {
    let mut rows = Vec::new();
    let mut raised = Vec::new();
    for index in 0..5 {
        let id = format!("PR_{index}");
        let ask = ask("a", AskKind::Comment);
        rows.push(row(&id, &format!("Title {index}"), vec![ask.clone()]));
        raised.push(Raised {
            pull_request: key(1, &id),
            ask,
        });
    }
    let inbox = Inbox {
        revision: 1,
        rows,
        new_count: 5,
    };
    let notices = notices::build(&inbox, &raised, &Settings::default(), &HashSet::new(), BASE);
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].title, "5 pull requests need you");
    assert_eq!(
        notices[0].body,
        "ben commented\nben commented\nben commented\nand 2 more"
    );
    assert_eq!(notices[0].opens, None);
}

#[test]
fn notices_respect_notifications_accounts_duplicates_and_the_day_limit() {
    let ask = ask("a", AskKind::Comment);
    let row = row("PR_1", "Title", vec![ask.clone()]);
    let inbox = Inbox {
        revision: 1,
        rows: vec![row],
        new_count: 1,
    };
    let raised = [Raised {
        pull_request: key(1, "PR_1"),
        ask: ask.clone(),
    }];
    let mut settings = Settings {
        notifications: false,
        ..Settings::default()
    };
    assert!(notices::build(&inbox, &raised, &settings, &HashSet::new(), BASE).is_empty());
    settings.notifications = true;
    assert!(notices::build(&inbox, &raised, &settings, &HashSet::from([1]), BASE).is_empty());
    let duplicate_inbox = Inbox {
        revision: 1,
        rows: vec![Row {
            is_duplicate: true,
            ..row_duplicate(&inbox.rows[0])
        }],
        new_count: 1,
    };
    assert!(notices::build(&duplicate_inbox, &raised, &settings, &HashSet::new(), BASE).is_empty());
    let old = Inbox {
        revision: 1,
        rows: vec![Row {
            asks: vec![Ask {
                at: BASE - 86_401,
                ..ask.clone()
            }],
            ..row_duplicate(&inbox.rows[0])
        }],
        new_count: 1,
    };
    let old_raised = [Raised {
        pull_request: key(1, "PR_1"),
        ask: Ask {
            at: BASE - 86_401,
            ..ask
        },
    }];
    assert!(notices::build(&old, &old_raised, &settings, &HashSet::new(), BASE).is_empty());
}

fn row_duplicate(row: &Row) -> Row {
    row.clone()
}

#[test]
fn conflicts_and_behind_use_the_base_branch() {
    for (kind, expected) in [
        (AskKind::Conflicts, "Conflicts with develop"),
        (AskKind::Behind, "Out of date with develop"),
    ] {
        let ask = ask("a", kind);
        let mut base = row("PR_1", "Title", vec![ask.clone()]);
        base.base_branch = "develop".into();
        let notices = one_with_row(base, ask);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].title, expected);
    }
}

#[test]
fn a_thread_without_a_path_says_only_commented() {
    let mut ask = ask("a", AskKind::Thread);
    ask.path = None;
    ask.line = None;
    let notices = one(ask, "Title");
    assert_eq!(notices[0].title, "ben commented");
}

#[test]
fn a_cut_excerpt_trims_trailing_whitespace_and_ends_with_an_ellipsis() {
    let mut ask = ask("a", AskKind::Comment);
    ask.excerpt = Some(format!("{}   tail", "x".repeat(138)));
    let notices = one(ask, "Title");
    let excerpt = notices[0].body.split('\n').nth(1).unwrap();
    assert_eq!(excerpt, format!("{}…", "x".repeat(138)));
}
