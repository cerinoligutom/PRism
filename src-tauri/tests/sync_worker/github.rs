//! A stand-in for GitHub. It answers the sync worker's requests from a list of
//! pull requests that a test can change between syncs, and it remembers every
//! request so a test can check what was asked for.

use std::collections::HashMap;
use std::ops::Range;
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
    /// A page of the open pull requests of this many repositories.
    List(usize),
}

/// Why the pull requests of a repository can't be listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// GitHub says there's no such repository, or not for this account.
    Unreadable,
    /// Every request that asks for this repository fails.
    Unavailable,
}

#[derive(Clone)]
pub struct GitHub {
    state: Arc<Mutex<State>>,
}

type Change = Box<dyn FnOnce(&mut Vec<Pull>) + Send>;

#[derive(Default)]
struct State {
    pulls: Vec<Pull>,
    failures: HashMap<Call, ResponseTemplate>,
    /// By name of the repository.
    trouble: HashMap<String, Trouble>,
    /// The new names of repositories by their old ones, which still work.
    renamed: HashMap<String, String>,
    calls: Vec<Call>,
    /// How much of the GraphQL budget of 5,000 has been used.
    used: u64,
    /// What happens on GitHub before the worker can ask for a second page.
    between_pages: Option<Change>,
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
    /// Everyone who was ever asked for a review, and when. Oldest first.
    pub asked: Vec<(String, i64)>,
    /// Who `involves:` matches besides the author.
    pub involved: Vec<String>,
    pub comments: Vec<Comment>,
    pub threads: Vec<Thread>,
    /// Oldest first, as GitHub returns them.
    pub reviews: Vec<Review>,
    /// The combined result of the checks, or `None` without any.
    pub checks: Option<&'static str>,
    pub mergeable: &'static str,
    /// Whether GitHub runs out of time on every refresh that includes this one.
    pub refresh_fails: bool,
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
    /// When it was written, which can be long before anybody else sees it: a
    /// review's comments are published together.
    pub created_at: i64,
    pub published_at: i64,
}

#[derive(Clone)]
pub struct Thread {
    pub id: String,
    pub is_resolved: bool,
    pub comments: Vec<Comment>,
}

#[derive(Clone)]
pub struct Review {
    pub author: String,
    pub state: &'static str,
    pub body: String,
    pub submitted_at: i64,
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
        asked: Vec::new(),
        involved: Vec::new(),
        comments: Vec::new(),
        threads: Vec::new(),
        reviews: Vec::new(),
        checks: None,
        mergeable: "MERGEABLE",
        refresh_fails: false,
    }
}

impl Pull {
    /// Put it in `owner/{name}` instead.
    pub fn in_repo(mut self, id: i64, name: &str) -> Self {
        self.repo.id = id;
        self.repo.name = name.into();
        self
    }

