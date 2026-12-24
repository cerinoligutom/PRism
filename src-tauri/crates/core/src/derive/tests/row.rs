use super::*;

type Blocker = (&'static str, fn(&mut PullRequest));

fn ready() -> PullRequest {
    let mut pr = mine("p");
    pr.review_decision = Some(ReviewDecision::Approved);
    pr.merge_state = MergeState::Clean;
    pr
}

#[test]
fn your_section_is_the_first_match() {
    let mut pr = mine("p");
    pr.queue = Some(QueuePosition {
        position: 1,
        entered_at: 500,
        estimated_seconds: None,
    });
    pr.checks = checks(&[("ci", CheckOutcome::Failed)]);
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    assert_eq!(run_row(&pr, &Marks::new()).section, Some(Section::Merging));

    let blockers: Vec<Blocker> = vec![
        ("changes", |pr| {
            pr.reviews
                .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
        }),
        ("checks", |pr| {
            pr.checks = checks(&[("ci", CheckOutcome::Failed)])
        }),
        ("conflicts", |pr| pr.mergeable = Mergeable::Conflicting),
        ("behind", |pr| {
            pr.review_decision = Some(ReviewDecision::Approved);
            pr.merge_state = MergeState::Behind;
        }),
        ("blocked", |pr| {
            pr.review_decision = Some(ReviewDecision::Approved);
            pr.merge_state = MergeState::Blocked;
            pr.threads
                .push(thread("t1", vec![comment("c1", "ben", 100)]));
        }),
        ("unsubmitted", |pr| {
            pr.reviews
                .push(review("u1", YOU, ReviewState::Unsubmitted, 200));
        }),
    ];
    for (name, make) in blockers {
        let mut pr = mine("p");
        make(&mut pr);
        pr.threads
            .push(thread("chat", vec![comment("c2", "ben", 100)]));
        assert_eq!(
            run_row(&pr, &Marks::new()).section,
            Some(Section::NeedsAction),
            "{name}"
        );
    }

    let mut draft_with_ask = mine("p");
    draft_with_ask.is_draft = true;
    assert_eq!(
        run_row(&draft_with_ask, &Marks::new()).section,
        Some(Section::Drafts)
    );
    draft_with_ask
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    assert_eq!(
        run_row(&draft_with_ask, &Marks::new()).section,
        Some(Section::NeedsReply)
    );

    let mut ready_with_ask = ready();
    assert_eq!(
        run_row(&ready_with_ask, &Marks::new()).section,
        Some(Section::ReadyToMerge)
    );
    ready_with_ask
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    assert_eq!(
        run_row(&ready_with_ask, &Marks::new()).section,
        Some(Section::NeedsReply)
    );

    assert_eq!(
        run_row(&mine("p"), &Marks::new()).section,
        Some(Section::Waiting)
    );
}

#[test]
fn someone_elses_section_is_the_first_match() {
    let mut asked_pr = theirs("p");
    asked_pr.review_requests.push(asked(reviewer(YOU)));
    asked_pr
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    assert_eq!(
        run_row(&asked_pr, &Marks::new()).section,
        Some(Section::NeedsReview)
    );

    let mut again = theirs("p");
    again.review_requests.push(asked(reviewer(YOU)));
    again
        .reviews
        .push(review("r1", YOU, ReviewState::Commented, 50));
    again
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    assert_eq!(
        run_row(&again, &Marks::new()).section,
        Some(Section::NeedsReview)
    );

    let mut unsubmitted = theirs("p");
    unsubmitted
        .reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 50));
    unsubmitted
        .review_requests
        .push(asked(team("acme/platform")));
    let found = Found {
        team_review: true,
        ..Found::default()
    };
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    let row = run_row_with(1, &unsubmitted, &viewer, &signals, found, None, &marks);
    assert_eq!(row.section, Some(Section::NeedsReview));

    let mut team_and_reply = theirs("p");
    team_and_reply
        .review_requests
        .push(asked(team("acme/platform")));
    team_and_reply
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    let row = run_row_with(1, &team_and_reply, &viewer, &signals, found, None, &marks);
    assert_eq!(row.section, Some(Section::NeedsReply));

    let mut only_team = theirs("p");
    only_team.review_requests.push(asked(team("acme/platform")));
    let row = run_row_with(1, &only_team, &viewer, &signals, found, None, &marks);
    assert_eq!(row.section, Some(Section::TeamReview));

    let plain = theirs("p");
    let row = run_row(&plain, &Marks::new());
    assert_eq!(row.section, None);
    assert!(row.asks.is_empty());
}

