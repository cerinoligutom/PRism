use super::*;

use crate::derive::carry_over as derive_carry_over;

fn resolved_thread(id: &str, last_at: Timestamp) -> Thread {
    let mut thread = thread(id, vec![comment("c1", "ben", last_at)]);
    thread.is_resolved = true;
    thread
}

#[test]
fn resolved_times_cover_exactly_the_resolved_threads_of_next() {
    let mut previous = mine("p");
    previous.observed.resolved.insert("t_keep".into(), 111);
    previous.observed.resolved.insert("t_reopened".into(), 222);
    previous.observed.resolved.insert("t_gone".into(), 333);

    let mut next = mine("p");
    next.threads.push(resolved_thread("t_keep", 500));
    let mut reopened = thread("t_reopened", vec![comment("c2", "ben", 400)]);
    reopened.is_resolved = false;
    next.threads.push(reopened);
    next.threads.push(resolved_thread("t_new", 600));

    derive_carry_over(Some(&previous), &mut next, 9_999);

    let expected = marks_resolved(&[("t_keep", 111), ("t_new", 600)]);
    assert_eq!(next.observed.resolved, expected);

    let mut without_previous = mine("p");
    without_previous.threads.push(resolved_thread("t_new", 700));
    derive_carry_over(None, &mut without_previous, 9_999);
    assert_eq!(
        without_previous.observed.resolved,
        marks_resolved(&[("t_new", 700)])
    );
}

fn marks_resolved(entries: &[(&str, Timestamp)]) -> std::collections::BTreeMap<String, Timestamp> {
    entries
        .iter()
        .map(|(id, time)| ((*id).to_owned(), *time))
        .collect()
}

#[test]
fn mergeable_and_merge_state_carry_over_for_the_same_head_sha_when_unknown() {
    let mut previous = mine("p");
    previous.head_sha = "sha-1".into();
    previous.mergeable = Mergeable::Conflicting;
    previous.merge_state = MergeState::Behind;

    let mut next = mine("p");
    next.head_sha = "sha-1".into();
    next.mergeable = Mergeable::Unknown;
    next.merge_state = MergeState::Unknown;
    derive_carry_over(Some(&previous), &mut next, 1);
    assert_eq!(next.mergeable, Mergeable::Conflicting);
    assert_eq!(next.merge_state, MergeState::Behind);

    let mut known = mine("p");
    known.head_sha = "sha-1".into();
    known.mergeable = Mergeable::Yes;
    known.merge_state = MergeState::Clean;
    derive_carry_over(Some(&previous), &mut known, 1);
    assert_eq!(known.mergeable, Mergeable::Yes);
    assert_eq!(known.merge_state, MergeState::Clean);

    let mut different_head = mine("p");
    different_head.head_sha = "sha-2".into();
    different_head.mergeable = Mergeable::Unknown;
    different_head.merge_state = MergeState::Unknown;
    derive_carry_over(Some(&previous), &mut different_head, 1);
    assert_eq!(different_head.mergeable, Mergeable::Unknown);
    assert_eq!(different_head.merge_state, MergeState::Unknown);

    let mut partially_unknown = mine("p");
    partially_unknown.head_sha = "sha-1".into();
    partially_unknown.mergeable = Mergeable::Conflicting;
    partially_unknown.merge_state = MergeState::Unknown;
    derive_carry_over(Some(&previous), &mut partially_unknown, 1);
    assert_eq!(partially_unknown.mergeable, Mergeable::Conflicting);
    assert_eq!(partially_unknown.merge_state, MergeState::Behind);

    let mut merged_unknown = mine("p");
    merged_unknown.head_sha = "sha-1".into();
    merged_unknown.mergeable = Mergeable::Unknown;
    merged_unknown.merge_state = MergeState::Clean;
    derive_carry_over(Some(&previous), &mut merged_unknown, 1);
    assert_eq!(merged_unknown.mergeable, Mergeable::Conflicting);
    assert_eq!(merged_unknown.merge_state, MergeState::Clean);
}

#[test]
fn conflicts_count_from_now_only_if_there_were_none_before() {
    let last_time = |mergeable| {
        let mut previous = mine("p");
        previous.mergeable = mergeable;
        Some(previous)
    };
    for (previous, updated_at, expected) in [
        (None, 300, 300),
        (None, 5000, 1234),
        (last_time(Mergeable::Unknown), 300, 300),
        (last_time(Mergeable::Unknown), 5000, 1234),
        (last_time(Mergeable::Yes), 300, 1234),
    ] {
        let before = previous.as_ref().map(|previous| previous.mergeable);
        let mut next = mine("p");
        next.updated_at = updated_at;
        next.mergeable = Mergeable::Conflicting;
        derive_carry_over(previous.as_ref(), &mut next, 1234);
        assert_eq!(
            next.observed.conflicting_since,
            Some(expected),
            "{before:?}, updated at {updated_at}"
        );
    }
}

