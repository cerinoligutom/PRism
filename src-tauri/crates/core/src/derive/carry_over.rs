//! Remembering what only shows when two fetches are compared.

use std::collections::BTreeMap;

use crate::model::{CheckState, MergeState, Mergeable, PullRequest, Timestamp};

const AWAITS_CHECKS_SECONDS: Timestamp = 120;

pub(crate) fn carry_over(previous: Option<&PullRequest>, next: &mut PullRequest, now: Timestamp) {
    let resolved = carry_resolved(previous, next, now);
    next.observed.resolved = resolved;
    let head_since = carry_head_since(previous, next, now);
    next.observed.head_since = Some(head_since);
    next.observed.awaits_checks = next.checks.state == CheckState::None
        && now.saturating_sub(head_since) < AWAITS_CHECKS_SECONDS;

    if let Some(previous) = previous
        && previous.head_sha == next.head_sha
    {
        if next.mergeable == Mergeable::Unknown {
            next.mergeable = previous.mergeable;
        }
        if next.merge_state == MergeState::Unknown {
            next.merge_state = previous.merge_state;
        }
    }

    next.observed.conflicting_since = carry_conflicting_since(previous, next, now);
}

fn carry_conflicting_since(
    previous: Option<&PullRequest>,
    next: &PullRequest,
    now: Timestamp,
) -> Option<Timestamp> {
    if next.mergeable != Mergeable::Conflicting {
        return None;
    }
    let known = previous.and_then(|previous| previous.observed.conflicting_since);
    let had_none = previous.is_some_and(|previous| previous.mergeable == Mergeable::Yes);
    known.or(Some(if had_none {
        now
    } else {
        now.min(next.updated_at)
    }))
}

fn carry_head_since(
    previous: Option<&PullRequest>,
    next: &PullRequest,
    now: Timestamp,
) -> Timestamp {
    previous
        .filter(|previous| previous.head_sha == next.head_sha)
        .and_then(|previous| previous.observed.head_since)
        .unwrap_or_else(|| now.min(next.updated_at))
}

fn carry_resolved(
    previous: Option<&PullRequest>,
    next: &PullRequest,
    now: Timestamp,
) -> BTreeMap<String, Timestamp> {
    let mut resolved = BTreeMap::new();
    for thread in &next.threads {
        if !thread.is_resolved {
            continue;
        }
        let kept =
            previous.and_then(|previous| previous.observed.resolved.get(&thread.id).copied());
        let time = kept.unwrap_or_else(|| {
            thread
                .comments
                .last()
                .map(|comment| comment.at)
                .unwrap_or(now)
        });
        resolved.insert(thread.id.clone(), time);
    }
    resolved
}
