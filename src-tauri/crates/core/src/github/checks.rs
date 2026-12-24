//! Mapping check runs, status contexts and the counts GitHub keeps for them.

use serde_json::json;

use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::queries;
use crate::github::timestamps;
use crate::github::wire::{
    CheckConclusionState, CheckContext, CheckRunState, CheckStatusState, CheckSuite,
    StatusCheckRollup, StatusState,
};
use crate::model::{CheckOutcome, CheckRun, CheckState, Checks};

const MAX_FURTHER_CHECK_PAGES: usize = 5;
const MAX_RUNS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bucket {
    Passed,
    Running,
    Failed,
}

#[derive(Default)]
struct Tally {
    total: i64,
    passed: i64,
    failed: i64,
    running: i64,
}

pub(super) fn map_checks(rollup: Option<&StatusCheckRollup>) -> Checks {
    let contexts = rollup.and_then(|rollup| rollup.contexts.as_ref());
    let nodes = contexts
        .and_then(|contexts| contexts.nodes.as_deref())
        .unwrap_or(&[]);
    let tally = rollup
        .and_then(tally_from_counts)
        .unwrap_or_else(|| tally_from_nodes(nodes));
    let mut runs: Vec<CheckRun> = nodes
        .iter()
        .filter_map(|node| node.as_ref().and_then(map_context))
        .collect();
    runs.sort_by(|left, right| {
        left.outcome
            .cmp(&right.outcome)
            .then_with(|| left.name.cmp(&right.name))
    });
    runs.truncate(MAX_RUNS);
    let state = if tally.total == 0 {
        CheckState::None
    } else if tally.failed > 0 {
        CheckState::Failed
    } else if tally.running > 0 {
        CheckState::Running
    } else {
        CheckState::Passed
    };
    Checks {
        state,
        total: tally.total,
        passed: tally.passed,
        failed: tally.failed,
        running: tally.running,
        runs,
    }
}

pub(super) async fn fill_failed_checks(
    client: &GitHubClient,
    id: &str,
    rollup: &mut Option<StatusCheckRollup>,
) -> Result<(), GitHubError> {
    let Some(current) = rollup.as_ref() else {
        return Ok(());
    };
    let Some(counts) = tally_from_counts(current) else {
        return Ok(());
    };
    let Some(contexts) = current.contexts.as_ref() else {
        return Ok(());
    };
    let mut failed = count_listed_failed(contexts.nodes.as_deref().unwrap_or(&[]));
    if failed >= counts.failed {
        return Ok(());
    }
    let mut page_info = contexts.page_info.clone().unwrap_or_default();
    let mut further_pages = 0usize;
    while failed < counts.failed && further_pages < MAX_FURTHER_CHECK_PAGES {
        if !page_info.has_next_page {
            break;
        }
        let Some(after) = page_info.end_cursor.clone() else {
            break;
        };
        let data: crate::github::wire::ContextsPageData = client
            .post_graphql(queries::CONTEXTS, json!({"id": id, "after": after}))
            .await?;
        let Some(next) = data
            .node
            .and_then(|node| node.status_check_rollup)
            .and_then(|rollup| rollup.contexts)
        else {
            break;
        };
        let Some(target) = rollup.as_mut().and_then(|rollup| rollup.contexts.as_mut()) else {
            break;
        };
        let nodes = target.nodes.get_or_insert_with(Vec::new);
        nodes.extend(next.nodes.unwrap_or_default());
        failed = count_listed_failed(nodes);
        page_info = next.page_info.unwrap_or_default();
        further_pages += 1;
    }
    Ok(())
}

fn tally_from_counts(rollup: &StatusCheckRollup) -> Option<Tally> {
    let contexts = rollup.contexts.as_ref()?;
    let check_counts = contexts.check_run_counts_by_state.as_ref();
    let status_counts = contexts.status_context_counts_by_state.as_ref();
    if check_counts.is_none() && status_counts.is_none() {
        return None;
    }
    let mut tally = Tally::default();
    for entry in check_counts.into_iter().flatten().flatten() {
        let count = entry.count.unwrap_or(0).max(0);
        add(
            &mut tally,
            count,
            check_run_state_bucket(entry.state.as_ref()),
        );
    }
    for entry in status_counts.into_iter().flatten().flatten() {
        let count = entry.count.unwrap_or(0).max(0);
        add(&mut tally, count, status_state_bucket(entry.state.as_ref()));
    }
    Some(tally)
}

