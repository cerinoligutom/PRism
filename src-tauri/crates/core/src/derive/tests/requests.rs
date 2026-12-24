use super::*;

#[test]
fn review_requests_use_the_latest_event_for_you_and_committed_commits() {
    let mut pr = theirs("p");
    pr.opened_at = 100;
    pr.review_requests.push(asked(reviewer(YOU)));
    pr.events.push(review_requested("ada", reviewer(YOU), 300));
    pr.events.push(review_requested("ada", reviewer(YOU), 500));
    pr.events
        .push(review_requested("ada", reviewer("ben"), 600));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ReviewRequested);
    assert_eq!(ask.key, "review:500");
    assert_eq!(ask.at, 500);
    assert_eq!(ask.person, Some(person("ada")));
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1/files");
    assert_eq!(ask.count, 1);
    assert_eq!(row.section, Some(Section::NeedsReview));

    pr.events.clear();
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::ReviewRequested);
    assert_eq!(ask.key, "review:100");
    assert_eq!(ask.at, 100);
    assert_eq!(ask.person, None);

    let mut again = pr.clone();
    again.events.clear();
    again
        .reviews
        .push(review("old", YOU, ReviewState::Commented, 400));
    again
        .reviews
        .push(review("new", YOU, ReviewState::Approved, 500));
    again.events.push(event(EventKind::Committed, "ada", 450));
    again.events.push(event(EventKind::Committed, "ada", 550));
    again.events.push(event(EventKind::Committed, "ada", 650));
    let row = run_row(&again, &Marks::new());
    let ask = ask_of(&row, AskKind::ReviewAgain);
    assert_eq!(ask.key, "review:100");
    assert_eq!(ask.count, 2);
    assert_eq!(row.section, Some(Section::NeedsReview));
}

#[test]
fn no_review_request_means_no_review_requested_or_again_ask() {
    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", YOU, ReviewState::Approved, 200));
    let row = run_row(&pr, &Marks::new());
    assert!(!has_ask(&row, AskKind::ReviewRequested));
    assert!(!has_ask(&row, AskKind::ReviewAgain));
}

#[test]
fn team_review_lists_your_teams_and_uses_their_latest_request() {
    let mut pr = theirs("p");
    pr.opened_at = 100;
    pr.review_requests.push(asked(team("acme/platform")));
    pr.review_requests.push(asked(team("acme/other")));
    pr.events
        .push(review_requested("ada", team("acme/platform"), 400));
    pr.events
        .push(review_requested("ada", team("acme/other"), 500));
    let found = Found {
        team_review: true,
        ..Found::default()
    };

    let row = with_found(&pr, found);
    let ask = ask_of(&row, AskKind::TeamReview);
    assert_eq!(ask.key, "team-review:400");
    assert_eq!(ask.at, 400);
    assert_eq!(ask.person, Some(person("ada")));
    assert_eq!(ask.names, vec!["acme/platform"]);
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1/files");
    assert_eq!(row.section, Some(Section::TeamReview));

    let no_teams = Viewer {
        login: YOU.into(),
        teams: Vec::new(),
    };
    let row = run_row_with(
        1,
        &pr,
        &no_teams,
        &all_signals(),
        found,
        None,
        &Marks::new(),
    );
    let ask = ask_of(&row, AskKind::TeamReview);
    assert_eq!(ask.names, vec!["acme/platform", "acme/other"]);
    assert_eq!(ask.key, "team-review:500");
    assert_eq!(ask.at, 500);
}

#[test]
fn team_review_needs_found_team_review_and_no_direct_ask() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(team("acme/platform")));

    let row = with_found(&pr, Found::default());
    assert!(!has_ask(&row, AskKind::TeamReview));

    let found = Found {
        team_review: true,
        ..Found::default()
    };
    let row = with_found(&pr, found);
    assert!(has_ask(&row, AskKind::TeamReview));

    pr.review_requests.push(asked(reviewer(YOU)));
    let row = with_found(&pr, found);
    assert!(!has_ask(&row, AskKind::TeamReview));

    let mut person_only = theirs("p");
    person_only.review_requests.push(asked(reviewer("ben")));
    let row = with_found(&person_only, found);
    assert!(!has_ask(&row, AskKind::TeamReview));

    let mut no_event = theirs("p");
    no_event.opened_at = 100;
    no_event.review_requests.push(asked(team("acme/platform")));
    let row = with_found(&no_event, found);
    let ask = ask_of(&row, AskKind::TeamReview);
    assert_eq!(ask.key, "team-review:100");
    assert_eq!(ask.at, 100);
    assert_eq!(ask.person, None);
}

#[test]
fn team_review_for_a_hidden_reviewer_has_no_names() {
    let mut pr = theirs("p");
    pr.opened_at = 100;
    pr.review_requests.push(asked(Reviewer {
        kind: ReviewerKind::Hidden,
        name: String::new(),
        avatar_url: None,
    }));
    let found = Found {
        team_review: true,
        ..Found::default()
    };

    let row = find_row_team(&pr, found, &all_signals());

    let ask = ask_of(&row, AskKind::TeamReview);
    assert!(ask.names.is_empty());
    assert_eq!(ask.key, "team-review:100");
    assert_eq!(ask.at, 100);
    assert_eq!(ask.person, None);
}

fn find_row_team(pr: &PullRequest, found: Found, signals: &Signals) -> Row {
    let viewer = viewer();
    let marks = Marks::new();
    run_row_with(1, pr, &viewer, signals, found, None, &marks)
}

#[test]
fn team_review_respects_the_signal() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(team("acme/platform")));
    let found = Found {
        team_review: true,
        ..Found::default()
    };

    let row = find_row_team(&pr, found, &Signals::default());
    let ask = ask_of(&row, AskKind::TeamReview);
    assert!(!ask.is_new);
    assert!(!row.is_new);

    let row = find_row_team(&pr, found, &all_signals());
    assert!(ask_of(&row, AskKind::TeamReview).is_new);
}

#[test]
fn your_change_request_waits_for_the_author_only_when_you_are_not_asked_again() {
    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", YOU, ReviewState::ChangesRequested, 200));

    let row = run_row(&pr, &Marks::new());
    assert_eq!(row.waiting.len(), 1);
    assert_eq!(row.waiting[0].kind, WaitingKind::Author);
    assert_eq!(row.waiting[0].since, Some(200));

    pr.reviews
        .push(review("r2", YOU, ReviewState::Approved, 300));
    let row = run_row(&pr, &Marks::new());
    assert!(!row.waiting.iter().any(|w| w.kind == WaitingKind::Author));

    let mut asked_again = theirs("p");
    asked_again
        .reviews
        .push(review("r1", YOU, ReviewState::ChangesRequested, 200));
    asked_again.review_requests.push(asked(reviewer(YOU)));
    let row = run_row(&asked_again, &Marks::new());
    assert!(!row.waiting.iter().any(|w| w.kind == WaitingKind::Author));
}
