use std::collections::BTreeMap;

use super::*;

fn stats_of(pr: &PullRequest) -> Stats {
    run_detail(pr, &Bodies::default()).stats
}

fn bot_comment(id: &str, login: &str, at: Timestamp) -> Comment {
    let mut comment = comment(id, login, at);
    comment.author = Some(bot(login));
    comment
}

fn bot_review(id: &str, login: &str, state: ReviewState, at: Timestamp) -> Review {
    let mut review = review(id, login, state, at);
    review.author = Some(bot(login));
    review
}

#[test]
fn counts_and_thread_totals() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 150)],
    ));
    pr.threads.push(thread(
        "t2",
        vec![comment("c3", "cara", 300), comment("c4", "ben", 320)],
    ));
    let mut resolved = thread("t3", vec![comment("c5", "dan", 400)]);
    resolved.is_resolved = true;
    pr.threads.push(resolved);
    pr.comments.push(comment("g1", "ben", 200));
    pr.comments.push(comment("g2", "cara", 250));
    pr.reviews.push(summary(
        review("r1", "ben", ReviewState::Commented, 500),
        "a summary",
    ));
    pr.reviews
        .push(review("r2", "ben", ReviewState::Commented, 510));
    pr.reviews
        .push(review("r3", "ben", ReviewState::Approved, 520));
    pr.reviews.push(summary(
        review("r4", "ben", ReviewState::Unsubmitted, 530),
        "draft",
    ));

    let stats = stats_of(&pr);

    assert_eq!(stats.thread_comments, 5);
    assert_eq!(stats.general_comments, 2);
    assert_eq!(stats.review_summaries, 1);
    assert_eq!(stats.reviews, 3);
    assert_eq!(stats.approvals, 1);
    assert_eq!(stats.change_requests, 0);
    assert_eq!(stats.threads, 3);
    assert_eq!(stats.threads_resolved, 1);
    assert_eq!(stats.oldest_open_thread_at, Some(100));
    assert_eq!(stats.bot_comments, 0);

    pr.threads[0].is_resolved = true;
    pr.threads[1].is_resolved = true;
    let stats = stats_of(&pr);
    assert_eq!(stats.oldest_open_thread_at, None);
}

#[test]
fn bots_are_counted_separately_and_deleted_accounts_count_as_people() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            bot_comment("c2", "dependabot", 110),
            deleted(comment("c3", "ghost", 120)),
        ],
    ));
    pr.comments.push(comment("g1", "cara", 130));
    pr.comments.push(bot_comment("g2", "dependabot", 140));
    pr.comments.push(deleted(comment("g3", "ghost", 150)));
    pr.reviews.push(summary(
        deleted_review(review("r1", "ghost", ReviewState::Approved, 200)),
        "summary",
    ));
    pr.reviews.push(summary(
        bot_review("r2", "dependabot", ReviewState::Approved, 210),
        "bump",
    ));
    pr.reviews
        .push(bot_review("r3", "dependabot", ReviewState::Approved, 220));
    pr.reviews
        .push(review("r4", "dan", ReviewState::Approved, 230));
    pr.reviews.push(summary(
        review("r5", "dan", ReviewState::Commented, 240),
        "notes",
    ));
    pr.reviews
        .push(review("r6", "dan", ReviewState::Unsubmitted, 250));
    pr.reviews.push(summary(
        bot_review("r7", "dependabot", ReviewState::Unsubmitted, 260),
        "draft",
    ));

    let stats = stats_of(&pr);

    assert_eq!(stats.thread_comments, 2);
    assert_eq!(stats.general_comments, 2);
    assert_eq!(stats.review_summaries, 2);
    assert_eq!(stats.reviews, 3);
    assert_eq!(stats.bot_comments, 3);
    assert_eq!(
        stats
            .participants
            .iter()
            .map(|person| person.login.as_str())
            .collect::<Vec<_>>(),
        vec!["dan", "ben", "cara"]
    );
}

#[test]
fn participants_count_comments_and_substantial_reviews_without_bots() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            comment("c2", "ben", 110),
            comment("c3", "cara", 120),
        ],
    ));
    pr.comments.push(comment("g1", "ben", 130));
    let mut bot_comment = comment("g2", "dependabot", 140);
    bot_comment.author = Some(bot("dependabot"));
    pr.comments.push(bot_comment);
    pr.comments.push(deleted(comment("g3", "ghost", 150)));
    pr.comments.push(comment("g4", "CARA", 160));

    pr.reviews
        .push(review("r1", "dan", ReviewState::Approved, 200));
    pr.reviews.push(summary(
        review("r2", "dan", ReviewState::Commented, 210),
        "reply",
    ));
    pr.reviews
        .push(review("r3", "eve", ReviewState::Commented, 220));
    pr.reviews
        .push(review("r4", "cara", ReviewState::Approved, 230));
    let mut bot_review = review("r5", "dependabot", ReviewState::Approved, 240);
    bot_review.author = Some(bot("dependabot"));
    pr.reviews.push(bot_review);
    pr.reviews.push(deleted_review(review(
        "r6",
        "ghost",
        ReviewState::Approved,
        250,
    )));
    pr.reviews.push(summary(
        review("r7", "frank", ReviewState::Unsubmitted, 260),
        "draft",
    ));

    let stats = stats_of(&pr);
    let logins: Vec<&str> = stats
        .participants
        .iter()
        .map(|person| person.login.as_str())
        .collect();
    assert_eq!(logins, vec!["ben", "cara", "dan"]);
    assert_eq!(stats.participants[0].login, "ben");
    assert_eq!(stats.participants[1].login, "cara");
}

