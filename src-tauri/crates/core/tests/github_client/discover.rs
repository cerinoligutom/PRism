//! Which pull requests there are.

use super::*;

#[tokio::test]
async fn discover_combines_searches_and_tracked_repositories() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER).await;
    mount_query(&server, "query OpenPullRequests", REPOSITORIES).await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    assert!(discovery.unreadable.is_empty());
    assert_eq!(discovery.pull_requests.len(), 6);
    assert_eq!(
        discovery.viewer,
        Person {
            login: "ada".into(),
            avatar_url: Some("https://example.test/ada.png".into()),
            is_bot: false,
        }
    );
    let by_id = |id: &str| {
        discovery
            .pull_requests
            .iter()
            .find(|pull| pull.id == id)
            .unwrap()
    };
    let first = by_id("PR_1");
    assert_eq!(first.owner, "acme");
    assert_eq!(first.repo, "web");
    assert_eq!(first.number, 1);
    assert_eq!(first.updated_at, ts("2026-01-02T00:00:00Z"));
    assert_eq!(
        first.found,
        Found {
            involved: true,
            tracked: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_4").found,
        Found {
            team_review: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_2").found,
        Found {
            involved: true,
            ..Found::default()
        }
    );
    assert_eq!(
        by_id("PR_9").found,
        Found {
            tracked: true,
            ..Found::default()
        }
    );
    assert_eq!(by_id("PR_6").owner, "acme");
    assert_eq!(by_id("PR_6").repo, "api");
    assert_eq!(
        by_id("PR_6").found,
        Found {
            involved: true,
            ..Found::default()
        }
    );
}

#[tokio::test]
async fn discover_follows_more_pages_with_search_variables() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_MORE).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .and(body_partial_json(json!({
            "variables": {
                "query": "is:pr state:open archived:false author:@me sort:updated-desc",
                "after": "authored-2"
            }
        })))
        .respond_with(json_response(DISCOVER_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(discovery.is_complete);
    assert_eq!(
        discovery.viewer,
        Person {
            login: "ada".into(),
            avatar_url: None,
            is_bot: false,
        }
    );
    let mut found: Vec<&str> = discovery
        .pull_requests
        .iter()
        .map(|pull| pull.id.as_str())
        .collect();
    found.sort();
    assert_eq!(found, vec!["PR_1", "PR_2"]);
}

#[tokio::test]
async fn discover_marks_incomplete_beyond_five_search_pages() {
    let server = MockServer::start().await;
    let initial = json!({
        "data": {
            "authored": {
                "pageInfo": { "hasNextPage": true, "endCursor": "c1" },
                "nodes": [{
                    "__typename": "PullRequest",
                    "id": "PR_1",
                    "number": 1,
                    "updatedAt": "2026-01-02T00:00:00Z",
                    "repository": { "name": "web", "owner": { "login": "acme" } }
                }]
            },
            "asked": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "team": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "involved": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] },
            "reviewed": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Discover"))
        .respond_with(value_response(&initial))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "search": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "c1" },
                    "nodes": []
                }
            }
        })))
        .expect(4)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(!discovery.is_complete);
    assert_eq!(discovery.pull_requests.len(), 1);
}

#[tokio::test]
async fn discover_ignores_a_count_without_matching_results() {
    let server = MockServer::start().await;
    let empty = json!({ "issueCount": 0, "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": [] });
    let initial = json!({
        "data": {
            "viewer": { "login": "ada", "avatarUrl": null },
            "authored": {
                "issueCount": 999,
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "nodes": [{
                    "__typename": "PullRequest",
                    "id": "PR_1",
                    "number": 1,
                    "updatedAt": "2026-01-02T00:00:00Z",
                    "repository": { "name": "web", "owner": { "login": "acme" } }
                }]
            },
            "asked": empty,
            "team": empty,
            "involved": empty,
            "reviewed": empty
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Discover"))
        .respond_with(value_response(&initial))
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&[]).await.unwrap();
    assert!(discovery.is_complete);
    assert_eq!(discovery.pull_requests.len(), 1);
}

#[tokio::test]
async fn discover_follows_tracked_repository_pages() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": null }
        })))
        .respond_with(json_response(REPOSITORIES_MORE))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": "repo-2" }
        })))
        .respond_with(json_response(REPOSITORIES_PAGE2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    let mut found: Vec<(&str, bool)> = discovery
        .pull_requests
        .iter()
        .map(|pull| (pull.id.as_str(), pull.found.tracked))
        .collect();
    found.sort();
    assert_eq!(found, vec![("PR_1", true), ("PR_10", true)]);
}

#[tokio::test]
async fn discover_reports_an_unreadable_repository_and_keeps_the_others() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(json_response(REPOSITORIES_FORBIDDEN))
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[
            ("acme".into(), "web".into()),
            ("secret".into(), "repo".into()),
        ])
        .await
        .unwrap();
    assert_eq!(discovery.unreadable, vec!["secret/repo"]);
    assert_eq!(discovery.pull_requests.len(), 1);
    assert_eq!(discovery.pull_requests[0].id, "PR_1");
    assert!(discovery.pull_requests[0].found.tracked);
}