#[test]
fn status_and_status_since_follow_the_first_match() {
    let mut merged = mine("p");
    merged.state = State::Merged;
    merged.closed_at = Some(500);
    merged.updated_at = 600;
    let row = run_row(&merged, &Marks::new());
    assert_eq!(row.status, Status::Merged);
    assert_eq!(row.status_since, 500);
    assert_eq!(row.closed_at, Some(500));

    merged.closed_at = None;
    let row = run_row(&merged, &Marks::new());
    assert_eq!(row.status_since, 600);

    let mut closed = mine("p");
    closed.state = State::Closed;
    closed.closed_at = Some(400);
    let row = run_row(&closed, &Marks::new());
    assert_eq!(row.status, Status::Closed);
    assert_eq!(row.status_since, 400);

    let mut queued = mine("p");
    queued.queue = Some(QueuePosition {
        position: 1,
        entered_at: 555,
        estimated_seconds: None,
    });
    let row = run_row(&queued, &Marks::new());
    assert_eq!(row.status, Status::Queued);
    assert_eq!(row.status_since, 555);

    let mut draft = mine("p");
    draft.is_draft = true;
    draft.opened_at = 100;
    draft.events.push(event(EventKind::MarkedDraft, "you", 400));
    let row = run_row(&draft, &Marks::new());
    assert_eq!(row.status, Status::Draft);
    assert_eq!(row.status_since, 400);

    draft.events.clear();
    let row = run_row(&draft, &Marks::new());
    assert_eq!(row.status_since, 100);

    let mut changes = mine("p");
    changes
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    changes
        .reviews
        .push(review("r-b", "cara", ReviewState::ChangesRequested, 250));
    changes.reviews.push(summary(
        review("r2", "ben", ReviewState::Commented, 300),
        "still here",
    ));
    let row = run_row(&changes, &Marks::new());
    assert_eq!(row.status, Status::ChangesRequested);
    assert_eq!(row.status_since, 250);

    let mut approved_review = mine("p");
    approved_review.review_decision = Some(ReviewDecision::Approved);
    approved_review.updated_at = 777;
    let row = run_row(&approved_review, &Marks::new());
    assert_eq!(row.status, Status::Approved);
    assert_eq!(row.status_since, 777);

    approved_review
        .reviews
        .push(review("r1", "ben", ReviewState::Approved, 300));
    let row = run_row(&approved_review, &Marks::new());
    assert_eq!(row.status_since, 300);
    approved_review
        .reviews
        .push(review("r2", "cara", ReviewState::Approved, 350));
    let row = run_row(&approved_review, &Marks::new());
    assert_eq!(row.status_since, 350);

    let mut approved_by_opinion = mine("p");
    approved_by_opinion.review_decision = None;
    approved_by_opinion
        .reviews
        .push(review("r1", "ben", ReviewState::Approved, 300));
    let row = run_row(&approved_by_opinion, &Marks::new());
    assert_eq!(row.status, Status::Approved);
    assert_eq!(row.status_since, 300);

    approved_by_opinion
        .review_requests
        .push(asked(reviewer("cara")));
    let row = run_row(&approved_by_opinion, &Marks::new());
    assert_eq!(row.status, Status::InReview);

    let mut draft_with_changes = mine("p");
    draft_with_changes.is_draft = true;
    draft_with_changes
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    draft_with_changes.queue = Some(QueuePosition {
        position: 1,
        entered_at: 100,
        estimated_seconds: None,
    });
    assert_eq!(
        run_row(&draft_with_changes, &Marks::new()).status,
        Status::Queued
    );
    draft_with_changes.queue = None;
    assert_eq!(
        run_row(&draft_with_changes, &Marks::new()).status,
        Status::Draft
    );
}

