use super::*;

#[test]
fn reviewers_are_pending_requests_then_everyone_else_who_reviewed() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(reviewer("you")));
    pr.review_requests.push(asked(team("acme/platform")));
    pr.events
        .push(review_requested("ada", reviewer("you"), 150));
    pr.events
        .push(review_requested("ada", reviewer("you"), 120));
    pr.reviews
        .push(review("r1", "ada", ReviewState::Approved, 100));
    pr.reviews
        .push(review("r2", "you", ReviewState::Approved, 120));
    pr.reviews
        .push(review("r3", "ben", ReviewState::ChangesRequested, 200));
    pr.reviews
        .push(review("r4", "cara", ReviewState::Approved, 300));
    pr.reviews.push(summary(
        review("r5", "dave", ReviewState::Commented, 400),
        "hello",
    ));
    pr.reviews
        .push(review("r6", "eve", ReviewState::Dismissed, 500));
    pr.reviews.push(summary(
        review("r7", "ben", ReviewState::Commented, 600),
        "reply",
    ));
    pr.reviews.push(deleted_review(review(
        "r8",
        "ghost",
        ReviewState::Approved,
        700,
    )));

    let row = run_row(&pr, &Marks::new());
    let summary: Vec<(String, ReviewerProgress, Option<Timestamp>, bool)> = row
        .reviewers
        .iter()
        .map(|state| {
            (
                state.reviewer.name.clone(),
                state.progress,
                state.at,
                state.is_you,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (
                "ben".to_owned(),
                ReviewerProgress::ChangesRequested,
                Some(200),
                false
            ),
            (
                "cara".to_owned(),
                ReviewerProgress::Approved,
                Some(300),
                false
            ),
            (
                "dave".to_owned(),
                ReviewerProgress::Commented,
                Some(400),
                false
            ),
            (
                "eve".to_owned(),
                ReviewerProgress::Dismissed,
                Some(500),
                false
            ),
            (
                "acme/platform".to_owned(),
                ReviewerProgress::Pending,
                None,
                false
            ),
            ("you".to_owned(), ReviewerProgress::Pending, Some(150), true),
        ]
    );
}

#[test]
fn reviewers_order_by_time_then_name_within_a_progress() {
    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", "zed", ReviewState::ChangesRequested, 200));
    pr.reviews
        .push(review("r2", "amy", ReviewState::ChangesRequested, 200));
    pr.reviews
        .push(review("r3", "ben", ReviewState::ChangesRequested, 100));
    pr.reviews
        .push(review("r4", "cara", ReviewState::ChangesRequested, 100));

    let row = run_row(&pr, &Marks::new());
    let names: Vec<&str> = row
        .reviewers
        .iter()
        .map(|state| state.reviewer.name.as_str())
        .collect();
    assert_eq!(names, vec!["ben", "cara", "amy", "zed"]);
}

#[test]
fn a_bot_reviewer_is_shown_as_a_bot() {
    let mut pr = theirs("p");
    pr.reviews.push(summary(
        review("r1", "dependabot", ReviewState::Commented, 100),
        "bump",
    ));
    pr.reviews[0].author = Some(bot("dependabot"));
    let row = run_row(&pr, &Marks::new());
    assert_eq!(row.reviewers.len(), 1);
    assert_eq!(row.reviewers[0].reviewer.kind, ReviewerKind::Bot);
    assert_eq!(row.reviewers[0].progress, ReviewerProgress::Commented);
    assert!(!row.reviewers[0].is_you);
}

#[test]
fn bots_go_after_people_even_when_they_have_reviewed() {
    let mut pr = theirs("p");
    pr.review_requests.push(asked(reviewer("you")));
    pr.reviews.push(summary(
        review("r1", "dependabot", ReviewState::Commented, 100),
        "bump",
    ));
    pr.reviews[0].author = Some(bot("dependabot"));
    let row = run_row(&pr, &Marks::new());
    let names: Vec<&str> = row
        .reviewers
        .iter()
        .map(|state| state.reviewer.name.as_str())
        .collect();
    assert_eq!(names, vec!["you", "dependabot"]);
    assert_eq!(row.reviewers[1].reviewer.kind, ReviewerKind::Bot);
}

#[test]
fn bots_keep_their_order_among_themselves() {
    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 300));
    pr.reviews.push(summary(
        review("r2", "dependabot", ReviewState::Commented, 100),
        "bump",
    ));
    pr.reviews[1].author = Some(bot("dependabot"));
    let mut approved = review("r3", "ci-bot", ReviewState::Approved, 200);
    approved.author = Some(bot("ci-bot"));
    pr.reviews.push(approved);
    let row = run_row(&pr, &Marks::new());
    let names: Vec<&str> = row
        .reviewers
        .iter()
        .map(|state| state.reviewer.name.as_str())
        .collect();
    assert_eq!(names, vec!["ben", "ci-bot", "dependabot"]);
}

#[test]
fn the_pull_request_author_is_left_out_of_reviewers() {
    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", "ADA", ReviewState::Approved, 100));
    let row = run_row(&pr, &Marks::new());
    assert!(row.reviewers.is_empty());
}

#[test]
fn a_deleted_review_author_is_left_out() {
    let mut pr = theirs("p");
    pr.reviews.push(deleted_review(review(
        "r1",
        "ghost",
        ReviewState::ChangesRequested,
        100,
    )));
    let row = run_row(&pr, &Marks::new());
    assert!(row.reviewers.is_empty());
    assert!(!has_ask(&row, AskKind::ChangesRequested));
}
