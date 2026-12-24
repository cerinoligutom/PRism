//! The small query that finds out which pull requests have changed.

use super::*;

#[tokio::test]
async fn check_maps_pulse_and_updates_the_rate_budget() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(
            json_response(PULSE)
                .insert_header("x-ratelimit-limit", "5000")
                .insert_header("x-ratelimit-remaining", "4999")
                .insert_header("x-ratelimit-used", "1")
                .insert_header("x-ratelimit-reset", "9999999999"),
        )
        .mount(&server)
        .await;
    let client = client_against(&server);
    let checks = client.check(&ids(&["PR_1"])).await.unwrap();
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "PR_1");
    assert_eq!(check.updated_at, ts("2026-05-19T10:00:00Z"));
    assert_eq!(check.state, State::Open);
    assert!(!check.is_draft);
    assert_eq!(check.head_sha, "sha-1");
    assert_eq!(check.review_decision, Some(ReviewDecision::Approved));
    assert_eq!(check.mergeable, Mergeable::Yes);
    assert_eq!(check.merge_state, MergeState::Clean);
    assert!(check.auto_merge);
    assert_eq!(
        check.queue,
        Some(QueuePosition {
            position: 1,
            entered_at: ts("2026-05-19T09:30:00Z"),
            estimated_seconds: Some(120),
        })
    );
    assert_eq!(
        check.stack,
        Some(StackPosition {
            position: 2,
            size: 3,
        })
    );
    assert_eq!(check.checks.state, CheckState::Failed);
    assert_eq!(check.checks.total, 3);
    assert_eq!(check.checks.passed, 1);
    assert_eq!(check.checks.failed, 1);
    assert_eq!(check.checks.running, 1);
    let runs: Vec<(&str, CheckOutcome)> = check
        .checks
        .runs
        .iter()
        .map(|run| (run.name.as_str(), run.outcome))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("build", CheckOutcome::Failed),
            ("deploy", CheckOutcome::Running),
            ("unit", CheckOutcome::Passed),
        ]
    );
    assert_eq!(check.checks.runs[2].workflow.as_deref(), Some("CI"));
    assert_eq!(
        check.checks.runs[2].started_at,
        Some(ts("2026-05-19T09:00:00Z"))
    );
    assert_eq!(check.threads.len(), 2);
    assert_eq!(
        check.threads[0].resolved_by,
        Some(Person {
            login: "ben".into(),
            avatar_url: Some("https://example.test/ben.png".into()),
            is_bot: false,
        })
    );
    assert!(check.threads[1].is_outdated);
    assert_eq!(check.threads[1].resolved_by, None);
    let budget = client.rate().budget().unwrap();
    assert_eq!(budget.remaining, 4999);
    assert_eq!(budget.limit, 5000);
}

#[tokio::test]
async fn check_keeps_null_fields_as_defaults_and_skips_null_nodes() {
    let server = MockServer::start().await;
    mount_query(&server, "query Pulse", PULSE_NULLS).await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "PR_2");
    assert_eq!(check.updated_at, 0);
    assert!(!check.is_draft);
    assert_eq!(check.head_sha, "");
    assert_eq!(check.review_decision, None);
    assert_eq!(check.mergeable, Mergeable::Unknown);
    assert_eq!(check.merge_state, MergeState::Unknown);
    assert!(!check.auto_merge);
    assert_eq!(check.queue, None);
    assert_eq!(check.stack, None);
    assert_eq!(check.checks.state, CheckState::None);
    assert_eq!(check.checks.total, 0);
    assert!(check.checks.runs.is_empty());
    assert_eq!(check.threads.len(), 1);
    assert!(!check.threads[0].is_resolved);
    assert!(!check.threads[0].is_outdated);
    assert_eq!(check.threads[0].resolved_by, None);
}

