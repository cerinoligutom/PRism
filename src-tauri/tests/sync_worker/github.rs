//! A stand-in for GitHub. It answers the sync worker's requests from a list of
//! pull requests that a test can change between syncs, and it remembers every
//! request so a test can check what was asked for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::harness::rate_headers_for;

/// When every pull request here was last updated, unless a test says otherwise:
/// 2026-05-20T10:00:00Z.
pub const LAST_UPDATED: i64 = 1_779_271_200;

/// One request the worker made, and the pull request it was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Call {
    Search,
    Detail(i64),
    Timeline(i64),
    /// The checks, merge status and threads of several pull requests.
    Refresh,
}

#[derive(Clone)]
pub struct GitHub {
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    pulls: Vec<Pull>,
    failures: HashMap<Call, u16>,
    calls: Vec<Call>,
    /// How much of the GraphQL budget of 5,000 has been used.
    used: u64,
}

#[derive(Clone)]
pub struct Pull {
    /// GitHub's database id, which PRism uses as `pull_requests.id`.
    pub id: i64,
    pub number: i64,
    pub repo: Repo,
    pub author: String,
    pub state: &'static str,
    pub updated_at: i64,
    pub review_requests: Vec<String>,
    /// Who `involves:` matches besides the author.
    pub involved: Vec<String>,
    pub comments: Vec<Comment>,
    pub threads: Vec<Thread>,
    /// The combined result of the checks, or `None` without any.
    pub checks: Option<&'static str>,
    pub mergeable: &'static str,
}

#[derive(Clone)]
pub struct Repo {
    pub id: i64,
    pub owner: String,
    pub name: String,
}

#[derive(Clone)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Clone)]
pub struct Thread {
    pub id: String,
    pub is_resolved: bool,
    pub comments: Vec<Comment>,
}

/// An open pull request in `owner/repo`, with the database id 1000 + `number`.
pub fn pull(number: i64, author: &str) -> Pull {
    Pull {
        id: 1000 + number,
        number,
        repo: Repo {
            id: 100,
            owner: "owner".into(),
            name: "repo".into(),
        },
        author: author.into(),
        state: "OPEN",
        updated_at: LAST_UPDATED,
        review_requests: Vec::new(),
        involved: Vec::new(),
        comments: Vec::new(),
        threads: Vec::new(),
        checks: None,
        mergeable: "MERGEABLE",
    }
}

impl Pull {
    pub fn asks(mut self, reviewer: &str) -> Self {
        self.review_requests.push(reviewer.into());
        self
    }

    pub fn involves(mut self, login: &str) -> Self {
        self.involved.push(login.into());
        self
    }

    /// Add a comment. GitHub moves `updatedAt` along with it.
    pub fn comment(&mut self, author: &str, body: &str) {
        self.updated_at += 60;
        self.comments
            .push(self.new_comment("IC", self.comments.len(), author, body));
    }

    /// Start a review thread. GitHub moves `updatedAt` along with it.
    pub fn review_thread(&mut self, author: &str, body: &str) {
        self.updated_at += 60;
        let index = self.threads.len();
        let first = self.new_comment("PRRC", index, author, body);
        self.threads.push(Thread {
            id: format!("PRRT_{}_{index}", self.id),
            is_resolved: false,
            comments: vec![first],
        });
    }

    fn new_comment(&self, kind: &str, index: usize, author: &str, body: &str) -> Comment {
        Comment {
            id: format!("{kind}_{}_{index}", self.id),
            author: author.into(),
            body: body.into(),
            created_at: self.updated_at,
        }
    }

    fn url(&self) -> String {
        let Repo { owner, name, .. } = &self.repo;
        format!("https://github.com/{owner}/{name}/pull/{}", self.number)
    }

    /// Whether `viewer` finds this pull request with the search `query`.
    fn matches(&self, query: &str, viewer: &str) -> bool {
        let has_viewer = |logins: &[String]| logins.iter().any(|login| login == viewer);
        self.state == "OPEN"
            && ((query.contains(" author:@me") && self.author == viewer)
                || (query.contains("review-requested:@me") && has_viewer(&self.review_requests))
                || (query.contains("involves:@me")
                    && (self.author == viewer || has_viewer(&self.involved))))
    }

