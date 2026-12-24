use super::*;

#[test]
fn waiting_for_review_lists_everyone_and_the_earliest_latest_request() {
    let mut pr = mine("p");
    pr.review_requests.push(asked(reviewer("ben")));
    pr.review_requests.push(asked(team("acme/platform")));
    pr.review_requests.push(asked(Reviewer {
        kind: ReviewerKind::Hidden,
        name: String::new(),
        avatar_url: None,
    }));
    pr.events
        .push(review_requested("ada", reviewer("ben"), 200));
    pr.events
        .push(review_requested("ada", reviewer("ben"), 300));
    pr.events
        .push(review_requested("ada", team("acme/platform"), 250));
    pr.events
        .push(review_requested("ada", reviewer("other"), 100));

    let row = run_row(&pr, &Marks::new());
    let waiting = row
        .waiting
        .iter()
        .find(|w| w.kind == WaitingKind::Review)
        .expect("review waiting");
    assert_eq!(waiting.reviewers.len(), 3);
    assert_eq!(waiting.reviewers[0], reviewer("ben"));
    assert_eq!(waiting.reviewers[1], team("acme/platform"));
    assert_eq!(waiting.reviewers[2].kind, ReviewerKind::Hidden);
    assert_eq!(waiting.since, Some(250));
    assert_eq!(waiting.done, 0);
    assert_eq!(waiting.total, 0);

    pr.events.clear();
    let row = run_row(&pr, &Marks::new());
    let waiting = row
        .waiting
        .iter()
        .find(|w| w.kind == WaitingKind::Review)
        .expect("review waiting");
    assert_eq!(waiting.since, None);
}

#[test]
fn waiting_nobody_asked_or_for_anyone_to_review() {
    let pr = mine("p");
    let row = run_row(&pr, &Marks::new());
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::NobodyAsked);

    let mut author_review = pr.clone();
    author_review
        .reviews
        .push(review("r1", YOU, ReviewState::Commented, 200));
    let row = run_row(&author_review, &Marks::new());
    assert_eq!(row.waiting[0].kind, WaitingKind::NobodyAsked);

    let mut someone = pr.clone();
    someone
        .reviews
        .push(review("r1", "ben", ReviewState::Commented, 200));
    let row = run_row(&someone, &Marks::new());
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::Review);
    assert!(row.waiting[0].reviewers.is_empty());
    assert_eq!(row.waiting[0].since, None);

    let mut changes = pr.clone();
    changes
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    let row = run_row(&changes, &Marks::new());
    assert!(
        !row.waiting
            .iter()
            .any(|w| w.kind == WaitingKind::NobodyAsked)
    );
    assert!(!row.waiting.iter().any(|w| w.kind == WaitingKind::Review));

    let mut approved = pr.clone();
    approved.review_decision = Some(ReviewDecision::Approved);
    approved.merge_state = MergeState::Clean;
    let row = run_row(&approved, &Marks::new());
    assert!(row.waiting.is_empty());
}

#[test]
fn waiting_for_checks_counts_finished_checks_and_when_running_started() {
    let mut pr = mine("p");
    let mut running = checks(&[
        ("slow", CheckOutcome::Running),
        ("fast", CheckOutcome::Running),
        ("queued", CheckOutcome::Queued),
        ("ok", CheckOutcome::Passed),
        ("bad", CheckOutcome::Failed),
    ]);
    running.runs[0].started_at = Some(300);
    running.runs[1].started_at = Some(200);
    running.runs[2].started_at = Some(100);
    running.runs[3].started_at = Some(50);
    running.runs[4].started_at = Some(40);
    running.state = CheckState::Running;
    pr.checks = running;

    let row = run_row(&pr, &Marks::new());
    let waiting = row
        .waiting
        .iter()
        .find(|w| w.kind == WaitingKind::Checks)
        .expect("checks waiting");
    assert_eq!(waiting.done, 2);
    assert_eq!(waiting.total, 5);
    assert_eq!(waiting.since, Some(200));
    assert!(waiting.reviewers.is_empty());

    pr.checks.runs[0].started_at = None;
    pr.checks.runs[1].started_at = None;
    let row = run_row(&pr, &Marks::new());
    let waiting = row
        .waiting
        .iter()
        .find(|w| w.kind == WaitingKind::Checks)
        .expect("checks waiting");
    assert_eq!(waiting.since, None);

    let mut passed = pr.clone();
    passed.checks = checks(&[("ok", CheckOutcome::Passed)]);
    assert!(
        !run_row(&passed, &Marks::new())
            .waiting
            .iter()
            .any(|w| w.kind == WaitingKind::Checks)
    );
}

