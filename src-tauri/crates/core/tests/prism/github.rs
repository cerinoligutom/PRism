//! The GitHub that the core talks to in these tests.

use super::*;

pub(super) struct Catalog {
    pub(super) pr1_updated: i64,
    pub(super) comment_at: Option<i64>,
    pub(super) unauthorized: bool,
    pub(super) refresh_refused: bool,
}

impl Default for Catalog {
    fn default() -> Self {
        Self {
            pr1_updated: BASE,
            comment_at: None,
            unauthorized: false,
            refresh_refused: false,
        }
    }
}

pub(super) struct FakeGitHub {
    server: MockServer,
    pub(super) catalog: Arc<Mutex<Catalog>>,
}

impl FakeGitHub {
    pub(super) async fn start() -> Self {
        let server = MockServer::start().await;
        let catalog = Arc::new(Mutex::new(Catalog::default()));
        Self::mount(&server, Arc::clone(&catalog)).await;
        Self { server, catalog }
    }

    pub(super) fn github(&self) -> GitHubAddresses {
        let base = Url::parse(&self.server.uri()).unwrap();
        GitHubAddresses::new(base.join("/").unwrap(), base.join("/graphql").unwrap())
    }

    pub(super) fn oauth(&self) -> OAuthClient {
        OAuthClient::new("test-client", &self.server.uri(), &self.server.uri()).unwrap()
    }

    async fn mount(server: &MockServer, catalog: Arc<Mutex<Catalog>>) {
        Mock::given(method("POST"))
            .and(path("/login/device/code"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "device_code": "device-secret",
                "user_code": "WDJB-MJHT",
                "verification_uri": "https://github.com/login/device",
                "expires_in": 60,
                "interval": 0,
            })))
            .mount(server)
            .await;
        let token_catalog = Arc::clone(&catalog);
        Mock::given(method("POST"))
            .and(path("/login/oauth/access_token"))
            .respond_with(move |request: &Request| {
                let body = String::from_utf8_lossy(&request.body);
                let refused = body.contains("grant_type=refresh_token")
                    && token_catalog.lock().unwrap().refresh_refused;
                if refused {
                    ResponseTemplate::new(200).set_body_json(json!({"error": "bad_refresh_token"}))
                } else {
                    ResponseTemplate::new(200).set_body_json(json!({
                        "access_token": "gho_new",
                        "token_type": "bearer",
                        "scope": "repo,read:org",
                        "expires_in": 28800,
                        "refresh_token": "ghr_new",
                        "refresh_token_expires_in": 15897600,
                    }))
                }
            })
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "login": "ada",
                "avatar_url": null,
            })))
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user/teams"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(server)
            .await;
        Mock::given(method("GET"))
            .and(path("/user/repos"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"name": "web", "owner": {"login": "acme"}, "private": false},
                {"name": "api", "owner": {"login": "acme"}, "private": false},
            ])))
            .mount(server)
            .await;
        let graphql_catalog = Arc::clone(&catalog);
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(move |request: &Request| {
                let body: Value = request.body_json().unwrap();
                let query = body["query"].as_str().unwrap_or("");
                let vars = &body["variables"];
                let catalog = graphql_catalog.lock().unwrap();
                if catalog.unauthorized {
                    return ResponseTemplate::new(401)
                        .set_body_json(json!({"message": "Bad credentials"}));
                }
                let data = if query.contains("query Discover") {
                    discover(catalog.pr1_updated)
                } else if query.contains("query OpenPullRequests") {
                    repositories(vars, catalog.pr1_updated)
                } else if query.contains("query Details") {
                    details(vars, &catalog)
                } else if query.contains("query Pulse") {
                    pulse(vars, catalog.pr1_updated)
                } else if query.contains("query SearchPage") {
                    past_list(vars)
                } else if query.contains("query Past") {
                    past_details(vars)
                } else {
                    json!({})
                };
                ResponseTemplate::new(200).set_body_json(json!({"data": data}))
            })
            .mount(server)
            .await;
    }
}

fn search(nodes: Vec<Value>) -> Value {
    json!({"pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": nodes})
}

fn pr_ref(id: &str, number: i64, owner: &str, repo: &str, updated: i64) -> Value {
    json!({
        "__typename": "PullRequest",
        "id": id,
        "number": number,
        "updatedAt": rfc(updated),
        "repository": {"name": repo, "owner": {"login": owner}},
    })
}