#[tokio::test]
async fn check_fetches_failed_checks_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    let passed: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "__typename": "CheckRun",
                "name": format!("pass-{index:03}"),
                "status": "COMPLETED",
                "conclusion": "SUCCESS",
            })
        })
        .collect();
    contexts["checkRunCountsByState"] =
        json!([{ "state": "SUCCESS", "count": 100 }, { "state": "FAILURE", "count": 1 }]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!(passed);
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "check-2" });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "check-2" }
        })))
        .respond_with(json_response(CONTEXTS_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &checks[0].checks;
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 101);
    assert_eq!(checks.passed, 100);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs.len(), 100);
    assert_eq!(checks.runs[0].name, "failure");
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Failed);
    assert_eq!(
        checks
            .runs
            .iter()
            .filter(|run| run.outcome == CheckOutcome::Failed)
            .count(),
        1
    );
}

#[tokio::test]
async fn check_fetches_at_most_five_further_check_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    let passed: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "__typename": "CheckRun",
                "name": format!("pass-{index:03}"),
                "status": "COMPLETED",
                "conclusion": "SUCCESS",
            })
        })
        .collect();
    contexts["checkRunCountsByState"] =
        json!([{ "state": "SUCCESS", "count": 100 }, { "state": "FAILURE", "count": 1 }]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!(passed);
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "more" });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let next_page = json!({
        "data": {
            "node": {
                "statusCheckRollup": {
                    "contexts": {
                        "pageInfo": { "hasNextPage": true, "endCursor": "more" },
                        "nodes": [{
                            "__typename": "CheckRun",
                            "name": "still-passing",
                            "status": "COMPLETED",
                            "conclusion": "SUCCESS"
                        }]
                    }
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .respond_with(ResponseTemplate::new(200).set_body_json(next_page))
        .expect(5)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(checks[0].checks.state, CheckState::Failed);
    assert_eq!(checks[0].checks.failed, 1);
    assert_eq!(checks[0].checks.total, 101);
    assert_eq!(checks[0].checks.runs.len(), 100);
}

#[tokio::test]
async fn check_uses_the_latest_workflow_run_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(PULSE).unwrap();
    let contexts = &mut body["data"]["nodes"][0]["statusCheckRollup"]["contexts"];
    contexts["pageInfo"] = json!({ "hasNextPage": true, "endCursor": "runs-2" });
    contexts["checkRunCountsByState"] = json!([
        { "state": "CANCELLED", "count": 1 },
        { "state": "SUCCESS", "count": 1 }
    ]);
    contexts["statusContextCountsByState"] = json!([]);
    contexts["nodes"] = json!([{
        "__typename": "CheckRun",
        "name": "build",
        "status": "COMPLETED",
        "conclusion": "CANCELLED",
        "checkSuite": {
            "workflowRun": {
                "runNumber": 412,
                "event": "push",
                "workflow": { "name": "CI" }
            }
        }
    }]);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Pulse"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let second_page = json!({
        "data": {
            "node": {
                "statusCheckRollup": {
                    "contexts": {
                        "pageInfo": { "hasNextPage": false, "endCursor": null },
                        "nodes": [{
                            "__typename": "CheckRun",
                            "name": "build",
                            "status": "COMPLETED",
                            "conclusion": "SUCCESS",
                            "checkSuite": {
                                "workflowRun": {
                                    "runNumber": 413,
                                    "event": "push",
                                    "workflow": { "name": "CI" }
                                }
                            }
                        }]
                    }
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query CheckContexts"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "runs-2" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(second_page))
        .expect(1)
        .mount(&server)
        .await;
    let checks = client_against(&server)
        .check(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &checks[0].checks;
    assert_eq!(checks.state, CheckState::Passed);
    assert_eq!(checks.total, 1);
    assert_eq!(checks.passed, 1);
    assert_eq!(checks.failed, 0);
    assert_eq!(checks.runs.len(), 1);
    assert_eq!(checks.runs[0].name, "build");
    assert_eq!(checks.runs[0].outcome, CheckOutcome::Passed);
    assert_eq!(checks.runs[0].workflow.as_deref(), Some("CI"));
}
