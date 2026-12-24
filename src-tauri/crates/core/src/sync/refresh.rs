//! Fetching one pull request now, for the open pane.

use std::sync::Arc;

use crate::derive;
use crate::lock;
use crate::model::{Account, Bodies, PullRequestKey, State, SyncProblem, Timestamp};
use crate::store::Stored;
use crate::sync::Shared;
use crate::sync::error;
use crate::sync::support::{self, on_store};

const FRESH_SECONDS: i64 = 15;

pub(crate) async fn refresh(shared: Arc<Shared>, key: &PullRequestKey) -> Result<(), SyncProblem> {
    support::without_panicking(key.account_id, refresh_inner(shared, key))
        .await
        .unwrap_or(Err(SyncProblem::Unexpected))
}

async fn refresh_inner(shared: Arc<Shared>, key: &PullRequestKey) -> Result<(), SyncProblem> {
    let Some((stored, bodies, account)) = current(&shared, key).await? else {
        return Ok(());
    };
    let github = connect(&shared, &account, key)?;
    let mut fetched = fetch(github, key).await?;
    let now = (shared.clock)();
    derive::carry_over(Some(&stored.pull_request), &mut fetched.pull_request, now);
    remember_refresh(&shared, key, now);
    if fetched.pull_request == stored.pull_request && fetched.bodies == bodies {
        return Ok(());
    }
    save(&shared, key, &stored, fetched, now).await?;
    support::publish(Arc::clone(&shared.board))
        .await
        .map_err(|_| SyncProblem::Unexpected)
}

async fn current(
    shared: &Shared,
    key: &PullRequestKey,
) -> Result<Option<(Stored, Bodies, Account)>, SyncProblem> {
    let now = (shared.clock)();
    let store = Arc::clone(&shared.store);
    let lookup = key.clone();
    let stored = on_store(move || store.pull_request(&lookup))
        .await
        .map_err(|_| SyncProblem::Unexpected)?;
    let Some((stored, bodies)) = stored else {
        return Ok(None);
    };
    let last_refresh = lock(&shared.refreshed).get(key).copied().unwrap_or(0);
    let last_fetched = stored.fetched_at.max(last_refresh);
    if now.saturating_sub(last_fetched) < FRESH_SECONDS {
        return Ok(None);
    }
    let store = Arc::clone(&shared.store);
    let account_id = key.account_id;
    let account = on_store(move || store.account(account_id))
        .await
        .map_err(|_| SyncProblem::Unexpected)?;
    let Some(account) = account else {
        return Ok(None);
    };
    Ok(Some((stored, bodies, account)))
}

fn connect(
    shared: &Shared,
    account: &Account,
    key: &PullRequestKey,
) -> Result<Arc<dyn crate::sync::GitHub>, SyncProblem> {
    (shared.connect)(account).map_err(|error| {
        let problem = error::problem(&error);
        log_failure(account.id, key, problem);
        problem
    })
}

async fn fetch(
    github: Arc<dyn crate::sync::GitHub>,
    key: &PullRequestKey,
) -> Result<crate::model::Fetched, SyncProblem> {
    let fetched = github.fetch(vec![key.id.clone()]).await.map_err(|error| {
        let problem = error::problem(&error);
        log_failure(key.account_id, key, problem);
        problem
    })?;
    fetched
        .into_iter()
        .find(|fetched| fetched.pull_request.id == key.id)
        .ok_or_else(|| {
            log_failure(key.account_id, key, SyncProblem::Unexpected);
            SyncProblem::Unexpected
        })
}

fn remember_refresh(shared: &Shared, key: &PullRequestKey, now: Timestamp) {
    lock(&shared.refreshed).insert(key.clone(), now);
}

async fn save(
    shared: &Shared,
    key: &PullRequestKey,
    stored: &Stored,
    fetched: crate::model::Fetched,
    now: Timestamp,
) -> Result<(), SyncProblem> {
    let reopened = stored.archived_at.is_some()
        && stored.pull_request.state != State::Open
        && fetched.pull_request.state == State::Open;
    let store = Arc::clone(&shared.store);
    let save_key = key.clone();
    on_store(move || store.save_fetched(save_key.account_id, &[fetched], now))
        .await
        .map_err(|_| SyncProblem::Unexpected)?;
    if reopened {
        let store = Arc::clone(&shared.store);
        let key = key.clone();
        on_store(move || store.unarchive(&[key]))
            .await
            .map_err(|_| SyncProblem::Unexpected)?;
    }
    Ok(())
}

fn log_failure(account_id: crate::model::AccountId, key: &PullRequestKey, problem: SyncProblem) {
    tracing::debug!(
        account_id,
        pull_request_id = %key.id,
        problem = ?problem,
        "refresh failed"
    );
}
