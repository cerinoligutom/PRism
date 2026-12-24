//! Loading your past pull requests for one account, when the window asks.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use futures_util::future::join_all;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::github::{GitHubError, Listed, Whose};
use crate::model::{Account, AccountId, Budget, PastPullRequest, Progress, SyncProblem, Timestamp};
use crate::store::Reach;
use crate::sync::error::{self, Failure};
use crate::sync::pace;
use crate::sync::support::{self, on_store, without_panicking};
use crate::sync::{GitHub, Shared};

const FRESH_SECONDS: Timestamp = 300;
/// GitHub's search lists a change a little later, and clocks differ.
const SETTLING_SECONDS: Timestamp = 60;
const CLOCK_SKEW_SECONDS: Timestamp = 3_600;
const BATCH_SIZE: usize = 25;
const BATCHES_AT_ONCE: usize = 3;
const LONE_FAILURE_LIMIT: u32 = 3;
const MIN_RATE_LIMIT_SECONDS: i64 = 60;

pub(crate) async fn run(
    shared: Arc<Shared>,
    account_id: AccountId,
    mut requests: mpsc::UnboundedReceiver<Timestamp>,
    cancel: CancellationToken,
) {
    let mut wait_until: Option<Timestamp> = None;
    loop {
        let first = tokio::select! {
            biased;
            _ = cancel.cancelled() => return,
            next = requests.recv() => match next {
                Some(since) => since,
                None => return,
            },
        };
        let mut since = first;
        while let Ok(next) = requests.try_recv() {
            since = since.min(next);
        }
        let now = (shared.clock)();
        if wait_until.is_some_and(|until| now < until) {
            continue;
        }
        wait_until = None;
        let outcome =
            without_panicking(account_id, load(&shared, account_id, since, &cancel)).await;
        match outcome {
            None => failed(
                &shared,
                account_id,
                LoadFailure::unexpected(None),
                &mut wait_until,
            ),
            Some(LoadEnd::Done) => {}
            Some(LoadEnd::Stopped) => return,
            Some(LoadEnd::Failed(failure)) => {
                failed(&shared, account_id, failure, &mut wait_until);
            }
        }
    }
}

fn failed(
    shared: &Arc<Shared>,
    account_id: AccountId,
    failure: LoadFailure,
    wait_until: &mut Option<Timestamp>,
) {
    let problem = failure.failure.problem;
    tracing::warn!(
        account_id,
        problem = ?problem,
        "loading past pull requests failed"
    );
    shared.update_history(account_id, |status| {
        status.progress = None;
        status.problem = Some(problem);
    });
    if problem == SyncProblem::RateLimited {
        let now = (shared.clock)();
        let seconds = pace::rate_limit_wait(failure.failure.retry_after, failure.budget, now)
            .max(MIN_RATE_LIMIT_SECONDS);
        *wait_until = Some(now.saturating_add(seconds));
    } else {
        *wait_until = None;
    }
}

#[derive(Debug, Clone, Copy)]
struct LoadFailure {
    failure: Failure,
    budget: Option<Budget>,
}

impl LoadFailure {
    fn github(error: &GitHubError, budget: Option<Budget>) -> Self {
        Self {
            failure: Failure::github(error),
            budget,
        }
    }

    fn unexpected(budget: Option<Budget>) -> Self {
        Self {
            failure: Failure::unexpected(),
            budget,
        }
    }

    fn outage(budget: Option<Budget>) -> Self {
        Self {
            failure: Failure::outage(),
            budget,
        }
    }
}

enum LoadEnd {
    Done,
    Stopped,
    Failed(LoadFailure),
}

