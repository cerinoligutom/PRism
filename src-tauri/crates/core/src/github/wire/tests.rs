use super::*;
use serde_json::json;

fn parse<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
    serde_json::from_value(value).unwrap()
}

fn check_enum<T>(name: &str, values: &[&str], unknown: &str)
where
    T: serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let other: T = parse(json!(unknown));
    for value in values {
        let parsed: T = parse(json!(value));
        assert_ne!(parsed, other, "{name}: {value} fell through to other");
    }
}

#[test]
fn every_enum_accepts_every_known_value_and_an_unknown_one() {
    check_enum::<PullRequestState>("state", &["OPEN", "MERGED", "CLOSED"], "NEW");
    check_enum::<ReviewDecision>(
        "decision",
        &["APPROVED", "CHANGES_REQUESTED", "REVIEW_REQUIRED"],
        "NEW",
    );
    check_enum::<MergeableState>("mergeable", &["MERGEABLE", "CONFLICTING", "UNKNOWN"], "NEW");
    check_enum::<MergeStateStatus>(
        "merge state",
        &[
            "BEHIND",
            "BLOCKED",
            "CLEAN",
            "DIRTY",
            "DRAFT",
            "HAS_HOOKS",
            "UNKNOWN",
            "UNSTABLE",
        ],
        "NEW",
    );
    check_enum::<RepositoryPermission>(
        "permission",
        &[
            "ADMIN",
            "MAINTAIN",
            "MODERATE",
            "READ",
            "TRIAGE",
            "TRIAGE_PLUS",
            "WRITE",
        ],
        "NEW",
    );
    check_enum::<CheckStatusState>(
        "check status",
        &[
            "COMPLETED",
            "IN_PROGRESS",
            "PENDING",
            "QUEUED",
            "REQUESTED",
            "WAITING",
        ],
        "NEW",
    );
    check_enum::<CheckConclusionState>(
        "check conclusion",
        &[
            "ACTION_REQUIRED",
            "CANCELLED",
            "FAILURE",
            "NEUTRAL",
            "SKIPPED",
            "STALE",
            "STARTUP_FAILURE",
            "SUCCESS",
            "TIMED_OUT",
        ],
        "NEW",
    );
    check_enum::<CheckRunState>(
        "check run state",
        &[
            "ACTION_REQUIRED",
            "CANCELLED",
            "COMPLETED",
            "FAILURE",
            "IN_PROGRESS",
            "NEUTRAL",
            "PENDING",
            "QUEUED",
            "SKIPPED",
            "STALE",
            "STARTUP_FAILURE",
            "SUCCESS",
            "TIMED_OUT",
            "WAITING",
        ],
        "NEW",
    );
    check_enum::<StatusState>(
        "status context",
        &["ERROR", "EXPECTED", "FAILURE", "PENDING", "SUCCESS"],
        "NEW",
    );
    check_enum::<PullRequestReviewState>(
        "review state",
        &[
            "APPROVED",
            "CHANGES_REQUESTED",
            "COMMENTED",
            "DISMISSED",
            "PENDING",
        ],
        "NEW",
    );
    check_enum::<CommentState>("comment state", &["PENDING", "SUBMITTED"], "NEW");
    check_enum::<ThreadSubjectType>("subject type", &["FILE", "LINE"], "NEW");

    assert_eq!(
        parse::<PullRequestState>(json!("NEW")),
        PullRequestState::Other
    );
    assert_eq!(parse::<ReviewDecision>(json!("NEW")), ReviewDecision::Other);
    assert_eq!(parse::<MergeableState>(json!("NEW")), MergeableState::Other);
    assert_eq!(
        parse::<MergeStateStatus>(json!("NEW")),
        MergeStateStatus::Other
    );
    assert_eq!(
        parse::<RepositoryPermission>(json!("NEW")),
        RepositoryPermission::Other
    );
    assert_eq!(
        parse::<CheckStatusState>(json!("NEW")),
        CheckStatusState::Other
    );
    assert_eq!(
        parse::<CheckConclusionState>(json!("NEW")),
        CheckConclusionState::Other
    );
    assert_eq!(parse::<CheckRunState>(json!("NEW")), CheckRunState::Other);
    assert_eq!(parse::<StatusState>(json!("NEW")), StatusState::Other);
    assert_eq!(
        parse::<PullRequestReviewState>(json!("NEW")),
        PullRequestReviewState::Other
    );
    assert_eq!(parse::<CommentState>(json!("NEW")), CommentState::Other);
    assert_eq!(
        parse::<ThreadSubjectType>(json!("NEW")),
        ThreadSubjectType::Other
    );
}

#[test]
fn tagged_unions_fall_back_to_other() {
    assert!(matches!(
        parse::<RequestedReviewer>(json!({"__typename": "User", "login": "ada"})),
        RequestedReviewer::User { .. }
    ));
    assert!(matches!(
        parse::<RequestedReviewer>(json!({"__typename": "Bot", "login": "bot"})),
        RequestedReviewer::Bot { .. }
    ));
    assert!(matches!(
        parse::<RequestedReviewer>(json!({"__typename": "Mannequin", "login": "ghost"})),
        RequestedReviewer::Mannequin { .. }
    ));
    assert!(matches!(
        parse::<RequestedReviewer>(
            json!({"__typename": "Team", "name": "Platform", "combinedSlug": "acme/platform"})
        ),
        RequestedReviewer::Team { .. }
    ));
    assert!(matches!(
        parse::<RequestedReviewer>(json!({"__typename": "EnterpriseTeam"})),
        RequestedReviewer::Other
    ));

    assert!(matches!(
        parse::<CheckContext>(json!({"__typename": "CheckRun", "name": "build"})),
        CheckContext::CheckRun { .. }
    ));
    assert!(matches!(
        parse::<CheckContext>(json!({"__typename": "StatusContext", "context": "ci"})),
        CheckContext::StatusContext { .. }
    ));
    assert!(matches!(
        parse::<CheckContext>(json!({"__typename": "SomethingNew"})),
        CheckContext::Other
    ));

    assert!(matches!(
        parse::<SearchNode>(json!({"__typename": "PullRequest", "id": "PR_1"})),
        SearchNode::PullRequest { .. }
    ));
    assert!(matches!(
        parse::<SearchNode>(json!({"__typename": "Issue", "id": "I_1"})),
        SearchNode::Other
    ));
}

#[test]
fn every_timeline_event_type_is_known_and_an_unknown_one_is_ignored() {
    let known = [
        "ReadyForReviewEvent",
        "ConvertToDraftEvent",
        "ReviewRequestedEvent",
        "ReviewRequestRemovedEvent",
        "ReviewDismissedEvent",
        "HeadRefForcePushedEvent",
        "MergedEvent",
        "ClosedEvent",
        "ReopenedEvent",
        "AddedToMergeQueueEvent",
        "RemovedFromMergeQueueEvent",
        "AutoMergeEnabledEvent",
        "AutoMergeDisabledEvent",
        "PullRequestCommit",
    ];
    for typename in known {
        let event: TimelineEvent = parse(json!({"__typename": typename}));
        assert!(!matches!(event, TimelineEvent::Other), "{typename}");
    }
    let unknown: TimelineEvent = parse(json!({"__typename": "SomethingNew", "createdAt": "x"}));
    assert!(matches!(unknown, TimelineEvent::Other));
}
