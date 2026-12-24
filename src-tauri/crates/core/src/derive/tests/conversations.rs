use super::*;

fn bot_comment(id: &str, login: &str, at: Timestamp) -> Comment {
    let mut comment = comment(id, login, at);
    comment.author = Some(bot(login));
    comment
}

#[test]
fn a_thread_you_replied_to_last_needs_nothing() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", YOU, 200)],
    ));

    let row = run_row(&pr, &Marks::new());

    assert!(row.asks.is_empty());
    assert_eq!(row.threads.needs_you, 0);
    assert_eq!(row.threads.open, 1);
}

#[test]
fn a_reaction_to_the_last_entry_handles_the_whole_conversation() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), react(comment("c2", "ben", 200))],
    ));
    pr.comments.push(react(comment("g1", "ben", 300)));

    let row = run_row(&pr, &Marks::new());

    assert!(row.asks.is_empty());
}

#[test]
fn a_reaction_to_an_earlier_entry_leaves_something_newer() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![react(comment("c1", "ben", 100)), comment("c2", "ben", 200)],
    ));
    pr.comments.push(react(comment("g1", "ben", 100)));
    pr.comments.push(comment("g2", "ben", 200));

    let row = run_row(&pr, &Marks::new());

    let thread_ask = ask_of(&row, AskKind::Thread);
    assert_eq!(thread_ask.key, "thread:t1:c2");
    assert_eq!(thread_ask.count, 1);
    let stream_ask = ask_of(&row, AskKind::Comment);
    assert_eq!(stream_ask.key, "stream:g2");
    assert_eq!(stream_ask.count, 1);
}

#[test]
fn marked_done_handles_entries_up_to_that_one_and_a_new_comment_brings_it_back() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    pr.comments.push(comment("g1", "ben", 100));
    let marks = marks_with(&[
        (
            "thread:t1:c1",
            Mark {
                seen: false,
                done: true,
            },
        ),
        (
            "stream:g1",
            Mark {
                seen: false,
                done: true,
            },
        ),
    ]);

    let before = run_row(&pr, &marks);
    assert!(before.asks.is_empty());

    pr.threads[0].comments.push(comment("c2", "ben", 200));
    pr.comments.push(comment("g2", "ben", 200));
    let after = run_row(&pr, &marks);

    let thread_ask = ask_of(&after, AskKind::Thread);
    assert_eq!(thread_ask.key, "thread:t1:c2");
    assert_eq!(thread_ask.count, 1);
    let stream_ask = ask_of(&after, AskKind::Comment);
    assert_eq!(stream_ask.key, "stream:g2");
    assert_eq!(stream_ask.count, 1);
}

#[test]
fn seen_without_done_clears_the_dot_but_not_the_ask() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    let marks = seen("thread:t1:c1");

    let row = run_row(&pr, &marks);

    let ask = ask_of(&row, AskKind::Thread);
    assert!(!ask.is_new);
    assert!(!row.is_new);
}

#[test]
fn a_seen_follow_up_disappears() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(comment("c2", "ben", 200));

    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:c2");
    assert!(ask.is_new);

    let row = run_row(&pr, &seen("stream:c2"));
    assert!(row.asks.is_empty());
}

#[test]
fn bots_count_in_threads() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![bot_comment("c1", "dependabot", 100)]));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Thread);
    assert_eq!(ask.key, "thread:t1:c1");
    assert_eq!(ask.count, 1);

    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("mine", YOU, 50),
            bot_comment("c1", "dependabot", 100),
        ],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Reply);
    assert_eq!(ask.key, "thread:t1:c1");
    assert_eq!(ask.count, 1);
}

#[test]
fn a_bot_in_a_thread_you_are_not_in_needs_a_mention() {
    let mut pr = theirs("p");
    pr.threads
        .push(thread("t1", vec![bot_comment("c1", "dependabot", 100)]));
    let row = run_row(&pr, &Marks::new());
    assert!(row.asks.is_empty());

    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![mention(bot_comment("c1", "dependabot", 100))],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "thread:t1:c1");
    assert_eq!(ask.count, 1);
}

#[test]
fn a_bot_in_the_stream_of_your_pull_request_needs_a_mention() {
    let mut pr = mine("p");
    pr.comments.push(bot_comment("c1", "dependabot", 100));
    let row = run_row(&pr, &Marks::new());
    assert!(row.asks.is_empty());

    pr.comments.push(comment("c2", "ben", 200));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Comment);
    assert_eq!(ask.key, "stream:c2");
    assert_eq!(ask.count, 1);

    pr.comments
        .push(mention(bot_comment("c3", "dependabot", 300)));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "stream:c3");
    assert_eq!(ask.count, 2);
}

