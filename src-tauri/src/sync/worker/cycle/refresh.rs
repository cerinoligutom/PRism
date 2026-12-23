//! What changes on a pull request without moving its `updatedAt`: the result of
//! its checks, whether it conflicts with its base branch, and which of its
//! review threads are resolved. Every sync asks for these again, for many pull
//! requests at once (issues #482 and #490).

use rusqlite::{params, Transaction};

use crate::auth::store::Account;
use crate::db::{lock_db, DbHandle};
use crate::github::graphql::PullRequestRefresh;
use crate::github::{GitHubClient, RateResource};
use crate::sync::discovery::DiscoveredPr;

use super::super::enrichment::compute_ci_rollup;
use super::super::WorkerContext;
use super::{budget, CycleError};

/// How many pull requests to ask for at once. GitHub takes up to five seconds
/// to answer for this many, and gives up after ten.
const BATCH_SIZE: usize = 25;

/// Refresh all of `prs`, and return how many of them that failed for. The next
/// sync tries those again.
pub(super) async fn run(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    prs: &[&DiscoveredPr],
) -> Result<u32, CycleError> {
    let mut failed = 0;
    for batch in prs.chunks(BATCH_SIZE) {
        budget::check(client, RateResource::Graphql)?;
        match refresh(&ctx.db, client, batch).await {
            Err(CycleError::Other(err)) => {
                let count = batch.len();
                tracing::warn!(account_id = account.id, count, %err, "couldn't refresh pull requests");
                failed += count as u32;
            }
            result => result?,
        }
    }
    Ok(failed)
}

async fn refresh(
    db: &DbHandle,
    client: &GitHubClient,
    batch: &[&DiscoveredPr],
) -> Result<(), CycleError> {
    let ids: Vec<&str> = batch.iter().map(|pr| pr.node_id.as_str()).collect();
    let answers = client
        .pr_refresh(&ids)
        .await
        .map_err(|err| CycleError::from_github(err, RateResource::Graphql))?;

    let mut conn = lock_db(db)?;
    let tx = conn.transaction()?;
    for (pr, answer) in batch.iter().zip(&answers) {
        if let Some(now) = answer {
            store(&tx, pr.pull_request_id, now)?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn store(tx: &Transaction<'_>, pr_id: i64, now: &PullRequestRefresh) -> rusqlite::Result<()> {
    let ci = compute_ci_rollup(now.commits.as_ref());
    // GitHub says `UNKNOWN` while it works out whether there are conflicts.
    tx.execute(
        "UPDATE pull_requests
            SET ci_state = ?2,
                ci_total = ?3,
                ci_passing = ?4,
                mergeable = COALESCE(NULLIF(?5, 'UNKNOWN'), mergeable)
          WHERE id = ?1",
        params![pr_id, ci.state, ci.total, ci.passing, now.mergeable],
    )?;

    let mut resolve = tx.prepare_cached(
        "UPDATE review_threads
            SET is_resolved = ?2,
                resolved_at = CASE WHEN ?2 THEN unixepoch() END
          WHERE node_id = ?1 AND is_resolved <> ?2",
    )?;
    for thread in &now.review_threads.nodes {
        resolve.execute(params![thread.id, thread.is_resolved])?;
    }
    Ok(())
}