fn tally_from_nodes(nodes: &[Option<CheckContext>]) -> Tally {
    let mut tally = Tally::default();
    for node in nodes.iter().flatten() {
        let Some(outcome) = context_outcome(node) else {
            continue;
        };
        add(&mut tally, 1, bucket(outcome));
    }
    tally
}

fn add(tally: &mut Tally, count: i64, bucket: Bucket) {
    tally.total += count;
    match bucket {
        Bucket::Passed => tally.passed += count,
        Bucket::Running => tally.running += count,
        Bucket::Failed => tally.failed += count,
    }
}

fn count_listed_failed(nodes: &[Option<CheckContext>]) -> i64 {
    nodes
        .iter()
        .flatten()
        .filter_map(context_outcome)
        .filter(|outcome| bucket(*outcome) == Bucket::Failed)
        .count() as i64
}

fn map_context(node: &CheckContext) -> Option<CheckRun> {
    let outcome = context_outcome(node)?;
    match node {
        CheckContext::CheckRun {
            name,
            started_at,
            completed_at,
            details_url,
            check_suite,
            ..
        } => Some(CheckRun {
            name: name.clone().unwrap_or_default(),
            workflow: workflow_name(check_suite.as_ref()),
            outcome,
            started_at: timestamps::optional(started_at.as_deref()),
            finished_at: timestamps::optional(completed_at.as_deref()),
            url: details_url.clone(),
        }),
        CheckContext::StatusContext {
            context,
            target_url,
            created_at,
            ..
        } => Some(CheckRun {
            name: context.clone().unwrap_or_default(),
            workflow: None,
            outcome,
            started_at: timestamps::optional(created_at.as_deref()),
            finished_at: None,
            url: target_url.clone(),
        }),
        CheckContext::Other => None,
    }
}

fn workflow_name(suite: Option<&CheckSuite>) -> Option<String> {
    suite
        .and_then(|suite| suite.workflow_run.as_ref())
        .and_then(|run| run.workflow.as_ref())
        .and_then(|workflow| workflow.name.clone())
}

fn context_outcome(node: &CheckContext) -> Option<CheckOutcome> {
    match node {
        CheckContext::CheckRun {
            status, conclusion, ..
        } => Some(check_run_outcome(status.as_ref(), conclusion.as_ref())),
        CheckContext::StatusContext { state, .. } => Some(status_context_outcome(state.as_ref())),
        CheckContext::Other => None,
    }
}

fn check_run_outcome(
    status: Option<&CheckStatusState>,
    conclusion: Option<&CheckConclusionState>,
) -> CheckOutcome {
    match status {
        Some(CheckStatusState::Completed) => match conclusion {
            Some(CheckConclusionState::Success) => CheckOutcome::Passed,
            Some(CheckConclusionState::Neutral) => CheckOutcome::Neutral,
            Some(CheckConclusionState::Skipped) => CheckOutcome::Skipped,
            Some(CheckConclusionState::ActionRequired) => CheckOutcome::ActionRequired,
            Some(CheckConclusionState::Cancelled | CheckConclusionState::Stale) => {
                CheckOutcome::Cancelled
            }
            Some(
                CheckConclusionState::Failure
                | CheckConclusionState::TimedOut
                | CheckConclusionState::StartupFailure
                | CheckConclusionState::Other,
            )
            | None => CheckOutcome::Failed,
        },
        Some(CheckStatusState::InProgress) => CheckOutcome::Running,
        Some(
            CheckStatusState::Pending
            | CheckStatusState::Queued
            | CheckStatusState::Requested
            | CheckStatusState::Waiting
            | CheckStatusState::Other,
        )
        | None => CheckOutcome::Queued,
    }
}

