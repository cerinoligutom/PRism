use super::*;

use crate::derive::row::sort_asks;

fn make_ask(key: &str, kind: AskKind, at: Timestamp, is_new: bool) -> Ask {
    Ask {
        key: key.to_owned(),
        kind,
        person: None,
        at,
        is_new,
        thread: None,
        comment: None,
        path: None,
        line: None,
        excerpt: None,
        count: 1,
        names: Vec::new(),
        url: "https://github.com/acme/web/pull/1".to_owned(),
    }
}

#[test]
fn asks_in_groups_one_two_and_four_follow_the_listed_kind_order() {
    let mut asks = vec![
        make_ask("followup", AskKind::FollowUp, 1, true),
        make_ask("ready", AskKind::Ready, 1, true),
        make_ask("team", AskKind::TeamReview, 1, true),
        make_ask("behind", AskKind::Behind, 1, true),
        make_ask("blocked", AskKind::Blocked, 1, true),
        make_ask("conflicts", AskKind::Conflicts, 1, true),
        make_ask("checks", AskKind::ChecksFailed, 1, true),
        make_ask("changes", AskKind::ChangesRequested, 1, true),
        make_ask("unsubmitted", AskKind::UnsubmittedReview, 1, true),
        make_ask("requested", AskKind::ReviewRequested, 1, true),
        make_ask("again", AskKind::ReviewAgain, 1, true),
    ];
    asks.reverse();

    sort_asks(&mut asks);

    let keys: Vec<&str> = asks.iter().map(|ask| ask.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "again",
            "requested",
            "unsubmitted",
            "changes",
            "checks",
            "conflicts",
            "blocked",
            "behind",
            "team",
            "ready",
            "followup",
        ]
    );
}

#[test]
fn within_a_kind_new_comes_first_then_latest_then_key() {
    let mut asks = vec![
        make_ask("changes:a", AskKind::ChangesRequested, 100, false),
        make_ask("changes:d", AskKind::ChangesRequested, 300, false),
        make_ask("changes:c", AskKind::ChangesRequested, 200, true),
        make_ask("changes:b", AskKind::ChangesRequested, 200, true),
    ];

    sort_asks(&mut asks);

    let keys: Vec<&str> = asks.iter().map(|ask| ask.key.as_str()).collect();
    assert_eq!(
        keys,
        vec!["changes:b", "changes:c", "changes:d", "changes:a"]
    );
}

#[test]
fn group_three_puts_mentions_first_then_new_then_latest() {
    let mut asks = vec![
        make_ask("reply:new:latest", AskKind::Reply, 100, true),
        make_ask("thread:new", AskKind::Thread, 100, true),
        make_ask("comment:new:newer", AskKind::Comment, 200, true),
        make_ask("mention:old", AskKind::Mention, 10, false),
        make_ask("mention:new", AskKind::Mention, 50, true),
        make_ask("mention:newer", AskKind::Mention, 50, true),
    ];

    sort_asks(&mut asks);

    let keys: Vec<&str> = asks.iter().map(|ask| ask.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "mention:new",
            "mention:newer",
            "mention:old",
            "comment:new:newer",
            "reply:new:latest",
            "thread:new",
        ]
    );
}

#[test]
fn the_row_orders_its_asks_end_to_end() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(reviewer(YOU)));
    pr.reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 400));
    pr.threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    pr.comments.push(comment("mine", YOU, 50));
    pr.comments.push(comment("g1", "ben", 300));

    let row = run_row(&pr, &Marks::new());

    assert_eq!(
        ask_kinds(&row),
        vec![
            AskKind::ReviewRequested,
            AskKind::UnsubmittedReview,
            AskKind::Mention,
            AskKind::FollowUp,
        ]
    );
}