enum GroupEnd {
    Stopped,
    Failed(LoadFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Recent,
    Fill,
}

#[derive(Debug)]
struct Pending {
    id: String,
    updated_at: Timestamp,
    whose: Whose,
}

#[derive(Debug)]
struct Batch {
    phase: Phase,
    whose: Whose,
    indices: Vec<usize>,
}

struct SearchRequest {
    whose: Whose,
    from: Timestamp,
    until: Option<Timestamp>,
    recent: bool,
}

struct Loader {
    shared: Arc<Shared>,
    account_id: AccountId,
    github: Arc<dyn GitHub>,
    cancel: CancellationToken,
    since: Timestamp,
    started_at: Timestamp,
    old_reach: Option<Reach>,
    reach: Option<Reach>,
    pending: Vec<Pending>,
    resolved: Vec<bool>,
    done: usize,
    lone_failures: u32,
}

async fn load(
    shared: &Arc<Shared>,
    account_id: AccountId,
    since: Timestamp,
    cancel: &CancellationToken,
) -> LoadEnd {
    let started_at = (shared.clock)();
    let Stored {
        reach: old_reach,
        versions,
        last_updated,
    } = match stored(shared, account_id).await {
        Ok(stored) => stored,
        Err(_) => return LoadEnd::Failed(LoadFailure::unexpected(None)),
    };
    if is_fresh(old_reach, since, last_updated, started_at) {
        return LoadEnd::Done;
    }
    shared.update_history(account_id, |status| {
        status.progress = Some(Progress { done: 0, total: 0 });
    });
    let account = match load_account(shared, account_id).await {
        Ok(Some(account)) => account,
        Ok(None) => return LoadEnd::Stopped,
        Err(_) => return LoadEnd::Failed(LoadFailure::unexpected(None)),
    };
    let github = match (shared.connect)(&account) {
        Ok(github) => github,
        Err(error) => return LoadEnd::Failed(LoadFailure::github(&error, None)),
    };
    if let Some(failure) = low_budget_failure(&github) {
        return LoadEnd::Failed(failure);
    }
    let requests = search_requests(old_reach, since);
    let answers = match run_searches(&github, cancel, &requests).await {
        Some(answers) => answers,
        None => return LoadEnd::Stopped,
    };
    let (recent, older) = match collect_candidates(answers, &requests, &versions, &github) {
        Ok(candidates) => candidates,
        Err(failure) => return LoadEnd::Failed(failure),
    };
    Loader {
        shared: Arc::clone(shared),
        account_id,
        github,
        cancel: cancel.clone(),
        since,
        started_at,
        old_reach,
        reach: old_reach,
        pending: Vec::new(),
        resolved: Vec::new(),
        done: 0,
        lone_failures: 0,
    }
    .start(recent, older)
    .await
}

/// Nothing to look for: the last look was a moment ago, and the inbox knows of
/// no change since.
fn is_fresh(
    reach: Option<Reach>,
    since: Timestamp,
    last_updated: Option<Timestamp>,
    now: Timestamp,
) -> bool {
    let Some(reach) = reach else {
        return false;
    };
    reach.known_since <= since
        && reach.refreshed_at <= now
        && now.saturating_sub(reach.refreshed_at) < FRESH_SECONDS
        && last_updated.is_none_or(|at| at < reach.refreshed_at - SETTLING_SECONDS)
}

struct Stored {
    reach: Option<Reach>,
    versions: HashMap<String, Timestamp>,
    last_updated: Option<Timestamp>,
}

async fn stored(
    shared: &Shared,
    account_id: AccountId,
) -> Result<Stored, crate::store::StoreError> {
    let store = Arc::clone(&shared.store);
    on_store(move || {
        Ok(Stored {
            reach: store.history_reach(account_id)?,
            versions: store.history_versions(account_id)?,
            last_updated: store.last_updated(account_id)?,
        })
    })
    .await
}

async fn load_account(
    shared: &Shared,
    account_id: AccountId,
) -> Result<Option<Account>, crate::store::StoreError> {
    let store = Arc::clone(&shared.store);
    on_store(move || store.account(account_id)).await
}

fn low_budget_failure(github: &Arc<dyn GitHub>) -> Option<LoadFailure> {
    let budget = github.budget()?;
    if budget.limit > 0 && budget.remaining.saturating_mul(10) < budget.limit {
        return Some(LoadFailure {
            failure: Failure {
                problem: SyncProblem::RateLimited,
                retry_after: None,
            },
            budget: Some(budget),
        });
    }
    None
}

fn search_requests(reach: Option<Reach>, since: Timestamp) -> Vec<SearchRequest> {
    let mut spans = Vec::new();
    match reach {
        None => spans.push((since, None, false)),
        Some(reach) => {
            spans.push((reach.refreshed_at - CLOCK_SKEW_SECONDS, None, true));
            if since < reach.known_since {
                spans.push((since, Some(reach.known_since), false));
            }
        }
    }
    spans
        .into_iter()
        .flat_map(|(from, until, recent)| {
            [Whose::Yours, Whose::Reviewed].map(|whose| SearchRequest {
                whose,
                from,
                until,
                recent,
            })
        })
        .collect()
}

async fn run_searches(
    github: &Arc<dyn GitHub>,
    cancel: &CancellationToken,
    requests: &[SearchRequest],
) -> Option<Vec<Result<Vec<Listed>, GitHubError>>> {
    let futures = requests
        .iter()
        .map(|request| github.past_list(request.whose, request.from, request.until));
    tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        answers = join_all(futures) => Some(answers),
    }
}

