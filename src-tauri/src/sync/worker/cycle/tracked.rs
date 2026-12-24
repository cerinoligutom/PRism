//! Listing the open pull requests of the repositories an account tracks
//! (ADR 0036).

use std::collections::BTreeMap;

use rusqlite::{params, Transaction};

use crate::auth::store::Account;
use crate::db::{lock_db, DbHandle};
use crate::github::graphql::{DiscoveryPullRequest, OpenPrsPage, RepoPage};
use crate::github::{AccountId, GitHubClient, RateResource};
use crate::sync::discovery::{store_pull_request, DiscoveredPr};
use crate::triage::query::CONCERNS_ACCOUNT;

use super::activity::emit_activity_repo_failed;
use super::{budget, CycleError, WorkerContext, MAX_FAILURES_IN_A_ROW};

/// How many repositories to ask for at once. GitHub takes about three seconds
/// to answer for this many, and gives up after ten.
const BATCH_SIZE: usize = 10;

/// 4 pages of 50 pull requests, the same limit as the searches have.
const MAX_PAGES: usize = 4;

#[derive(Debug, Clone)]
pub(super) struct TrackedRepo {
    pub id: i64,
    pub owner: String,
    pub name: String,
}

pub(super) fn repositories(
    db: &DbHandle,
    account_id: AccountId,
) -> rusqlite::Result<Vec<TrackedRepo>> {
    let conn = lock_db(db)?;
    let mut stmt = conn.prepare(
        "SELECT id, owner, name FROM repos
          WHERE account_id = ?1 AND is_tracked = 1
          ORDER BY owner, name",
    )?;
    let rows = stmt.query_map(params![account_id as i64], |row| {
        Ok(TrackedRepo {
            id: row.get(0)?,
            owner: row.get(1)?,
            name: row.get(2)?,
        })
    })?;
    rows.collect()
}

#[derive(Debug, Default)]
pub(super) struct Listed {
    pub pulls: Vec<DiscoveredPr>,
    /// The ones that the user archived and that weren't listed any more. They're
    /// over, or past the limit.
    pub missing: Vec<i64>,
    /// How many repositories couldn't be listed.
    pub failed: u32,
    /// Why the last repositories weren't tried. They count as failed.
    pub gave_up: Option<String>,
}

/// List the open pull requests of `repos` and store them. A repository that
/// fails is reported and keeps the ones it had, and the others go on.
pub(super) async fn list(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    repos: &[TrackedRepo],
) -> Result<Listed, CycleError> {
    let mut listed = Listed::default();
    let mut failed_in_a_row = 0;
    let mut batches: Vec<Vec<Listing>> = repos
        .chunks(BATCH_SIZE)
        .rev()
        .map(|batch| batch.iter().cloned().map(Listing::new).collect())
        .collect();
    while let Some(batch) = batches.pop() {
        budget::check(client, RateResource::Graphql)?;
        match fetch(client, &batch).await {
            Ok(pages) => {
                failed_in_a_row = 0;
                let unfinished = take_in(ctx, account, batch, pages, &mut listed)?;
                if !unfinished.is_empty() {
                    batches.push(unfinished);
                }
            }
            // Ask for them one at a time, to find the one that's the problem.
            Err(CycleError::Other(_)) if batch.len() > 1 => {
                batches.extend(batch.into_iter().rev().map(|listing| vec![listing]));
            }
            Err(CycleError::Other(message)) => {
                emit_activity_repo_failed(ctx, account, &batch[0].repo, &message);
                listed.failed += 1;
                failed_in_a_row += 1;
                if failed_in_a_row == MAX_FAILURES_IN_A_ROW {
                    listed.failed += batches.iter().map(Vec::len).sum::<usize>() as u32;
                    listed.gave_up = Some(format!(
                        "gave up after {failed_in_a_row} repositories in a row: {message}"
                    ));
                    break;
                }
            }
            Err(stop) => return Err(stop),
        }
    }
    Ok(listed)
}

/// Add a page to each of the listings, and store the ones that are done.
/// Returns the others.
fn take_in(
    ctx: &WorkerContext,
    account: &Account,
    batch: Vec<Listing>,
    pages: Vec<Option<OpenPrsPage>>,
    listed: &mut Listed,
) -> rusqlite::Result<Vec<Listing>> {
    let mut unfinished = Vec::new();
    for (mut listing, page) in batch.into_iter().zip(pages) {
        let Some(page) = page else {
            let message = "not found, or this account can't read it";
            emit_activity_repo_failed(ctx, account, &listing.repo, message);
            listed.failed += 1;
            continue;
        };
        listing.add(page);
        if listing.is_done {
            store(&ctx.db, account.id, &listing, listed)?;
        } else {
            unfinished.push(listing);
        }
    }
    Ok(unfinished)
}

async fn fetch(
    client: &GitHubClient,
    batch: &[Listing],
) -> Result<Vec<Option<OpenPrsPage>>, CycleError> {
    let pages: Vec<RepoPage<'_>> = batch
        .iter()
        .map(|listing| RepoPage {
            owner: &listing.repo.owner,
            name: &listing.repo.name,
            after: listing.after.as_deref(),
        })
        .collect();
    client
        .open_prs(&pages)
        .await
        .map_err(|err| CycleError::from_github(err, RateResource::Graphql))
}

