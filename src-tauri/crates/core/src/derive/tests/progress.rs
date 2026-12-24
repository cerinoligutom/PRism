use super::*;

#[test]
fn a_standing_change_request_is_an_ask_until_they_are_asked_again() {
    let mut pr = mine("p");
    pr.reviews.push(summary(
        review("r1", "ben", ReviewState::ChangesRequested, 200),
        "fix this",
    ));
    pr.events.push(event(EventKind::Committed, "ada", 150));
    pr.events.push(event(EventKind::Committed, "ada", 250));
    pr.events.push(event(EventKind::Committed, "ada", 350));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ChangesRequested);
    assert_eq!(ask.key, "changes:r1");
    assert_eq!(ask.person, Some(person("ben")));
    assert_eq!(ask.at, 200);
    assert_eq!(ask.excerpt.as_deref(), Some("fix this"));
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1#r1");
    assert_eq!(ask.comment.as_deref(), Some("r1"));
    assert_eq!(ask.count, 2);
    assert!(ask.is_new);
    assert_eq!(row.section, Some(Section::NeedsAction));
    assert_eq!(row.status, Status::ChangesRequested);
    assert_eq!(row.status_since, 200);

    pr.review_requests.push(asked(reviewer("ben")));
    let row = run_row(&pr, &Marks::new());
    assert!(!has_ask(&row, AskKind::ChangesRequested));
    assert_eq!(row.status, Status::InReview);
    assert!(row.waiting.iter().any(|w| w.kind == WaitingKind::Review));
}

#[test]
fn a_bot_change_request_stops_standing_when_the_bot_is_asked_again() {
    let mut pr = mine("p");
    let mut bot_review = review("r1", "dependabot", ReviewState::ChangesRequested, 200);
    bot_review.author = Some(bot("dependabot"));
    pr.reviews.push(bot_review);
    assert!(has_ask(
        &run_row(&pr, &Marks::new()),
        AskKind::ChangesRequested
    ));

    pr.review_requests.push(asked(Reviewer {
        kind: ReviewerKind::Bot,
        name: "dependabot".into(),
        avatar_url: None,
    }));
    assert!(!has_ask(
        &run_row(&pr, &Marks::new()),
        AskKind::ChangesRequested
    ));
}

#[test]
fn every_standing_change_request_is_its_own_ask() {
    let mut pr = mine("p");
    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    pr.reviews
        .push(review("r2", "ada", ReviewState::ChangesRequested, 300));
    let row = run_row(&pr, &Marks::new());
    let changes: Vec<&Ask> = row
        .asks
        .iter()
        .filter(|ask| ask.kind == AskKind::ChangesRequested)
        .collect();
    assert_eq!(changes.len(), 2);
}

#[test]
fn a_commented_review_does_not_change_an_opinion() {
    let mut pr = mine("p");
    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    pr.reviews.push(summary(
        review("r2", "ben", ReviewState::Commented, 300),
        "still thinking",
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ChangesRequested);
    assert_eq!(ask.key, "changes:r1");
    assert_eq!(ask.at, 200);

    pr.reviews
        .push(review("r3", "ben", ReviewState::Dismissed, 400));
    let row = run_row(&pr, &Marks::new());
    assert!(!has_ask(&row, AskKind::ChangesRequested));
}

#[test]
fn a_reviewer_asked_again_after_requesting_changes_from_the_reviewers_side() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(reviewer(YOU)));
    pr.reviews
        .push(review("r1", YOU, ReviewState::ChangesRequested, 200));
    pr.events.push(event(EventKind::Committed, "ada", 300));
    pr.events.push(event(EventKind::Committed, "ada", 350));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ReviewAgain);
    assert_eq!(ask.key, "review:1000");
    assert_eq!(ask.count, 2);
    assert_eq!(row.section, Some(Section::NeedsReview));
    assert_eq!(row.status, Status::InReview);
    assert!(!row.waiting.iter().any(|w| w.kind == WaitingKind::Author));

    pr.review_requests.clear();
    let row = run_row(&pr, &Marks::new());
    assert!(!has_ask(&row, AskKind::ReviewAgain));
    assert!(
        row.waiting
            .iter()
            .any(|w| w.kind == WaitingKind::Author && w.since == Some(200))
    );
    assert_eq!(row.status, Status::ChangesRequested);
    assert_eq!(row.section, None);
}