#[test]
fn in_review_status_since_is_the_latest_turning_point() {
    let mut pr = mine("p");
    pr.opened_at = 100;
    pr.updated_at = 100;
    assert_eq!(run_row(&pr, &Marks::new()).status_since, 100);

    pr.events.push(event(EventKind::MarkedReady, "you", 200));
    assert_eq!(run_row(&pr, &Marks::new()).status_since, 200);

    pr.events.push(event(EventKind::Reopened, "you", 300));
    assert_eq!(run_row(&pr, &Marks::new()).status_since, 300);

    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 350));
    pr.review_requests.push(asked(reviewer("ben")));
    pr.events
        .push(review_requested("ada", reviewer("ben"), 400));
    assert_eq!(run_row(&pr, &Marks::new()).status_since, 400);

    pr.reviews
        .push(review("r2", "cara", ReviewState::Approved, 360));
    pr.events
        .push(review_requested("ada", reviewer("cara"), 500));
    assert_eq!(run_row(&pr, &Marks::new()).status_since, 400);
}

#[test]
fn lists_show_where_the_pull_request_belongs() {
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();

    let mine_pr = mine("p");
    let row = run_row_with(
        1,
        &mine_pr,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(row.lists.authored);
    assert!(row.lists.involved);
    assert!(!row.lists.review_requested);
    assert!(!row.lists.assigned);
    assert!(!row.lists.tracked);

    let plain = theirs("p");
    let row = run_row_with(1, &plain, &viewer, &signals, Found::default(), None, &marks);
    assert_eq!(row.lists, Lists::default());

    let found = Found {
        involved: true,
        tracked: true,
        team_review: false,
        ..Found::default()
    };
    let row = run_row_with(1, &plain, &viewer, &signals, found, None, &marks);
    assert!(row.lists.involved);
    assert!(row.lists.tracked);

    let mut asked_pr = theirs("p");
    asked_pr.review_requests.push(asked(reviewer(YOU)));
    let row = run_row_with(
        1,
        &asked_pr,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(row.lists.review_requested);
    assert!(row.lists.involved);
    assert!(!row.lists.authored);

    let mut assigned = theirs("p");
    assigned.assignees.push(person(YOU));
    let row = run_row_with(
        1,
        &assigned,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(row.lists.assigned);
    assert!(row.lists.involved);

    let mut team_pr = theirs("p");
    team_pr.review_requests.push(asked(team("acme/platform")));
    let team_found = Found {
        team_review: true,
        ..Found::default()
    };
    let row = run_row_with(1, &team_pr, &viewer, &signals, team_found, None, &marks);
    assert!(row.lists.review_requested);
    assert!(!row.lists.involved);
    let row = run_row_with(
        1,
        &team_pr,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(!row.lists.review_requested);

    let mut not_your_team = theirs("p");
    not_your_team.review_requests.push(asked(reviewer("ben")));
    let row = run_row_with(
        1,
        &not_your_team,
        &viewer,
        &signals,
        team_found,
        None,
        &marks,
    );
    assert!(!row.lists.review_requested);

    let mut hidden_pr = theirs("p");
    hidden_pr.review_requests.push(asked(Reviewer {
        kind: ReviewerKind::Hidden,
        name: String::new(),
        avatar_url: None,
    }));
    let row = run_row_with(1, &hidden_pr, &viewer, &signals, team_found, None, &marks);
    assert!(row.lists.review_requested);

    let mut participated = theirs("p");
    participated.comments.push(comment("c1", YOU, 100));
    let row = run_row_with(
        1,
        &participated,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(row.lists.involved);
}

#[test]
fn a_bot_pull_request_assigned_to_you_is_yours_until_you_are_asked() {
    let mut pr = pull_request("p", "dependabot");
    pr.author = Some(bot("dependabot"));
    pr.assignees.push(person(YOU));

    let row = run_row(&pr, &Marks::new());
    assert!(row.is_yours);
    assert!(row.lists.assigned);
    assert!(!row.lists.authored);
    assert_eq!(row.section, Some(Section::Waiting));

    pr.review_requests.push(asked(reviewer(YOU)));
    let row = run_row(&pr, &Marks::new());
    assert!(!row.is_yours);
    assert!(has_ask(&row, AskKind::ReviewRequested));
    assert_eq!(row.section, Some(Section::NeedsReview));
    assert!(row.lists.review_requested);
    assert!(row.lists.assigned);

    pr.reviews
        .push(review("r1", YOU, ReviewState::Commented, 300));
    let row = run_row(&pr, &Marks::new());
    assert!(!row.is_yours);
    assert!(has_ask(&row, AskKind::ReviewAgain));
    assert_eq!(row.section, Some(Section::NeedsReview));

    pr.review_requests.clear();
    let row = run_row(&pr, &Marks::new());
    assert!(row.is_yours);
    assert!(!has_ask(&row, AskKind::ReviewRequested));
    assert!(!has_ask(&row, AskKind::ReviewAgain));
    assert_eq!(row.section, Some(Section::Waiting));

    let mut changes = pr.clone();
    changes
        .reviews
        .push(review("r2", YOU, ReviewState::ChangesRequested, 400));
    let row = run_row(&changes, &Marks::new());
    assert!(row.is_yours);
    assert!(has_ask(&row, AskKind::ChangesRequested));
    assert_eq!(row.section, Some(Section::NeedsAction));
}

#[test]
fn a_bot_pull_request_not_assigned_to_you_is_not_yours() {
    let mut pr = pull_request("p", "dependabot");
    pr.author = Some(bot("dependabot"));
    pr.assignees.push(person("ben"));
    let row = run_row(&pr, &Marks::new());
    assert!(!row.is_yours);
}

#[test]
fn a_bot_pull_request_assigned_to_you_and_asked_with_changes_is_not_yours() {
    let mut pr = pull_request("p", "dependabot");
    pr.author = Some(bot("dependabot"));
    pr.assignees.push(person(YOU));
    pr.review_requests.push(asked(reviewer(YOU)));
    pr.reviews
        .push(review("r1", YOU, ReviewState::ChangesRequested, 300));
    let row = run_row(&pr, &Marks::new());
    assert!(!row.is_yours);
}

#[test]
fn the_row_projects_every_field_of_the_pull_request() {
    let mut pr = mine("p");
    pr.owner = "acme".into();
    pr.repo = "web".into();
    pr.number = 42;
    pr.url = "https://github.com/acme/web/pull/42".into();
    pr.title = "Fix the bug".into();
    pr.author = Some(person(YOU));
    pr.base_branch = "main".into();
    pr.head_branch = "fix".into();
    pr.additions = 42;
    pr.deletions = 7;
    pr.changed_files = 3;
    pr.labels.push(Label {
        name: "bug".into(),
        color: "ff0000".into(),
    });
    pr.assignees = vec![person("ben"), person(YOU)];
    pr.viewer_can_merge = true;
    pr.mergeable = Mergeable::Conflicting;
    pr.auto_merge = true;
    pr.stack = Some(StackPosition {
        position: 1,
        size: 3,
    });
    pr.checks = checks(&[
        ("a", CheckOutcome::Passed),
        ("b", CheckOutcome::Failed),
        ("c", CheckOutcome::Running),
    ]);
    pr.opened_at = 123;
    pr.updated_at = 456;
    pr.closed_at = None;
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 110)],
    ));
    pr.comments.push(comment("g1", "ben", 200));
    pr.comments.push(comment("g2", "ada", 210));
    pr.reviews.push(summary(
        review("r1", "ben", ReviewState::Commented, 300),
        "hi",
    ));
    pr.reviews
        .push(review("r2", "cara", ReviewState::Commented, 310));
    pr.reviews.push(summary(
        review("u1", YOU, ReviewState::Unsubmitted, 320),
        "draft",
    ));

    let found = Found {
        involved: true,
        team_review: false,
        tracked: true,
        ..Found::default()
    };
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    let row = run_row_with(7, &pr, &viewer, &signals, found, None, &marks);

    assert_eq!(row.key.account_id, 7);
    assert_eq!(row.key.id, "p");
    assert_eq!(row.owner, "acme");
    assert_eq!(row.repo, "web");
    assert_eq!(row.number, 42);
    assert_eq!(row.url, pr.url);
    assert_eq!(row.title, "Fix the bug");
    assert_eq!(row.author, Some(person(YOU)));
    assert!(row.is_yours);
    assert_eq!(row.state, State::Open);
    assert_eq!(row.labels.len(), 1);
    assert_eq!(row.labels[0].name, "bug");
    assert_eq!(row.assignees, vec![person("ben"), person(YOU)]);
    assert_eq!(row.base_branch, "main");
    assert_eq!(row.head_branch, "fix");
    assert_eq!(row.additions, 42);
    assert_eq!(row.deletions, 7);
    assert_eq!(row.changed_files, 3);
    assert_eq!(row.comments, 2 + 2 + 1);
    assert_eq!(row.opened_at, 123);
    assert_eq!(row.updated_at, 456);
    assert_eq!(row.closed_at, None);
    assert_eq!(row.archived_at, None);
    assert!(row.auto_merge);
    assert!(row.has_conflicts);
    assert_eq!(row.stack, pr.stack);
    assert_eq!(row.queue, None);
    assert_eq!(row.checks.state, CheckState::Failed);
    assert_eq!(row.checks.total, 3);
    assert_eq!(row.checks.passed, 1);
    assert_eq!(row.checks.failed, 1);
    assert_eq!(row.checks.running, 1);
    assert_eq!(row.threads.needs_you, 1);
    assert!(!row.is_duplicate);
    assert_eq!(row.archived_at, None);
}

#[test]
fn closed_merged_and_archived_rows_have_no_asks_section_or_waiting() {
    let mut base = mine("p");
    base.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    base.checks = checks(&[("ci", CheckOutcome::Failed)]);
    base.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));

    let mut merged = base.clone();
    merged.state = State::Merged;
    merged.closed_at = Some(500);
    let row = run_row(&merged, &Marks::new());
    assert_eq!(row.section, None);
    assert!(row.asks.is_empty());
    assert!(row.waiting.is_empty());
    assert!(!row.is_new);
    assert_eq!(row.status, Status::Merged);
    assert_eq!(row.status_since, 500);
    assert_eq!(row.threads.needs_you, 0);
    assert_eq!(row.threads.open, 1);

    let mut closed = base.clone();
    closed.state = State::Closed;
    let row = run_row(&closed, &Marks::new());
    assert_eq!(row.section, None);
    assert!(row.asks.is_empty());
    assert_eq!(row.status, Status::Closed);

    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    let row = run_row_with(
        1,
        &base,
        &viewer,
        &signals,
        Found::default(),
        Some(999),
        &marks,
    );
    assert_eq!(row.section, None);
    assert!(row.asks.is_empty());
    assert!(row.waiting.is_empty());
    assert!(!row.is_new);
    assert_eq!(row.archived_at, Some(999));
    assert_eq!(row.threads.needs_you, 0);
}