/// The pages of one repository that have come in so far.
#[derive(Debug)]
struct Listing {
    repo: TrackedRepo,
    pulls: BTreeMap<i64, DiscoveryPullRequest>,
    pages: usize,
    /// Where the next page starts, or `None` for the first page.
    after: Option<String>,
    is_done: bool,
    /// Whether GitHub left out a pull request, without saying which one.
    has_gaps: bool,
}

impl Listing {
    fn new(repo: TrackedRepo) -> Self {
        Self {
            repo,
            pulls: BTreeMap::new(),
            pages: 0,
            after: None,
            is_done: false,
            has_gaps: false,
        }
    }

    /// Add a page and decide which one comes next. A pull request that's updated
    /// in the meantime moves to the first page and is on none of the next ones,
    /// so after several pages the first one is read again.
    fn add(&mut self, page: OpenPrsPage) {
        let is_second_look = self.after.is_none() && self.pages > 0;
        self.has_gaps |= page.nodes.iter().any(Option::is_none);
        let pulls = page.nodes.into_iter().flatten();
        self.pulls.extend(pulls.map(|pr| (pr.database_id, pr)));
        self.pages += 1;
        let has_next = page.page_info.has_next_page && self.pages < MAX_PAGES;
        self.after = page.page_info.end_cursor.filter(|_| has_next);
        self.is_done = is_second_look || (self.after.is_none() && self.pages == 1);
    }
}

/// Store the pull requests of one repository. Any others in it that this account
/// only tracks go: they were merged or closed, or are past the limit. The ones
/// in the archive stay, because that's where the user put them. If GitHub left
/// one out, nothing goes, because it could be any of them.
fn store(
    db: &DbHandle,
    account_id: AccountId,
    listing: &Listing,
    listed: &mut Listed,
) -> rusqlite::Result<()> {
    let account_id = account_id as i64;
    let mut conn = lock_db(db)?;
    let tx = conn.transaction()?;
    for pr in listing.pulls.values() {
        store_pull_request(&tx, account_id, pr)?;
        relate(&tx, account_id, pr.database_id)?;
    }
    for (pr_id, is_archived) in only_tracked(&tx, account_id, listing.repo.id)? {
        if listing.pulls.contains_key(&pr_id) || listing.has_gaps {
            continue;
        }
        if is_archived {
            listed.missing.push(pr_id);
            continue;
        }
        tx.execute(
            "DELETE FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id],
        )?;
    }
    tx.commit()?;

    let discovered = listing.pulls.values().map(|pr| DiscoveredPr {
        pull_request_id: pr.database_id,
        node_id: pr.id.clone(),
    });
    listed.pulls.extend(discovered);
    Ok(())
}

/// Give the account a relation to the pull request, or bring back the one that
/// was gone. Opening a pull request marks it as read for every account that has
/// a relation to it, so a new one starts out read if it was opened before.
fn relate(tx: &Transaction<'_>, account_id: i64, pr_id: i64) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO pull_request_viewer_relations
            (account_id, pull_request_id, relation_observed_at,
             read_at, read_pr_updated_at, changes_requested_seen_at)
         SELECT ?1, ?2, unixepoch(),
                MAX(read_at), read_pr_updated_at, changes_requested_seen_at
           FROM pull_request_viewer_relations
          WHERE pull_request_id = ?2
         ON CONFLICT (account_id, pull_request_id) DO UPDATE SET gone_at = NULL",
        params![account_id, pr_id],
    )?;
    Ok(())
}

/// The pull requests in the repository that the account only tracks, and whether
/// each one is in its archive. One that's gone did concern the account, so it's
/// not one of them. They can be stored under another account's row for the
/// repository, which is found as in [`TRACKED_BY_ACCOUNT`].
///
/// [`TRACKED_BY_ACCOUNT`]: crate::triage::query::TRACKED_BY_ACCOUNT
fn only_tracked(
    tx: &Transaction<'_>,
    account_id: i64,
    repo_id: i64,
) -> rusqlite::Result<Vec<(i64, bool)>> {
    let mut stmt = tx.prepare(&format!(
        "SELECT pr.id, rel.archived_at IS NOT NULL
           FROM repos tracked
           JOIN repos r ON CASE WHEN tracked.github_id IS NULL
                                THEN r.owner = tracked.owner AND r.name = tracked.name
                                ELSE r.github_id = tracked.github_id END
           JOIN pull_requests pr ON pr.repo_id = r.id
           JOIN pull_request_viewer_relations rel ON rel.pull_request_id = pr.id
          WHERE tracked.id = ?2
            AND rel.account_id = ?1
            AND rel.gone_at IS NULL
            AND NOT {CONCERNS_ACCOUNT}"
    ))?;
    let pulls = stmt.query_map(params![account_id, repo_id], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;
    pulls.collect()
}