fn collect_candidates(
    answers: Vec<Result<Vec<Listed>, GitHubError>>,
    requests: &[SearchRequest],
    versions: &HashMap<String, Timestamp>,
    github: &Arc<dyn GitHub>,
) -> Result<(Vec<Pending>, Vec<Pending>), LoadFailure> {
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut recent = Vec::new();
    let mut older = Vec::new();
    for (request, answer) in requests.iter().zip(answers) {
        let listed = match answer {
            Ok(listed) => listed,
            Err(error) => return Err(LoadFailure::github(&error, github.budget())),
        };
        for item in listed {
            if !seen_ids.insert(item.id.clone()) {
                continue;
            }
            if versions.get(&item.id).copied() == Some(item.updated_at) {
                continue;
            }
            let pending = Pending {
                id: item.id,
                updated_at: item.updated_at,
                whose: request.whose,
            };
            if request.recent {
                recent.push(pending);
            } else {
                older.push(pending);
            }
        }
    }
    recent.sort_by(compare_pending);
    older.sort_by(compare_pending);
    Ok((recent, older))
}

fn compare_pending(a: &Pending, b: &Pending) -> std::cmp::Ordering {
    b.updated_at
        .cmp(&a.updated_at)
        .then_with(|| a.id.cmp(&b.id))
}

fn make_batches(pending: &[Pending], phase: Phase, range: Range<usize>) -> Vec<Batch> {
    let mut yours = Vec::new();
    let mut reviewed = Vec::new();
    for index in range {
        match pending[index].whose {
            Whose::Yours => yours.push(index),
            Whose::Reviewed => reviewed.push(index),
        }
    }
    let mut batches = Vec::new();
    for (whose, indices) in [(Whose::Yours, yours), (Whose::Reviewed, reviewed)] {
        for chunk in indices.chunks(BATCH_SIZE) {
            batches.push(Batch {
                phase,
                whose,
                indices: chunk.to_vec(),
            });
        }
    }
    batches.sort_by(|a, b| {
        let first_a = &pending[a.indices[0]];
        let first_b = &pending[b.indices[0]];
        first_b
            .updated_at
            .cmp(&first_a.updated_at)
            .then_with(|| a.indices[0].cmp(&b.indices[0]))
    });
    batches
}

