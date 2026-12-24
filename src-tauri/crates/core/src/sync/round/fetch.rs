//! Fetching the pull requests that are new or changed.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::task::JoinSet;

use crate::derive;
use crate::github::GitHubError;
use crate::model::{Fetched, Found, PullRequestKey, State};
use crate::sync::error::{self, Failure};
use crate::sync::plan::{
    FETCH_BATCH_SIZE, FETCH_BATCHES_AT_ONCE, FetchItem, MISSING_FORGET_SECONDS,
};
use crate::sync::round::{RoundState, StepError};
use crate::sync::support;

pub(super) async fn run(state: &mut RoundState) -> Result<(), StepError> {
    if state.fetch_queue.is_empty() {
        return Ok(());
    }
    let mut items = std::mem::take(&mut state.fetch_queue);
    sort_fetch(&mut items);
    state.set_fetch_total(items.len());
    let mut lone_failures = 0u32;
    let per_group = FETCH_BATCH_SIZE * FETCH_BATCHES_AT_ONCE;
    for group in items.chunks(per_group) {
        let batches: Vec<&[FetchItem]> = group.chunks(FETCH_BATCH_SIZE).collect();
        let results = run_batches(state, &batches).await?;
        for (batch, result) in batches.into_iter().zip(results) {
            let Some(result) = result else {
                continue;
            };
            match result {
                Ok(fetched) => {
                    lone_failures = 0;
                    apply_response(state, batch, fetched).await?;
                    state.advance_progress(batch.len());
                    state.publish_if_due().await?;
                }
                Err(error) if error::ends_round(&error) => {
                    return Err(Failure::github(&error).into());
                }
                Err(_error) => {
                    for item in batch {
                        match fetch_one(state, item).await? {
                            OneOutcome::Success => {
                                lone_failures = 0;
                                state.advance_progress(1);
                                state.publish_if_due().await?;
                            }
                            OneOutcome::Skipped => {
                                lone_failures += 1;
                                state.advance_progress(1);
                                state.publish_if_due().await?;
                                if lone_failures >= 3 {
                                    return Err(Failure::outage().into());
                                }
                            }
                            OneOutcome::Fatal(error) => {
                                return Err(Failure::github(&error).into());
                            }
                            OneOutcome::Stopped => return Err(StepError::Stopped),
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

enum OneOutcome {
    Success,
    Skipped,
    Fatal(GitHubError),
    Stopped,
}

async fn fetch_one(state: &mut RoundState, item: &FetchItem) -> Result<OneOutcome, StepError> {
    let answer = support::on_github(
        &state.ctx.cancel,
        state.ctx.github.fetch(vec![item.id.clone()]),
    )
    .await;
    match answer {
        None => Ok(OneOutcome::Stopped),
        Some(Ok(fetched)) => {
            apply_response(state, std::slice::from_ref(item), fetched).await?;
            Ok(OneOutcome::Success)
        }
        Some(Err(error)) => {
            if error::ends_round(&error) {
                return Ok(OneOutcome::Fatal(error));
            }
            if !item.has_facts {
                state.add_unreadable_pull_request(&item.id);
            }
            tracing::debug!(
                account_id = state.ctx.account_id,
                pull_request_id = %item.id,
                problem = ?error::problem(&error),
                "fetch failed alone; skipped until the next round"
            );
            Ok(OneOutcome::Skipped)
        }
    }
}

async fn run_batches(
    state: &RoundState,
    batches: &[&[FetchItem]],
) -> Result<Vec<Option<Result<Vec<Fetched>, GitHubError>>>, StepError> {
    let mut set = JoinSet::new();
    for (index, batch) in batches.iter().enumerate() {
        let github = Arc::clone(&state.ctx.github);
        let ids: Vec<String> = batch.iter().map(|item| item.id.clone()).collect();
        set.spawn(async move { (index, github.fetch(ids).await) });
    }
    let mut results: Vec<Option<Result<Vec<Fetched>, GitHubError>>> =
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

async fn abort(set: &mut JoinSet<(usize, Result<Vec<Fetched>, GitHubError>)>) {
    set.abort_all();
    while set.join_next().await.is_some() {}
}

async fn apply_response(
    state: &mut RoundState,
    batch: &[FetchItem],
    fetched: Vec<Fetched>,
) -> Result<(), StepError> {
    let mut by_id: HashMap<String, Fetched> = fetched
        .into_iter()
        .map(|item| (item.pull_request.id.clone(), item))
        .collect();
    let now = state.now();
    let mut saved = Vec::new();
    let mut found = Vec::new();
    let mut unarchive = Vec::new();
    let mut forget = Vec::new();
    for item in batch {
        let Some(mut fetched) = by_id.remove(&item.id) else {
            state.add_unreadable_pull_request(&item.id);
            if item
                .missing_since
                .is_some_and(|since| now.saturating_sub(since) >= MISSING_FORGET_SECONDS)
            {
                forget.push(item.id.clone());
            }
            continue;
        };
        let previous = state.facts.get(&item.id).cloned();
        derive::carry_over(previous.as_ref(), &mut fetched.pull_request, now);
        if fetched.pull_request.state == State::Open
            && matches!(item.known_state, Some(State::Merged | State::Closed))
            && item.known_archived
        {
            unarchive.push(PullRequestKey {
                account_id: state.ctx.account_id,
                id: item.id.clone(),
            });
        }
        saved.push(fetched);
        let wanted = state
            .desired_found
            .get(&item.id)
            .copied()
            .unwrap_or(item.found);
        found.push((item.id.clone(), wanted));
    }
    store_writes(state, saved, found, unarchive, forget, now).await
}

async fn store_writes(
    state: &mut RoundState,
    saved: Vec<Fetched>,
    found: Vec<(String, Found)>,
    unarchive: Vec<PullRequestKey>,
    forget: Vec<String>,
    now: crate::model::Timestamp,
) -> Result<(), StepError> {
    let account_id = state.ctx.account_id;
    if !saved.is_empty() {
        let store = Arc::clone(&state.ctx.store);
        support::on_store(move || store.save_fetched(account_id, &saved, now)).await?;
        state.mark_written();
        let store = Arc::clone(&state.ctx.store);
        support::on_store(move || store.save_found(account_id, &found)).await?;
        state.mark_written();
        if !unarchive.is_empty() {
            let store = Arc::clone(&state.ctx.store);
            support::on_store(move || store.unarchive(&unarchive)).await?;
            state.mark_written();
        }
    }
    if !forget.is_empty() {
        let store = Arc::clone(&state.ctx.store);
        let ids = forget.clone();
        support::on_store(move || store.forget(account_id, &ids)).await?;
        state.mark_written();
        for id in &forget {
            state.known.remove(id);
            state.facts.remove(id);
        }
    }
    Ok(())
}

fn sort_fetch(items: &mut [FetchItem]) {
    items.sort_by(|a, b| {
        b.involves
            .cmp(&a.involves)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
            .then_with(|| a.id.cmp(&b.id))
    });
}
