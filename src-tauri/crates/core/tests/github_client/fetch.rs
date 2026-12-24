//! A pull request in full.

use super::*;

#[tokio::test]
async fn fetch_maps_a_pull_request_in_full() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    let fetched = &fetched[0];
    let pull = &fetched.pull_request;
    let bodies = &fetched.bodies;
    assert_eq!(pull.id, "PR_1");
    assert_eq!(pull.owner, "acme");
    assert_eq!(pull.repo, "web");
    assert_eq!(pull.number, 42);
    assert_eq!(pull.url, "https://github.com/acme/web/pull/42");
    assert_eq!(pull.title, "Add a thing");
    assert_eq!(
        pull.author,
        Some(Person {
            login: "ada".into(),
            avatar_url: Some("https://example.test/ada.png".into()),
            is_bot: false,
        })
    );
    assert_eq!(pull.state, State::Open);
    assert!(!pull.is_draft);
    assert_eq!(pull.base_branch, "main");
    assert_eq!(pull.head_branch, "feature/thing");
    assert_eq!(pull.head_sha, "sha-1");
    assert_eq!(pull.opened_at, ts("2026-05-01T00:00:00Z"));
    assert_eq!(pull.updated_at, ts("2026-05-19T10:00:00Z"));
    assert_eq!(pull.closed_at, None);
    assert_eq!(pull.additions, 10);
    assert_eq!(pull.deletions, 2);
    assert_eq!(pull.changed_files, 3);
    assert_eq!(
        pull.labels,
        vec![Label {
            name: "bug".into(),
            color: "d73a4a".into(),
        }]
    );
    assert_eq!(pull.assignees.len(), 2);
    assert_eq!(pull.assignees[0].login, "ben");
    assert!(pull.assignees[1].is_bot);
    assert!(pull.viewer_can_merge);
    assert_eq!(pull.review_decision, Some(ReviewDecision::Approved));
    assert_eq!(pull.mergeable, Mergeable::Yes);
    assert_eq!(pull.merge_state, MergeState::Clean);
    assert!(pull.auto_merge);
    assert_eq!(
        pull.queue,
        Some(QueuePosition {
            position: 2,
            entered_at: ts("2026-05-19T09:30:00Z"),
            estimated_seconds: Some(300),
        })
    );
    assert_eq!(
        pull.stack,
        Some(StackPosition {
            position: 1,
            size: 2,
        })
    );
    assert_eq!(pull.checks.state, CheckState::Failed);
    assert_eq!(pull.checks.total, 4);
    assert_eq!(pull.checks.passed, 1);
    assert_eq!(pull.checks.failed, 1);
    assert_eq!(pull.checks.running, 2);
    let runs: Vec<(&str, CheckOutcome)> = pull
        .checks
        .runs
        .iter()
        .map(|run| (run.name.as_str(), run.outcome))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("legacy", CheckOutcome::Failed),
            ("lint", CheckOutcome::Running),
            ("wait", CheckOutcome::Queued),
            ("unit", CheckOutcome::Passed),
        ]
    );
    assert_eq!(pull.review_requests.len(), 5);
    assert_eq!(
        pull.review_requests[1].reviewer,
        Reviewer {
            kind: ReviewerKind::Team,
            name: "acme/platform".into(),
            avatar_url: Some("https://example.test/team.png".into()),
        }
    );
    assert!(pull.review_requests[1].as_code_owner);
    assert_eq!(
        pull.review_requests[2].reviewer.kind,
        ReviewerKind::Bot,
        "dependabot"
    );
    assert_eq!(
        pull.review_requests[3].reviewer.kind,
        ReviewerKind::Person,
        "mannequin"
    );
    assert_eq!(
        pull.review_requests[4].reviewer,
        Reviewer {
            kind: ReviewerKind::Hidden,
            name: String::new(),
            avatar_url: None,
        }
    );
    assert_eq!(pull.reviews.len(), 3);
    assert_eq!(pull.reviews[0].id, "R_1");
    assert_eq!(pull.reviews[0].state, ReviewState::Approved);
    assert_eq!(pull.reviews[0].at, ts("2026-05-18T10:00:00Z"));
    assert_eq!(pull.reviews[0].excerpt, "Looks good @ada");
    assert!(pull.reviews[0].mentions_you);
    assert_eq!(pull.reviews[0].commit.as_deref(), Some("sha-0"));
    assert_eq!(pull.reviews[1].id, "R_3");
    assert_eq!(pull.reviews[1].author, None);
    assert_eq!(pull.reviews[1].excerpt, "");
    assert_eq!(pull.reviews[2].id, "R_2");
    assert_eq!(pull.reviews[2].state, ReviewState::Unsubmitted);
    assert_eq!(pull.reviews[2].at, ts("2026-05-19T09:00:00Z"));
    assert!(pull.reviews[2].you_reacted);
    assert_eq!(pull.threads.len(), 2);
    let first_thread = &pull.threads[0];
    assert_eq!(first_thread.id, "T_1");
    assert_eq!(first_thread.line, Some(12));
    let thread_comments: Vec<&str> = first_thread
        .comments
        .iter()
        .map(|comment| comment.id.as_str())
        .collect();
    assert_eq!(thread_comments, vec!["C_1", "C_2"]);
    assert_eq!(first_thread.comments[1].excerpt, "Reply @ada");
    assert!(first_thread.comments[1].mentions_you);
    let second_thread = &pull.threads[1];
    assert_eq!(second_thread.id, "T_2");
    assert_eq!(second_thread.line, None);
    assert_eq!(
        second_thread.resolved_by,
        Some(Person {
            login: "dependabot[bot]".into(),
            avatar_url: None,
            is_bot: true,
        })
    );
    assert_eq!(
        second_thread.comments[0].author.as_ref().unwrap().login,
        "ghost"
    );
    assert!(!second_thread.comments[0].author.as_ref().unwrap().is_bot);
    assert_eq!(bodies.hunks["T_1"], "hunk-first");
    assert_eq!(bodies.hunks["T_2"], "@@ -5 +5 @@");
    assert!(!bodies.hunks.contains_key("T_3"));
    assert!(bodies.comments.contains_key("C_1"));
    assert!(bodies.comments.contains_key("C_2"));
    assert!(!bodies.comments.contains_key("C_hidden"));
    assert!(!bodies.comments.contains_key("C_pending"));
    assert_eq!(pull.comments.len(), 2);
    assert_eq!(pull.comments[0].id, "IC_1");
    assert_eq!(pull.comments[0].author, None);
    assert!(pull.comments[0].you_reacted);
    assert_eq!(pull.comments[1].id, "IC_2");
    assert_eq!(pull.comments[1].excerpt, "Later @ada");
    assert!(pull.comments[1].mentions_you);
    assert!(!bodies.comments.contains_key("IC_hidden"));
    assert_eq!(pull.description.excerpt, "Hi @ada, please check.");
    assert!(pull.description.mentions_you);
    assert!(pull.description.you_reacted);
    assert_eq!(
        bodies.description,
        serde_json::from_str::<Value>(DETAIL).unwrap()["data"]["nodes"][0]["bodyHTML"]
            .as_str()
            .unwrap()
    );
    assert_eq!(pull.events.len(), 15);
    let kinds: Vec<EventKind> = pull.events.iter().map(|event| event.kind).collect();
    assert_eq!(
        kinds,
        vec![
            EventKind::MarkedReady,
            EventKind::MarkedDraft,
            EventKind::ReviewRequested,
            EventKind::ReviewRequestRemoved,
            EventKind::ReviewDismissed,
            EventKind::ForcePushed,
            EventKind::Committed,
            EventKind::Committed,
            EventKind::Reopened,
            EventKind::Merged,
            EventKind::Closed,
            EventKind::Queued,
            EventKind::Dequeued,
            EventKind::AutoMergeEnabled,
            EventKind::AutoMergeDisabled,
        ]
    );
    assert_eq!(pull.events[0].actor.as_ref().unwrap().login, "ada");
    assert_eq!(pull.events[1].actor, None);
    assert!(pull.events[2].actor.as_ref().unwrap().is_bot);
    assert_eq!(
        pull.events[2].reviewer,
        Some(Reviewer {
            kind: ReviewerKind::Team,
            name: "acme/platform".into(),
            avatar_url: None,
        })
    );
    assert_eq!(
        pull.events[3].reviewer.as_ref().unwrap().kind,
        ReviewerKind::Hidden
    );
    assert_eq!(pull.events[4].text.as_deref(), Some("Stale approval"));
    assert_eq!(pull.events[6].text.as_deref(), Some("First commit"));
    assert_eq!(
        pull.events[6].actor,
        Some(Person {
            login: "Ben Git".into(),
            avatar_url: None,
            is_bot: false,
        })
    );
    assert_eq!(pull.events[7].text.as_deref(), Some("Second commit"));
    assert_eq!(pull.events[7].actor.as_ref().unwrap().login, "ada");
    assert_eq!(pull.events[12].text.as_deref(), Some("Failed checks"));
    assert_eq!(pull.events[12].at, ts("2026-05-19T09:03:00Z"));
    assert_eq!(pull.observed, Default::default());
    assert!(bodies.comments.contains_key("R_1"));
    assert!(bodies.comments.contains_key("R_2"));
    assert!(!bodies.comments.contains_key("R_3"));
}