    /// The fields every query asks for.
    fn summary(&self) -> Value {
        json!({
            "__typename": "PullRequest",
            "id": self.node_id(),
            "databaseId": self.id,
            "number": self.number,
            "title": format!("Pull request {}", self.number),
            "url": self.url(),
            "state": self.state,
            "isDraft": false,
            "createdAt": rfc3339(LAST_UPDATED - 86_400),
            "updatedAt": rfc3339(self.updated_at),
            "author": { "login": self.author },
            "baseRefName": "main",
            "headRefName": "feature",
            "repository": {
                "databaseId": self.repo.id,
                "owner": { "login": self.repo.owner },
                "name": self.repo.name,
                "isPrivate": false,
            },
        })
    }

    fn detail(&self) -> Value {
        let last_page = json!({ "hasNextPage": false, "endCursor": null });
        let review_requests = self
            .review_requests
            .iter()
            .map(|login| json!({ "requestedReviewer": { "__typename": "User", "login": login } }));
        let threads = self.threads.iter().map(|thread| {
            json!({
                "id": thread.id,
                "isResolved": thread.is_resolved,
                "isOutdated": false,
                "comments": {
                    "totalCount": thread.comments.len(),
                    "pageInfo": last_page,
                    "nodes": self.comment_nodes(&thread.comments),
                },
            })
        });
        let checks = self.checks.map(|state| {
            json!({ "state": state, "contexts": { "totalCount": 1, "nodes": [
                { "__typename": "StatusContext", "state": state },
            ] } })
        });

        let mut detail = self.summary();
        let more = json!({
            "merged": self.state == "MERGED",
            "mergeable": self.mergeable,
            "reviewRequests": { "nodes": review_requests.collect::<Vec<_>>() },
            "commits": { "nodes": [{ "commit": { "statusCheckRollup": checks } }] },
            "reviewThreads": { "pageInfo": last_page, "nodes": threads.collect::<Vec<_>>() },
            "reviews": { "nodes": [] },
            "issueComments": {
                "totalCount": self.comments.len(),
                "pageInfo": last_page,
                "nodes": self.comment_nodes(&self.comments),
            },
        });
        merge(&mut detail, more);
        detail
    }

    fn comment_nodes(&self, comments: &[Comment]) -> Vec<Value> {
        comments
            .iter()
            .map(|comment| {
                json!({
                    "id": comment.id,
                    "url": format!("{}#{}", self.url(), comment.id),
                    "author": { "login": comment.author },
                    "body": comment.body,
                    "bodyText": comment.body,
                    "createdAt": rfc3339(comment.created_at),
                })
            })
            .collect()
    }

    fn node_id(&self) -> String {
        format!("PR_{}", self.id)
    }
}

impl GitHub {
    /// Answer every request that reaches `server`.
    pub async fn serve(server: &MockServer) -> Self {
        let github = Self {
            state: Arc::new(Mutex::new(State::default())),
        };
        Mock::given(any())
            .respond_with(github.clone())
            .mount(server)
            .await;
        github
    }

    pub fn open(&self, pull: Pull) {
        self.state().pulls.push(pull);
    }

    /// Change the pull request numbered `number`. As on GitHub, this moves
    /// `updatedAt` only if the change does so itself.
    pub fn change(&self, number: i64, change: impl FnOnce(&mut Pull)) {
        let mut state = self.state();
        let pull = state.pulls.iter_mut().find(|pull| pull.number == number);
        change(pull.expect("a pull request with this number"));
    }

    /// Merge or close the pull request numbered `number`.
    pub fn end(&self, number: i64, state: &'static str) {
        self.change(number, |pull| {
            pull.state = state;
            pull.updated_at += 60;
        });
    }

    /// Delete the pull request, or take away the account's access to it.
    pub fn hide(&self, number: i64) {
        self.state().pulls.retain(|pull| pull.number != number);
    }

    /// Answer `call` with an HTTP error until [`recover`](Self::recover).
    pub fn fail(&self, call: Call, status: u16) {
        self.state().failures.insert(call, status);
    }