#[test]
fn conflicting_since_stays_as_long_as_there_are_conflicts() {
    let mut previous = mine("p");
    previous.mergeable = Mergeable::Conflicting;
    previous.observed.conflicting_since = Some(500);
    let mut next = mine("p");
    next.mergeable = Mergeable::Conflicting;
    derive_carry_over(Some(&previous), &mut next, 1234);
    assert_eq!(next.observed.conflicting_since, Some(500));

    let mut clean = mine("p");
    clean.mergeable = Mergeable::Yes;
    derive_carry_over(Some(&previous), &mut clean, 1234);
    assert_eq!(clean.observed.conflicting_since, None);
}

#[test]
fn conflicting_since_uses_mergeable_after_the_carry_over() {
    let mut previous = mine("p");
    previous.head_sha = "sha-1".into();
    previous.mergeable = Mergeable::Conflicting;
    previous.observed.conflicting_since = Some(500);

    let mut next = mine("p");
    next.head_sha = "sha-1".into();
    next.mergeable = Mergeable::Unknown;
    derive_carry_over(Some(&previous), &mut next, 1234);
    assert_eq!(next.mergeable, Mergeable::Conflicting);
    assert_eq!(next.observed.conflicting_since, Some(500));

    let mut different_head = mine("p");
    different_head.head_sha = "sha-2".into();
    different_head.mergeable = Mergeable::Unknown;
    derive_carry_over(Some(&previous), &mut different_head, 1234);
    assert_eq!(different_head.mergeable, Mergeable::Unknown);
    assert_eq!(different_head.observed.conflicting_since, None);

    let mut still_conflicting = mine("p");
    still_conflicting.head_sha = "sha-2".into();
    still_conflicting.mergeable = Mergeable::Conflicting;
    derive_carry_over(Some(&previous), &mut still_conflicting, 1234);
    assert_eq!(still_conflicting.observed.conflicting_since, Some(500));
}

#[test]
fn a_new_head_starts_the_awaits_checks_window() {
    for (elapsed, expected) in [(119, true), (120, false)] {
        let mut next = mine("p");
        next.updated_at = 1000 - elapsed;
        next.checks = no_checks();
        derive_carry_over(None, &mut next, 1000);
        assert_eq!(next.observed.head_since, Some(1000 - elapsed));
        assert_eq!(next.observed.awaits_checks, expected, "{elapsed}");
    }

    let mut first_seen_now = mine("p");
    first_seen_now.updated_at = 1000;
    first_seen_now.checks = no_checks();
    derive_carry_over(None, &mut first_seen_now, 1000);
    assert_eq!(first_seen_now.observed.head_since, Some(1000));
    assert!(first_seen_now.observed.awaits_checks);

    let mut first_seen_updated_later = mine("p");
    first_seen_updated_later.updated_at = 1500;
    first_seen_updated_later.checks = no_checks();
    derive_carry_over(None, &mut first_seen_updated_later, 1000);
    assert_eq!(first_seen_updated_later.observed.head_since, Some(1000));
    assert!(first_seen_updated_later.observed.awaits_checks);

    let mut first_seen_yesterday = mine("p");
    first_seen_yesterday.updated_at = 1000 - 86_400;
    first_seen_yesterday.checks = no_checks();
    derive_carry_over(None, &mut first_seen_yesterday, 1000);
    assert_eq!(
        first_seen_yesterday.observed.head_since,
        Some(1000 - 86_400)
    );
    assert!(!first_seen_yesterday.observed.awaits_checks);

    let mut with_checks = mine("p");
    with_checks.updated_at = 1000;
    with_checks.checks = checks(&[("ci", CheckOutcome::Passed)]);
    derive_carry_over(None, &mut with_checks, 1000);
    assert_eq!(with_checks.observed.head_since, Some(1000));
    assert!(!with_checks.observed.awaits_checks);
}

#[test]
fn the_same_head_keeps_its_head_since_while_a_new_one_resets_it() {
    let mut previous = mine("p");
    previous.head_sha = "sha-1".into();
    previous.observed.head_since = Some(1000);

    let mut same_later = mine("p");
    same_later.head_sha = "sha-1".into();
    same_later.updated_at = 2000;
    same_later.checks = no_checks();
    derive_carry_over(Some(&previous), &mut same_later, 1119);
    assert_eq!(same_later.observed.head_since, Some(1000));
    assert!(same_later.observed.awaits_checks);

    let mut same_after_window = mine("p");
    same_after_window.head_sha = "sha-1".into();
    same_after_window.updated_at = 2000;
    same_after_window.checks = no_checks();
    derive_carry_over(Some(&previous), &mut same_after_window, 1120);
    assert_eq!(same_after_window.observed.head_since, Some(1000));
    assert!(!same_after_window.observed.awaits_checks);

    let mut new_commit = mine("p");
    new_commit.head_sha = "sha-2".into();
    new_commit.updated_at = 990;
    new_commit.checks = no_checks();
    derive_carry_over(Some(&previous), &mut new_commit, 1000);
    assert_eq!(new_commit.observed.head_since, Some(990));
    assert!(new_commit.observed.awaits_checks);

    let mut old_commit = mine("p");
    old_commit.head_sha = "sha-3".into();
    old_commit.updated_at = 800;
    old_commit.checks = no_checks();
    derive_carry_over(Some(&previous), &mut old_commit, 1000);
    assert_eq!(old_commit.observed.head_since, Some(800));
    assert!(!old_commit.observed.awaits_checks);
}