#[tokio::test]
async fn fetch_handles_nulls_and_a_missing_node() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL_NULLS).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    let fetched = &fetched[0];
    let pull = &fetched.pull_request;
    assert_eq!(pull.id, "PR_2");
    assert_eq!(pull.number, 2);
    assert_eq!(pull.url, "");
    assert_eq!(pull.title, "");
    assert_eq!(pull.state, State::Open);
    assert_eq!(pull.author, None);
    assert!(!pull.is_draft);
    assert_eq!(pull.head_sha, "");
    assert_eq!(pull.opened_at, 0);
    assert_eq!(pull.updated_at, 0);
    assert_eq!(pull.closed_at, None);
    assert_eq!(pull.additions, 0);
    assert!(pull.labels.is_empty());
    assert!(pull.assignees.is_empty());
    assert!(!pull.viewer_can_merge);
    assert_eq!(pull.review_decision, None);
    assert_eq!(pull.mergeable, Mergeable::Unknown);
    assert_eq!(pull.merge_state, MergeState::Unknown);
    assert!(!pull.auto_merge);
    assert_eq!(pull.queue, None);
    assert_eq!(pull.stack, None);
    assert_eq!(pull.checks.state, CheckState::None);
    assert_eq!(pull.checks.total, 0);
    assert!(pull.checks.runs.is_empty());
    assert_eq!(pull.review_requests.len(), 2);
    assert_eq!(pull.review_requests[0].reviewer.kind, ReviewerKind::Hidden);
    assert_eq!(pull.review_requests[1].reviewer.kind, ReviewerKind::Hidden);
    assert!(pull.reviews.is_empty());
    assert_eq!(pull.threads.len(), 1);
    assert_eq!(pull.threads[0].id, "T_null");
    assert_eq!(pull.threads[0].line, None);
    assert_eq!(pull.threads[0].resolved_by, None);
    assert_eq!(pull.threads[0].comments[0].id, "C_null");
    assert_eq!(pull.threads[0].comments[0].excerpt, "");
    assert!(pull.comments.is_empty());
    assert_eq!(pull.description.excerpt, "");
    assert!(!pull.description.mentions_you);
    assert!(!pull.description.you_reacted);
    assert_eq!(pull.events.len(), 1);
    assert_eq!(pull.events[0].kind, EventKind::Closed);
    assert_eq!(pull.events[0].at, 0);
    assert_eq!(pull.events[0].actor, None);
    assert_eq!(pull.observed, Default::default());
    assert_eq!(fetched.bodies.description, "");
    assert_eq!(
        fetched.bodies.comments.get("C_null").map(String::as_str),
        Some("")
    );
    assert_eq!(
        fetched.bodies.hunks.get("T_null").map(String::as_str),
        Some("")
    );
}