impl Loader {
    async fn start(mut self, recent: Vec<Pending>, older: Vec<Pending>) -> LoadEnd {
        let recent_len = recent.len();
        self.pending = recent;
        self.pending.extend(older);
        self.resolved = vec![false; self.pending.len()];
        if recent_len == 0
            && let Some(old) = self.old_reach
        {
            let reach = Reach {
                known_since: old.known_since,
                refreshed_at: self.started_at,
            };
            if let Err(failure) = self.save_reach(reach).await {
                return LoadEnd::Failed(failure);
            }
        }
        self.publish_progress();
        let mut batches = make_batches(&self.pending, Phase::Recent, 0..recent_len);
        batches.extend(make_batches(
            &self.pending,
            Phase::Fill,
            recent_len..self.pending.len(),
        ));
        let mut start = 0usize;
        while start < batches.len() {
            let phase = batches[start].phase;
            let phase_end = batches[start..]
                .iter()
                .position(|batch| batch.phase != phase)
                .map(|offset| start + offset)
                .unwrap_or(batches.len());
            let end = (start + BATCHES_AT_ONCE).min(phase_end);
            let group = &batches[start..end];
            let last_recent = phase == Phase::Recent && end == phase_end;
            if let Err(end) = self.process_group(group, phase, last_recent).await {
                return match end {
                    GroupEnd::Stopped => LoadEnd::Stopped,
                    GroupEnd::Failed(failure) => LoadEnd::Failed(failure),
                };
            }
            start = end;
        }
        match self.finish().await {
            Ok(()) => LoadEnd::Done,
            Err(failure) => LoadEnd::Failed(failure),
        }
    }

    fn publish_progress(&self) {
        let progress = Progress {
            done: self.done as i64,
            total: self.pending.len() as i64,
        };
        let reach = self.reach;
        self.shared.update_history(self.account_id, |status| {
            status.progress = Some(progress);
            if let Some(reach) = reach {
                status.known_since = Some(reach.known_since);
                status.refreshed_at = Some(reach.refreshed_at);
            }
        });
    }

    async fn request_group(
        &self,
        group: &[Batch],
    ) -> Result<Vec<Result<Vec<PastPullRequest>, GitHubError>>, GroupEnd> {
        let futures = group.iter().map(|batch| {
            let ids = batch
                .indices
                .iter()
                .map(|&index| self.pending[index].id.clone())
                .collect::<Vec<_>>();
            self.github.past_fetch(batch.whose, ids)
        });
        tokio::select! {
            biased;
            _ = self.cancel.cancelled() => Err(GroupEnd::Stopped),
            results = join_all(futures) => Ok(results),
        }
    }

    async fn process_group(
        &mut self,
        group: &[Batch],
        phase: Phase,
        last_recent: bool,
    ) -> Result<(), GroupEnd> {
        if let Some(failure) = low_budget_failure(&self.github) {
            return Err(GroupEnd::Failed(failure));
        }
        let results = self.request_group(group).await?;
        let mut failure: Option<LoadFailure> = None;
        let mut failed_batches = Vec::new();
        for (batch, result) in group.iter().zip(results) {
            match result {
                Ok(fetched) => {
                    if let Err(err) = self.apply_batch(batch, fetched).await
                        && failure.is_none()
                    {
                        failure = Some(err);
                    }
                }
                Err(error) if error::ends_round(&error) => {
                    if failure.is_none() {
                        failure = Some(LoadFailure::github(&error, self.github.budget()));
                    }
                }
                Err(_) => failed_batches.push(batch),
            }
        }
        if failure.is_none() {
            for batch in failed_batches {
                match self.retry_alone(batch).await {
                    Ok(()) => {}
                    Err(GroupEnd::Stopped) => return Err(GroupEnd::Stopped),
                    Err(GroupEnd::Failed(err)) => {
                        failure = Some(err);
                        break;
                    }
                }
            }
        }
        let failed = failure.is_some();
        let finalized = self.finalize_group(phase, last_recent, failed).await;
        match (failure, finalized) {
            (Some(failure), _) => Err(GroupEnd::Failed(failure)),
            (None, Err(failure)) => Err(GroupEnd::Failed(failure)),
            (None, Ok(())) => Ok(()),
        }
    }

    async fn apply_batch(
        &mut self,
        batch: &Batch,
        fetched: Vec<PastPullRequest>,
    ) -> Result<(), LoadFailure> {
        self.save_docs(fetched).await?;
        for &index in &batch.indices {
            self.resolved[index] = true;
        }
        self.done += batch.indices.len();
        self.lone_failures = 0;
        Ok(())
    }

