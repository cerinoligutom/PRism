use std::collections::BTreeMap;

use super::*;

#[test]
fn detail_builds_the_same_row_as_the_list() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            mention(comment("c2", "ben", 200)),
        ],
    ));
    pr.comments.push(comment("g1", "ben", 300));
    pr.reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 400));
    pr.checks = checks(&[("ci", CheckOutcome::Failed)]);
    pr.events.push(event(EventKind::Committed, "ada", 500));
    let bodies = Bodies {
        description: "<p>Hello</p>".into(),
        comments: BTreeMap::new(),
        hunks: BTreeMap::new(),
    };

    let expected = run_row(&pr, &Marks::new());
    let result = run_detail(&pr, &bodies);

    assert_eq!(result.row, expected);
    assert_eq!(result.description, "<p>Hello</p>");
    assert_eq!(result.fetched_at, 9000);
    assert_eq!(result.checks, pr.checks.runs);
    assert_eq!(result.events, pr.events);
}

#[test]
fn detail_threads_are_ordered_and_carry_their_ask_hunk_and_url() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t_needs",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    ));
    pr.threads[0].is_outdated = true;
    pr.threads[0].resolved_by = Some(person("ben"));
    pr.threads[0].path = "src/needs.rs".into();
    pr.threads[0].line = Some(7);
    pr.threads
        .push(thread("t_open_old", vec![comment("c3", YOU, 150)]));
    pr.threads
        .push(thread("t_open_new", vec![comment("c4", YOU, 250)]));
    let mut resolved_new = thread("t_res_new", vec![comment("c5", "ben", 400)]);
    resolved_new.is_resolved = true;
    pr.threads.push(resolved_new);
    let mut resolved_old = thread("t_res_old", vec![comment("c6", "ben", 300)]);
    resolved_old.is_resolved = true;
    pr.threads.push(resolved_old);
    pr.observed.resolved.insert("t_res_new".into(), 400);
    pr.observed.resolved.insert("t_res_old".into(), 300);
    pr.threads[0].comments[0].excerpt = "ignored".into();
    pr.threads[0].comments[1] = text(pr.threads[0].comments[1].clone(), "a < b & \"c\" > d");

    let mut bodies = Bodies::default();
    bodies.comments.insert("c1".into(), "<p>rich</p>".into());
    bodies.hunks.insert("t_needs".into(), "@@ -1 +1 @@".into());

    let result = run_detail(&pr, &bodies);

    let ids: Vec<&str> = result
        .threads
        .iter()
        .map(|thread| thread.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "t_needs",
            "t_open_old",
            "t_open_new",
            "t_res_new",
            "t_res_old"
        ]
    );
    let needs = &result.threads[0];
    assert_eq!(needs.state, ThreadState::NeedsYou);
    assert_eq!(needs.ask.as_deref(), Some("thread:t_needs:c2"));
    assert_eq!(needs.url, "https://github.com/acme/web/pull/1#c1");
    assert_eq!(needs.path, "src/needs.rs");
    assert_eq!(needs.line, Some(7));
    assert!(needs.is_outdated);
    assert_eq!(needs.resolved_by, Some(person("ben")));
    assert_eq!(needs.hunk, "@@ -1 +1 @@");
    assert_eq!(needs.comments.len(), 2);
    assert_eq!(needs.comments[0].html, "<p>rich</p>");
    assert_eq!(
        needs.comments[1].html,
        "a &lt; b &amp; &quot;c&quot; &gt; d"
    );
    assert!(needs.comments.iter().all(|comment| comment.is_new));

    let open = &result.threads[1];
    assert_eq!(open.state, ThreadState::Open);
    assert_eq!(open.ask, None);
    assert_eq!(open.hunk, "");
    assert_eq!(open.url, "https://github.com/acme/web/pull/1#c3");

    let resolved = &result.threads[3];
    assert_eq!(resolved.state, ThreadState::Resolved);
    assert_eq!(resolved.ask, None);
}

#[test]
fn open_threads_start_with_the_one_opened_first() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("second", vec![comment("c1", YOU, 200)]));
    pr.threads.push(thread(
        "first",
        vec![comment("c2", YOU, 100), comment("c3", YOU, 250)],
    ));
    pr.threads
        .push(thread("third", vec![comment("c4", YOU, 300)]));

    let result = run_detail(&pr, &Bodies::default());

    let ids: Vec<&str> = result
        .threads
        .iter()
        .map(|thread| thread.id.as_str())
        .collect();
    assert_eq!(ids, vec!["first", "second", "third"]);
}

