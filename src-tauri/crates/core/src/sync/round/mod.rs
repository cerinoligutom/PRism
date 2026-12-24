//! One sync round, testable without a task around it.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;

use crate::board::Board;
use crate::clock::Clock;
use crate::github::{Discovered, Discovery, GitHubError};
use crate::model::{AccountId, Budget, Found, Progress, PullRequest, PullRequestKey, Timestamp};
use crate::store::{Known, Store, StoreError};
use crate::sync::GitHub;
use crate::sync::error::Failure;
use crate::sync::plan::{
    self, CheckItem, FetchItem, PROGRESS_PUBLISH_SECONDS, Plan, TEAMS_MAX_AGE_SECONDS,
};
use crate::sync::support;

mod check;
mod fetch;

pub(crate) struct RoundContext {
    pub store: Arc<Store>,
    pub board: Arc<Board>,
    pub clock: Clock,
    pub account_id: AccountId,
    pub github: Arc<dyn GitHub>,
    pub cancel: CancellationToken,
    pub progress: Box<dyn Fn(Progress) + Send + Sync>,
    pub checked_at: Arc<Mutex<HashMap<String, Timestamp>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoundProblem {
    pub problem: crate::model::SyncProblem,
    pub retry_after: Option<std::time::Duration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoundOutcome {
    pub complete: bool,
    pub stopped: bool,
    pub problem: Option<RoundProblem>,
    pub unreadable: Vec<String>,
    pub budget: Option<Budget>,
    pub synced_at: Option<Timestamp>,
}

pub(super) enum StepError {
    Failed(Failure),
    Stopped,
}

impl From<Failure> for StepError {
    fn from(failure: Failure) -> Self {
        StepError::Failed(failure)
    }
}

impl From<StoreError> for StepError {
    fn from(_: StoreError) -> Self {
        StepError::Failed(Failure::unexpected())
    }
}

pub(super) struct RoundState {
    pub ctx: RoundContext,
    pub known: HashMap<String, Known>,
    pub discovered: HashMap<String, Discovered>,
    pub desired_found: HashMap<String, Found>,
    pub unreadable: BTreeSet<String>,
    pub fetch_queue: Vec<FetchItem>,
    pub facts: HashMap<String, PullRequest>,
    unpublished: bool,
    last_publish: Timestamp,
    fetch_total: usize,
    fetch_done: usize,
}

impl RoundState {
    fn new(ctx: RoundContext) -> Self {
        let now = (ctx.clock)();
        Self {
            ctx,
            known: HashMap::new(),
            discovered: HashMap::new(),
            desired_found: HashMap::new(),
            unreadable: BTreeSet::new(),
            fetch_queue: Vec::new(),
            facts: HashMap::new(),
            unpublished: false,
            last_publish: now,
            fetch_total: 0,
            fetch_done: 0,
        }
    }

    pub fn now(&self) -> Timestamp {
        (self.ctx.clock)()
    }

    pub fn mark_written(&mut self) {
        self.unpublished = true;
    }

    pub fn add_unreadable_repo(&mut self, repository: String) {
        self.unreadable.insert(repository);
    }

    pub fn add_unreadable_pull_request(&mut self, id: &str) {
        if self.known.get(id).is_some_and(|known| known.is_archived) {
            return;
        }
        let name = self
            .known
            .get(id)
            .map(|known| format!("{}/{}#{}", known.owner, known.repo, known.number))
            .or_else(|| {
                self.discovered
                    .get(id)
                    .map(|hit| format!("{}/{}#{}", hit.owner, hit.repo, hit.number))
            });
        if let Some(name) = name {
            self.unreadable.insert(name);
        }
    }

    pub fn set_fetch_total(&mut self, total: usize) {
        self.fetch_total = total;
        if total > 10 {
            (self.ctx.progress)(Progress {
                done: 0,
                total: total as i64,
            });
        }
    }

    pub fn advance_progress(&mut self, done: usize) {
        self.fetch_done += done;
        if self.fetch_total > 10 {
            (self.ctx.progress)(Progress {
                done: self.fetch_done as i64,
                total: self.fetch_total as i64,
            });
        }
    }

    pub async fn publish_if_due(&mut self) -> Result<(), StepError> {
        if self.fetch_total <= 10 || !self.unpublished {
            return Ok(());
        }
        let now = self.now();
        if now.saturating_sub(self.last_publish) < PROGRESS_PUBLISH_SECONDS {
            return Ok(());
        }
        self.publish().await?;
        self.last_publish = now;
        Ok(())
    }

    async fn publish(&mut self) -> Result<(), StepError> {
        support::publish(Arc::clone(&self.ctx.board))
            .await
            .map_err(|_| StepError::Failed(Failure::unexpected()))?;
        self.unpublished = false;
        Ok(())
    }

    fn unreadable_list(&self) -> Vec<String> {
        self.unreadable.iter().cloned().collect()
    }
}

pub(crate) async fn run(ctx: RoundContext) -> RoundOutcome {
    let mut state = RoundState::new(ctx);
    match run_steps(&mut state).await {
        Ok(()) => complete(&mut state).await,
        Err(StepError::Stopped) => stopped(&mut state).await,
        Err(StepError::Failed(failure)) => failed(&mut state, failure).await,
    }
}

async fn run_steps(state: &mut RoundState) -> Result<(), StepError> {
    teams(state).await?;
    let discovery = discover(state).await?;
    let known = load_known(state).await?;
    let checked = apply_plan(state, known, &discovery).await?;
    check::run(state, checked).await?;
    fetch::run(state).await?;
    tidy(state).await
}

async fn teams(state: &mut RoundState) -> Result<(), StepError> {
    let account_id = state.ctx.account_id;
    let store = Arc::clone(&state.ctx.store);
    let (times, old_teams) = support::on_store(move || {
        let times = store.sync_times(account_id)?;
        let teams = store
            .viewer(account_id)?
            .map(|viewer| viewer.teams)
            .unwrap_or_default();
        Ok((times, teams))
    })
    .await?;
    let now = state.now();
    let due = times
        .teams_checked_at
        .is_none_or(|checked| now.saturating_sub(checked) > TEAMS_MAX_AGE_SECONDS);
    if !due {
        return Ok(());
    }
    let answer = support::on_github(&state.ctx.cancel, state.ctx.github.teams()).await;
    let new_teams = match answer {
        None => return Err(StepError::Stopped),
        Some(Ok(teams)) => teams,
        Some(Err(GitHubError::Forbidden | GitHubError::NotFound)) => Vec::new(),
        Some(Err(error)) => return Err(Failure::github(&error).into()),
    };
    let changed = old_teams != new_teams;
    let store = Arc::clone(&state.ctx.store);
    support::on_store(move || store.save_teams(account_id, &new_teams, now)).await?;
    if changed {
        state.mark_written();
    }
    Ok(())
}

async fn discover(state: &mut RoundState) -> Result<Discovery, StepError> {
    let account_id = state.ctx.account_id;
    let store = Arc::clone(&state.ctx.store);
    let tracked = support::on_store(move || store.tracked_repositories(account_id)).await?;
    let discovery =
        match support::on_github(&state.ctx.cancel, state.ctx.github.discover(tracked)).await {
            None => return Err(StepError::Stopped),
            Some(Ok(discovery)) => discovery,
            Some(Err(error)) => return Err(Failure::github(&error).into()),
        };
    let login = discovery.viewer.login.clone();
    let avatar = discovery.viewer.avatar_url.clone();
    let store = Arc::clone(&state.ctx.store);
    let changed =
        support::on_store(move || store.save_viewer(account_id, &login, avatar.as_deref())).await?;
    if changed {
        state.mark_written();
    }
    Ok(discovery)
}

async fn load_known(state: &mut RoundState) -> Result<Vec<Known>, StepError> {
    let account_id = state.ctx.account_id;
    let store = Arc::clone(&state.ctx.store);
    let known = support::on_store(move || store.known(account_id)).await?;
    state.known = known
        .iter()
        .map(|item| (item.id.clone(), item.clone()))
        .collect();
    Ok(known)
}

async fn apply_plan(
    state: &mut RoundState,
    known: Vec<Known>,
    discovery: &Discovery,
) -> Result<Vec<CheckItem>, StepError> {
    let last_checked = state
        .ctx
        .checked_at
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    let now = state.now();
    let planned = plan::plan(&known, discovery, now, &last_checked);
    state.desired_found = planned.desired_found.clone();
    state.fetch_queue = planned.fetch.clone();
    for repo in &planned.unreadable_repos {
        state.add_unreadable_repo(repo.clone());
    }
    state.discovered = discovery
        .pull_requests
        .iter()
        .map(|hit| (hit.id.clone(), hit.clone()))
        .collect();
    save_found_updates(state, &planned).await?;
    forget_without_check(state, &planned.forget_without_check).await?;
    state.facts = load_facts(state, &planned).await?;
    Ok(planned.check)
}

async fn save_found_updates(state: &mut RoundState, planned: &Plan) -> Result<(), StepError> {
    if planned.found_updates.is_empty() {
        return Ok(());
    }
    let account_id = state.ctx.account_id;
    let updates = planned.found_updates.clone();
    let store = Arc::clone(&state.ctx.store);
    support::on_store(move || store.save_found(account_id, &updates)).await?;
    state.mark_written();
    Ok(())
}

async fn forget_without_check(state: &mut RoundState, ids: &[String]) -> Result<(), StepError> {
    if ids.is_empty() {
        return Ok(());
    }
    let account_id = state.ctx.account_id;
    let ids = ids.to_vec();
    let forget = ids.clone();
    let store = Arc::clone(&state.ctx.store);
    support::on_store(move || store.forget(account_id, &forget)).await?;
    for id in &ids {
        state.known.remove(id);
    }
    state.mark_written();
    Ok(())
}

async fn load_facts(
    state: &RoundState,
    planned: &Plan,
) -> Result<HashMap<String, PullRequest>, StepError> {
    let ids: Vec<String> = planned
        .check
        .iter()
        .map(|item| item.id.clone())
        .chain(planned.fetch.iter().map(|item| item.id.clone()))
        .filter(|id| state.known.get(id).is_some_and(|known| known.has_facts))
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let account_id = state.ctx.account_id;
    let store = Arc::clone(&state.ctx.store);
    support::on_store(move || {
        let mut facts = HashMap::new();
        for id in ids {
            let key = PullRequestKey {
                account_id,
                id: id.clone(),
            };
            if let Some((stored, _)) = store.pull_request(&key)? {
                facts.insert(id, stored.pull_request);
            }
        }
        Ok(facts)
    })
    .await
    .map_err(StepError::from)
}

async fn tidy(state: &mut RoundState) -> Result<(), StepError> {
    let store = Arc::clone(&state.ctx.store);
    let settings = support::on_store(move || store.settings()).await?;
    let days = settings.archive_after_days;
    let now = state.now();
    let store = Arc::clone(&state.ctx.store);
    let changed = support::on_store(move || store.tidy(days, now)).await?;
    if changed {
        state.mark_written();
    }
    Ok(())
}

async fn complete(state: &mut RoundState) -> RoundOutcome {
    if state.unpublished && state.publish().await.is_err() {
        return failed(state, Failure::unexpected()).await;
    }
    let now = state.now();
    let account_id = state.ctx.account_id;
    let store = Arc::clone(&state.ctx.store);
    if support::on_store(move || store.finish_sync(account_id, now))
        .await
        .is_err()
    {
        return failed(state, Failure::unexpected()).await;
    }
    outcome(state, true, false, None, Some(now))
}

async fn failed(state: &mut RoundState, failure: Failure) -> RoundOutcome {
    let mut failure = failure;
    if state.unpublished && state.publish().await.is_err() {
        failure = Failure::unexpected();
    }
    outcome(
        state,
        false,
        false,
        Some(RoundProblem {
            problem: failure.problem,
            retry_after: failure.retry_after,
        }),
        None,
    )
}

async fn stopped(state: &mut RoundState) -> RoundOutcome {
    if state.unpublished {
        let _ = state.publish().await;
    }
    outcome(state, false, true, None, None)
}

fn outcome(
    state: &RoundState,
    complete: bool,
    stopped: bool,
    problem: Option<RoundProblem>,
    synced_at: Option<Timestamp>,
) -> RoundOutcome {
    RoundOutcome {
        complete,
        stopped,
        problem,
        unreadable: state.unreadable_list(),
        budget: state.ctx.github.budget(),
        synced_at,
    }
}