#[test]
fn failed_checks_are_an_ask_with_names_and_counts() {
    let mut pr = mine("p");
    let mut failed = checks(&[
        ("build", CheckOutcome::Failed),
        ("lint", CheckOutcome::ActionRequired),
        ("deploy", CheckOutcome::Cancelled),
        ("test", CheckOutcome::Passed),
        ("queued", CheckOutcome::Queued),
    ]);
    failed.runs[0].finished_at = Some(120);
    failed.runs[1].finished_at = Some(180);
    failed.runs[2].finished_at = None;
    failed.runs[3].finished_at = Some(999);
    pr.checks = failed;
    pr.updated_at = 777;

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ChecksFailed);
    assert_eq!(ask.key, "checks:sha-1");
    assert_eq!(ask.count, 3);
    assert_eq!(ask.names, vec!["build", "lint", "deploy"]);
    assert_eq!(ask.at, 180);
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1/checks");
    assert_eq!(ask.person, None);
    assert_eq!(ask.comment, None);
    assert_eq!(ask.excerpt, None);
    assert_eq!(row.section, Some(Section::NeedsAction));

    for run in &mut pr.checks.runs[..3] {
        run.finished_at = None;
    }
    let row = run_row(&pr, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::ChecksFailed).at, 777);
}

#[test]
fn checks_that_are_not_failing_have_no_ask() {
    for (run_name, outcome) in [
        ("passed", CheckOutcome::Passed),
        ("running", CheckOutcome::Running),
        ("queued", CheckOutcome::Queued),
        ("skipped", CheckOutcome::Skipped),
    ] {
        let mut pr = mine("p");
        pr.checks = checks(&[(run_name, outcome)]);
        assert!(
            !has_ask(&run_row(&pr, &Marks::new()), AskKind::ChecksFailed),
            "{run_name}"
        );
    }
    let mut pr = mine("p");
    pr.checks = no_checks();
    assert!(!has_ask(
        &run_row(&pr, &Marks::new()),
        AskKind::ChecksFailed
    ));
}

#[test]
fn conflicts_are_an_ask_since_when_observed_or_updated() {
    let mut pr = mine("p");
    pr.mergeable = Mergeable::Conflicting;
    pr.observed.conflicting_since = Some(500);

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Conflicts);
    assert_eq!(ask.key, "conflicts:sha-1");
    assert_eq!(ask.at, 500);
    assert_eq!(ask.url, pr.url);
    assert_eq!(ask.count, 1);
    assert_eq!(ask.names, Vec::<String>::new());
    assert!(row.has_conflicts);

    pr.observed.conflicting_since = None;
    pr.updated_at = 777;
    assert_eq!(
        ask_of(&run_row(&pr, &Marks::new()), AskKind::Conflicts).at,
        777
    );
}

#[test]
fn mergeable_without_conflicts_has_no_conflicts_ask() {
    for mergeable in [Mergeable::Yes, Mergeable::Unknown] {
        let mut pr = mine("p");
        pr.mergeable = mergeable;
        let row = run_row(&pr, &Marks::new());
        assert!(!has_ask(&row, AskKind::Conflicts));
        assert!(!row.has_conflicts);
    }
}

