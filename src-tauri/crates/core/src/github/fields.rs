//! Mapping the scalar and enum fields a pull request has in common.

use crate::github::timestamps;
use crate::github::wire::{
    MergeQueueEntry, MergeStateStatus, MergeableState, PullRequestReviewState, PullRequestState,
    RepositoryPermission, RepositoryRef, ReviewDecision, Stack, StackEntry,
};
use crate::model::{MergeState, Mergeable, QueuePosition, ReviewState, StackPosition, State};

pub(super) fn state(value: Option<PullRequestState>) -> State {
    match value {
        Some(PullRequestState::Open) => State::Open,
        Some(PullRequestState::Merged) => State::Merged,
        Some(PullRequestState::Closed) => State::Closed,
        Some(PullRequestState::Other) | None => State::Open,
    }
}

pub(super) fn review_decision(
    value: Option<ReviewDecision>,
) -> Option<crate::model::ReviewDecision> {
    use crate::model::ReviewDecision as Model;
    match value {
        Some(ReviewDecision::Approved) => Some(Model::Approved),
        Some(ReviewDecision::ChangesRequested) => Some(Model::ChangesRequested),
        Some(ReviewDecision::ReviewRequired) => Some(Model::ReviewRequired),
        Some(ReviewDecision::Other) | None => None,
    }
}

pub(super) fn mergeable(value: Option<MergeableState>) -> Mergeable {
    match value {
        Some(MergeableState::Mergeable) => Mergeable::Yes,
        Some(MergeableState::Conflicting) => Mergeable::Conflicting,
        Some(MergeableState::Unknown | MergeableState::Other) | None => Mergeable::Unknown,
    }
}

pub(super) fn merge_state(value: Option<MergeStateStatus>) -> MergeState {
    match value {
        Some(MergeStateStatus::Clean | MergeStateStatus::HasHooks) => MergeState::Clean,
        Some(MergeStateStatus::Draft) => MergeState::Blocked,
        Some(MergeStateStatus::Behind) => MergeState::Behind,
        Some(MergeStateStatus::Blocked) => MergeState::Blocked,
        Some(MergeStateStatus::Dirty) => MergeState::Dirty,
        Some(MergeStateStatus::Unstable) => MergeState::Unstable,
        Some(MergeStateStatus::Unknown | MergeStateStatus::Other) | None => MergeState::Unknown,
    }
}

pub(super) fn review_state(value: Option<PullRequestReviewState>) -> ReviewState {
    match value {
        Some(PullRequestReviewState::Approved) => ReviewState::Approved,
        Some(PullRequestReviewState::ChangesRequested) => ReviewState::ChangesRequested,
        Some(PullRequestReviewState::Commented) => ReviewState::Commented,
        Some(PullRequestReviewState::Dismissed) => ReviewState::Dismissed,
        Some(PullRequestReviewState::Pending) => ReviewState::Unsubmitted,
        Some(PullRequestReviewState::Other) | None => ReviewState::Commented,
    }
}

pub(super) fn viewer_can_merge(repository: Option<&RepositoryRef>) -> bool {
    matches!(
        repository.and_then(|repository| repository.viewer_permission),
        Some(
            RepositoryPermission::Admin
                | RepositoryPermission::Maintain
                | RepositoryPermission::Write
        )
    )
}

pub(super) fn queue(entry: Option<&MergeQueueEntry>) -> Option<QueuePosition> {
    let entry = entry?;
    // GitHub numbers the first entry in the merge queue as 1, like PRism.
    Some(QueuePosition {
        position: entry.position?,
        entered_at: timestamps::unix(entry.enqueued_at.as_deref()),
        estimated_seconds: entry.estimated_time_to_merge,
    })
}