#[test]
fn a_bot_in_the_stream_of_someone_elses_pull_request_needs_a_mention() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(bot_comment("bot", "dependabot", 200));
    let row = run_row(&pr, &Marks::new());
    assert!(row.asks.is_empty());

    pr.comments
        .push(mention(bot_comment("bot2", "dependabot", 300)));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "stream:bot2");
    assert_eq!(ask.count, 1);
}

#[test]
fn a_mention_in_a_thread_you_are_not_in_still_needs_you() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            mention(comment("c2", "ben", 200)),
            comment("c3", "ben", 300),
        ],
    ));

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.count, 1);
    assert_eq!(ask.person, Some(person("ben")));
    assert_eq!(ask.at, 200);
    assert_eq!(ask.excerpt.as_deref(), Some("c2 by ben"));
    assert_eq!(ask.url, "https://github.com/acme/web/pull/1#c2");
    assert_eq!(ask.comment.as_deref(), Some("c2"));
    assert_eq!(ask.thread.as_deref(), Some("t1"));
    assert_eq!(ask.path.as_deref(), Some("src/lib.rs"));
    assert_eq!(ask.line, Some(12));
}

#[test]
fn a_thread_you_are_not_in_without_a_mention_is_not_an_ask() {
    let mut pr = theirs("p");
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    assert!(run_row(&pr, &Marks::new()).asks.is_empty());
}

#[test]
fn a_resolved_thread_without_a_later_comment_is_handled() {
    let mut pr = mine("p");
    let mut t = thread("t1", vec![comment("c1", "ben", 100)]);
    t.is_resolved = true;
    pr.threads.push(t);
    pr.observed.resolved.insert("t1".into(), 100);
    assert!(!has_ask(&run_row(&pr, &Marks::new()), AskKind::Thread));

    pr.observed.resolved.clear();
    assert!(!has_ask(&run_row(&pr, &Marks::new()), AskKind::Thread));
}

#[test]
fn a_resolved_thread_with_a_later_comment_needs_you_again() {
    let mut pr = mine("p");
    let mut t = thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    );
    t.is_resolved = true;
    pr.threads.push(t);
    pr.observed.resolved.insert("t1".into(), 100);

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Thread);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.count, 1);
}

#[test]
fn your_approval_clears_earlier_threads_only_on_someone_elses_pull_request() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("v1", YOU, 50), comment("r1", "ben", 200)],
    ));
    pr.threads.push(thread(
        "t2",
        vec![comment("v2", YOU, 50), comment("r2", "ben", 200)],
    ));
    assert!(has_ask(&run_row(&pr, &Marks::new()), AskKind::Reply));

    pr.reviews
        .push(review("rev", YOU, ReviewState::Approved, 250));
    let row = run_row(&pr, &Marks::new());
    assert!(row.asks.is_empty());

    let mut own = mine("p");
    own.threads
        .push(thread("t1", vec![comment("r1", "ben", 200)]));
    own.reviews
        .push(review("rev", YOU, ReviewState::Approved, 250));
    assert!(has_ask(&run_row(&own, &Marks::new()), AskKind::Thread));
}

#[test]
fn an_empty_commented_review_does_not_clear_threads() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("v1", YOU, 50), comment("r1", "ben", 200)],
    ));
    pr.threads.push(thread(
        "t2",
        vec![comment("v2", YOU, 50), comment("r2", "ben", 200)],
    ));
    pr.reviews
        .push(review("rev", YOU, ReviewState::Commented, 250));

    let row = run_row(&pr, &Marks::new());

    let replies: Vec<&Ask> = row
        .asks
        .iter()
        .filter(|ask| ask.kind == AskKind::Reply)
        .collect();
    assert_eq!(replies.len(), 2);
}

#[test]
fn deliberate_reviews_clear_earlier_threads_and_stream_entries() {
    let cases = [
        ("approved", ReviewState::Approved, ""),
        ("changes", ReviewState::ChangesRequested, ""),
        ("dismissed", ReviewState::Dismissed, ""),
        ("commented", ReviewState::Commented, "a summary"),
    ];
    for (name, state, excerpt) in cases {
        let mut pr = theirs("p");
        pr.threads.push(thread(
            "t1",
            vec![comment("v1", YOU, 50), comment("r1", "ben", 200)],
        ));
        pr.comments.push(comment("g1", "ben", 200));
        pr.reviews
            .push(summary(review("rev", YOU, state, 250), excerpt));

        let row = run_row(&pr, &Marks::new());

        assert!(row.asks.is_empty(), "{name}");
    }
}

