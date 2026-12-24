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
fn conflicting_since_starts_when_conflicts_are_seen_and_clears_with_them() {
    let mut next = mine("p");
    next.mergeable = Mergeable::Conflicting;
    derive_carry_over(None, &mut next, 1234);
    assert_eq!(next.observed.conflicting_since, Some(1234));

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