fn status_context_outcome(state: Option<&StatusState>) -> CheckOutcome {
    match state {
        Some(StatusState::Success) => CheckOutcome::Passed,
        Some(StatusState::Pending) => CheckOutcome::Running,
        Some(StatusState::Expected) => CheckOutcome::Queued,
        Some(StatusState::Error | StatusState::Failure | StatusState::Other) | None => {
            CheckOutcome::Failed
        }
    }
}

fn check_run_state_bucket(state: Option<&CheckRunState>) -> Bucket {
    match state {
        Some(CheckRunState::Success | CheckRunState::Neutral | CheckRunState::Skipped) => {
            Bucket::Passed
        }
        Some(
            CheckRunState::InProgress
            | CheckRunState::Pending
            | CheckRunState::Queued
            | CheckRunState::Waiting,
        ) => Bucket::Running,
        _ => Bucket::Failed,
    }
}

fn status_state_bucket(state: Option<&StatusState>) -> Bucket {
    match state {
        Some(StatusState::Success) => Bucket::Passed,
        Some(StatusState::Expected | StatusState::Pending) => Bucket::Running,
        _ => Bucket::Failed,
    }
}

fn bucket(outcome: CheckOutcome) -> Bucket {
    match outcome {
        CheckOutcome::Passed | CheckOutcome::Neutral | CheckOutcome::Skipped => Bucket::Passed,
        CheckOutcome::Running | CheckOutcome::Queued => Bucket::Running,
        CheckOutcome::Failed | CheckOutcome::ActionRequired | CheckOutcome::Cancelled => {
            Bucket::Failed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::wire::{CheckRunStateCount, StatusStateCount};
    use crate::model::{CheckOutcome, CheckState};

    fn check_run_context(status: &str, conclusion: Option<&str>) -> CheckContext {
        serde_json::from_value(json!({
            "__typename": "CheckRun",
            "name": "build",
            "status": status,
            "conclusion": conclusion,
        }))
        .unwrap()
    }

    fn status_context(state: &str) -> CheckContext {
        serde_json::from_value(json!({
            "__typename": "StatusContext",
            "context": "ci",
            "state": state,
        }))
        .unwrap()
    }

    #[test]
    fn every_check_conclusion_maps_to_its_outcome() {
        let cases = [
            ("SUCCESS", CheckOutcome::Passed),
            ("NEUTRAL", CheckOutcome::Neutral),
            ("SKIPPED", CheckOutcome::Skipped),
            ("ACTION_REQUIRED", CheckOutcome::ActionRequired),
            ("CANCELLED", CheckOutcome::Cancelled),
            ("STALE", CheckOutcome::Cancelled),
            ("FAILURE", CheckOutcome::Failed),
            ("TIMED_OUT", CheckOutcome::Failed),
            ("STARTUP_FAILURE", CheckOutcome::Failed),
            ("ERROR", CheckOutcome::Failed),
            ("SOMETHING_NEW", CheckOutcome::Failed),
        ];
        for (conclusion, expected) in cases {
            let node = check_run_context("COMPLETED", Some(conclusion));
            assert_eq!(context_outcome(&node), Some(expected), "{conclusion}");
        }
        assert_eq!(
            context_outcome(&check_run_context("COMPLETED", None)),
            Some(CheckOutcome::Failed)
        );
    }

    #[test]
    fn every_check_status_maps_to_its_outcome() {
        let cases = [
            ("IN_PROGRESS", CheckOutcome::Running),
            ("PENDING", CheckOutcome::Queued),
            ("QUEUED", CheckOutcome::Queued),
            ("REQUESTED", CheckOutcome::Queued),
            ("WAITING", CheckOutcome::Queued),
            ("SOMETHING_NEW", CheckOutcome::Queued),
        ];
        for (status, expected) in cases {
            let node = check_run_context(status, None);
            assert_eq!(context_outcome(&node), Some(expected), "{status}");
        }
    }

    #[test]
    fn every_status_context_state_maps_to_its_outcome() {
        let cases = [
            ("SUCCESS", CheckOutcome::Passed),
            ("PENDING", CheckOutcome::Running),
            ("EXPECTED", CheckOutcome::Queued),
            ("ERROR", CheckOutcome::Failed),
            ("FAILURE", CheckOutcome::Failed),
            ("SOMETHING_NEW", CheckOutcome::Failed),
        ];
        for (state, expected) in cases {
            assert_eq!(
                context_outcome(&status_context(state)),
                Some(expected),
                "{state}"
            );
        }
    }

    #[test]
    fn counts_cover_every_check_run_state() {
        let cases = [
            ("SUCCESS", Bucket::Passed),
            ("NEUTRAL", Bucket::Passed),
            ("SKIPPED", Bucket::Passed),
            ("IN_PROGRESS", Bucket::Running),
            ("PENDING", Bucket::Running),
            ("QUEUED", Bucket::Running),
            ("WAITING", Bucket::Running),
            ("FAILURE", Bucket::Failed),
            ("TIMED_OUT", Bucket::Failed),
            ("STARTUP_FAILURE", Bucket::Failed),
            ("ACTION_REQUIRED", Bucket::Failed),
            ("CANCELLED", Bucket::Failed),
            ("STALE", Bucket::Failed),
            ("COMPLETED", Bucket::Failed),
            ("SOMETHING_NEW", Bucket::Failed),
        ];
        for (state, expected) in cases {
            let parsed: CheckRunState = serde_json::from_value(json!(state)).unwrap();
            assert_eq!(check_run_state_bucket(Some(&parsed)), expected, "{state}");
        }
    }

    #[test]
    fn counts_cover_every_status_context_state() {
        let cases = [
            ("SUCCESS", Bucket::Passed),
            ("EXPECTED", Bucket::Running),
            ("PENDING", Bucket::Running),
            ("ERROR", Bucket::Failed),
            ("FAILURE", Bucket::Failed),
            ("SOMETHING_NEW", Bucket::Failed),
        ];
        for (state, expected) in cases {
            let parsed: StatusState = serde_json::from_value(json!(state)).unwrap();
            assert_eq!(status_state_bucket(Some(&parsed)), expected, "{state}");
        }
    }

    #[test]
    fn counts_override_the_first_hundred_listed_checks() {
        let rollup: StatusCheckRollup = serde_json::from_value(json!({
            "contexts": {
                "checkRunCountsByState": [
                    {"state": "SUCCESS", "count": 120},
                    {"state": "FAILURE", "count": 2},
                ],
                "statusContextCountsByState": [
                    {"state": "READY", "count": 1}
                ],
                "nodes": []
            }
        }))
        .unwrap();
        let checks = map_checks(Some(&rollup));
        assert_eq!(checks.state, CheckState::Failed);
        assert_eq!(checks.total, 123);
        assert_eq!(checks.passed, 120);
        assert_eq!(checks.failed, 3);
        assert_eq!(checks.running, 0);
    }

    #[test]
    fn runs_sort_by_outcome_then_name_and_stop_at_one_hundred() {
        let nodes = vec![
            json!({"__typename": "CheckRun", "name": "z-ok", "status": "COMPLETED", "conclusion": "SUCCESS"}),
            json!({"__typename": "CheckRun", "name": "a-ok", "status": "COMPLETED", "conclusion": "SUCCESS"}),
            json!({"__typename": "CheckRun", "name": "z-neutral", "status": "COMPLETED", "conclusion": "NEUTRAL"}),
            json!({"__typename": "CheckRun", "name": "a-neutral", "status": "COMPLETED", "conclusion": "NEUTRAL"}),
            json!({"__typename": "CheckRun", "name": "z-run", "status": "IN_PROGRESS", "conclusion": null}),
            json!({"__typename": "CheckRun", "name": "a-run", "status": "IN_PROGRESS", "conclusion": null}),
            json!({"__typename": "CheckRun", "name": "z-fail", "status": "COMPLETED", "conclusion": "FAILURE"}),
            json!({"__typename": "CheckRun", "name": "a-fail", "status": "COMPLETED", "conclusion": "FAILURE"}),
        ];
        let rollup: StatusCheckRollup = serde_json::from_value(json!({
            "contexts": { "nodes": nodes }
        }))
        .unwrap();
        let checks = map_checks(Some(&rollup));
        assert_eq!(checks.state, CheckState::Failed);
        assert_eq!(checks.runs.len(), 8);
        let outcomes: Vec<CheckOutcome> = checks.runs.iter().map(|run| run.outcome).collect();
        let names: Vec<&str> = checks.runs.iter().map(|run| run.name.as_str()).collect();
        assert_eq!(
            outcomes,
            vec![
                CheckOutcome::Failed,
                CheckOutcome::Failed,
                CheckOutcome::Running,
                CheckOutcome::Running,
                CheckOutcome::Passed,
                CheckOutcome::Passed,
                CheckOutcome::Neutral,
                CheckOutcome::Neutral,
            ]
        );
        assert_eq!(
            names,
            vec![
                "a-fail",
                "z-fail",
                "a-run",
                "z-run",
                "a-ok",
                "z-ok",
                "a-neutral",
                "z-neutral"
            ]
        );

        let many: Vec<serde_json::Value> = (0..150)
            .map(|index| {
                json!({
                    "__typename": "CheckRun",
                    "name": format!("job-{index:03}"),
                    "status": "COMPLETED",
                    "conclusion": "SUCCESS",
                })
            })
            .collect();
        let rollup: StatusCheckRollup =
            serde_json::from_value(json!({"contexts": {"nodes": many}})).unwrap();
        assert_eq!(map_checks(Some(&rollup)).runs.len(), 100);
    }

    #[test]
    fn absent_counts_fall_back_to_the_listed_nodes() {
        let rollup: StatusCheckRollup = serde_json::from_value(json!({
            "contexts": {
                "checkRunCountsByState": null,
                "statusContextCountsByState": null,
                "nodes": [
                    {"__typename": "CheckRun", "name": "ok", "status": "COMPLETED", "conclusion": "SUCCESS"},
                    {"__typename": "StatusContext", "context": "wait", "state": "PENDING"}
                ]
            }
        }))
        .unwrap();
        let checks = map_checks(Some(&rollup));
        assert_eq!(checks.total, 2);
        assert_eq!(checks.passed, 1);
        assert_eq!(checks.running, 1);
        assert_eq!(checks.state, CheckState::Running);
    }

    #[test]
    fn missing_rollup_is_no_checks() {
        let checks = map_checks(None);
        assert_eq!(checks.state, CheckState::None);
        assert_eq!(checks.total, 0);
        assert!(checks.runs.is_empty());
    }

    #[test]
    fn checks_that_all_passed_have_a_passed_state() {
        let rollup: StatusCheckRollup = serde_json::from_value(json!({
            "contexts": {
                "checkRunCountsByState": [
                    {"state": "SUCCESS", "count": 1},
                    {"state": "SKIPPED", "count": 1},
                    {"state": "NEUTRAL", "count": 1}
                ],
                "statusContextCountsByState": [
                    {"state": "SUCCESS", "count": 1}
                ],
                "nodes": [
                    {"__typename": "CheckRun", "name": "ok", "status": "COMPLETED", "conclusion": "SUCCESS"}
                ]
            }
        }))
        .unwrap();
        let checks = map_checks(Some(&rollup));
        assert_eq!(checks.state, CheckState::Passed);
        assert_eq!(checks.total, 4);
        assert_eq!(checks.passed, 4);
        assert_eq!(checks.failed, 0);
        assert_eq!(checks.running, 0);
    }

    #[test]
    fn count_types_accept_unknown_states_and_missing_numbers() {
        let unknown_run: CheckRunStateCount =
            serde_json::from_value(json!({"state": "SOMETHING_NEW"})).unwrap();
        assert_eq!(unknown_run.state, Some(CheckRunState::Other));
        assert_eq!(unknown_run.count, None);
        let unknown_status: StatusStateCount =
            serde_json::from_value(json!({"state": "SOMETHING_NEW", "count": 2})).unwrap();
        assert_eq!(unknown_status.state, Some(StatusState::Other));
    }
}