fn discover(pr1_updated: i64) -> Value {
    json!({
        "viewer": {"login": "ada", "avatarUrl": null},
        "authored": search(vec![pr_ref("PR_1", 1, "acme", "web", pr1_updated)]),
        "asked": search(Vec::new()),
        "team": search(Vec::new()),
        "involved": search(Vec::new()),
        "reviewed": search(Vec::new()),
    })
}

fn repositories(vars: &Value, pr1_updated: i64) -> Value {
    let map = vars.as_object();
    let mut data = serde_json::Map::new();
    let mut index = 0;
    while let Some(owner) = map.and_then(|map| map.get(&format!("owner{index}"))) {
        let Some(name) = map.and_then(|map| map.get(&format!("name{index}"))) else {
            break;
        };
        let owner = owner.as_str().unwrap_or("");
        let name = name.as_str().unwrap_or("");
        let nodes = if owner.eq_ignore_ascii_case("acme") && name.eq_ignore_ascii_case("web") {
            vec![pr_ref("PR_1", 1, "acme", "web", pr1_updated)]
        } else if owner.eq_ignore_ascii_case("acme") && name.eq_ignore_ascii_case("api") {
            vec![pr_ref("PR_2", 2, "acme", "api", BASE)]
        } else {
            Vec::new()
        };
        data.insert(
            format!("repo{index}"),
            json!({"pullRequests": search(nodes)}),
        );
        index += 1;
    }
    Value::Object(data)
}

fn details(vars: &Value, catalog: &Catalog) -> Value {
    let mut nodes = Vec::new();
    for id in vars["ids"].as_array().into_iter().flatten() {
        match id.as_str() {
            Some("PR_1") => nodes.push(pr1_detail(catalog)),
            Some("PR_2") => nodes.push(pr2_detail()),
            _ => {}
        }
    }
    json!({"nodes": nodes})
}

fn pr1_detail(catalog: &Catalog) -> Value {
    let mut comments = Vec::new();
    if let Some(at) = catalog.comment_at {
        comments.push(json!({
            "id": "C_1",
            "url": "https://github.com/acme/web/pull/1#issuecomment-1",
            "createdAt": rfc(at),
            "bodyHTML": "<p><a class=\"user-mention notranslate\" href=\"https://github.com/ada\">@ada</a> please look</p>",
            "author": {"__typename": "User", "login": "ben", "avatarUrl": null},
            "reactionGroups": [],
        }));
    }
    json!({
        "id": "PR_1",
        "number": 1,
        "url": "https://github.com/acme/web/pull/1",
        "title": "Add a thing",
        "state": "OPEN",
        "isDraft": false,
        "createdAt": rfc(BASE - 1000),
        "updatedAt": rfc(catalog.pr1_updated),
        "closedAt": null,
        "mergedAt": null,
        "baseRefName": "main",
        "headRefName": "feature",
        "headRefOid": "sha-1",
        "additions": 10,
        "deletions": 2,
        "changedFiles": 1,
        "bodyHTML": "<p>Hello</p>",
        "author": {"__typename": "User", "login": "ada", "avatarUrl": null},
        "repository": {
            "name": "web",
            "owner": {"login": "acme"},
            "viewerPermission": "WRITE",
        },
        "labels": {"nodes": []},
        "assignees": {"nodes": []},
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "REVIEW_REQUIRED",
        "autoMergeRequest": null,
        "mergeQueueEntry": null,
        "stackEntry": null,
        "stack": null,
        "reactionGroups": [],
        "reviewRequests": {"nodes": []},
        "reviews": {"nodes": []},
        "reviewThreads": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [],
        },
        "comments": {"nodes": comments},
        "statusCheckRollup": null,
        "commits": {"nodes": []},
        "events": {"nodes": []},
    })
}

fn pr2_detail() -> Value {
    json!({
        "id": "PR_2",
        "number": 2,
        "url": "https://github.com/acme/api/pull/2",
        "title": "Only tracked",
        "state": "OPEN",
        "isDraft": false,
        "createdAt": rfc(BASE - 1000),
        "updatedAt": rfc(BASE),
        "closedAt": null,
        "mergedAt": null,
        "baseRefName": "main",
        "headRefName": "branch",
        "headRefOid": "sha-2",
        "additions": 1,
        "deletions": 0,
        "changedFiles": 1,
        "bodyHTML": "<p>Hello</p>",
        "author": {"__typename": "User", "login": "ben", "avatarUrl": null},
        "repository": {
            "name": "api",
            "owner": {"login": "acme"},
            "viewerPermission": "READ",
        },
        "labels": {"nodes": []},
        "assignees": {"nodes": []},
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "REVIEW_REQUIRED",
        "autoMergeRequest": null,
        "mergeQueueEntry": null,
        "stackEntry": null,
        "stack": null,
        "reactionGroups": [],
        "reviewRequests": {"nodes": []},
        "reviews": {"nodes": []},
        "reviewThreads": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [],
        },
        "comments": {"nodes": []},
        "statusCheckRollup": null,
        "commits": {"nodes": []},
        "events": {"nodes": []},
    })
}