#[test]
fn an_unsubmitted_review_is_an_ask() {
    let mut pr = mine("p");
    pr.reviews.push(summary(
        review("u1", YOU, ReviewState::Unsubmitted, 400),
        "draft body",
    ));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::UnsubmittedReview);
    assert_eq!(ask.key, "unsubmitted:u1");
    assert_eq!(ask.at, 400);
    assert_eq!(ask.comment.as_deref(), Some("u1"));
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1/files");
    assert_eq!(ask.person, None);
    assert_eq!(ask.excerpt, None);
    assert_eq!(ask.count, 1);
    assert_eq!(row.section, Some(Section::NeedsAction));

    for state in [
        ReviewState::Approved,
        ReviewState::ChangesRequested,
        ReviewState::Commented,
        ReviewState::Dismissed,
    ] {
        let mut other = mine("p");
        other.reviews.push(review("u1", YOU, state, 400));
        assert!(!has_ask(
            &run_row(&other, &Marks::new()),
            AskKind::UnsubmittedReview
        ));
    }

    let mut someone_else = mine("p");
    someone_else
        .reviews
        .push(review("u1", "ben", ReviewState::Unsubmitted, 400));
    assert!(!has_ask(
        &run_row(&someone_else, &Marks::new()),
        AskKind::UnsubmittedReview
    ));

    let mut on_theirs = theirs("p");
    on_theirs
        .reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 400));
    assert!(has_ask(
        &run_row(&on_theirs, &Marks::new()),
        AskKind::UnsubmittedReview
    ));

    pr.is_draft = true;
    let draft = run_row(&pr, &Marks::new());
    assert!(!has_ask(&draft, AskKind::UnsubmittedReview));
    assert_eq!(draft.section, Some(Section::Drafts));
}

#[test]
fn behind_is_an_ask_when_everything_else_is_clear() {
    let mut pr = ready_base();
    pr.merge_state = MergeState::Behind;
    pr.updated_at = 777;

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Behind);
    assert_eq!(ask.key, "behind:sha-1");
    assert_eq!(ask.at, 777);
    assert_eq!(ask.url, pr.url);
    assert_eq!(ask.count, 1);
    assert_eq!(row.section, Some(Section::NeedsAction));
    assert!(row.waiting.is_empty());
}

#[test]
fn cleared_by_people_needs_no_standing_change_and_the_decision() {
    let cases = [
        (Some(ReviewDecision::Approved), false, false, true),
        (None, true, false, true),
        (None, true, true, false),
        (Some(ReviewDecision::ReviewRequired), true, false, false),
        (Some(ReviewDecision::ChangesRequested), true, false, false),
    ];
    for (decision, no_requests, standing, expected) in cases {
        let mut pr = ready_base();
        pr.review_decision = decision;
        if !no_requests {
            pr.review_requests.push(asked(reviewer("ben")));
        }
        if standing {
            pr.reviews
                .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
        }
        let row = run_row(&pr, &Marks::new());
        assert_eq!(has_ask(&row, AskKind::Ready), expected, "{decision:?}");
        if expected {
            assert_eq!(row.section, Some(Section::ReadyToMerge));
        }
    }
}

#[test]
fn cleared_by_checks_accepts_none_or_passed_only() {
    for (runs, expected) in [
        (vec![], true),
        (vec![("ok", CheckOutcome::Passed)], true),
        (vec![("slow", CheckOutcome::Running)], false),
        (vec![("bad", CheckOutcome::Failed)], false),
    ] {
        let mut pr = ready_base();
        pr.checks = if runs.is_empty() {
            no_checks()
        } else {
            checks(&runs)
        };
        let row = run_row(&pr, &Marks::new());
        assert_eq!(has_ask(&row, AskKind::Ready), expected);
    }
}

#[test]
fn cleared_by_git_needs_mergeable_yes() {
    for (mergeable, expected) in [
        (Mergeable::Yes, true),
        (Mergeable::Conflicting, false),
        (Mergeable::Unknown, false),
    ] {
        let mut pr = ready_base();
        pr.mergeable = mergeable;
        let row = run_row(&pr, &Marks::new());
        assert_eq!(has_ask(&row, AskKind::Ready), expected, "{mergeable:?}");
    }
}

