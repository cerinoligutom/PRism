//! Pull requests you opened or reviewed in the past.

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use prism_core::github::{Listed, Whose};
use prism_core::model::{DraftChange, Person, ReviewState, State};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use super::*;

fn rfc(timestamp: i64) -> String {
    OffsetDateTime::from_unix_timestamp(timestamp)
        .unwrap()
        .format(&Rfc3339)
        .unwrap()
}

fn empty_search() -> String {
    r#"{"data":{"search":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}"#.into()
}

#[tokio::test]
async fn list_past_sends_the_exact_search_texts_for_both_kinds_and_ranges() {
    let server = MockServer::start().await;
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&bodies);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(move |request: &Request| {
            captured
                .lock()
                .unwrap()
                .push(String::from_utf8(request.body.clone()).unwrap());
            json_response(&empty_search())
        })
        .mount(&server)
        .await;
    let client = client_against(&server);
    let from = ts("2026-10-26T00:00:00Z");
    let until = ts("2026-11-26T00:00:00Z");
    assert!(
        client
            .list_past(Whose::Yours, from, None)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        client
            .list_past(Whose::Yours, from, Some(until))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        client
            .list_past(Whose::Reviewed, from, None)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        client
            .list_past(Whose::Reviewed, from, Some(until))
            .await
            .unwrap()
            .is_empty()
    );

    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 4);
    let expected = [
        "is:pr author:@me updated:>=2026-10-26T00:00:00Z sort:updated-desc",
        "is:pr author:@me updated:2026-10-26T00:00:00Z..2026-11-26T00:00:00Z sort:updated-desc",
        "is:pr reviewed-by:@me -author:@me updated:>=2026-10-26T00:00:00Z sort:updated-desc",
        "is:pr reviewed-by:@me -author:@me updated:2026-10-26T00:00:00Z..2026-11-26T00:00:00Z sort:updated-desc",
    ];
    for (raw, expected) in bodies.iter().zip(expected) {
        let body: Value = serde_json::from_str(raw).unwrap();
        assert_eq!(body["variables"]["query"], json!(expected));
        assert!(body["variables"]["after"].is_null());
        let query = body["query"].as_str().unwrap();
        assert!(query.contains("query SearchPage"));
        assert!(!query.to_ascii_lowercase().contains("mutation"));
    }
}