#[test]
fn response_seconds_is_the_lower_median_of_thread_response_times() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "cara", 130)],
    ));
    pr.threads.push(thread(
        "t2",
        vec![comment("c3", "ben", 100), comment("c4", "cara", 110)],
    ));
    pr.threads.push(thread(
        "t3",
        vec![comment("c5", "ben", 100), comment("c6", "cara", 200)],
    ));
    pr.threads.push(thread(
        "t4",
        vec![
            comment("c7", "ben", 100),
            comment("c8", "ben", 120),
            comment("c9", "cara", 140),
        ],
    ));

    let stats = stats_of(&pr);

    assert_eq!(stats.response_seconds, Some(30));
}

#[test]
fn response_seconds_handles_odd_medians_and_no_answers() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "cara", 110)],
    ));
    pr.threads.push(thread(
        "t2",
        vec![comment("c3", "ben", 100), comment("c4", "cara", 150)],
    ));
    pr.threads.push(thread(
        "t3",
        vec![comment("c5", "ben", 100), comment("c6", "cara", 210)],
    ));
    assert_eq!(stats_of(&pr).response_seconds, Some(50));

    let mut unanswered = mine("p");
    unanswered.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    ));
    assert_eq!(stats_of(&unanswered).response_seconds, None);

    let mut deleted_pr = mine("p");
    deleted_pr.threads.push(thread(
        "t1",
        vec![
            deleted(comment("c1", "ghost", 100)),
            comment("c2", "ben", 130),
        ],
    ));
    assert_eq!(stats_of(&deleted_pr).response_seconds, Some(30));
}

#[test]
fn response_seconds_ignores_bots_and_threads_started_by_bots() {
    let mut bot_started = mine("p");
    bot_started.threads.push(thread(
        "t1",
        vec![
            bot_comment("c1", "dependabot", 100),
            comment("c2", "ben", 130),
        ],
    ));
    assert_eq!(stats_of(&bot_started).response_seconds, None);

    let mut mixed = mine("p");
    mixed.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            bot_comment("c2", "dependabot", 110),
            comment("c3", "ben", 120),
            comment("c4", "cara", 150),
        ],
    ));
    assert_eq!(stats_of(&mixed).response_seconds, Some(50));
}

#[test]
fn verdicts_count_every_submitted_review_by_a_person() {
    let mut pr = mine("p");
    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 100));
    pr.reviews
        .push(review("r2", "ben", ReviewState::ChangesRequested, 110));
    pr.reviews
        .push(review("r3", "ben", ReviewState::Approved, 120));
    pr.reviews
        .push(review("r4", "cara", ReviewState::Dismissed, 130));
    pr.reviews
        .push(bot_review("r5", "dependabot", ReviewState::Approved, 140));

    let stats = stats_of(&pr);

    assert_eq!(
        (stats.reviews, stats.approvals, stats.change_requests),
        (4, 1, 2)
    );
}

#[test]
fn the_first_review_skips_bots_the_author_and_unsubmitted_reviews() {
    let mut pr = theirs("p");
    pr.opened_at = 100;
    let mut bot_review = review("r1", "dependabot", ReviewState::Approved, 150);
    bot_review.author = Some(bot("dependabot"));
    pr.reviews.push(bot_review);
    pr.reviews
        .push(review("r2", "ada", ReviewState::Approved, 160));
    pr.reviews.push(deleted_review(review(
        "r3",
        "ghost",
        ReviewState::Approved,
        170,
    )));
    pr.reviews
        .push(review("r4", YOU, ReviewState::Unsubmitted, 180));
    pr.reviews
        .push(review("r5", "ben", ReviewState::Commented, 200));
    pr.events.push(event(EventKind::MarkedReady, "ada", 120));
    pr.events.push(event(EventKind::MarkedReady, "ada", 190));
    pr.events.push(event(EventKind::MarkedReady, "ada", 250));

    assert_eq!(stats_of(&pr).first_review_seconds, Some(10));
    assert_eq!(stats_of(&pr).first_review_by, Some(person("ben")));

    pr.events.clear();
    assert_eq!(stats_of(&pr).first_review_seconds, Some(100));

    pr.reviews.clear();
    assert_eq!(stats_of(&pr).first_review_seconds, None);
    assert_eq!(stats_of(&pr).first_review_by, None);
}

#[test]
fn last_comment_at_prefers_people_then_falls_back_to_bots() {
    let mut pr = mine("p");
    pr.opened_at = 100;
    assert_eq!(stats_of(&pr).last_comment_at, None);

    pr.comments.push(bot_comment("g1", "dependabot", 200));
    assert_eq!(stats_of(&pr).last_comment_at, Some(200));

    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 150)]));
    assert_eq!(stats_of(&pr).last_comment_at, Some(150));

    pr.comments.push(bot_comment("g2", "dependabot", 300));
    pr.events.push(event(EventKind::Committed, "ada", 400));
    assert_eq!(stats_of(&pr).last_comment_at, Some(150));

    pr.comments.push(deleted(comment("g3", "ghost", 250)));
    assert_eq!(stats_of(&pr).last_comment_at, Some(250));

    pr.reviews.push(summary(
        review("r1", "ben", ReviewState::Commented, 260),
        "ok",
    ));
    assert_eq!(stats_of(&pr).last_comment_at, Some(260));

    pr.reviews
        .push(review("r2", "ben", ReviewState::Unsubmitted, 900));
    assert_eq!(stats_of(&pr).last_comment_at, Some(260));
}

#[test]
fn stats_ignore_bodies() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    let bodies = Bodies {
        description: "description".into(),
        comments: BTreeMap::from([("c1".to_owned(), "<p>rich</p>".to_owned())]),
        hunks: BTreeMap::new(),
    };
    assert_eq!(
        run_detail(&pr, &bodies).stats,
        run_detail(&pr, &Bodies::default()).stats
    );
}