#[test]
fn signals_turn_off_dots_but_not_asks() {
    let mut mention_pr = theirs("p");
    mention_pr
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));

    let mut reply_pr = theirs("p");
    reply_pr.threads.push(thread(
        "t1",
        vec![comment("v1", YOU, 50), comment("c1", "ben", 100)],
    ));

    let mut thread_pr = mine("p");
    thread_pr
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));

    let mut comment_pr = mine("p");
    comment_pr.comments.push(comment("g1", "ben", 100));

    let mut follow_pr = theirs("p");
    follow_pr.comments.push(comment("mine", YOU, 100));
    follow_pr.comments.push(comment("g1", "ben", 200));

    let mut requested_pr = theirs("p");
    requested_pr.review_requests.push(asked(reviewer(YOU)));

    let mut again_pr = theirs("p");
    again_pr.review_requests.push(asked(reviewer(YOU)));
    again_pr
        .reviews
        .push(review("r1", YOU, ReviewState::Commented, 50));

    let mut team_pr = theirs("p");
    team_pr.review_requests.push(asked(team("acme/platform")));
    let team_found = Found {
        team_review: true,
        ..Found::default()
    };

    let mut changes_pr = mine("p");
    changes_pr
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 100));

    let mut checks_pr = mine("p");
    checks_pr.checks = checks(&[("ci", CheckOutcome::Failed)]);

    let mut conflicts_pr = mine("p");
    conflicts_pr.mergeable = Mergeable::Conflicting;

    let mut behind_pr = mine("p");
    behind_pr.review_decision = Some(ReviewDecision::Approved);
    behind_pr.merge_state = MergeState::Behind;

    let mut blocked_pr = mine("p");
    blocked_pr.review_decision = Some(ReviewDecision::Approved);
    blocked_pr.merge_state = MergeState::Blocked;

    let mut ready_pr = mine("p");
    ready_pr.review_decision = Some(ReviewDecision::Approved);
    ready_pr.merge_state = MergeState::Clean;

    let cases: Vec<(AskKind, PullRequest, Found)> = vec![
        (AskKind::Mention, mention_pr, Found::default()),
        (AskKind::Reply, reply_pr, Found::default()),
        (AskKind::Thread, thread_pr, Found::default()),
        (AskKind::Comment, comment_pr, Found::default()),
        (AskKind::FollowUp, follow_pr, Found::default()),
        (AskKind::ReviewRequested, requested_pr, Found::default()),
        (AskKind::ReviewAgain, again_pr, Found::default()),
        (AskKind::TeamReview, team_pr, team_found),
        (AskKind::ChangesRequested, changes_pr, Found::default()),
        (AskKind::ChecksFailed, checks_pr, Found::default()),
        (AskKind::Conflicts, conflicts_pr, Found::default()),
        (AskKind::Behind, behind_pr, Found::default()),
        (AskKind::Blocked, blocked_pr, Found::default()),
        (AskKind::Ready, ready_pr, Found::default()),
    ];
    let viewer = viewer();
    let marks = Marks::new();
    let all = all_signals();
    let none = no_signals();
    for (kind, pr, found) in cases {
        let on = run_row_with(1, &pr, &viewer, &all, found, None, &marks);
        let ask = ask_of(&on, kind);
        assert!(ask.is_new, "{kind:?} on");
        assert!(on.is_new, "{kind:?} row new");

        let off = run_row_with(1, &pr, &viewer, &none, found, None, &marks);
        let ask = ask_of(&off, kind);
        assert!(!ask.is_new, "{kind:?} off");
        assert!(!off.is_new, "{kind:?} row not new");
    }
}

#[test]
fn a_review_you_started_yourself_never_has_a_dot() {
    let mut pr = mine("p");
    pr.reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 100));
    let viewer = viewer();
    let marks = Marks::new();
    let row = run_row_with(
        1,
        &pr,
        &viewer,
        &all_signals(),
        Found::default(),
        None,
        &marks,
    );
    assert!(!ask_of(&row, AskKind::UnsubmittedReview).is_new);
    assert!(!row.is_new);
}

#[test]
fn the_default_signals_turn_off_team_review_dots_only() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(team("acme/platform")));
    let found = Found {
        team_review: true,
        ..Found::default()
    };
    let viewer = viewer();
    let marks = Marks::new();
    let row = run_row_with(1, &pr, &viewer, &Signals::default(), found, None, &marks);
    let ask = ask_of(&row, AskKind::TeamReview);
    assert!(!ask.is_new);
}

#[test]
fn every_ask_kind_belongs_to_one_signal_except_your_unsubmitted_review() {
    let base = no_signals();
    let conversation_kinds = vec![
        AskKind::Mention,
        AskKind::Reply,
        AskKind::Thread,
        AskKind::Comment,
        AskKind::FollowUp,
    ];
    let review_kinds = vec![AskKind::ReviewRequested, AskKind::ReviewAgain];
    let problem_kinds = vec![
        AskKind::ChecksFailed,
        AskKind::Conflicts,
        AskKind::Behind,
        AskKind::Blocked,
    ];
    let all_kinds = vec![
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
    let groups = [
        (
            Signals {
                conversations: true,
                ..base
            },
            conversation_kinds,
        ),
        (
            Signals {
                reviews: true,
                ..base
            },
            review_kinds,
        ),
        (
            Signals {
                team_reviews: true,
                ..base
            },
            vec![AskKind::TeamReview],
        ),
        (
            Signals {
                changes_requested: true,
                ..base
            },
            vec![AskKind::ChangesRequested],
        ),
        (
            Signals {
                problems: true,
                ..base
            },
            problem_kinds,
        ),
        (
            Signals {
                ready: true,
                ..base
            },
            vec![AskKind::Ready],
        ),
    ];
    for (signals, included) in groups {
        for kind in &all_kinds {
            assert_eq!(signals.includes(*kind), included.contains(kind), "{kind:?}");
        }
    }
}

#[test]
fn marks_clear_dots_and_remove_conversation_asks_but_not_pull_request_asks() {
    let mut pr = mine("p");
    pr.checks = checks(&[("ci", CheckOutcome::Failed)]);

    let row = run_row(&pr, &seen("checks:sha-1"));
    let ask = ask_of(&row, AskKind::ChecksFailed);
    assert!(!ask.is_new);
    assert!(!row.is_new);
    assert_eq!(row.section, Some(Section::NeedsAction));

    let row = run_row(&pr, &done("checks:sha-1"));
    assert!(has_ask(&row, AskKind::ChecksFailed));
    assert!(!ask_of(&row, AskKind::ChecksFailed).is_new);

    let mut conversation = mine("p");
    conversation
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    let row = run_row(&conversation, &seen("thread:t1:c1"));
    assert!(has_ask(&row, AskKind::Thread));
    assert!(!ask_of(&row, AskKind::Thread).is_new);

    let row = run_row(&conversation, &done("thread:t1:c1"));
    assert!(!has_ask(&row, AskKind::Thread));
}
