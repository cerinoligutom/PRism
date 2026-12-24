//! Remembering what only shows when two fetches are compared.

use std::collections::BTreeMap;

use crate::model::{MergeState, Mergeable, PullRequest, Timestamp};

pub(crate) fn carry_over(previous: Option<&PullRequest>, next: &mut PullRequest, now: Timestamp) {
    let resolved = carry_resolved(previous, next, now);
    next.observed.resolved = resolved;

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

    next.observed.conflicting_since = if next.mergeable == Mergeable::Conflicting {
        previous
            .and_then(|previous| previous.observed.conflicting_since)
            .or(Some(now))
    } else {
        None
    };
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
