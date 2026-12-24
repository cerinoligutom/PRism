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

fn workflow_check(
    name: &str,
    status: &str,
    conclusion: Option<&str>,
    workflow: &str,
    event: &str,
    run_number: i64,
) -> serde_json::Value {
    json!({
        "__typename": "CheckRun",
        "name": name,
        "status": status,
        "conclusion": conclusion,
        "checkSuite": {
            "workflowRun": {
                "runNumber": run_number,
                "event": event,
                "workflow": { "name": workflow }
            }
        }
    })
}

fn rollup_with(nodes: Vec<serde_json::Value>) -> StatusCheckRollup {
    serde_json::from_value(json!({
        "contexts": {
            "pageInfo": { "hasNextPage": false, "endCursor": null },
            "nodes": nodes
        }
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
fn a_status_has_the_time_it_got_its_state() {
    let cases = [
        ("PENDING", Some(1100), None),
        ("EXPECTED", Some(1100), None),
        ("SUCCESS", None, Some(1100)),
        ("FAILURE", None, Some(1100)),
        ("ERROR", None, Some(1100)),
    ];
    for (state, started_at, finished_at) in cases {
        let node = serde_json::from_value(json!({
            "__typename": "StatusContext",
            "context": "deploy-preview",
            "state": state,
            "createdAt": "1970-01-01T00:18:20Z",
        }))
        .unwrap();
        let run = map_context(&node).unwrap();
        assert_eq!(
            (run.started_at, run.finished_at),
            (started_at, finished_at),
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
            "pageInfo": {"hasNextPage": true, "endCursor": "more"},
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
                {"__typename": "CheckRun", "name": "ok", "status": "COMPLETED", "conclusion": "SUCCESS"},
                {"__typename": "CheckRun", "name": "skip", "status": "COMPLETED", "conclusion": "SKIPPED"},
                {"__typename": "CheckRun", "name": "neutral", "status": "COMPLETED", "conclusion": "NEUTRAL"},
                {"__typename": "StatusContext", "context": "ci", "state": "SUCCESS"}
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
fn all_read_contexts_are_counted_from_the_kept_runs_instead_of_github_counts() {
    let rollup: StatusCheckRollup = serde_json::from_value(json!({
        "contexts": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "checkRunCountsByState": [
                {"state": "FAILURE", "count": 9}
            ],
            "nodes": [
                workflow_check("test", "COMPLETED", Some("SUCCESS"), "CI", "push", 2)
            ]
        }
    }))
    .unwrap();
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Passed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.passed, 1);
    assert_eq!(checks.failed, 0);
}

#[test]
fn newer_workflow_run_replaces_an_older_cancelled_one() {
    let rollup = rollup_with(vec![
        workflow_check("test", "COMPLETED", Some("CANCELLED"), "CI", "push", 412),
        workflow_check("test", "COMPLETED", Some("SUCCESS"), "CI", "push", 413),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Passed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.passed, 1);
    assert_eq!(checks.failed, 0);
    assert_eq!(checks.runs.len(), 1);
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Passed);
    assert_eq!(checks.runs[0].workflow.as_deref(), Some("CI"));
}

#[test]
fn same_run_failure_survives_a_skipped_job_of_the_same_name() {
    let rollup = rollup_with(vec![
        workflow_check("test", "COMPLETED", Some("SKIPPED"), "CI", "push", 7),
        workflow_check("test", "COMPLETED", Some("FAILURE"), "CI", "push", 7),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs.len(), 1);
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Failed);
}

#[test]
fn a_failed_rerun_replaces_an_earlier_pass() {
    let rollup = rollup_with(vec![
        workflow_check("test", "COMPLETED", Some("SUCCESS"), "CI", "push", 1),
        workflow_check("test", "COMPLETED", Some("FAILURE"), "CI", "push", 2),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Failed);
}

#[test]
fn a_newer_running_run_replaces_an_older_pass() {
    let rollup = rollup_with(vec![
        workflow_check("test", "COMPLETED", Some("SUCCESS"), "CI", "push", 1),
        workflow_check("test", "IN_PROGRESS", None, "CI", "push", 2),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Running);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.running, 1);
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Running);
}

#[test]
fn a_skipped_rerun_does_not_replace_a_failure() {
    let rollup = rollup_with(vec![
        workflow_check("test", "COMPLETED", Some("FAILURE"), "CI", "push", 1),
        workflow_check("test", "COMPLETED", Some("SKIPPED"), "CI", "push", 2),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Failed);
}

#[test]
fn runs_from_other_events_and_workflows_are_all_kept() {
    let rollup = rollup_with(vec![
        workflow_check("build", "COMPLETED", Some("SUCCESS"), "CI", "push", 1),
        workflow_check(
            "build",
            "COMPLETED",
            Some("SUCCESS"),
            "CI",
            "pull_request",
            2,
        ),
        workflow_check("build", "COMPLETED", Some("SUCCESS"), "Deploy", "push", 3),
    ]);
    let checks = map_checks(Some(&rollup));
    assert_eq!(checks.state, CheckState::Passed);
    assert_eq!(checks.total, 3);
    assert_eq!(checks.passed, 3);
    assert_eq!(checks.runs.len(), 3);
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