#[test]
fn a_ready_ask_names_approvers_and_uses_the_latest_approval() {
    let mut pr = ready_base();
    pr.opened_at = 100;
    pr.review_decision = Some(ReviewDecision::Approved);
    pr.checks = checks(&[("ci", CheckOutcome::Passed)]);
    pr.checks.runs[0].finished_at = Some(500);
    pr.events.push(event(EventKind::MarkedReady, "ada", 400));
    pr.reviews
        .push(review("cara-review", "cara", ReviewState::Approved, 200));
    pr.reviews
        .push(review("ada-review", "ada", ReviewState::Approved, 400));
    pr.reviews.push(summary(
        review("ben-review", "ben", ReviewState::Approved, 700),
        "lgtm",
    ));
    pr.reviews
        .push(review("eve-review", "eve", ReviewState::Dismissed, 800));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Ready);
    assert_eq!(ask.key, "ready:sha-1");
    assert_eq!(ask.names, vec!["cara", "ada", "ben"]);
    assert_eq!(ask.person, Some(person("ben")));
    assert_eq!(ask.comment.as_deref(), Some("ben-review"));
    assert_eq!(ask.excerpt.as_deref(), Some("lgtm"));
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1#ben-review");
    assert_eq!(ask.at, 700);
    assert_eq!(ask.count, 1);
    assert_eq!(row.section, Some(Section::ReadyToMerge));
}

#[test]
fn a_ready_ask_at_is_the_latest_of_its_parts() {
    let mut pr = ready_base();
    pr.opened_at = 100;
    pr.review_decision = Some(ReviewDecision::Approved);
    pr.checks = checks(&[("ci", CheckOutcome::Passed)]);
    pr.checks.runs[0].finished_at = Some(500);
    pr.events.push(event(EventKind::MarkedReady, "ada", 400));
    pr.reviews
        .push(review("ben-review", "ben", ReviewState::Approved, 200));
    assert_eq!(ask_of(&run_row(&pr, &Marks::new()), AskKind::Ready).at, 500);

    pr.events.push(event(EventKind::MarkedReady, "ada", 600));
    assert_eq!(ask_of(&run_row(&pr, &Marks::new()), AskKind::Ready).at, 600);

    pr.reviews
        .push(review("cara-review", "cara", ReviewState::Approved, 700));
    assert_eq!(ask_of(&run_row(&pr, &Marks::new()), AskKind::Ready).at, 700);

    let mut fresh = ready_base();
    fresh.opened_at = 900;
    fresh.checks = no_checks();
    fresh.review_decision = None;
    assert_eq!(
        ask_of(&run_row(&fresh, &Marks::new()), AskKind::Ready).at,
        900
    );
}

#[test]
fn a_ready_ask_without_approvals_uses_the_pull_request_url() {
    let mut pr = ready_base();
    pr.review_decision = None;
    pr.checks = no_checks();
    pr.opened_at = 100;
    pr.updated_at = 100;

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Ready);
    assert!(ask.names.is_empty());
    assert_eq!(ask.person, None);
    assert_eq!(ask.comment, None);
    assert_eq!(ask.excerpt, None);
    assert_eq!(ask.url, pr.url);
    assert_eq!(ask.at, 100);
}

#[test]
fn approvals_in_the_same_second_keep_their_review_order() {
    let mut pr = ready_base();
    pr.review_decision = Some(ReviewDecision::Approved);
    pr.reviews
        .push(review("ben-review", "ben", ReviewState::Approved, 300));
    pr.reviews
        .push(review("cara-review", "cara", ReviewState::Approved, 300));

    let ask = ask_of(&run_row(&pr, &Marks::new()), AskKind::Ready).clone();
    assert_eq!(ask.names, vec!["ben", "cara"]);
    assert_eq!(ask.person, Some(person("cara")));
    assert_eq!(ask.comment.as_deref(), Some("cara-review"));
    assert_eq!(ask.excerpt, None);
}

#[test]
fn blocked_asks_when_threads_are_open_or_only_you_can_merge() {
    let mut pr = ready_base();
    pr.merge_state = MergeState::Blocked;
    pr.updated_at = 777;
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    pr.threads
        .push(thread("t2", vec![comment("c2", "ben", 110)]));
    let mut resolved = thread("t3", vec![comment("c3", "ben", 120)]);
    resolved.is_resolved = true;
    pr.threads.push(resolved);

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Blocked);
    assert_eq!(ask.key, "blocked:sha-1");
    assert_eq!(ask.at, 777);
    assert_eq!(ask.count, 2);
    assert_eq!(row.section, Some(Section::NeedsAction));
    assert!(row.waiting.is_empty());

    let mut no_threads = ready_base();
    no_threads.merge_state = MergeState::Blocked;
    no_threads.viewer_can_merge = true;
    no_threads.auto_merge = false;
    let row = run_row(&no_threads, &Marks::new());
    let ask = ask_of(&row, AskKind::Blocked);
    assert_eq!(ask.count, 0);
}