pub(super) fn stack(entry: Option<&StackEntry>, stack: Option<&Stack>) -> Option<StackPosition> {
    Some(StackPosition {
        position: entry?.position?,
        size: stack?.size?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ReviewDecision as ModelDecision;
    use serde_json::json;

    fn parse<T: serde::de::DeserializeOwned>(value: &str) -> T {
        serde_json::from_value(json!(value)).unwrap()
    }

    #[test]
    fn every_pull_request_state_maps_including_unknown() {
        let cases = [
            ("OPEN", State::Open),
            ("MERGED", State::Merged),
            ("CLOSED", State::Closed),
            ("SOMETHING_NEW", State::Open),
        ];
        for (value, expected) in cases {
            assert_eq!(state(Some(parse(value))), expected, "{value}");
        }
        assert_eq!(state(None), State::Open);
    }

    #[test]
    fn every_review_decision_maps_including_unknown() {
        let cases = [
            ("APPROVED", Some(ModelDecision::Approved)),
            ("CHANGES_REQUESTED", Some(ModelDecision::ChangesRequested)),
            ("REVIEW_REQUIRED", Some(ModelDecision::ReviewRequired)),
            ("SOMETHING_NEW", None),
        ];
        for (value, expected) in cases {
            assert_eq!(review_decision(Some(parse(value))), expected, "{value}");
        }
        assert_eq!(review_decision(None), None);
    }

    #[test]
    fn every_mergeable_state_maps_including_unknown() {
        let cases = [
            ("MERGEABLE", Mergeable::Yes),
            ("CONFLICTING", Mergeable::Conflicting),
            ("UNKNOWN", Mergeable::Unknown),
            ("SOMETHING_NEW", Mergeable::Unknown),
        ];
        for (value, expected) in cases {
            assert_eq!(mergeable(Some(parse(value))), expected, "{value}");
        }
        assert_eq!(mergeable(None), Mergeable::Unknown);
    }

    #[test]
    fn every_merge_state_maps_including_unknown() {
        let cases = [
            ("CLEAN", MergeState::Clean),
            ("HAS_HOOKS", MergeState::Clean),
            ("DRAFT", MergeState::Blocked),
            ("BEHIND", MergeState::Behind),
            ("BLOCKED", MergeState::Blocked),
            ("DIRTY", MergeState::Dirty),
            ("UNSTABLE", MergeState::Unstable),
            ("UNKNOWN", MergeState::Unknown),
            ("SOMETHING_NEW", MergeState::Unknown),
        ];
        for (value, expected) in cases {
            assert_eq!(merge_state(Some(parse(value))), expected, "{value}");
        }
        assert_eq!(merge_state(None), MergeState::Unknown);
    }

    #[test]
    fn every_review_state_maps_including_unknown() {
        let cases = [
            ("APPROVED", ReviewState::Approved),
            ("CHANGES_REQUESTED", ReviewState::ChangesRequested),
            ("COMMENTED", ReviewState::Commented),
            ("DISMISSED", ReviewState::Dismissed),
            ("PENDING", ReviewState::Unsubmitted),
            ("SOMETHING_NEW", ReviewState::Commented),
        ];
        for (value, expected) in cases {
            assert_eq!(review_state(Some(parse(value))), expected, "{value}");
        }
        assert_eq!(review_state(None), ReviewState::Commented);
    }

    #[test]
    fn every_repository_permission_maps_including_unknown() {
        let cases = [
            ("ADMIN", true),
            ("MAINTAIN", true),
            ("WRITE", true),
            ("MODERATE", false),
            ("READ", false),
            ("TRIAGE", false),
            ("TRIAGE_PLUS", false),
            ("SOMETHING_NEW", false),
        ];
        for (value, expected) in cases {
            let repository: RepositoryRef =
                serde_json::from_value(json!({"viewerPermission": value})).unwrap();
            assert_eq!(viewer_can_merge(Some(&repository)), expected, "{value}");
        }
        assert!(!viewer_can_merge(None));
    }

    #[test]
    fn queue_and_stack_are_missing_when_github_withholds_the_numbers() {
        let entry: MergeQueueEntry = serde_json::from_value(json!({
            "position": 1,
            "enqueuedAt": "2026-05-19T10:00:00Z",
            "estimatedTimeToMerge": 120,
        }))
        .unwrap();
        assert_eq!(
            queue(Some(&entry)),
            Some(QueuePosition {
                position: 1,
                entered_at: 1_779_184_800,
                estimated_seconds: Some(120),
            })
        );
        assert_eq!(queue(None), None);
        let no_position: MergeQueueEntry =
            serde_json::from_value(json!({"position": null})).unwrap();
        assert_eq!(queue(Some(&no_position)), None);

        let stack_entry: StackEntry = serde_json::from_value(json!({"position": 2})).unwrap();
        let stack_wire: Stack = serde_json::from_value(json!({"size": 4})).unwrap();
        assert_eq!(
            stack(Some(&stack_entry), Some(&stack_wire)),
            Some(StackPosition {
                position: 2,
                size: 4,
            })
        );
        assert_eq!(stack(Some(&stack_entry), None), None);
        assert_eq!(stack(None, Some(&stack_wire)), None);
    }
}
