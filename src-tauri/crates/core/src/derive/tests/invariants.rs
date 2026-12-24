use std::collections::HashSet;

use super::*;

fn varied_pull_requests() -> Vec<PullRequest> {
    let mut cases = Vec::new();

    cases.push(mine("mine-default"));

    let mut draft = mine("mine-draft");
    draft.is_draft = true;
    cases.push(draft);

    let mut queued = mine("mine-queued");
    queued.queue = Some(QueuePosition {
        position: 1,
        entered_at: 100,
        estimated_seconds: None,
    });
    cases.push(queued);

    let mut ready = mine("mine-ready");
    ready.review_decision = Some(ReviewDecision::Approved);
    ready.merge_state = MergeState::Clean;
    ready
        .reviews
        .push(review("ready", "ben", ReviewState::Approved, 200));
    cases.push(ready);

    let mut changes = mine("mine-changes");
    changes
        .reviews
        .push(review("changes", "ben", ReviewState::ChangesRequested, 200));
    cases.push(changes);

    let mut failed = mine("mine-failed");
    failed.checks = checks(&[("ci", CheckOutcome::Failed)]);
    cases.push(failed);

    let mut conflicts = mine("mine-conflicts");
    conflicts.mergeable = Mergeable::Conflicting;
    cases.push(conflicts);

    let mut behind = mine("mine-behind");
    behind.review_decision = Some(ReviewDecision::Approved);
    behind.merge_state = MergeState::Behind;
    cases.push(behind);

    let mut blocked = mine("mine-blocked");
    blocked.review_decision = Some(ReviewDecision::Approved);
    blocked.merge_state = MergeState::Blocked;
    blocked
        .threads
        .push(thread("blocked-thread", vec![comment("c1", "ben", 100)]));
    cases.push(blocked);

    let mut unsubmitted = mine("mine-unsubmitted");
    unsubmitted
        .reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 100));
    cases.push(unsubmitted);

    let mut thread_ask = mine("mine-thread");
    thread_ask.threads.push(thread(
        "t1",
        vec![
            comment("c1", "ben", 100),
            mention(comment("c2", "ben", 200)),
        ],
    ));
    cases.push(thread_ask);

    let mut stream_ask = mine("mine-stream");
    stream_ask.comments.push(comment("g1", "ben", 100));
    cases.push(stream_ask);

    let mut draft_ask = mine("mine-draft-ask");
    draft_ask.is_draft = true;
    draft_ask
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    cases.push(draft_ask);

    let mut ready_ask = mine("mine-ready-ask");
    ready_ask.review_decision = Some(ReviewDecision::Approved);
    ready_ask.merge_state = MergeState::Clean;
    ready_ask
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    cases.push(ready_ask);

    let mut queued_with_ask = mine("mine-queued-ask");
    queued_with_ask.queue = Some(QueuePosition {
        position: 2,
        entered_at: 100,
        estimated_seconds: None,
    });
    queued_with_ask.checks = checks(&[("ci", CheckOutcome::Failed)]);
    queued_with_ask
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    cases.push(queued_with_ask);

    let mut counts = mine("mine-counts");
    counts.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    ));
    counts.threads.push(thread(
        "t2",
        vec![comment("c3", YOU, 100), comment("c4", "ben", 200)],
    ));
    let mut resolved = thread("t3", vec![comment("c5", "ben", 100)]);
    resolved.is_resolved = true;
    counts.threads.push(resolved);
    cases.push(counts);

    let mut auto = mine("mine-auto");
    auto.auto_merge = true;
    auto.review_decision = Some(ReviewDecision::Approved);
    auto.checks = checks(&[("ci", CheckOutcome::Running)]);
    cases.push(auto);

    let mut auto_waiting = mine("mine-auto-waiting");
    auto_waiting.auto_merge = true;
    auto_waiting.review_decision = Some(ReviewDecision::Approved);
    auto_waiting.merge_state = MergeState::Blocked;
    auto_waiting.viewer_can_merge = false;
    cases.push(auto_waiting);

    let mut requested = theirs("theirs-requested");
    requested.review_requests.push(asked(reviewer(YOU)));
    cases.push(requested);

    let mut again = theirs("theirs-again");
    again.review_requests.push(asked(reviewer(YOU)));
    again
        .reviews
        .push(review("r1", YOU, ReviewState::Commented, 50));
    cases.push(again);

    let mut theirs_unsubmitted = theirs("theirs-unsubmitted");
    theirs_unsubmitted
        .reviews
        .push(review("u1", YOU, ReviewState::Unsubmitted, 50));
    cases.push(theirs_unsubmitted);

    let mut theirs_mention = theirs("theirs-mention");
    theirs_mention
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    cases.push(theirs_mention);

    let mut theirs_follow = theirs("theirs-follow");
    theirs_follow.comments.push(comment("mine", YOU, 50));
    theirs_follow.comments.push(comment("g1", "ben", 100));
    cases.push(theirs_follow);

    let mut theirs_stream_mention = theirs("theirs-stream-mention");
    theirs_stream_mention
        .comments
        .push(mention(comment("g1", "ben", 100)));
    cases.push(theirs_stream_mention);

    let mut theirs_team = theirs("theirs-team");
    theirs_team
        .review_requests
        .push(asked(team("acme/platform")));
    cases.push(theirs_team);

    let mut theirs_team_reply = theirs("theirs-team-reply");
    theirs_team_reply
        .review_requests
        .push(asked(team("acme/platform")));
    theirs_team_reply
        .threads
        .push(thread("t1", vec![mention(comment("c1", "ben", 100))]));
    cases.push(theirs_team_reply);

    cases.push(theirs("theirs-plain"));

    let mut theirs_quiet = theirs("theirs-quiet");
    theirs_quiet.comments.push(comment("g1", "ben", 100));
    cases.push(theirs_quiet);

    let mut theirs_seen = theirs("theirs-seen");
    theirs_seen.comments.push(comment("mine", YOU, 50));
    theirs_seen.comments.push(comment("g1", "ben", 100));
    cases.push(theirs_seen);

    let mut bot_yours = pull_request("bot-yours", "dependabot");
    bot_yours.author = Some(bot("dependabot"));
    bot_yours.assignees.push(person(YOU));
    let mut bot_asked = bot_yours.clone();
    bot_asked.review_requests.push(asked(reviewer(YOU)));
    cases.push(bot_yours);
    cases.push(bot_asked);

    let mut closed = mine("closed");
    closed.state = State::Closed;
    closed
        .threads
        .push(thread("t1", vec![comment("c1", "ben", 100)]));
    cases.push(closed);

    let mut merged = theirs("merged");
    merged.state = State::Merged;
    merged
        .reviews
        .push(review("r1", "ben", ReviewState::ChangesRequested, 100));
    cases.push(merged);

    let mut mixed_marks = mine("mixed-marks");
    mixed_marks.threads.push(thread(
        "t1",
        vec![comment("c1", "ben", 100), comment("c2", "ben", 200)],
    ));
    mixed_marks
        .comments
        .push(mention(comment("g1", "ben", 100)));
    cases.push(mixed_marks);

    cases
}

