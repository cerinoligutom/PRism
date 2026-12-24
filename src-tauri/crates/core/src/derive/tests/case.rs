use super::*;

#[test]
fn logins_are_compared_without_case_for_identity_and_requests() {
    let viewer = Viewer {
        login: "AdA".into(),
        teams: vec!["Acme/Platform".into()],
    };
    let signals = all_signals();
    let marks = Marks::new();

    let mut authored = pull_request("p", "ADA");
    authored.assignees.push(person("ada"));
    authored.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 50), comment("c2", "ADa", 100)],
    ));
    let row = run_row_with(
        1,
        &authored,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(row.is_yours);
    assert!(row.lists.authored);
    assert!(row.lists.assigned);
    assert!(!has_ask(&row, AskKind::Thread));

    let mut requested = pull_request("q", "ben");
    requested.review_requests.push(asked(reviewer("ADA")));
    requested
        .events
        .push(review_requested("ada", reviewer("Ada"), 400));
    let row = run_row_with(
        1,
        &requested,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    let ask = ask_of(&row, AskKind::ReviewRequested);
    assert_eq!(ask.key, "review:400");
    assert!(row.lists.review_requested);
    assert!(row.lists.involved);
    let pending = row
        .reviewers
        .iter()
        .find(|state| state.progress == ReviewerProgress::Pending)
        .expect("pending reviewer");
    assert!(pending.is_you);

    let mut reviewed = requested.clone();
    reviewed
        .reviews
        .push(review("r1", "ADA", ReviewState::Commented, 450));
    let row = run_row_with(
        1,
        &reviewed,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    assert!(has_ask(&row, AskKind::ReviewAgain));
    assert_eq!(
        row.reviewers
            .iter()
            .filter(|state| state.reviewer.name.eq_ignore_ascii_case("ada"))
            .count(),
        1
    );
}

#[test]
fn logins_are_compared_without_case_for_opinions_and_team_reviews() {
    let mut pr = mine("p");
    pr.opened_at = 100;
    pr.updated_at = 100;
    pr.reviews
        .push(review("r1", "BEN", ReviewState::ChangesRequested, 200));
    assert!(has_ask(
        &run_row(&pr, &Marks::new()),
        AskKind::ChangesRequested
    ));

    pr.review_requests.push(asked(reviewer("ben")));
    pr.events
        .push(review_requested("ada", reviewer("Ben"), 400));
    let row = run_row(&pr, &Marks::new());
    assert!(!has_ask(&row, AskKind::ChangesRequested));
    assert_eq!(row.status_since, 400);

    let mut combined = mine("p");
    combined
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 200));
    combined
        .reviews
        .push(review("r2", "BEN", ReviewState::Approved, 300));
    combined.review_decision = Some(ReviewDecision::Approved);
    combined.merge_state = MergeState::Clean;
    let row = run_row(&combined, &Marks::new());
    let ready = ask_of(&row, AskKind::Ready);
    assert_eq!(ready.names, vec!["BEN"]);

    let viewer = Viewer {
        login: YOU.into(),
        teams: vec!["Acme/Platform".into()],
    };
    let signals = all_signals();
    let marks = Marks::new();
    let mut team_pr = theirs("p");
    team_pr.review_requests.push(asked(team("acme/platform")));
    team_pr
        .events
        .push(review_requested("ada", team("ACME/PLATFORM"), 500));
    let found = Found {
        team_review: true,
        ..Found::default()
    };
    let row = run_row_with(1, &team_pr, &viewer, &signals, found, None, &marks);
    let ask = ask_of(&row, AskKind::TeamReview);
    assert_eq!(ask.names, vec!["acme/platform"]);
    assert_eq!(ask.key, "team-review:500");
}
