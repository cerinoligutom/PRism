//! Fetching and storing one pull request.

use rusqlite::params;

use crate::auth::store::Account;
use crate::db::{lock_db, DbHandle};
use crate::github::graphql::{PrCoord, PullRequestDetail};
use crate::github::{
    list_pr_timeline, AccountId, GitHubClient, GitHubError, RateResource, RepoCoord,
};
use crate::sync::status_timeline::TimelineEvent;

use super::super::dispatch::dispatch_triggers;
use super::super::enrichment::write_pr_updates;
use super::super::{rfc3339_to_unix, unix_now, WorkerContext};
use super::activity::{emit_activity_pr_detail_empty, emit_activity_pr_fetched};
use super::budget;
use super::queue::QueuedPr;
use super::CycleError;

/// How many more pages of review threads and comments to read after the first
/// (ADR 0029).
const MAX_EXTRA_PAGES: usize = 4;
const MAX_TIMELINE_PAGES: usize = 5;

/// Bring one pull request up to date for this account. Returns whether it's
/// still one of the account's.
///
/// Every request has the client's timeout, so none of them can hang the sync.
pub(super) async fn sync(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    pr: &QueuedPr,
) -> Result<bool, CycleError> {
    budget::check(client, RateResource::Graphql)?;
    budget::check(client, RateResource::Core)?;

    let started_at = unix_now();
    let Some(detail) = fetch_detail(ctx, client, account, pr).await? else {
        // The account can't read it any more, unless the search still finds it.
        // Then the next sync tries again.
        if !pr.found {
            mark_gone(&ctx.db, account.id, pr.id)?;
        }
        return Ok(false);
    };
    let events = fetch_timeline(client, pr).await?;

    // Still open, so GitHub doesn't return it because it has nothing to do with
    // the account any more, or because it was missed or past the limit.
    let is_gone = !pr.found && detail.state == "OPEN";
    if is_gone {
        mark_gone(&ctx.db, account.id, pr.id)?;
    }
    let triggers = write_pr_updates(
        &ctx.db,
        account.id,
        pr.repo_id,
        pr.id,
        Some(&detail),
        events.as_deref(),
    )?;
    dispatch_triggers(&ctx.db, &ctx.notify_sink, &triggers);
    if is_gone {
        return Ok(false);
    }
    // Last, so that a failure above means it's fetched again (issue #484).
    mark_fetched(&ctx.db, account.id, pr.id, &detail, started_at)?;
    emit_activity_pr_fetched(ctx, account, pr);
    Ok(true)
}

/// `None` when GitHub says there's no such pull request, or not for this
/// account.
async fn fetch_detail(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    pr: &QueuedPr,
) -> Result<Option<PullRequestDetail>, CycleError> {
    let coord = PrCoord {
        owner: &pr.owner,
        name: &pr.name,
        number: pr.number,
    };
    let (mut detail, body) = match client.pr_detail_with_raw(coord.clone()).await {
        Err(GitHubError::Forbidden | GitHubError::NotFound) => return Ok(None),
        result => result.map_err(|err| CycleError::from_github(err, RateResource::Graphql))?,
    };
    match detail.as_mut() {
        Some(detail) => client
            .pr_detail_extend_pages(coord, detail, MAX_EXTRA_PAGES)
            .await
            .map_err(|err| CycleError::from_github(err, RateResource::Graphql))?,
        // The search returned it a moment ago, so show what GitHub sent (#402).
        None if pr.found => emit_activity_pr_detail_empty(ctx, account, pr, &body),
        None => {}
    }
    // In a repository that was deleted and created again, the number belongs to
    // another pull request.
    Ok(detail.filter(|detail| detail.database_id == pr.id))
}

/// `None` when the account can read the pull request but not its timeline.
async fn fetch_timeline(
    client: &GitHubClient,
    pr: &QueuedPr,
) -> Result<Option<Vec<TimelineEvent>>, CycleError> {
    let repo = RepoCoord {
        owner: &pr.owner,
        repo: &pr.name,
    };
    match list_pr_timeline(client, repo, pr.number as u32, MAX_TIMELINE_PAGES).await {
        Ok(events) => Ok(Some(events)),
        Err(GitHubError::Forbidden | GitHubError::NotFound) => Ok(None),
        Err(err) => Err(CycleError::from_github(err, RateResource::Core)),
    }
}

/// The pull request doesn't concern this account any more, as far as this sync
/// can tell. What the user has read and archived stays, because a search that
/// missed it returns it again the next time, and if the account tracks the
/// repository, listing that does. It's fetched again then.
fn mark_gone(db: &DbHandle, account_id: AccountId, pr_id: i64) -> rusqlite::Result<()> {
    lock_db(db)?.execute(
        "UPDATE pull_request_viewer_relations
            SET is_authored = 0,
                is_review_requested = 0,
                is_involved = 0,
                needs_attention = 0,
                detail_updated_at = NULL,
                detail_failed_at = NULL,
                gone_at = unixepoch()
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id as i64, pr_id],
    )?;
    Ok(())
}

/// Let the other pull requests go first in the next sync.
pub(super) fn mark_failed(
    db: &DbHandle,
    account_id: AccountId,
    pr_id: i64,
) -> rusqlite::Result<()> {
    lock_db(db)?.execute(
        "UPDATE pull_request_viewer_relations
            SET detail_failed_at = unixepoch()
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id as i64, pr_id],
    )?;
    Ok(())
}

/// Remember which version of the pull request this account has. GitHub's
/// timestamps are whole seconds, so one that changed in the second the fetch
/// began may have changed again just after. That one counts as out of date.
fn mark_fetched(
    db: &DbHandle,
    account_id: AccountId,
    pr_id: i64,
    detail: &PullRequestDetail,
    started_at: i64,
) -> rusqlite::Result<()> {
    let updated_at = rfc3339_to_unix(&detail.updated_at).unwrap_or(0);
    lock_db(db)?.execute(
        "UPDATE pull_request_viewer_relations
            SET detail_updated_at = ?3,
                detail_failed_at = NULL
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id as i64, pr_id, updated_at.min(started_at - 1)],
    )?;
    Ok(())
}