    /// Pretend that `used` of the 5,000 GraphQL requests per hour are gone.
    pub fn use_up(&self, used: u64) {
        self.state().used = used;
    }

    pub fn recover(&self) {
        self.state().failures.clear();
    }

    /// Every request since the last time this was asked.
    pub fn take_calls(&self) -> Vec<Call> {
        std::mem::take(&mut self.state().calls)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }
}

impl State {
    fn graphql(&self, data: Value) -> ResponseTemplate {
        rate_headers_for("graphql", 5000 - self.used, 5000).set_body_json(data)
    }

    fn answer(&self, call: Call, request: &Asked) -> ResponseTemplate {
        if let Some(status) = self.failures.get(&call) {
            return ResponseTemplate::new(*status).insert_header("retry-after", "1");
        }
        let found = |number| self.pulls.iter().find(|pull| pull.number == number);
        match call {
            Call::Search => {
                let query = request.variables["q"].as_str().expect("a search query");
                let nodes: Vec<Value> = self
                    .pulls
                    .iter()
                    .filter(|pull| pull.matches(query, &request.viewer))
                    .map(Pull::summary)
                    .collect();
                self.graphql(json!({ "data": { "search": {
                    "pageInfo": { "hasNextPage": false, "endCursor": null },
                    "nodes": nodes,
                } } }))
            }
            Call::Detail(number) => match found(number) {
                Some(pull) => self
                    .graphql(json!({ "data": { "repository": { "pullRequest": pull.detail() } } })),
                None => self.graphql(json!({
                    "data": { "repository": { "pullRequest": null } },
                    "errors": [{
                        "type": "NOT_FOUND",
                        "path": ["repository", "pullRequest"],
                        "message": "Could not resolve to a PullRequest.",
                    }],
                })),
            },
            Call::Refresh => {
                let ids = request.variables["ids"].as_array().expect("a list of ids");
                let nodes: Vec<Value> = ids
                    .iter()
                    .map(|id| self.pulls.iter().find(|pull| *id == pull.node_id()))
                    .map(|pull| pull.map_or(Value::Null, Pull::detail))
                    .collect();
                self.graphql(json!({ "data": { "nodes": nodes } }))
            }
            Call::Timeline(number) if found(number).is_none() => ResponseTemplate::new(404),
            Call::Timeline(_) => rate_headers_for("core", 5000, 5000).set_body_json(json!([])),
        }
    }
}

/// The parts of a request that decide the answer.
struct Asked {
    /// Who `@me` is. [`crate::harness::MockServerFactory`] uses the login as
    /// the token.
    viewer: String,
    variables: Value,
}

impl Respond for GitHub {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let token = request.headers["authorization"].to_str().unwrap();
        let body: Value = serde_json::from_slice(&request.body).unwrap_or_default();
        let asked = Asked {
            viewer: token.trim_start_matches("Bearer ").to_owned(),
            variables: body["variables"].clone(),
        };
        let call = match body["query"].as_str() {
            Some(query) if query.contains("DiscoverPrs") => Call::Search,
            Some(query) if query.contains("PrDetail") => {
                Call::Detail(asked.variables["number"].as_i64().expect("a number"))
            }
            Some(query) if query.contains("RefreshPrs") => Call::Refresh,
            Some(query) => panic!("unexpected query: {query}"),
            None => Call::Timeline(timeline_number(request.url.path())),
        };

        let mut state = self.state();
        state.calls.push(call);
        state.answer(call, &asked)
    }
}

/// The pull request in `/repos/{owner}/{name}/issues/{number}/timeline`.
fn timeline_number(path: &str) -> i64 {
    let number = path
        .strip_suffix("/timeline")
        .and_then(|path| path.rsplit('/').next())
        .and_then(|number| number.parse().ok());
    number.unwrap_or_else(|| panic!("unexpected path: {path}"))
}

fn merge(into: &mut Value, more: Value) {
    let (Value::Object(into), Value::Object(more)) = (into, more) else {
        panic!("both sides have to be objects");
    };
    into.extend(more);
}

fn rfc3339(seconds: i64) -> String {
    OffsetDateTime::from_unix_timestamp(seconds)
        .unwrap()
        .format(&Rfc3339)
        .unwrap()
}