#[tokio::test]
async fn list_past_follows_a_second_page() {
    let server = MockServer::start().await;
    let from = ts("2026-01-01T00:00:00Z");
    let query = "is:pr author:@me updated:>=2026-01-01T00:00:00Z sort:updated-desc";
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .and(body_partial_json(json!({
            "variables": {"query": query, "after": null}
        })))
        .respond_with(value_response(&json!({
            "data": {
                "search": {
                    "pageInfo": {"hasNextPage": true, "endCursor": "cursor-1"},
                    "nodes": [{
                        "__typename": "PullRequest",
                        "id": "PR_1",
                        "number": 1,
                        "updatedAt": "2026-01-03T00:00:00Z",
                        "repository": {"name": "web", "owner": {"login": "acme"}}
                    }]
                }
            }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .and(body_partial_json(json!({
            "variables": {"query": query, "after": "cursor-1"}
        })))
        .respond_with(value_response(&json!({
            "data": {
                "search": {
                    "pageInfo": {"hasNextPage": false, "endCursor": null},
                    "nodes": [{
                        "__typename": "PullRequest",
                        "id": "PR_2",
                        "number": 2,
                        "updatedAt": "2026-01-02T00:00:00Z",
                        "repository": {"name": "web", "owner": {"login": "acme"}}
                    }]
                }
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let listed = client_against(&server)
        .list_past(Whose::Yours, from, None)
        .await
        .unwrap();
    assert_eq!(
        listed,
        vec![
            Listed {
                id: "PR_1".into(),
                updated_at: ts("2026-01-03T00:00:00Z"),
            },
            Listed {
                id: "PR_2".into(),
                updated_at: ts("2026-01-02T00:00:00Z"),
            },
        ]
    );
}

#[tokio::test]
async fn list_past_goes_on_after_a_thousand_results_without_doubles() {
    let server = MockServer::start().await;
    let base = ts("2026-06-01T00:00:00Z");
    let from = ts("2026-01-01T00:00:00Z");
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&requests);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(move |request: &Request| {
            counter.fetch_add(1, Ordering::SeqCst);
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let query = body["variables"]["query"].as_str().unwrap();
            let after = body["variables"]["after"].as_str();
            if query.contains("updated:>=") {
                let page: usize = match after {
                    Some(cursor) => cursor.strip_prefix("c").unwrap().parse().unwrap(),
                    None => 0,
                };
                let nodes: Vec<Value> = (0..100)
                    .map(|offset| {
                        let index = page * 100 + offset;
                        json!({
                            "__typename": "PullRequest",
                            "id": format!("PR_{index}"),
                            "number": index + 1,
                            "updatedAt": rfc(base - index as i64),
                            "repository": {"name": "web", "owner": {"login": "acme"}}
                        })
                    })
                    .collect();
                let has_next = page < 9;
                let end_cursor = has_next.then(|| format!("c{}", page + 1));
                json_response(
                    &json!({
                        "data": {
                            "search": {
                                "pageInfo": {
                                    "hasNextPage": has_next,
                                    "endCursor": end_cursor
                                },
                                "nodes": nodes
                            }
                        }
                    })
                    .to_string(),
                )
            } else {
                assert!(query.contains(&format!("..{} ", rfc(base - 999))));
                assert!(after.is_none());
                json_response(
                    &json!({
                        "data": {
                            "search": {
                                "pageInfo": {"hasNextPage": false, "endCursor": null},
                                "nodes": [
                                    {
                                        "__typename": "PullRequest",
                                        "id": "PR_999",
                                        "number": 1000,
                                        "updatedAt": rfc(base - 999),
                                        "repository": {"name": "web", "owner": {"login": "acme"}}
                                    },
                                    {
                                        "__typename": "PullRequest",
                                        "id": "PR_1000",
                                        "number": 1001,
                                        "updatedAt": rfc(base - 1_000),
                                        "repository": {"name": "web", "owner": {"login": "acme"}}
                                    },
                                    {
                                        "__typename": "PullRequest",
                                        "id": "PR_1001",
                                        "number": 1002,
                                        "updatedAt": rfc(base - 1_001),
                                        "repository": {"name": "web", "owner": {"login": "acme"}}
                                    }
                                ]
                            }
                        }
                    })
                    .to_string(),
                )
            }
        })
        .mount(&server)
        .await;

    let listed = client_against(&server)
        .list_past(Whose::Yours, from, None)
        .await
        .unwrap();
    assert_eq!(requests.load(Ordering::SeqCst), 11);
    assert_eq!(listed.len(), 1_002);
    let ids: HashSet<&str> = listed.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids.len(), 1_002);
    assert_eq!(listed.first().unwrap().id, "PR_0");
    assert_eq!(listed.first().unwrap().updated_at, base);
    assert_eq!(listed.last().unwrap().id, "PR_1001");
    assert_eq!(listed.last().unwrap().updated_at, base - 1_001);
    assert!(
        listed
            .windows(2)
            .all(|pair| pair[0].updated_at >= pair[1].updated_at)
    );
}

#[tokio::test]
async fn list_past_goes_on_when_github_holds_some_of_a_thousand_back() {
    let server = MockServer::start().await;
    let base = ts("2026-06-01T00:00:00Z");
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&requests);
    let node = move |index: usize| {
        json!({
            "__typename": "PullRequest",
            "id": format!("PR_{index}"),
            "number": index + 1,
            "updatedAt": rfc(base - index as i64),
            "repository": {"name": "web", "owner": {"login": "acme"}}
        })
    };
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(move |request: &Request| {
            counter.fetch_add(1, Ordering::SeqCst);
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let is_first_search = body["variables"]["query"]
                .as_str()
                .unwrap()
                .contains("updated:>=");
            let page: usize = body["variables"]["after"].as_str().map_or(0, |cursor| {
                cursor.strip_prefix("c").unwrap().parse().unwrap()
            });
            let nodes: Vec<Value> = if is_first_search {
                (page * 100..page * 100 + 99).map(node).collect()
            } else {
                vec![node(998), node(1_000)]
            };
            let has_next = is_first_search && page < 9;
            json_response(
                &json!({
                    "data": {
                        "search": {
                            "pageInfo": {
                                "hasNextPage": has_next,
                                "endCursor": has_next.then(|| format!("c{}", page + 1))
                            },
                            "nodes": nodes
                        }
                    }
                })
                .to_string(),
            )
        })
        .mount(&server)
        .await;

    let listed = client_against(&server)
        .list_past(Whose::Yours, ts("2026-01-01T00:00:00Z"), None)
        .await
        .unwrap();
    assert_eq!(requests.load(Ordering::SeqCst), 11);
    assert_eq!(listed.len(), 991);
    assert_eq!(listed.last().unwrap().id, "PR_1000");
}

#[tokio::test]
async fn list_past_stops_when_the_until_does_not_move() {
    let server = MockServer::start().await;
    let base = ts("2026-06-01T00:00:00Z");
    let from = ts("2026-01-01T00:00:00Z");
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&requests);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query SearchPage"))
        .respond_with(move |request: &Request| {
            counter.fetch_add(1, Ordering::SeqCst);
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let after = body["variables"]["after"].as_str();
            let query = body["variables"]["query"].as_str().unwrap();
            let first_search = query.contains("updated:>=");
            if first_search {
                assert!(query.contains("updated:>="));
            } else {
                assert!(query.contains(&format!("..{} ", rfc(base))));
            }
            let page: usize = match after {
                Some(cursor) => cursor.strip_prefix("c").unwrap().parse().unwrap(),
                None => 0,
            };
            let search_index = if first_search { 0 } else { 1 };
            let nodes: Vec<Value> = (0..100)
                .map(|offset| {
                    let index = search_index * 1_000 + page * 100 + offset;
                    json!({
                        "__typename": "PullRequest",
                        "id": format!("PR_{index}"),
                        "number": index + 1,
                        "updatedAt": rfc(base),
                        "repository": {"name": "web", "owner": {"login": "acme"}}
                    })
                })
                .collect();
            let has_next = page < 9;
            let end_cursor = has_next.then(|| format!("c{}", page + 1));
            json_response(
                &json!({
                    "data": {
                        "search": {
                            "pageInfo": {
                                "hasNextPage": has_next,
                                "endCursor": end_cursor
                            },
                            "nodes": nodes
                        }
                    }
                })
                .to_string(),
            )
        })
        .mount(&server)
        .await;

    let listed = client_against(&server)
        .list_past(Whose::Yours, from, None)
        .await
        .unwrap();
    assert_eq!(requests.load(Ordering::SeqCst), 20);
    assert_eq!(listed.len(), 2_000);
}

#[tokio::test]
async fn fetch_past_maps_your_own_pull_requests_and_keeps_dismissed_reviews() {
    let server = MockServer::start().await;
    let wanted = ids(&["PR_Y1", "PR_Y2", "PR_null"]);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Past"))
        .and(body_partial_json(json!({
            "variables": {"ids": wanted, "reviewed": false, "me": "ada"}
        })))
        .respond_with(json_response(PAST_YOURS))
        .expect(1)
        .mount(&server)
        .await;

    let past = client_against(&server)
        .fetch_past(Whose::Yours, &wanted)
        .await
        .unwrap();
    assert_eq!(past.len(), 2);
    let first = &past[0];
    assert_eq!(first.id, "PR_Y1");
    assert_eq!(first.owner, "acme");
    assert_eq!(first.repo, "web");
    assert_eq!(first.number, 7);
    assert_eq!(first.url, "https://github.com/acme/web/pull/7");
    assert_eq!(first.title, "Tidy the parser");
    assert_eq!(
        first.author,
        Some(Person {
            login: "ada".into(),
            avatar_url: Some("https://example.test/ada.png".into()),
            is_bot: false,
        })
    );
    assert!(first.is_yours);
    assert_eq!(first.state, State::Merged);
    assert!(!first.is_draft);
    assert_eq!(first.opened_at, ts("2026-01-01T00:00:00Z"));
    assert_eq!(first.updated_at, ts("2026-01-05T00:00:00Z"));
    assert_eq!(first.closed_at, Some(ts("2026-01-05T12:00:00Z")));
    assert_eq!(first.additions, 120);
    assert_eq!(first.deletions, 30);
    assert_eq!(
        first.draft_changes,
        vec![
            DraftChange {
                at: ts("2026-01-01T06:00:00Z"),
                is_draft: true,
            },
            DraftChange {
                at: ts("2026-01-01T12:00:00Z"),
                is_draft: false,
            },
        ]
    );
    assert!(first.asked_at.is_empty());
    let states: Vec<(Option<&str>, ReviewState, i64, i64)> = first
        .reviews
        .iter()
        .map(|review| {
            (
                review.author.as_ref().map(|author| author.login.as_str()),
                review.state,
                review.at,
                review.comments,
            )
        })
        .collect();
    assert_eq!(
        states,
        vec![
            (
                Some("dependabot[bot]"),
                ReviewState::Approved,
                ts("2026-01-02T00:00:00Z"),
                0,
            ),
            (
                Some("ben"),
                ReviewState::ChangesRequested,
                ts("2026-01-03T00:00:00Z"),
                0,
            ),
            (
                Some("cara"),
                ReviewState::Dismissed,
                ts("2026-01-03T12:00:00Z"),
                0,
            ),
            (None, ReviewState::Commented, ts("2026-01-04T00:00:00Z"), 0),
        ]
    );
    assert!(first.reviews[0].author.as_ref().unwrap().is_bot);

    let second = &past[1];
    assert_eq!(second.id, "PR_Y2");
    assert_eq!(second.state, State::Closed);
    assert_eq!(second.closed_at, Some(ts("2026-01-02T06:00:00Z")));
    assert_eq!(second.author, None);
    assert!(second.is_yours);
    assert!(second.draft_changes.is_empty());
    assert!(second.asked_at.is_empty());
    assert!(second.reviews.is_empty());
}

#[tokio::test]
async fn fetch_past_maps_reviewed_pull_requests_with_your_reviews_only() {
    let server = MockServer::start().await;
    let wanted = ids(&["PR_R1", "PR_R2", "PR_null"]);
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Past"))
        .and(body_partial_json(json!({
            "variables": {"ids": wanted, "reviewed": true, "me": "ada"}
        })))
        .respond_with(json_response(PAST_REVIEWED))
        .expect(1)
        .mount(&server)
        .await;

    let past = client_against(&server)
        .fetch_past(Whose::Reviewed, &wanted)
        .await
        .unwrap();
    assert_eq!(past.len(), 2);
    let first = &past[0];
    assert_eq!(first.id, "PR_R1");
    assert_eq!(first.owner, "acme");
    assert_eq!(first.repo, "api");
    assert_eq!(first.number, 12);
    assert!(!first.is_yours);
    assert!(first.is_draft);
    assert_eq!(first.state, State::Open);
    assert_eq!(first.closed_at, None);
    assert_eq!(
        first.author,
        Some(Person {
            login: "ben".into(),
            avatar_url: Some("https://example.test/ben.png".into()),
            is_bot: false,
        })
    );
    assert_eq!(
        first.draft_changes,
        vec![
            DraftChange {
                at: ts("2026-02-01T02:00:00Z"),
                is_draft: true,
            },
            DraftChange {
                at: ts("2026-02-01T04:00:00Z"),
                is_draft: false,
            },
        ]
    );
    assert_eq!(first.asked_at, vec![ts("2026-02-01T06:00:00Z")]);
    let reviews: Vec<(Option<&Person>, ReviewState, i64, i64)> = first
        .reviews
        .iter()
        .map(|review| {
            (
                review.author.as_ref(),
                review.state,
                review.at,
                review.comments,
            )
        })
        .collect();
    assert_eq!(
        reviews,
        vec![
            (None, ReviewState::Commented, ts("2026-02-02T00:00:00Z"), 0),
            (None, ReviewState::Approved, ts("2026-02-03T00:00:00Z"), 2,),
            (None, ReviewState::Approved, ts("2026-02-04T00:00:00Z"), 4,),
        ]
    );

    let second = &past[1];
    assert_eq!(second.id, "PR_R2");
    assert!(!second.is_yours);
    assert_eq!(second.state, State::Closed);
    assert_eq!(second.closed_at, Some(ts("2026-02-02T12:00:00Z")));
    assert!(second.reviews.is_empty());
}

#[tokio::test]
async fn fetch_past_with_no_ids_makes_no_request() {
    let server = MockServer::start().await;
    let past = client_against(&server)
        .fetch_past(Whose::Reviewed, &[])
        .await
        .unwrap();
    assert!(past.is_empty());
    assert!(server.received_requests().await.unwrap().is_empty());
}