    async fn retry_alone(&mut self, batch: &Batch) -> Result<(), GroupEnd> {
        for &index in &batch.indices {
            let id = self.pending[index].id.clone();
            let answer = support::on_github(
                &self.cancel,
                self.github.past_fetch(batch.whose, vec![id.clone()]),
            )
            .await;
            let Some(answer) = answer else {
                return Err(GroupEnd::Stopped);
            };
            match answer {
                Ok(fetched) => {
                    if let Err(err) = self.save_docs(fetched).await {
                        return Err(GroupEnd::Failed(err));
                    }
                    self.resolved[index] = true;
                    self.done += 1;
                    self.lone_failures = 0;
                }
                Err(error) if error::ends_round(&error) => {
                    return Err(GroupEnd::Failed(LoadFailure::github(
                        &error,
                        self.github.budget(),
                    )));
                }
                Err(error) => {
                    tracing::debug!(
                        account_id = self.account_id,
                        pull_request_id = %id,
                        problem = ?error::problem(&error),
                        "past pull request failed alone; left out"
                    );
                    self.resolved[index] = true;
                    self.done += 1;
                    self.lone_failures += 1;
                    if self.lone_failures >= LONE_FAILURE_LIMIT {
                        return Err(GroupEnd::Failed(LoadFailure::outage(self.github.budget())));
                    }
                }
            }
        }
        Ok(())
    }

    async fn finalize_group(
        &mut self,
        phase: Phase,
        last_recent: bool,
        failed: bool,
    ) -> Result<(), LoadFailure> {
        let next_reach = match phase {
            Phase::Recent => {
                if last_recent
                    && !failed
                    && let Some(old) = self.old_reach
                {
                    Some(Reach {
                        known_since: old.known_since,
                        refreshed_at: self.started_at,
                    })
                } else {
                    None
                }
            }
            Phase::Fill => Some(Reach {
                known_since: self.next_known_since(),
                refreshed_at: self.started_at,
            }),
        };
        let saved = match next_reach {
            Some(reach) => self.save_reach(reach).await,
            None => Ok(()),
        };
        self.publish_progress();
        saved
    }

    fn next_known_since(&self) -> Timestamp {
        let ceiling = self
            .old_reach
            .filter(|old| self.since < old.known_since)
            .map(|old| old.known_since);
        match self.remaining_max_updated() {
            None => self.since,
            Some(updated_at) => {
                let next = updated_at.saturating_add(1);
                ceiling.map_or(next, |ceiling| next.min(ceiling))
            }
        }
    }

    fn remaining_max_updated(&self) -> Option<Timestamp> {
        self.pending
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.resolved[*index])
            .map(|(_, item)| item.updated_at)
            .max()
    }

    async fn save_docs(&self, docs: Vec<PastPullRequest>) -> Result<(), LoadFailure> {
        if docs.is_empty() {
            return Ok(());
        }
        let store = Arc::clone(&self.shared.store);
        let account_id = self.account_id;
        let failure = LoadFailure::unexpected(self.github.budget());
        on_store(move || store.save_history(account_id, &docs))
            .await
            .map_err(|_| failure)
    }

    async fn save_reach(&mut self, reach: Reach) -> Result<(), LoadFailure> {
        if self.reach == Some(reach) {
            return Ok(());
        }
        let store = Arc::clone(&self.shared.store);
        let account_id = self.account_id;
        let failure = LoadFailure::unexpected(self.github.budget());
        on_store(move || store.save_history_reach(account_id, reach))
            .await
            .map_err(|_| failure)?;
        self.reach = Some(reach);
        Ok(())
    }

    async fn finish(&mut self) -> Result<(), LoadFailure> {
        let known_since = self
            .old_reach
            .map_or(self.since, |old| old.known_since.min(self.since));
        let reach = Reach {
            known_since,
            refreshed_at: self.started_at,
        };
        self.save_reach(reach).await?;
        let shared = &self.shared;
        shared.update_history(self.account_id, |status| {
            status.progress = None;
            status.problem = None;
            status.known_since = Some(reach.known_since);
            status.refreshed_at = Some(reach.refreshed_at);
        });
        Ok(())
    }
}