#[test]
fn blocked_waits_for_auto_merge_or_a_maintainer_when_it_can() {
    let mut auto = ready_base();
    auto.merge_state = MergeState::Blocked;
    auto.auto_merge = true;
    auto.viewer_can_merge = true;
    let row = run_row(&auto, &Marks::new());
    assert!(!has_ask(&row, AskKind::Blocked));
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::AutoMerge);

    let mut maintainer = ready_base();
    maintainer.merge_state = MergeState::Blocked;
    maintainer.auto_merge = false;
    maintainer.viewer_can_merge = false;
    let row = run_row(&maintainer, &Marks::new());
    assert!(!has_ask(&row, AskKind::Blocked));
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::Maintainer);

    let mut auto_without_merge = auto.clone();
    auto_without_merge.viewer_can_merge = false;
    let row = run_row(&auto_without_merge, &Marks::new());
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::AutoMerge);

    let mut open_with_auto = auto.clone();
    open_with_auto
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    let row = run_row(&open_with_auto, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::Blocked).count, 1);
    assert!(row.waiting.is_empty());
}

#[test]
fn clean_and_unstable_are_ready_or_wait_for_auto_merge_or_a_maintainer() {
    for state in [MergeState::Clean, MergeState::Unstable] {
        let mut pr = ready_base();
        pr.merge_state = state;
        let row = run_row(&pr, &Marks::new());
        assert!(has_ask(&row, AskKind::Ready));
        assert!(row.waiting.is_empty());

        let mut auto = pr.clone();
        auto.auto_merge = true;
        let row = run_row(&auto, &Marks::new());
        assert!(!has_ask(&row, AskKind::Ready));
        assert_eq!(row.waiting.len(), 1);
        assert_eq!(row.waiting[0].kind, WaitingKind::AutoMerge);

        let mut maintainer = pr.clone();
        maintainer.viewer_can_merge = false;
        let row = run_row(&maintainer, &Marks::new());
        assert!(!has_ask(&row, AskKind::Ready));
        assert_eq!(row.waiting.len(), 1);
        assert_eq!(row.waiting[0].kind, WaitingKind::Maintainer);
    }
}

#[test]
fn dirty_and_unknown_merge_states_do_nothing() {
    for state in [MergeState::Dirty, MergeState::Unknown] {
        let mut pr = ready_base();
        pr.merge_state = state;
        let row = run_row(&pr, &Marks::new());
        assert!(row.asks.is_empty());
        assert!(row.waiting.is_empty());
        assert_eq!(row.section, Some(Section::Waiting));
    }
}

#[test]
fn behind_blocked_and_ready_need_all_three_clearances() {
    for (merge_state, kind) in [
        (MergeState::Behind, AskKind::Behind),
        (MergeState::Blocked, AskKind::Blocked),
        (MergeState::Clean, AskKind::Ready),
    ] {
        let mut not_checks = ready_base();
        not_checks.merge_state = merge_state;
        not_checks.checks = checks(&[("ci", CheckOutcome::Running)]);
        assert!(!has_ask(&run_row(&not_checks, &Marks::new()), kind));

        let mut not_people = ready_base();
        not_people.merge_state = merge_state;
        not_people.review_decision = Some(ReviewDecision::ReviewRequired);
        assert!(!has_ask(&run_row(&not_people, &Marks::new()), kind));

        let mut not_git = ready_base();
        not_git.merge_state = merge_state;
        not_git.mergeable = Mergeable::Conflicting;
        assert!(!has_ask(&run_row(&not_git, &Marks::new()), kind));

        let mut cleared = ready_base();
        cleared.merge_state = merge_state;
        assert!(has_ask(&run_row(&cleared, &Marks::new()), kind));
    }
}
