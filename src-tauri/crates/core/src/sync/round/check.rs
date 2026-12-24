//! Checking the pull requests that didn't change.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::task::JoinSet;

use crate::derive;
use crate::github::{Check, GitHubError};
use crate::model::{PullRequest, State, Timestamp};
use crate::sync::error::{self, Failure};
use crate::sync::plan::{
    CHECK_BATCH_SIZE, CHECK_BATCHES_AT_ONCE, CHECK_MAX, CheckItem, FetchItem,
    MISSING_FORGET_SECONDS,
};
use crate::sync::round::{RoundState, StepError};

pub(super) async fn run(state: &mut RoundState, items: Vec<CheckItem>) -> Result<(), StepError> {
    if items.is_empty() {
        return Ok(());
    }
    let per_group = CHECK_BATCH_SIZE * CHECK_BATCHES_AT_ONCE;
    for group in items.chunks(per_group).take(CHECK_MAX.div_ceil(per_group)) {
        let batches: Vec<&[CheckItem]> = group.chunks(CHECK_BATCH_SIZE).collect();
        let results = run_batches(state, &batches).await?;
        for (batch, result) in batches.into_iter().zip(results) {
            let Some(result) = result else {
                continue;
            };
            let ids: Vec<String> = batch.iter().map(|item| item.id.clone()).collect();
            match result {
                Err(error) if error::ends_round(&error) => {
                    return Err(Failure::github(&error).into());
                }
                Err(_error) => {
                    tracing::debug!(
                        account_id = state.ctx.account_id,
                        pull_request_ids = ?ids,
                        "check batch skipped until the next round"
                    );
                }
                Ok(checks) => {
                    mark_checked(state, &ids);
                    process_batch(state, batch, checks).await?;
                }
            }
        }
    }
    Ok(())
}

async fn run_batches(
    state: &RoundState,
    batches: &[&[CheckItem]],
) -> Result<Vec<Option<Result<Vec<Check>, GitHubError>>>, StepError> {
    let mut set = JoinSet::new();
    for (index, batch) in batches.iter().enumerate() {
        let github = Arc::clone(&state.ctx.github);
        let ids: Vec<String> = batch.iter().map(|item| item.id.clone()).collect();
        set.spawn(async move { (index, github.check(ids).await) });
    }
    let mut results: Vec<Option<Result<Vec<Check>, GitHubError>>> =
        (0..batches.len()).map(|_| None).collect();
    loop {
        tokio::select! {
            biased;
            _ = state.ctx.cancel.cancelled() => {
                abort(&mut set).await;
                return Err(StepError::Stopped);
            }
            joined = set.join_next() => {
                match joined {
                    None => break,
                    Some(Ok((index, result))) => results[index] = Some(result),
                    Some(Err(_)) => {
                        abort(&mut set).await;
                        return Err(Failure::unexpected().into());
                    }
                }
            }
        }
    }
    Ok(results)
}

async fn abort(set: &mut JoinSet<(usize, Result<Vec<Check>, GitHubError>)>) {
    set.abort_all();
    while set.join_next().await.is_some() {}
}

fn mark_checked(state: &RoundState, ids: &[String]) {
    let now = state.now();
    let mut checked = state
        .ctx
        .checked_at
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for id in ids {
        checked.insert(id.clone(), now);
    }
}

async fn process_batch(
    state: &mut RoundState,
    batch: &[CheckItem],
    checks: Vec<Check>,
) -> Result<(), StepError> {
    let mut by_id: HashMap<String, Check> = checks
        .into_iter()
        .map(|check| (check.id.clone(), check))
        .collect();
    let now = state.now();
    let mut changed_facts = Vec::new();
    let mut forget_ids = Vec::new();
    let mut fetches = Vec::new();
    for item in batch {
        let Some(check) = by_id.remove(&item.id) else {
            state.add_unreadable_pull_request(&item.id);
            if item
                .missing_since
                .is_some_and(|since| now.saturating_sub(since) >= MISSING_FORGET_SECONDS)
            {
                forget_ids.push(item.id.clone());
            }
            continue;
        };
        match apply_one(state, item, &check, now) {
            Applied::Facts(facts) => changed_facts.push(*facts),
            Applied::Forget => forget_ids.push(item.id.clone()),
            Applied::Fetch => {
                if let Some(fetch) = fetch_item(state, item, check.updated_at) {
                    fetches.push(fetch);
                }
            }
            Applied::Nothing => {}
        }
    }
    store_writes(state, changed_facts, &forget_ids).await?;
    for mut fetch in fetches {
        if let Some(existing) = state
            .fetch_queue
            .iter_mut()
            .find(|item| item.id == fetch.id)
        {
            existing.updated_at = existing.updated_at.max(fetch.updated_at);
        } else {
            fetch.missing_since = fetch.missing_since.or_else(|| {
                state
                    .desired_found
                    .get(&fetch.id)
                    .and_then(|found| found.missing_since)
            });
            state.fetch_queue.push(fetch);
        }
    }
    Ok(())
}

enum Applied {
    Nothing,
    Facts(Box<PullRequest>),
    Fetch,
    Forget,
}

fn apply_one(state: &RoundState, item: &CheckItem, check: &Check, now: Timestamp) -> Applied {
    let Some(previous) = state.facts.get(&item.id) else {
        return Applied::Fetch;
    };
    let mut copy = previous.clone();
    if !check.apply(&mut copy) || copy.state != State::Open {
        return Applied::Fetch;
    }
    derive::carry_over(Some(previous), &mut copy, now);
    if item.missing && item.can_forget {
        return Applied::Forget;
    }
    if copy == *previous {
        Applied::Nothing
    } else {
        Applied::Facts(Box::new(copy))
    }
}

fn fetch_item(state: &RoundState, item: &CheckItem, updated_at: Timestamp) -> Option<FetchItem> {
    let known = state.known.get(&item.id)?;
    let found = state
        .desired_found
        .get(&item.id)
        .copied()
        .unwrap_or(item.found);
    Some(FetchItem {
        id: item.id.clone(),
        owner: known.owner.clone(),
        repo: known.repo.clone(),
        number: known.number,
        updated_at: updated_at.max(known.updated_at),
        involves: found.involved || found.team_review,
        found,
        known_state: Some(known.state),
        known_archived: known.is_archived,
        has_facts: known.has_facts,
        missing_since: item.missing_since,
    })
}

async fn store_writes(
    state: &mut RoundState,
    changed_facts: Vec<PullRequest>,
    forget_ids: &[String],
) -> Result<(), StepError> {
    if !changed_facts.is_empty() {
        let account_id = state.ctx.account_id;
        let store = Arc::clone(&state.ctx.store);
        let facts = changed_facts;
        let ids: Vec<String> = facts.iter().map(|item| item.id.clone()).collect();
        support::on_store(move || store.save_facts(account_id, &facts)).await?;
        state.mark_written();
        for id in ids {
            state.facts.remove(&id);
        }
    }
    if !forget_ids.is_empty() {
        let account_id = state.ctx.account_id;
        let store = Arc::clone(&state.ctx.store);
        let ids = forget_ids.to_vec();
        support::on_store(move || store.forget(account_id, &ids)).await?;
        state.mark_written();
        for id in forget_ids {
            state.known.remove(id);
            state.facts.remove(id);
        }
    }
    Ok(())
}

use crate::sync::support;