#[tokio::test]
async fn fetch_omits_a_forbidden_pull_request() {
    let server = MockServer::start().await;
    mount_query(&server, "query Details", DETAIL_FORBIDDEN).await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1", "PR_2"]))
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0].pull_request.id, "PR_2");
    assert_eq!(fetched[0].pull_request.title, "Readable");
    assert!(!fetched[0].pull_request.viewer_can_merge);
}

#[tokio::test]
async fn fetch_follows_more_than_one_hundred_threads() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let threads: Vec<Value> = (0..100)
        .map(|index| {
            json!({
                "id": format!("T_{index}"),
                "isResolved": false,
                "isOutdated": false,
                "path": format!("src/{index}.rs"),
                "line": index,
                "originalLine": index,
                "subjectType": "LINE",
                "resolvedBy": null,
                "comments": {
                    "nodes": [{
                        "id": format!("C_{index}"),
                        "url": format!("https://example.test/c{index}"),
                        "state": "SUBMITTED",
                        "createdAt": "2026-05-19T10:00:00Z",
                        "bodyHTML": "<p>thread</p>",
                        "diffHunk": "@@ -1 +1 @@",
                        "isMinimized": false,
                        "author": null,
                        "reactionGroups": []
                    }]
                }
            })
        })
        .collect();
    body["data"]["nodes"][0]["reviewThreads"] = json!({
        "pageInfo": { "hasNextPage": true, "endCursor": "threads-2" },
        "nodes": threads
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Threads"))
        .and(body_partial_json(json!({
            "variables": { "id": "PR_1", "after": "threads-2" }
        })))
        .respond_with(json_response(THREADS_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let threads = &fetched[0].pull_request.threads;
    assert_eq!(threads.len(), 101);
    assert_eq!(threads[0].id, "T_0");
    assert_eq!(threads[100].id, "T_101");
    assert_eq!(fetched[0].bodies.hunks["T_101"], "@@ -3 +3 @@");
}

#[tokio::test]
async fn fetch_fetches_failed_checks_from_the_second_page() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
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
        .and(body_string_contains("query Details"))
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
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let checks = &fetched[0].pull_request.checks;
    assert_eq!(checks.state, CheckState::Failed);
    assert_eq!(checks.total, 101);
    assert_eq!(checks.failed, 1);
    assert_eq!(checks.runs.len(), 100);
    assert_eq!(checks.runs[0].name, "failure");
}

#[tokio::test]
async fn fetch_fetches_at_most_ten_further_thread_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    body["data"]["nodes"][0]["reviewThreads"] = json!({
        "pageInfo": { "hasNextPage": true, "endCursor": "more" },
        "nodes": [{
            "id": "T_start",
            "isResolved": false,
            "isOutdated": false,
            "path": "src/start.rs",
            "line": 1,
            "originalLine": 1,
            "subjectType": "LINE",
            "resolvedBy": null,
            "comments": {
                "nodes": [{
                    "id": "C_start",
                    "url": "https://example.test/cstart",
                    "state": "SUBMITTED",
                    "createdAt": "2026-05-19T10:00:00Z",
                    "bodyHTML": "<p>start</p>",
                    "diffHunk": "@@ -1 +1 @@",
                    "isMinimized": false,
                    "author": null,
                    "reactionGroups": []
                }]
            }
        }]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let next_page = json!({
        "data": {
            "node": {
                "reviewThreads": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "more" },
                    "nodes": [{
                        "id": "T_more",
                        "isResolved": false,
                        "isOutdated": false,
                        "path": "src/more.rs",
                        "line": 2,
                        "originalLine": 2,
                        "subjectType": "LINE",
                        "resolvedBy": null,
                        "comments": {
                            "nodes": [{
                                "id": "C_more",
                                "url": "https://example.test/cmore",
                                "state": "SUBMITTED",
                                "createdAt": "2026-05-19T10:00:00Z",
                                "bodyHTML": "<p>more</p>",
                                "diffHunk": "@@ -2 +2 @@",
                                "isMinimized": false,
                                "author": null,
                                "reactionGroups": []
                            }]
                        }
                    }]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Threads"))
        .respond_with(ResponseTemplate::new(200).set_body_json(next_page))
        .expect(10)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    assert_eq!(fetched[0].pull_request.threads.len(), 11);
}
