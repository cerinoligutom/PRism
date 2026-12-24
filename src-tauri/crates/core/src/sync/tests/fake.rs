use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{Notify, watch};

use crate::github::{AuthError, Check, Discovery, GitHubError, Listed, ThreadCheck, Whose};
use crate::model::{Budget, Fetched, PastPullRequest, PullRequest, SyncProblem, Timestamp};
use crate::sync::{Answer, GitHub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Step {
    Teams,
    Discover,
    Check,
    Fetch,
    PastList,
    PastFetch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    Unauthorized,
    AuthMissing,
    AuthRenewal,
    AuthKeychain,
    RateLimited(Option<u64>),
    Forbidden,
    NotFound,
    Server(u16),
    Graphql,
    Network,
}

impl Fault {
    pub(crate) fn error_now(self) -> GitHubError {
        match self {
            Fault::Unauthorized => GitHubError::Unauthorized,
            Fault::AuthMissing => GitHubError::Auth(AuthError::Missing(1)),
            Fault::AuthRenewal => GitHubError::Auth(AuthError::RenewalFailed("offline".into())),
            Fault::AuthKeychain => GitHubError::Auth(AuthError::Keychain(
                crate::auth::keychain::KeychainError::AccessDenied,
            )),
            Fault::RateLimited(seconds) => GitHubError::RateLimited {
                retry_after: seconds.map(Duration::from_secs),
            },
            Fault::Forbidden => GitHubError::Forbidden,
            Fault::NotFound => GitHubError::NotFound,
            Fault::Server(status) => GitHubError::Server { status },
            Fault::Graphql => GitHubError::Graphql(vec![crate::github::GraphqlError {
                message: "something failed".into(),
                path: None,
                kind: None,
            }]),
            Fault::Network => GitHubError::InvalidHeader("network".into()),
        }
    }

    pub(crate) async fn error(self) -> GitHubError {
        if matches!(self, Fault::Network) {
            let client = reqwest::Client::builder()
                .connect_timeout(Duration::from_millis(100))
                .build()
                .unwrap();
            let error = client
                .get("http://127.0.0.1:1/")
                .send()
                .await
                .expect_err("port 1 refuses connections");
            GitHubError::Network(error)
        } else {
            self.error_now()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Call {
    Teams,
    Discover(Vec<(String, String)>),
    Check(Vec<String>),
    Fetch(Vec<String>),
    PastList {
        whose: Whose,
        from: Timestamp,
        until: Option<Timestamp>,
    },
    PastFetch {
        whose: Whose,
        ids: Vec<String>,
    },
}

pub(crate) struct Fake {
    pub(crate) calls: Mutex<Vec<Call>>,
    pub(crate) teams: Mutex<Vec<String>>,
    pub(crate) fail_teams: Mutex<Option<Fault>>,
    pub(crate) discovery: Mutex<Discovery>,
    pub(crate) fail_discover: Mutex<Option<Fault>>,
    pub(crate) fetched: Mutex<HashMap<String, Fetched>>,
    pub(crate) check_answers: Mutex<HashMap<String, Check>>,
    pub(crate) omit_check: Mutex<HashSet<String>>,
    pub(crate) omit_fetch: Mutex<HashSet<String>>,
    pub(crate) fail_check: Mutex<Option<Fault>>,
    pub(crate) fail_fetch_all: Mutex<Option<Fault>>,
    pub(crate) fail_fetch_many: Mutex<Option<Fault>>,
    pub(crate) fail_fetch_ids: Mutex<HashMap<String, Fault>>,
    pub(crate) budget: Mutex<Option<Budget>>,
    pub(crate) fetch_delay: Mutex<Option<Duration>>,
    pub(crate) past_listed: Mutex<HashMap<Whose, Vec<Listed>>>,
    pub(crate) past_docs: Mutex<HashMap<(Whose, String), PastPullRequest>>,
    pub(crate) omit_past_fetch: Mutex<HashSet<String>>,
    pub(crate) fail_past_list: Mutex<Option<Fault>>,
    pub(crate) fail_past_fetch_all: Mutex<Option<Fault>>,
    pub(crate) fail_past_fetch_many: Mutex<Option<Fault>>,
    pub(crate) fail_past_fetch_ids: Mutex<HashMap<String, Fault>>,
    pub(crate) past_fetch_calls: Mutex<usize>,
    pub(crate) fail_past_fetch_after: Mutex<Option<usize>>,
    past_list_hold: Mutex<Option<watch::Sender<bool>>>,
    past_fetch_hold: Mutex<Option<watch::Sender<bool>>>,
    panic_step: Mutex<Option<Step>>,
    gates: Mutex<HashMap<Step, Arc<Notify>>>,
}

impl Fake {
    pub(crate) fn new(viewer_login: &str) -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
            teams: Mutex::new(Vec::new()),
            fail_teams: Mutex::new(None),
            discovery: Mutex::new(Discovery {
                viewer: super::viewer(viewer_login),
                pull_requests: Vec::new(),
                is_complete: true,
                unreadable: Vec::new(),
            }),
            fail_discover: Mutex::new(None),
            fetched: Mutex::new(HashMap::new()),
            check_answers: Mutex::new(HashMap::new()),
            omit_check: Mutex::new(HashSet::new()),
            omit_fetch: Mutex::new(HashSet::new()),
            fail_check: Mutex::new(None),
            fail_fetch_all: Mutex::new(None),
            fail_fetch_many: Mutex::new(None),
            fail_fetch_ids: Mutex::new(HashMap::new()),
            budget: Mutex::new(None),
            fetch_delay: Mutex::new(None),
            past_listed: Mutex::new(HashMap::new()),
            past_docs: Mutex::new(HashMap::new()),
            omit_past_fetch: Mutex::new(HashSet::new()),
            fail_past_list: Mutex::new(None),
            fail_past_fetch_all: Mutex::new(None),
            fail_past_fetch_many: Mutex::new(None),
            fail_past_fetch_ids: Mutex::new(HashMap::new()),
            past_fetch_calls: Mutex::new(0),
            fail_past_fetch_after: Mutex::new(None),
            past_list_hold: Mutex::new(None),
            past_fetch_hold: Mutex::new(None),
            panic_step: Mutex::new(None),
            gates: Mutex::new(HashMap::new()),
        })
    }

    pub(crate) fn put(&self, fetched: Fetched) {
        self.fetched
            .lock()
            .unwrap()
            .insert(fetched.pull_request.id.clone(), fetched);
    }

    pub(crate) fn set_discovery(&self, discovery: Discovery) {
        *self.discovery.lock().unwrap() = discovery;
    }

    pub(crate) fn put_past(&self, whose: Whose, doc: PastPullRequest) {
        let mut listed = self.past_listed.lock().unwrap();
        let entry = listed.entry(whose).or_default();
        entry.retain(|item| item.id != doc.id);
        entry.push(Listed {
            id: doc.id.clone(),
            updated_at: doc.updated_at,
        });
        drop(listed);
        self.past_docs
            .lock()
            .unwrap()
            .insert((whose, doc.id.clone()), doc);
    }

    pub(crate) fn hold_past_list(&self) {
        let (sender, _) = watch::channel(true);
        *self.past_list_hold.lock().unwrap() = Some(sender);
    }

    pub(crate) fn release_past_list(&self) {
        if let Some(sender) = self.past_list_hold.lock().unwrap().take() {
            let _ = sender.send(false);
        }
    }

    pub(crate) fn hold_past_fetch(&self) {
        let (sender, _) = watch::channel(true);
        *self.past_fetch_hold.lock().unwrap() = Some(sender);
    }

    pub(crate) fn release_past_fetch(&self) {
        if let Some(sender) = self.past_fetch_hold.lock().unwrap().take() {
            let _ = sender.send(false);
        }
    }

    fn past_list_hold(&self) -> Option<watch::Receiver<bool>> {
        self.past_list_hold
            .lock()
            .unwrap()
            .as_ref()
            .map(|sender| sender.subscribe())
    }

    fn past_fetch_hold(&self) -> Option<watch::Receiver<bool>> {
        self.past_fetch_hold
            .lock()
            .unwrap()
            .as_ref()
            .map(|sender| sender.subscribe())
    }

    pub(crate) fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    pub(crate) fn count(&self, matches: impl Fn(&Call) -> bool) -> usize {
        self.calls().iter().filter(|call| matches(call)).count()
    }

    pub(crate) fn hold(&self, step: Step) -> Arc<Notify> {
        let notify = Arc::new(Notify::new());
        self.gates.lock().unwrap().insert(step, Arc::clone(&notify));
        notify
    }

    pub(crate) fn release(&self, step: Step) {
        if let Some(notify) = self.gates.lock().unwrap().remove(&step) {
            notify.notify_one();
        }
    }

    pub(crate) fn panic_once(&self, step: Step) {
        *self.panic_step.lock().unwrap() = Some(step);
    }

    fn take_panic(&self, step: Step) -> bool {
        let mut panic_step = self.panic_step.lock().unwrap();
        if *panic_step == Some(step) {
            *panic_step = None;
            true
        } else {
            false
        }
    }

    fn gate(&self, step: Step) -> Option<Arc<Notify>> {
        self.gates.lock().unwrap().get(&step).cloned()
    }

    pub(crate) fn check_for(&self, id: &str) -> Option<Check> {
        if let Some(check) = self.check_answers.lock().unwrap().get(id) {
            return Some(check.clone());
        }
        let fetched = self.fetched.lock().unwrap().get(id).cloned()?;
        Some(check_from(&fetched.pull_request))
    }
}

pub(crate) fn check_from(pr: &PullRequest) -> Check {
    Check {
        id: pr.id.clone(),
        updated_at: pr.updated_at,
        state: pr.state,
        is_draft: pr.is_draft,
        head_sha: pr.head_sha.clone(),
        review_decision: pr.review_decision,
        mergeable: pr.mergeable,
        merge_state: pr.merge_state,
        auto_merge: pr.auto_merge,
        queue: pr.queue.clone(),
        stack: pr.stack,
        checks: pr.checks.clone(),
        threads: pr
            .threads
            .iter()
            .map(|thread| ThreadCheck {
                id: thread.id.clone(),
                is_resolved: thread.is_resolved,
                is_outdated: thread.is_outdated,
                resolved_by: thread.resolved_by.clone(),
            })
            .collect(),
    }
}

impl GitHub for Fake {
    fn discover(&self, tracked: Vec<(String, String)>) -> Answer<'_, Discovery> {
        self.calls.lock().unwrap().push(Call::Discover(tracked));
        let gate = self.gate(Step::Discover);
        let panic = self.take_panic(Step::Discover);
        let fail = *self.fail_discover.lock().unwrap();
        let discovery = self.discovery.lock().unwrap().clone();
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.notified().await;
            }
            if panic {
                panic!("the fake GitHub panicked in discover");
            }
            if let Some(fault) = fail {
                return Err(fault.error().await);
            }
            Ok(discovery)
        })
    }

    fn check(&self, ids: Vec<String>) -> Answer<'_, Vec<Check>> {
        self.calls.lock().unwrap().push(Call::Check(ids.clone()));
        let gate = self.gate(Step::Check);
        let panic = self.take_panic(Step::Check);
        let fail = *self.fail_check.lock().unwrap();
        let mut checks = Vec::new();
        for id in &ids {
            if self.omit_check.lock().unwrap().contains(id) {
                continue;
            }
            if let Some(check) = self.check_for(id) {
                checks.push(check);
            }
        }
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.notified().await;
            }
            if panic {
                panic!("the fake GitHub panicked in check");
            }
            if let Some(fault) = fail {
                return Err(fault.error().await);
            }
            Ok(checks)
        })
    }

    fn fetch(&self, ids: Vec<String>) -> Answer<'_, Vec<Fetched>> {
        self.calls.lock().unwrap().push(Call::Fetch(ids.clone()));
        let gate = self.gate(Step::Fetch);
        let panic = self.take_panic(Step::Fetch);
        let delay = *self.fetch_delay.lock().unwrap();
        let all = *self.fail_fetch_all.lock().unwrap();
        let many = if ids.len() > 1 {
            *self.fail_fetch_many.lock().unwrap()
        } else {
            None
        };
        let one = {
            let map = self.fail_fetch_ids.lock().unwrap();
            ids.iter().find_map(|id| map.get(id).copied())
        };
        let fault = all.or(many).or(one);
        let mut fetched = Vec::new();
        for id in &ids {
            if self.omit_fetch.lock().unwrap().contains(id) {
                continue;
            }
            if let Some(item) = self.fetched.lock().unwrap().get(id).cloned() {
                fetched.push(item);
            }
        }
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.notified().await;
            }
            if panic {
                panic!("the fake GitHub panicked in fetch");
            }
            if let Some(delay) = delay {
                tokio::time::sleep(delay).await;
            }
            if let Some(fault) = fault {
                return Err(fault.error().await);
            }
            Ok(fetched)
        })
    }

    fn teams(&self) -> Answer<'_, Vec<String>> {
        self.calls.lock().unwrap().push(Call::Teams);
        let gate = self.gate(Step::Teams);
        let panic = self.take_panic(Step::Teams);
        let fail = *self.fail_teams.lock().unwrap();
        let teams = self.teams.lock().unwrap().clone();
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.notified().await;
            }
            if panic {
                panic!("the fake GitHub panicked in teams");
            }
            if let Some(fault) = fail {
                return Err(fault.error().await);
            }
            Ok(teams)
        })
    }

    fn budget(&self) -> Option<Budget> {
        *self.budget.lock().unwrap()
    }

    fn past_list(
        &self,
        whose: Whose,
        from: Timestamp,
        until: Option<Timestamp>,
    ) -> Answer<'_, Vec<Listed>> {
        self.calls
            .lock()
            .unwrap()
            .push(Call::PastList { whose, from, until });
        let hold = self.past_list_hold();
        let panic = self.take_panic(Step::PastList);
        let fail = *self.fail_past_list.lock().unwrap();
        let mut listed: Vec<Listed> = self
            .past_listed
            .lock()
            .unwrap()
            .get(&whose)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|item| {
                item.updated_at >= from && until.is_none_or(|until| item.updated_at <= until)
            })
            .collect();
        listed.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        Box::pin(async move {
            wait_past_hold(hold).await;
            if panic {
                panic!("the fake GitHub panicked in a past search");
            }
            if let Some(fault) = fail {
                return Err(fault.error().await);
            }
            Ok(listed)
        })
    }

    fn past_fetch(&self, whose: Whose, ids: Vec<String>) -> Answer<'_, Vec<PastPullRequest>> {
        self.calls.lock().unwrap().push(Call::PastFetch {
            whose,
            ids: ids.clone(),
        });
        let hold = self.past_fetch_hold();
        let panic = self.take_panic(Step::PastFetch);
        let all = *self.fail_past_fetch_all.lock().unwrap();
        let many = if ids.len() > 1 {
            *self.fail_past_fetch_many.lock().unwrap()
        } else {
            None
        };
        let one = {
            let map = self.fail_past_fetch_ids.lock().unwrap();
            ids.iter().find_map(|id| map.get(id).copied())
        };
        let limited = {
            let mut count = self.past_fetch_calls.lock().unwrap();
            *count += 1;
            let limit = *self.fail_past_fetch_after.lock().unwrap();
            limit.is_some_and(|limit| *count > limit)
        };
        let fault = if limited {
            Some(Fault::Unauthorized)
        } else {
            all.or(many).or(one)
        };
        let mut fetched = Vec::new();
        for id in &ids {
            if self.omit_past_fetch.lock().unwrap().contains(id) {
                continue;
            }
            if let Some(item) = self
                .past_docs
                .lock()
                .unwrap()
                .get(&(whose, id.clone()))
                .cloned()
            {
                fetched.push(item);
            }
        }
        Box::pin(async move {
            wait_past_hold(hold).await;
            if panic {
                panic!("the fake GitHub panicked in a past fetch");
            }
            if let Some(fault) = fault {
                return Err(fault.error().await);
            }
            Ok(fetched)
        })
    }
}

async fn wait_past_hold(hold: Option<watch::Receiver<bool>>) {
    let Some(mut hold) = hold else {
        return;
    };
    while *hold.borrow() {
        if hold.changed().await.is_err() {
            break;
        }
    }
}

pub(crate) fn fault_problem(fault: Fault) -> SyncProblem {
    match fault {
        Fault::Unauthorized | Fault::AuthMissing => SyncProblem::SignedOut,
        Fault::AuthRenewal | Fault::Network => SyncProblem::Offline,
        Fault::AuthKeychain => SyncProblem::Keychain,
        Fault::RateLimited(_) => SyncProblem::RateLimited,
        Fault::Server(_) => SyncProblem::Outage,
        Fault::Forbidden | Fault::NotFound | Fault::Graphql => SyncProblem::Unexpected,
    }
}