#[test]
fn auto_merge_waits_while_people_or_checks_are_not_cleared() {
    let mut pr = ready_base();
    pr.auto_merge = true;
    let row = run_row(&pr, &Marks::new());
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::AutoMerge);

    let mut checks_running = mine("p");
    checks_running.auto_merge = true;
    checks_running.review_decision = Some(ReviewDecision::Approved);
    checks_running.checks = checks(&[("ci", CheckOutcome::Running)]);
    let row = run_row(&checks_running, &Marks::new());
    assert_eq!(
        row.waiting.iter().map(|w| w.kind).collect::<Vec<_>>(),
        vec![WaitingKind::Checks, WaitingKind::AutoMerge]
    );

    let mut review_wanted = mine("p");
    review_wanted.auto_merge = true;
    review_wanted.review_requests.push(asked(reviewer("ben")));
    let row = run_row(&review_wanted, &Marks::new());
    assert_eq!(
        row.waiting.iter().map(|w| w.kind).collect::<Vec<_>>(),
        vec![WaitingKind::Review, WaitingKind::AutoMerge]
    );

    let mut behind = ready_base();
    behind.merge_state = MergeState::Behind;
    behind.auto_merge = true;
    let row = run_row(&behind, &Marks::new());
    assert!(row.waiting.is_empty());

    let mut conflicting = ready_base();
    conflicting.auto_merge = true;
    conflicting.mergeable = Mergeable::Conflicting;
    let row = run_row(&conflicting, &Marks::new());
    assert!(row.waiting.is_empty());
}

#[test]
fn a_queued_pull_request_waits_only_for_the_queue() {
    let mut pr = mine("p");
    pr.queue = Some(QueuePosition {
        position: 2,
        entered_at: 900,
        estimated_seconds: None,
    });
    pr.review_requests.push(asked(reviewer("ben")));
    pr.checks = checks(&[("ci", CheckOutcome::Running)]);
    pr.auto_merge = true;

    let row = run_row(&pr, &Marks::new());

    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::Queue);
    assert_eq!(row.waiting[0].since, Some(900));
    assert_eq!(row.waiting[0].done, 2);
    assert_eq!(row.section, Some(Section::Merging));
}

#[test]
fn waits_for_checks_while_a_new_head_has_no_checks_yet() {
    for merge_state in [
        MergeState::Clean,
        MergeState::Unstable,
        MergeState::Behind,
        MergeState::Blocked,
    ] {
        let mut pr = ready_base();
        pr.merge_state = merge_state;
        pr.checks = no_checks();
        pr.observed.head_since = Some(1000);
        pr.observed.awaits_checks = true;

        let row = run_row(&pr, &Marks::new());

        assert!(!has_ask(&row, AskKind::Ready), "{merge_state:?}");
        assert!(!has_ask(&row, AskKind::Behind), "{merge_state:?}");
        assert!(!has_ask(&row, AskKind::Blocked), "{merge_state:?}");
        assert_eq!(row.section, Some(Section::Waiting), "{merge_state:?}");
        assert_eq!(row.waiting.len(), 1, "{merge_state:?}");
        let waiting = &row.waiting[0];
        assert_eq!(waiting.kind, WaitingKind::Checks, "{merge_state:?}");
        assert_eq!(waiting.done, 0, "{merge_state:?}");
        assert_eq!(waiting.total, 0, "{merge_state:?}");
        assert_eq!(waiting.since, Some(1000), "{merge_state:?}");
        assert!(waiting.reviewers.is_empty(), "{merge_state:?}");
    }
}