#[tokio::test]
async fn discover_sends_ten_repositories_in_one_request_with_variables() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    let tracked: Vec<(String, String)> = (0..10)
        .map(|index| (format!("acme{index}"), format!("project{index}")))
        .collect();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&bodies);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(move |request: &Request| {
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8(request.body.clone()).unwrap());
            json_response(REPOSITORIES_TEN)
        })
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server).discover(&tracked).await.unwrap();
    assert!(discovery.unreadable.is_empty());
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 1);
    let body: Value = serde_json::from_str(&bodies[0]).unwrap();
    let query = body["query"].as_str().unwrap();
    assert!(!query.to_ascii_lowercase().contains("mutation"));
    assert!(!query.contains("acme0"));
    assert!(!query.contains("project0"));
    for index in 0..10 {
        assert_eq!(
            body["variables"][format!("owner{index}")],
            json!(format!("acme{index}"))
        );
        assert_eq!(
            body["variables"][format!("name{index}")],
            json!(format!("project{index}"))
        );
        assert_eq!(body["variables"][format!("after{index}")], Value::Null);
    }
}

#[tokio::test]
async fn discover_stops_at_two_hundred_pull_requests_per_repository() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": null }
        })))
        .respond_with(json_response(REPOSITORIES_MORE))
        .expect(1)
        .mount(&server)
        .await;
    let page2 = json!({
        "data": {
            "repo0": {
                "pullRequests": {
                    "pageInfo": { "hasNextPage": true, "endCursor": "repo-3" },
                    "nodes": [{
                        "__typename": "PullRequest",
                        "id": "PR_10",
                        "number": 10,
                        "updatedAt": "2026-01-10T00:00:00Z",
                        "repository": { "name": "web", "owner": { "login": "acme" } }
                    }]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .and(body_partial_json(json!({
            "variables": { "owner0": "acme", "name0": "web", "after0": "repo-2" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(page2))
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.is_complete);
    let mut found: Vec<&str> = discovery
        .pull_requests
        .iter()
        .map(|pull| pull.id.as_str())
        .collect();
    found.sort();
    assert_eq!(found, vec!["PR_1", "PR_10"]);
}

#[tokio::test]
async fn discover_queries_only_the_repositories_it_tracks() {
    let server = MockServer::start().await;
    mount_query(&server, "query Discover", DISCOVER_EMPTY).await;
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&bodies);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query OpenPullRequests"))
        .respond_with(move |request: &Request| {
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8(request.body.clone()).unwrap());
            json_response(REPOSITORIES)
        })
        .expect(1)
        .mount(&server)
        .await;
    let discovery = client_against(&server)
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    assert!(discovery.unreadable.is_empty());
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 1);
    let body: Value = serde_json::from_str(&bodies[0]).unwrap();
    let query = body["query"].as_str().unwrap();
    assert!(query.contains("repo0:"));
    assert!(query.contains("fragment OpenPrs on PullRequestConnection"));
    assert!(!query.contains("repo1:"));
    assert!(!query.contains("$owner1"));
    assert!(!query.contains("$name1"));
    assert!(!query.contains("$after1"));
    assert!(!query.contains("acme"));
    assert!(!query.contains("web"));
    assert_eq!(body["variables"]["owner0"], json!("acme"));
    assert_eq!(body["variables"]["name0"], json!("web"));
    assert_eq!(body["variables"]["after0"], Value::Null);
    assert!(body["variables"].get("owner1").is_none());
    assert!(body["variables"].get("name1").is_none());
    assert!(body["variables"].get("after1").is_none());
}
