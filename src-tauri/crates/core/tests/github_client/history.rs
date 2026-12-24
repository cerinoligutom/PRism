//! Comments and reviews that don't fit into the first page.

use super::*;

fn history_comment(id: &str, at: &str) -> Value {
    json!({
        "id": id,
        "url": format!("https://example.test/{id}"),
        "createdAt": at,
        "bodyHTML": format!("<p>{id}</p>"),
        "isMinimized": false,
        "author": null,
        "reactionGroups": []
    })
}

fn history_review(id: &str, at: &str) -> Value {
    json!({
        "id": id,
        "url": format!("https://example.test/{id}"),
        "state": "COMMENTED",
        "submittedAt": at,
        "createdAt": at,
        "bodyHTML": format!("<p>{id}</p>"),
        "author": null,
        "commit": { "oid": "sha-1" },
        "reactionGroups": []
    })
}

#[tokio::test]
async fn fetch_follows_earlier_comments_and_reviews_in_one_request() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-18T09:00:00Z")]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let first_page = json!({
        "data": {
            "node": {
                "comments": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_comment("C_old", "2026-05-17T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_review("R_old", "2026-05-17T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": "comments-2",
                "reviewsBefore": "reviews-2",
                "includeComments": true,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&first_page))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    let comment_ids: Vec<&str> = pull
        .comments
        .iter()
        .map(|comment| comment.id.as_str())
        .collect();
    assert_eq!(comment_ids, vec!["C_old", "C_new"]);
    let review_ids: Vec<&str> = pull
        .reviews
        .iter()
        .map(|review| review.id.as_str())
        .collect();
    assert_eq!(review_ids, vec!["R_old", "R_new"]);
}

#[tokio::test]
async fn fetch_leaves_a_complete_history_connection_out_with_include() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-19T09:00:00Z")]
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query Details"))
        .respond_with(value_response(&body))
        .mount(&server)
        .await;
    let first_page = json!({
        "data": {
            "node": {
                "comments": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_comment("C_old", "2026-05-17T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-3" },
                    "nodes": [history_review("R_mid", "2026-05-18T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": "comments-2",
                "reviewsBefore": "reviews-2",
                "includeComments": true,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&first_page))
        .expect(1)
        .mount(&server)
        .await;
    let second_page = json!({
        "data": {
            "node": {
                "reviews": {
                    "pageInfo": { "hasPreviousPage": false, "startCursor": null },
                    "nodes": [history_review("R_old", "2026-05-17T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .and(body_partial_json(json!({
            "variables": {
                "id": "PR_1",
                "commentsBefore": null,
                "reviewsBefore": "reviews-3",
                "includeComments": false,
                "includeReviews": true
            }
        })))
        .respond_with(value_response(&second_page))
        .expect(1)
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    let review_ids: Vec<&str> = pull
        .reviews
        .iter()
        .map(|review| review.id.as_str())
        .collect();
    assert_eq!(review_ids, vec!["R_old", "R_mid", "R_new"]);
    assert_eq!(pull.comments.len(), 2);
    assert_eq!(pull.comments[0].id, "C_old");
    let requests = server.received_requests().await.unwrap();
    let history = requests
        .iter()
        .filter(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            body["query"]
                .as_str()
                .is_some_and(|query| query.contains("query DetailHistory"))
        })
        .count();
    assert_eq!(history, 2);
}

#[tokio::test]
async fn fetch_fetches_at_most_four_further_history_pages() {
    let server = MockServer::start().await;
    let mut body: Value = serde_json::from_str(DETAIL).unwrap();
    let node = &mut body["data"]["nodes"][0];
    node["comments"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "comments-2" },
        "nodes": [history_comment("C_new", "2026-05-19T09:00:00Z")]
    });
    node["reviews"] = json!({
        "pageInfo": { "hasPreviousPage": true, "startCursor": "reviews-2" },
        "nodes": [history_review("R_new", "2026-05-19T09:00:00Z")]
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
                "comments": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "more" },
                    "nodes": [history_comment("C_more", "2026-05-16T09:00:00Z")]
                },
                "reviews": {
                    "pageInfo": { "hasPreviousPage": true, "startCursor": "more" },
                    "nodes": [history_review("R_more", "2026-05-16T09:00:00Z")]
                }
            }
        }
    });
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(body_string_contains("query DetailHistory"))
        .respond_with(value_response(&next_page))
        .mount(&server)
        .await;
    let fetched = client_against(&server)
        .fetch(&ids(&["PR_1"]))
        .await
        .unwrap();
    let pull = &fetched[0].pull_request;
    assert_eq!(pull.comments.len(), 5);
    assert_eq!(pull.reviews.len(), 5);
    let requests = server.received_requests().await.unwrap();
    let history = requests
        .iter()
        .filter(|request| {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            body["query"]
                .as_str()
                .is_some_and(|query| query.contains("query DetailHistory"))
        })
        .count();
    assert_eq!(history, 4);
}