#[test]
fn detail_stream_is_oldest_first_and_leaves_out_empty_commented_and_unsubmitted() {
    let mut pr = mine("p");
    pr.comments.push(comment("g1", "ben", 100));
    pr.comments.push(comment("g2", "ben", 300));
    pr.reviews
        .push(review("r_empty", "ben", ReviewState::Commented, 150));
    pr.reviews.push(summary(
        review("r_summary", "ben", ReviewState::Commented, 200),
        "a & b",
    ));
    pr.reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 250));
    pr.reviews.push(summary(
        review("r_changes", "ben", ReviewState::ChangesRequested, 350),
        "please fix",
    ));
    pr.reviews
        .push(review("r_approved", "ben", ReviewState::Approved, 400));
    pr.reviews
        .push(review("r_dismissed", "ben", ReviewState::Dismissed, 450));

    let mut bodies = Bodies::default();
    bodies.comments.insert("g1".into(), "<p>g1</p>".into());

    let result = run_detail(&pr, &bodies);

    let ids: Vec<&str> = result
        .stream
        .iter()
        .map(|entry| entry.comment.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "g1",
            "r_summary",
            "g2",
            "r_changes",
            "r_approved",
            "r_dismissed"
        ]
    );
    assert_eq!(result.stream[0].kind, StreamKind::Comment);
    assert_eq!(result.stream[0].review, None);
    assert_eq!(result.stream[0].comment.html, "<p>g1</p>");
    assert_eq!(
        result.stream[0].comment.url,
        "https://github.com/acme/web/pull/1#g1"
    );
    assert_eq!(result.stream[1].kind, StreamKind::Review);
    assert_eq!(result.stream[1].review, Some(ReviewState::Commented));
    assert_eq!(result.stream[1].comment.html, "a &amp; b");
    assert_eq!(result.stream[3].review, Some(ReviewState::ChangesRequested));
    assert_eq!(result.stream[4].review, Some(ReviewState::Approved));
    assert_eq!(result.stream[5].review, Some(ReviewState::Dismissed));
    assert!(result.stream[0].comment.is_new);
    assert!(result.stream[1].comment.is_new);
    assert!(result.stream[2].comment.is_new);
    assert!(result.stream[3..].iter().all(|entry| !entry.comment.is_new));
}

#[test]
fn detail_comment_is_new_uses_relevance_and_the_seen_watermark() {
    let mut pr = mine("p");
    pr.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    ));
    let result = run_detail_with(&pr, &Bodies::default(), &Marks::new());
    assert!(
        result.threads[0]
            .comments
            .iter()
            .all(|comment| comment.is_new)
    );

    let result = run_detail_with(&pr, &Bodies::default(), &seen("thread:t1:c1"));
    assert!(!result.threads[0].comments[0].is_new);
    assert!(result.threads[0].comments[1].is_new);

    let result = run_detail_with(&pr, &Bodies::default(), &seen("thread:t1:c2"));
    assert!(
        result.threads[0]
            .comments
            .iter()
            .all(|comment| !comment.is_new)
    );

    let mut theirs_pr = theirs("p");
    theirs_pr.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            mention(comment("c2", "ben", 200)),
            comment("c3", "ben", 300),
        ],
    ));
    let result = run_detail_with(&theirs_pr, &Bodies::default(), &Marks::new());
    let flags: Vec<bool> = result.threads[0]
        .comments
        .iter()
        .map(|comment| comment.is_new)
        .collect();
    assert_eq!(flags, vec![false, true, false]);

    let mut stream_pr = mine("p");
    stream_pr.comments.push(comment("g1", "ben", 100));
    stream_pr.comments.push(comment("g2", "ben", 200));
    let result = run_detail_with(&stream_pr, &Bodies::default(), &seen("stream:g1"));
    let flags: Vec<bool> = result
        .stream
        .iter()
        .map(|entry| entry.comment.is_new)
        .collect();
    assert_eq!(flags, vec![false, true]);

    let mut follow_pr = theirs("p");
    follow_pr.comments.push(comment("mine", YOU, 100));
    follow_pr.comments.push(comment("g1", "ben", 200));
    follow_pr.comments.push(comment("g2", "ben", 300));
    let result = run_detail_with(&follow_pr, &Bodies::default(), &seen("stream:g1"));
    let flags: Vec<bool> = result
        .stream
        .iter()
        .map(|entry| entry.comment.is_new)
        .collect();
    assert_eq!(flags, vec![false, false, true]);
}

#[test]
fn detail_stream_does_not_include_the_description() {
    let mut pr = theirs("p");
    pr.description = Description {
        excerpt: "hi @you".into(),
        mentions_you: true,
        you_reacted: false,
    };
    let bodies = Bodies {
        description: "<p>hi @you</p>".into(),
        ..Bodies::default()
    };

    let result = run_detail(&pr, &bodies);

    assert!(result.stream.is_empty());
    assert_eq!(result.description, "<p>hi @you</p>");
    assert_eq!(result.row.asks[0].kind, AskKind::Mention);
}

#[test]
fn detail_comments_are_not_new_when_the_signal_is_off() {
    let mut pr = mine("p");
    pr.threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    let marks = Marks::new();

    let result = run_detail_with_signals(&pr, &Bodies::default(), &marks, &no_signals());
    assert!(has_ask(&result.row, AskKind::Thread));
    assert!(!result.threads[0].comments[0].is_new);
}

#[test]
fn a_mentioning_review_in_the_stream_can_be_new() {
    let mut pr = theirs("p");
    pr.reviews.push(summary(
        mention_review(review("r1", "ben", ReviewState::Approved, 200)),
        "please look",
    ));

    let result = run_detail(&pr, &Bodies::default());

    assert_eq!(result.row.asks[0].kind, AskKind::Mention);
    assert_eq!(result.stream.len(), 1);
    assert_eq!(result.stream[0].review, Some(ReviewState::Approved));
    assert!(result.stream[0].comment.is_new);
}