    pub fn asks(mut self, reviewer: &str) -> Self {
        self.review_requests.push(reviewer.into());
        self.asked.push((reviewer.into(), self.updated_at));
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

    /// Reply in the first review thread.
    pub fn reply(&mut self, author: &str, body: &str) {
        self.updated_at += 60;
        let index = self.threads[0].comments.len();
        let reply = self.new_comment("PRRC_reply", index, author, body);
        self.threads[0].comments.push(reply);
    }

    /// Submit a review, which settles the request for it. GitHub moves
    /// `updatedAt` along with it.
    pub fn review(&mut self, author: &str, state: &'static str) {
        self.updated_at += 60;
        self.review_requests.retain(|login| login != author);
        self.reviews.push(Review {
            author: author.into(),
            state,
            body: String::new(),
            submitted_at: self.updated_at,
        });
    }

    /// Ask for a review, which can be another one. GitHub moves `updatedAt` along
    /// with it.
    pub fn ask(&mut self, reviewer: &str) {
        self.updated_at += 60;
        self.review_requests.retain(|login| login != reviewer);
        self.review_requests.push(reviewer.into());
        self.asked.push((reviewer.into(), self.updated_at));
    }

    fn new_comment(&self, kind: &str, index: usize, author: &str, body: &str) -> Comment {
        Comment {
            id: format!("{kind}_{}_{index}", self.id),
            author: author.into(),
            body: body.into(),
            created_at: self.updated_at,
            published_at: self.updated_at,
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
            "fullDatabaseId": self.id.to_string(),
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

    /// The reviews that `query` asks for: the oldest with `first`, the newest
    /// with `last`.
    fn reviews_for(&self, query: &str) -> &[Review] {
        let Some((_, rest)) = query.split_once(" reviews(") else {
            return &[];
        };
        let argument = rest
            .split_once(')')
            .and_then(|(arguments, _)| arguments.split_once(": "));
        let (side, count) = argument.expect("one argument");
        let count: usize = count.parse().expect("a number");
        let left_out = self.reviews.len().saturating_sub(count);
        match side {
            "first" => &self.reviews[..self.reviews.len() - left_out],
            "last" => &self.reviews[left_out..],
            _ => panic!("unexpected argument: {side}"),
        }
    }

    fn detail(&self, query: &str) -> Value {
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
        let reviews = self.reviews_for(query).iter().map(|review| {
            json!({
                "id": format!("PRR_{}_{}", self.id, review.submitted_at),
                "author": { "login": review.author },
                "state": review.state,
                "body": review.body,
                "bodyHTML": rendered(&review.body),
                "submittedAt": rfc3339(review.submitted_at),
            })
        });
        let decision = self
            .reviews
            .iter()
            .rfind(|review| review.state != "COMMENTED");
        let checks = self.checks.map(|state| {
            json!({ "state": state, "contexts": { "totalCount": 1, "nodes": [
                { "__typename": "StatusContext", "state": state },
            ] } })
        });

        let mut detail = self.summary();
        let more = json!({
            "merged": self.state == "MERGED",
            "mergeable": self.mergeable,
            "changedFiles": 1,
            "reviewDecision": decision.map(|review| review.state),
            "reviewRequests": { "nodes": review_requests.collect::<Vec<_>>() },
            "commits": { "nodes": [{ "commit": { "statusCheckRollup": checks } }] },
            "reviewThreads": { "pageInfo": last_page, "nodes": threads.collect::<Vec<_>>() },
            "reviews": { "nodes": reviews.collect::<Vec<_>>() },
            "issueComments": {
                "totalCount": self.comments.len(),
                "pageInfo": last_page,
                "nodes": self.comment_nodes(&self.comments),
            },
        });
        merge(&mut detail, more);
        detail
    }

    fn timeline(&self) -> Vec<Value> {
        self.asked
            .iter()
            .map(|(reviewer, asked_at)| {
                json!({
                    "event": "review_requested",
                    "created_at": rfc3339(*asked_at),
                    "actor": { "login": self.author },
                    "requested_reviewer": { "login": reviewer },
                })
            })
            .collect()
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
                    "bodyHTML": rendered(&comment.body),
                    "bodyText": comment.body,
                    "createdAt": rfc3339(comment.created_at),
                    "publishedAt": rfc3339(comment.published_at),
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
        self.fail_with(call, ResponseTemplate::new(status));
    }

    pub fn fail_with(&self, call: Call, answer: ResponseTemplate) {
        self.state().failures.insert(call, answer);
    }

    /// Change the pull requests once GitHub has answered with a page that has
    /// another one after it.
    pub fn between_pages(&self, change: impl FnOnce(&mut Vec<Pull>) + Send + 'static) {
        self.state().between_pages = Some(Box::new(change));
    }

    /// Make listing the pull requests of `owner/{name}` fail until
    /// [`recover`](Self::recover).
    pub fn trouble(&self, name: &str, trouble: Trouble) {
        self.state().trouble.insert(name.into(), trouble);
    }

    /// Rename `owner/{from}`, and leave a redirect.
    pub fn rename(&self, from: &str, to: &str) {
        let mut state = self.state();
        state.renamed.insert(from.into(), to.into());
        for pull in &mut state.pulls {
            if pull.repo.name == from {
                pull.repo.name = to.into();
            }
        }
    }

    /// Pretend that `used` of the 5,000 GraphQL requests per hour are gone.
    pub fn use_up(&self, used: u64) {
        self.state().used = used;
    }

    pub fn recover(&self) {
        let mut state = self.state();
        state.failures.clear();
        state.trouble.clear();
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

    /// The most recently updated pull requests come first, 50 to a page. The
    /// cursor is how many there are on the pages before.
    fn search(&mut self, request: &Asked) -> ResponseTemplate {
        let query = request.variables["q"].as_str().expect("a search query");
        let mut matching: Vec<&Pull> = self
            .pulls
            .iter()
            .filter(|pull| pull.matches(query, &request.viewer))
            .collect();
        matching.sort_by_key(|pull| (-pull.updated_at, pull.id));
        let after = request.variables["after"].as_str();
        let start: usize = after.map_or(0, |cursor| cursor.parse().expect("our cursor"));
        let end = matching.len().min(start + 50);
        let page = matching.get(start..end).unwrap_or_default();
        let has_next_page = end < matching.len();
        let answer = self.graphql(json!({ "data": { "search": {
            "pageInfo": { "hasNextPage": has_next_page, "endCursor": end.to_string() },
            "nodes": page.iter().map(|pull| pull.summary()).collect::<Vec<_>>(),
        } } }));
        self.turn_page(has_next_page);
        answer
    }

    fn turn_page(&mut self, has_next_page: bool) {
        if !has_next_page {
            return;
        }
        if let Some(change) = self.between_pages.take() {
            change(&mut self.pulls);
        }
    }

    fn answer(&mut self, call: Call, request: &Asked) -> ResponseTemplate {
        if let Some(answer) = self.failures.get(&call) {
            return answer.clone();
        }
        let found = |number| self.pulls.iter().find(|pull| pull.number == number);
        match call {
            Call::Search => self.search(request),
            Call::Detail(number) => match found(number) {
                Some(pull) => self.graphql(json!({ "data": { "repository": {
                        "pullRequest": pull.detail(&request.query),
                    } } })),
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
                let asked: Vec<Option<&Pull>> = ids
                    .iter()
                    .map(|id| self.pulls.iter().find(|pull| *id == pull.node_id()))
                    .collect();
                if asked.iter().flatten().any(|pull| pull.refresh_fails) {
                    return ResponseTemplate::new(502);
                }
                let nodes: Vec<Value> = asked
                    .into_iter()
                    .map(|pull| pull.map_or(Value::Null, |pull| pull.detail(&request.query)))
                    .collect();
                self.graphql(json!({ "data": { "nodes": nodes } }))
            }
            Call::List(count) => self.list(0..count, &request.variables),
            Call::Timeline(number) => match found(number) {
                Some(pull) => rate_headers_for("core", 5000, 5000).set_body_json(pull.timeline()),
                None => ResponseTemplate::new(404),
            },
        }
    }

    /// Answer a request with one alias per repository: `repo0`, `repo1`, and so
    /// on. The cursor is the number of pull requests on the pages before.
    fn list(&mut self, aliases: Range<usize>, variables: &Value) -> ResponseTemplate {
        const PAGE: usize = 50;
        let mut data = json!({});
        let mut errors = Vec::new();
        let mut has_next_page = false;
        for i in aliases {
            let name = variables[format!("name{i}")].as_str().expect("a name");
            assert_eq!(variables[format!("owner{i}")], "owner");
            let alias = format!("repo{i}");
            match self.trouble.get(name) {
                Some(Trouble::Unavailable) => return ResponseTemplate::new(502),
                Some(Trouble::Unreadable) => {
                    data[&alias] = Value::Null;
                    errors.push(json!({
                        "type": "NOT_FOUND",
                        "path": [alias],
                        "message": format!("Could not resolve to a Repository named '{name}'."),
                    }));
                    continue;
                }
                None => {}
            }
            let name = self.renamed.get(name).map_or(name, String::as_str);
            let mut open: Vec<&Pull> = self
                .pulls
                .iter()
                .filter(|pull| pull.repo.name == name && pull.state == "OPEN")
                .collect();
            open.sort_by_key(|pull| (-pull.updated_at, pull.id));
            let after = variables[format!("after{i}")].as_str();
            let start: usize = after.map_or(0, |cursor| cursor.parse().expect("our cursor"));
            let end = open.len().min(start + PAGE);
            let page = open.get(start..end).unwrap_or_default();
            has_next_page |= end < open.len();
            data[&alias] = json!({ "pullRequests": {
                "pageInfo": { "hasNextPage": end < open.len(), "endCursor": end.to_string() },
                "nodes": page.iter().map(|pull| pull.summary()).collect::<Vec<_>>(),
            } });
        }
        let answer = self.graphql(json!({ "data": data, "errors": errors }));
        self.turn_page(has_next_page);
        answer
    }
}

/// The parts of a request that decide the answer.
struct Asked {
    /// Who `@me` is. [`crate::harness::MockServerFactory`] uses the login as
    /// the token.
    viewer: String,
    /// Empty for a REST request.
    query: String,
    variables: Value,
}

impl Respond for GitHub {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let token = request.headers["authorization"].to_str().unwrap();
        let body: Value = serde_json::from_slice(&request.body).unwrap_or_default();
        let asked = Asked {
            viewer: token.trim_start_matches("Bearer ").to_owned(),
            query: body["query"].as_str().unwrap_or_default().to_owned(),
            variables: body["variables"].clone(),
        };
        let call = match body["query"].as_str() {
            Some(query) if query.contains("DiscoverPrs") => Call::Search,
            Some(query) if query.contains("PrDetail") => {
                Call::Detail(asked.variables["number"].as_i64().expect("a number"))
            }
            Some(query) if query.contains("RefreshPrs") => Call::Refresh,
            Some(query) if query.contains("ListOpenPrs") => {
                Call::List(query.matches("repository(").count())
            }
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

/// A comment's Markdown as HTML, with only what PRism looks at: a link for each
/// word that mentions somebody, unless it's in backticks.
fn rendered(body: &str) -> String {
    let word = |word: &str| match word.strip_prefix('@') {
        Some(rest) => {
            let end = rest.find(|c: char| !c.is_ascii_alphanumeric());
            let (login, after) = rest.split_at(end.unwrap_or(rest.len()));
            format!(
                r#"<a class="user-mention notranslate" href="https://github.com/{login}">@{login}</a>{after}"#
            )
        }
        None => word.to_owned(),
    };
    let parts = body.split('`').enumerate().map(|(index, part)| {
        if index % 2 == 1 {
            return format!("<code>{part}</code>");
        }
        let words: Vec<String> = part.split(' ').map(word).collect();
        words.join(" ")
    });
    format!("<p>{}</p>", parts.collect::<String>())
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
