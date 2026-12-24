use std::collections::BTreeMap;

use super::*;

fn stats_of(pr: &PullRequest) -> Stats {
    run_detail(pr, &Bodies::default()).stats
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
    assert_eq!(stats.threads, 3);
    assert_eq!(stats.threads_resolved, 1);
    assert_eq!(stats.oldest_open_thread_at, Some(100));

    pr.threads[0].is_resolved = true;
    pr.threads[1].is_resolved = true;
    let stats = stats_of(&pr);
    assert_eq!(stats.oldest_open_thread_at, None);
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
fn first_review_seconds_skips_bots_the_author_and_unsubmitted_reviews() {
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

    pr.events.clear();
    assert_eq!(stats_of(&pr).first_review_seconds, Some(100));

    pr.reviews.clear();
    assert_eq!(stats_of(&pr).first_review_seconds, None);
}

#[test]
fn last_activity_at_is_the_latest_of_anything_and_at_least_opened() {
    let mut pr = mine("p");
    pr.opened_at = 100;
    assert_eq!(stats_of(&pr).last_activity_at, 100);

    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 200)]));
    assert_eq!(stats_of(&pr).last_activity_at, 200);

    pr.comments.push(comment("g1", "ben", 250));
    assert_eq!(stats_of(&pr).last_activity_at, 250);

    pr.reviews
        .push(review("r1", "ben", ReviewState::Commented, 300));
    assert_eq!(stats_of(&pr).last_activity_at, 300);

    pr.events.push(event(EventKind::Committed, "ada", 400));
    assert_eq!(stats_of(&pr).last_activity_at, 400);

    pr.opened_at = 900;
    assert_eq!(stats_of(&pr).last_activity_at, 900);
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