#[test]
fn every_row_keeps_the_sections_asks_threads_and_keys_consistent() {
    let viewer = viewer();
    let signals = all_signals();
    let marks = seen("thread:t1:c1");
    let found_team = Found {
        team_review: true,
        ..Found::default()
    };
    let mut seen_sections: HashSet<Option<Section>> = HashSet::new();
    let cases = varied_pull_requests();
    assert!(cases.len() >= 25);

    for pr in &cases {
        let archived = if pr.id == "closed" { Some(5_000) } else { None };
        let found = if pr.id.starts_with("theirs-team") {
            found_team
        } else {
            Found::default()
        };
        let row = run_row_with(1, pr, &viewer, &signals, found, archived, &marks);
        seen_sections.insert(row.section);

        let has_asks = !row.asks.is_empty();
        match row.section {
            None => assert!(!has_asks, "{} has asks with no section", pr.id),
            Some(Section::Waiting | Section::Drafts | Section::Merging) => {}
            Some(_) => assert!(has_asks, "{} needs an ask", pr.id),
        }
        if let Some(section) = row.section {
            let fittings = match section {
                Section::NeedsAction => row.asks.iter().any(|ask| {
                    matches!(
                        ask.kind,
                        AskKind::ChangesRequested
                            | AskKind::ChecksFailed
                            | AskKind::Conflicts
                            | AskKind::Behind
                            | AskKind::Blocked
                            | AskKind::UnsubmittedReview
                    )
                }),
                Section::NeedsReview => row.asks.iter().any(|ask| {
                    matches!(
                        ask.kind,
                        AskKind::ReviewRequested
                            | AskKind::ReviewAgain
                            | AskKind::UnsubmittedReview
                    )
                }),
                Section::NeedsReply => row.asks.iter().any(|ask| ask.kind.is_conversation()),
                Section::TeamReview => row.asks.iter().any(|ask| ask.kind == AskKind::TeamReview),
                Section::ReadyToMerge => row.asks.iter().any(|ask| ask.kind == AskKind::Ready),
                Section::Waiting | Section::Drafts | Section::Merging => true,
            };
            assert!(fittings, "{} section {:?} ask mismatch", pr.id, section);
        }

        assert_eq!(
            row.is_new,
            row.asks.iter().any(|ask| ask.is_new),
            "{} is_new",
            pr.id
        );
        assert_eq!(
            row.threads.needs_you + row.threads.open + row.threads.resolved,
            pr.threads.len() as i64,
            "{} thread count",
            pr.id
        );
        assert_eq!(
            row.threads.needs_you,
            row.asks.iter().filter(|ask| ask.thread.is_some()).count() as i64,
            "{} needs_you",
            pr.id
        );
        let keys: HashSet<&str> = row.asks.iter().map(|ask| ask.key.as_str()).collect();
        assert_eq!(keys.len(), row.asks.len(), "{} duplicate ask key", pr.id);
        assert!(!row.is_duplicate, "{}", pr.id);
    }

    for section in Section::ALL {
        assert!(
            seen_sections.contains(&Some(section)),
            "missing section {section:?}"
        );
    }
    assert!(seen_sections.contains(&None), "missing no-section case");
}