fn pulse(vars: &Value, pr1_updated: i64) -> Value {
    let mut nodes = Vec::new();
    for id in vars["ids"].as_array().into_iter().flatten() {
        let id = id.as_str().unwrap_or("");
        let updated = if id == "PR_1" { pr1_updated } else { BASE };
        nodes.push(json!({
            "id": id,
            "updatedAt": rfc(updated),
            "state": "OPEN",
            "isDraft": false,
            "headRefOid": "sha-1",
            "mergeable": "MERGEABLE",
            "mergeStateStatus": "CLEAN",
            "reviewDecision": "REVIEW_REQUIRED",
            "autoMergeRequest": null,
            "mergeQueueEntry": null,
            "stackEntry": null,
            "stack": null,
            "statusCheckRollup": null,
            "reviewThreads": null,
        }));
    }
    json!({"nodes": nodes})
}

fn past_search(nodes: Vec<Value>) -> Value {
    json!({
        "search": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": nodes
        }
    })
}

fn past_list(vars: &Value) -> Value {
    let query = vars["query"].as_str().unwrap_or("");
    if query.contains("reviewed-by:@me") {
        past_search(vec![pr_ref("PR_PAST2", 12, "acme", "api", BASE - 500)])
    } else {
        past_search(vec![pr_ref("PR_PAST1", 11, "acme", "web", BASE - 200)])
    }
}

fn past_details(vars: &Value) -> Value {
    let mut nodes = Vec::new();
    for id in vars["ids"].as_array().into_iter().flatten() {
        match id.as_str() {
            Some("PR_PAST1") => nodes.push(past_yours()),
            Some("PR_PAST2") => nodes.push(past_reviewed()),
            _ => nodes.push(Value::Null),
        }
    }
    json!({"nodes": nodes})
}

fn past_yours() -> Value {
    json!({
        "id": "PR_PAST1",
        "number": 11,
        "url": "https://github.com/acme/web/pull/11",
        "title": "Add the past",
        "state": "MERGED",
        "isDraft": false,
        "createdAt": rfc(BASE - 1_000),
        "updatedAt": rfc(BASE - 200),
        "closedAt": rfc(BASE - 200),
        "mergedAt": rfc(BASE - 200),
        "additions": 10,
        "deletions": 2,
        "author": {"__typename": "User", "login": "ada", "avatarUrl": null},
        "repository": {"name": "web", "owner": {"login": "acme"}},
        "reviews": {
            "nodes": [{
                "id": "R_1",
                "state": "APPROVED",
                "submittedAt": rfc(BASE - 400),
                "author": {"__typename": "User", "login": "ben", "avatarUrl": null}
            }]
        },
        "mine": null,
        "events": {"nodes": []}
    })
}

fn past_reviewed() -> Value {
    json!({
        "id": "PR_PAST2",
        "number": 12,
        "url": "https://github.com/acme/api/pull/12",
        "title": "Reviewed in the past",
        "state": "OPEN",
        "isDraft": false,
        "createdAt": rfc(BASE - 2_000),
        "updatedAt": rfc(BASE - 500),
        "closedAt": null,
        "mergedAt": null,
        "additions": 4,
        "deletions": 1,
        "author": {"__typename": "User", "login": "ben", "avatarUrl": null},
        "repository": {"name": "api", "owner": {"login": "acme"}},
        "reviews": null,
        "mine": {
            "nodes": [{
                "id": "R_2",
                "state": "APPROVED",
                "submittedAt": rfc(BASE - 300),
                "comments": {"totalCount": 2}
            }]
        },
        "events": {
            "nodes": [{
                "__typename": "ReviewRequestedEvent",
                "createdAt": rfc(BASE - 800),
                "requestedReviewer": {"__typename": "User", "login": "ada"}
            }]
        }
    })
}