#[test]
fn the_latest_deliberate_review_sets_what_it_clears() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("v1", YOU, 50),
            comment("r1", "ben", 200),
            comment("r2", "ben", 280),
        ],
    ));
    pr.reviews
        .push(review("rev1", YOU, ReviewState::Approved, 250));
    pr.reviews.push(summary(
        review("rev2", YOU, ReviewState::Commented, 300),
        "later",
    ));

    let row = run_row(&pr, &Marks::new());

    assert!(!has_ask(&row, AskKind::Reply));
}

#[test]
fn a_follow_up_after_an_empty_commented_review_still_appears() {
    let mut pr = theirs("p");
    pr.threads.push(thread("t1", vec![comment("v1", YOU, 50)]));
    pr.comments.push(comment("g1", "ben", 200));
    pr.comments.push(comment("g2", "ben", 300));
    pr.reviews
        .push(review("rev", YOU, ReviewState::Commented, 250));

    let row = run_row(&pr, &Marks::new());

    let follow = ask_of(&row, AskKind::FollowUp);
    assert_eq!(follow.key, "stream:g2");
    assert_eq!(follow.count, 1);
}

#[test]
fn your_approval_clears_earlier_stream_entries_even_on_your_pull_request() {
    let mut pr = mine("p");
    pr.comments.push(comment("c1", "ben", 100));
    pr.reviews
        .push(review("rev", YOU, ReviewState::Approved, 200));

    let row = run_row(&pr, &Marks::new());

    assert!(!has_ask(&row, AskKind::Comment));
}

#[test]
fn the_description_mentioning_you_is_a_stream_entry() {
    let mut pr = theirs("p");
    pr.description = Description {
        excerpt: "hi @you".into(),
        mentions_you: true,
        you_reacted: false,
    };

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, format!("stream:{}", pr.id));
    assert_eq!(ask.comment, None);
    assert_eq!(ask.person, Some(person("ada")));
    assert_eq!(ask.at, 1000);
    assert_eq!(ask.excerpt.as_deref(), Some("hi @you"));
    assert_eq!(ask.url, pr.url);
}

#[test]
fn the_description_is_not_counted_as_a_comment() {
    let mut pr = theirs("p");
    pr.description = Description {
        excerpt: "hi @you".into(),
        mentions_you: true,
        you_reacted: false,
    };
    let row = run_row(&pr, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::Mention).count, 1);

    pr.comments.push(mention(comment("c1", "ada", 2000)));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "stream:c1");
    assert_eq!(ask.count, 1);

    pr.comments.push(mention(comment("c2", "ada", 3000)));
    let row = run_row(&pr, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::Mention).count, 2);
}

#[test]
fn a_description_without_a_mention_or_by_you_is_not_an_ask() {
    let mut pr = theirs("p");
    pr.description = Description::default();
    assert!(run_row(&pr, &Marks::new()).asks.is_empty());

    let mut own = mine("p");
    own.description = Description {
        excerpt: "hi @you".into(),
        mentions_you: true,
        you_reacted: false,
    };
    assert!(run_row(&own, &Marks::new()).asks.is_empty());
}

#[test]
fn a_deleted_author_is_someone_else() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![deleted(comment("c1", "ghost", 100))]));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Thread);
    assert_eq!(ask.person, None);
    assert_eq!(ask.comment.as_deref(), Some("c1"));

    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(deleted(comment("c2", "ghost", 200)));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:c2");
    assert_eq!(ask.person, None);
}

#[test]
fn two_entries_in_the_same_second_keep_the_order_they_were_written() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ada", 100)],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Thread);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.person, Some(person("ada")));

    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            comment("c2", YOU, 100),
            comment("c3", "ben", 100),
        ],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Reply);
    assert_eq!(ask.key, "thread:t1:c3");
    assert_eq!(ask.count, 1);

    let mut pr = mine("p");
    pr.comments.push(comment("g1", "ben", 100));
    pr.comments.push(comment("g2", "ada", 100));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Comment);
    assert_eq!(ask.key, "stream:g2");
    assert_eq!(ask.person, Some(person("ada")));

    let mut pr = mine("p");
    pr.comments.push(comment("g1", "ben", 100));
    pr.reviews.push(summary(
        review("r1", "ada", ReviewState::Commented, 100),
        "a summary",
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Comment);
    assert_eq!(ask.key, "stream:r1");
    assert_eq!(ask.person, Some(person("ada")));
}

#[test]
fn an_approval_at_the_same_second_as_a_reply_clears_it() {
    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("v1", YOU, 50), comment("r1", "ben", 200)],
    ));
    pr.reviews
        .push(review("rev", YOU, ReviewState::Approved, 200));

    assert!(!has_ask(&run_row(&pr, &Marks::new()), AskKind::Reply));
}

#[test]
fn thread_asks_count_relevant_entries_and_name_the_latest() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![
            mention(comment("c1", "ben", 100)),
            comment("c2", "ben", 200),
        ],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Thread);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.count, 2);

    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            mention(comment("c2", "ben", 200)),
        ],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.count, 2);

    let mut pr = theirs("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("v1", YOU, 50),
            comment("c1", "ben", 100),
            comment("c2", "ben", 200),
        ],
    ));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::Reply);
    assert_eq!(ask.key, "thread:t1:c2");
    assert_eq!(ask.count, 2);
}

#[test]
fn an_empty_excerpt_is_none() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![text(comment("c1", "ben", 100), "")]));
    let row = run_row(&pr, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::Thread).excerpt, None);

    pr.comments.push(text(comment("g1", "ben", 200), ""));
    let row = run_row(&pr, &Marks::new());
    assert_eq!(ask_of(&row, AskKind::Comment).excerpt, None);
}

#[test]
fn a_follow_up_appears_after_you_join_through_a_thread_or_review() {
    let mut pr = theirs("p");
    pr.threads.push(thread("t1", vec![comment("v1", YOU, 100)]));
    pr.comments.push(comment("g1", "ben", 200));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:g1");
    assert_eq!(ask.count, 1);

    let mut pr = theirs("p");
    pr.reviews
        .push(review("r1", YOU, ReviewState::Commented, 100));
    pr.comments.push(comment("g1", "ben", 200));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:g1");
}

#[test]
fn a_follow_up_needs_you_to_be_taking_part() {
    let mut pr = theirs("p");
    pr.comments.push(comment("g1", "ben", 200));
    assert!(run_row(&pr, &Marks::new()).asks.is_empty());
}

#[test]
fn a_follow_up_is_about_the_latest_unhandled_non_bot_entry() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(comment("g1", "ben", 200));
    pr.comments.push(bot_comment("b1", "dependabot", 250));
    pr.comments.push(comment("g2", "ada", 300));
    pr.comments.push(bot_comment("b2", "dependabot", 400));

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:g2");
    assert_eq!(ask.count, 2);
    assert_eq!(ask.person, Some(person("ada")));
    assert_eq!(ask.at, 300);
}

#[test]
fn a_follow_up_returns_after_it_is_seen_when_something_newer_arrives() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(comment("g1", "ben", 200));
    pr.comments.push(comment("g2", "ada", 300));
    let marks = seen("stream:g2");

    assert!(run_row(&pr, &marks).asks.is_empty());

    pr.comments.push(comment("g3", "ben", 400));
    let row = run_row(&pr, &marks);
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:g3");
    assert_eq!(ask.count, 1);
}

#[test]
fn a_follow_up_is_written_after_the_last_time_you_took_part() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 200));
    pr.comments.push(comment("g1", "ben", 200));
    assert!(run_row(&pr, &Marks::new()).asks.is_empty());

    pr.comments.push(comment("g2", "ben", 201));
    let row = run_row(&pr, &Marks::new());
    let ask = ask_of(&row, AskKind::FollowUp);
    assert_eq!(ask.key, "stream:g2");
}

#[test]
fn a_mention_beats_a_follow_up_and_only_mentions_count() {
    let mut pr = theirs("p");
    pr.comments.push(comment("mine", YOU, 100));
    pr.comments.push(mention(comment("g1", "ben", 200)));
    pr.comments.push(comment("g2", "ada", 300));

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "stream:g1");
    assert_eq!(ask.count, 1);
    assert_eq!(ask.at, 200);
}

#[test]
fn stream_includes_commented_summaries_and_mentioning_opinion_reviews() {
    let mut pr = theirs("p");
    pr.reviews.push(summary(
        review("a1", "ben", ReviewState::Approved, 100),
        "no mention",
    ));
    pr.reviews.push(summary(
        mention_review(review("a2", "ben", ReviewState::ChangesRequested, 200)),
        "please look",
    ));
    pr.reviews.push(summary(
        mention_review(review("a3", "ben", ReviewState::Dismissed, 300)),
        "dismissed note",
    ));
    pr.reviews.push(summary(
        mention_review(review("a4", "ben", ReviewState::Commented, 400)),
        "replied",
    ));
    pr.reviews.push(mention_review(review(
        "a5",
        "ben",
        ReviewState::Approved,
        500,
    )));

    let row = run_row(&pr, &Marks::new());

    let ask = ask_of(&row, AskKind::Mention);
    assert_eq!(ask.key, "stream:a4");
    assert_eq!(ask.count, 3);
    assert_eq!(ask.at, 400);
    assert_eq!(ask.excerpt.as_deref(), Some("replied"));
}
