//! One sync of one account (ADR 0035).
//!
//! 1. Discovery searches for the open pull requests that concern the account.
//! 2. [`queue`] picks the ones that changed, or that the searches stopped
//!    returning, and [`pull_request`] fetches them one at a time.
//! 3. [`refresh`] asks for the little that can change on the others.
//! 4. [`tracked`] lists the open pull requests of the repositories the account
//!    tracks, and steps 2 and 3 follow for those (ADR 0036).
//! 5. [`sweeps`] archive and delete what's over.

use std::time::{Duration, SystemTime};

use crate::auth::store::Account;
use crate::github::auth::AuthError;
use crate::github::{GitHubClient, GitHubError, RateResource};
use crate::sync::activity::SyncPhaseLabel;
use crate::sync::discovery::{discover_account, DiscoveredPr, DiscoveryError};
use crate::sync::events::{SyncRateLimitPayload, SYNC_RATE_LIMIT_EVENT};
use crate::sync::state::{format_rfc3339, SyncPhase};

use super::{
    emit_status, next_sync_hint, record_failure, CycleOutcome, SyncCycleReport, WorkerContext,
};

mod activity;
mod budget;
mod pull_request;
mod queue;
mod refresh;
mod sweeps;
#[cfg(test)]
mod tests;
mod tracked;

pub(super) use activity::{emit_activity_cycle_failed, emit_activity_cycle_stopped};

use activity::{
    emit_activity_cycle_completed, emit_activity_cycle_started, emit_activity_phase_completed,
    emit_activity_phase_progress, emit_activity_phase_started, emit_activity_pr_failed,
    emit_activity_rate_pause,
};
use queue::{Plan, QueuedPr};
use tracked::{Listed, TrackedRepo};

/// Once this many requests in a row have failed, the next one likely will too.
const MAX_FAILURES_IN_A_ROW: u32 = 5;

/// GitHub asks clients it has limited to wait at least this long. Its clock can
/// also be behind ours, which would make the wait it names look over already.
const MIN_RATE_LIMIT_WAIT: Duration = Duration::from_secs(60);

/// Why a request failed, or why its answer couldn't be stored.
#[derive(Debug)]
enum CycleError {
    /// The account has to sign in again.
    Unauthorized,
    RateLimited {
        retry_after: Option<Duration>,
        resource: RateResource,
    },
    Other(String),
}

impl CycleError {
    /// `resource` is the budget that the failed request counts against.
    fn from_github(err: GitHubError, resource: RateResource) -> Self {
        match err {
            GitHubError::Unauthorized
            | GitHubError::Auth(AuthError::Missing(_) | AuthError::Empty(_)) => Self::Unauthorized,
            GitHubError::RateLimited { retry_after } => Self::RateLimited {
                retry_after,
                resource,
            },
            other => Self::Other(other.to_string()),
        }
    }
}

impl From<rusqlite::Error> for CycleError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Other(format!("database: {err}"))
    }
}

/// Run a single sync cycle for one account. Public for integration tests.
pub async fn run_one_cycle(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
) -> SyncCycleReport {
    let state = ctx.state.update(account.id, |s| {
        s.phase = SyncPhase::Syncing;
        s.next_sync_in_seconds = None;
        s.message = None;
    });
    emit_status(&ctx.emit, &state);
    emit_activity_cycle_started(ctx, account);

    match run_phases(ctx, client, account).await {
        Ok(synced) => {
            finish_completed(ctx, client, account);
            emit_activity_cycle_completed(ctx, account, synced.up_to_date, synced.summary());
            SyncCycleReport {
                prs_visited: synced.up_to_date,
                outcome: CycleOutcome::Completed,
            }
        }
        Err((phase, err)) => SyncCycleReport {
            prs_visited: 0,
            outcome: finish_early(ctx, client, account, phase, err),
        },
    }
}

/// How a sync, or a part of it, left the account's pull requests.
#[derive(Debug, Default)]
struct Synced {
    up_to_date: u32,
    failed: u32,
    /// How many tracked repositories couldn't be listed.
    unlisted_repos: u32,
    /// Why the last ones weren't tried. They count as failed.
    gave_up: Option<PhaseError>,
}

/// What went wrong, and in which phase.
type PhaseError = (SyncPhaseLabel, CycleError);

impl Synced {
    fn and(self, other: Self) -> Self {
        Self {
            up_to_date: self.up_to_date + other.up_to_date,
            failed: self.failed + other.failed,
            unlisted_repos: self.unlisted_repos + other.unlisted_repos,
            gave_up: self.gave_up.or(other.gave_up),
        }
    }

    fn summary(&self) -> String {
        let synced = format!("synced {} pull request(s)", self.up_to_date);
        let summary = with_failures(synced, self.failed);
        match self.unlisted_repos {
            0 => summary,
            repos => format!("{summary}, couldn't list {repos} repo(s)"),
        }
    }

    /// Giving up only counts as a failure if it left nothing up to date.
    fn or_failure(self) -> Result<Self, PhaseError> {
        match self.gave_up {
            Some(cause) if self.up_to_date == 0 => Err(cause),
            _ => Ok(self),
        }
    }
}

async fn run_phases(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
) -> Result<Synced, PhaseError> {
    let found = discover(ctx, client, account)
        .await
        .map_err(|err| (SyncPhaseLabel::Discovery, err))?;
    let synced = sync_found(ctx, client, account, &found).await;
    // Discovery has stored something, so show it even if the sync ends here.
    show(ctx);
    synced
}

async fn sync_found(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    found: &[DiscoveredPr],
) -> Result<Synced, PhaseError> {
    let plan = queue::own(&ctx.db, account.id, found);
    let own = enrich(ctx, client, account, plan).await?.or_failure()?;
    let tracked = sync_tracked(ctx, client, account).await;
    prune(ctx, account);
    own.and(tracked?).or_failure()
}

/// Sync the pull requests that are only there because the account tracks their
/// repository. That can take a while, so whatever is known is shown before each
/// step.
async fn sync_tracked(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
) -> Result<Synced, PhaseError> {
    let failed = |err| (SyncPhaseLabel::Tracked, err);
    let repos = tracked::repositories(&ctx.db, account.id).map_err(|err| failed(err.into()))?;
    if repos.is_empty() {
        return Ok(Synced::default());
    }
    show(ctx);
    let mut listed = list_tracked(ctx, client, account, &repos)
        .await
        .map_err(failed)?;
    show(ctx);
    let gave_up = listed.gave_up.take();
    let plan = queue::tracked(&ctx.db, account.id, &listed);
    let synced = enrich(ctx, client, account, plan).await?;
    Ok(Synced {
        unlisted_repos: listed.failed,
        gave_up: gave_up
            .map(|cause| failed(CycleError::Other(cause)))
            .or(synced.gave_up),
        ..synced
    })
}

/// ADR 0029: one refresh signal for every cache-mutating write.
fn show(ctx: &WorkerContext) {
    ctx.badge.refresh();
    ctx.emit.emit(
        crate::sync::DASHBOARD_REFRESH_EVENT,
        &serde_json::Value::Null,
    );
}

async fn discover(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
) -> Result<Vec<DiscoveredPr>, CycleError> {
    emit_activity_phase_started(ctx, account, SyncPhaseLabel::Discovery);
    let found = discover_account(&ctx.db, client, account.id)
        .await
        .map_err(|err| match err {
            DiscoveryError::GitHub(err) => CycleError::from_github(err, RateResource::Graphql),
            DiscoveryError::Db(err) => err.into(),
        })?;
    emit_activity_phase_completed(
        ctx,
        account,
        SyncPhaseLabel::Discovery,
        format!("discovered {} pull request(s)", found.len()),
    );
    Ok(found)
}

async fn list_tracked(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    repos: &[TrackedRepo],
) -> Result<Listed, CycleError> {
    emit_activity_phase_started(ctx, account, SyncPhaseLabel::Tracked);
    let listed = tracked::list(ctx, client, account, repos).await?;
    let summary = format!(
        "listed {} pull request(s) in {} repo(s)",
        listed.pulls.len(),
        repos.len()
    );
    emit_activity_phase_completed(
        ctx,
        account,
        SyncPhaseLabel::Tracked,
        with_failures(summary, listed.failed),
    );
    Ok(listed)
}

/// Bring pull requests up to date, in the order of the plan.
async fn enrich(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    plan: rusqlite::Result<Plan<'_>>,
) -> Result<Synced, PhaseError> {
    let failed = |err| (SyncPhaseLabel::Enrichment, err);
    emit_activity_phase_started(ctx, account, SyncPhaseLabel::Enrichment);
    let plan = plan.map_err(|err| failed(err.into()))?;
    let fetched = fetch_all(ctx, client, account, &plan.fetch)
        .await
        .map_err(failed)?;
    let not_refreshed = refresh::run(ctx, client, account, &plan.refresh)
        .await
        .map_err(failed)?;

    let synced = Synced {
        up_to_date: fetched.stored + plan.refresh.len() as u32 - not_refreshed,
        failed: fetched.failed + not_refreshed,
        gave_up: fetched
            .gave_up
            .map(|cause| failed(CycleError::Other(cause))),
        ..Synced::default()
    };
    let summary = format!("fetched detail for {} pull request(s)", fetched.stored);
    emit_activity_phase_completed(
        ctx,
        account,
        SyncPhaseLabel::Enrichment,
        with_failures(summary, synced.failed),
    );
    Ok(synced)
}

#[derive(Debug, Default)]
struct Fetched {
    stored: u32,
    failed: u32,
    /// Why the end of the queue wasn't tried. It counts as failed.
    gave_up: Option<String>,
}

/// Fetch the pull requests in `queue`. One that fails is reported and tried
/// again in the next sync, and the others go on (issue #483).
async fn fetch_all(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    queue: &[QueuedPr],
) -> Result<Fetched, CycleError> {
    let total = queue.len() as u32;
    let mut fetched = Fetched::default();
    let mut failed_in_a_row = 0;
    for (current, pr) in (1..).zip(queue) {
        match pull_request::sync(ctx, client, account, pr).await {
            Ok(stored) => {
                fetched.stored += u32::from(stored);
                failed_in_a_row = 0;
            }
            Err(CycleError::Other(message)) => {
                pull_request::mark_failed(&ctx.db, account.id, pr.id)?;
                emit_activity_pr_failed(ctx, account, pr, &message);
                fetched.failed += 1;
                failed_in_a_row += 1;
                if failed_in_a_row == MAX_FAILURES_IN_A_ROW {
                    fetched.failed += total - current;
                    fetched.gave_up = Some(format!(
                        "gave up after {failed_in_a_row} pull requests in a row: {message}"
                    ));
                    break;
                }
            }
            Err(stop) => return Err(stop),
        }
        emit_activity_phase_progress(ctx, account, SyncPhaseLabel::Enrichment, current, total);
    }
    Ok(fetched)
}

fn with_failures(summary: String, failed: u32) -> String {
    match failed {
        0 => summary,
        _ => format!("{summary}, {failed} failed"),
    }
}

fn prune(ctx: &WorkerContext, account: &Account) {
    emit_activity_phase_started(ctx, account, SyncPhaseLabel::Pruning);
    let removed = sweeps::run(&ctx.db);
    emit_activity_phase_completed(
        ctx,
        account,
        SyncPhaseLabel::Pruning,
        format!("removed {removed} pull request(s)"),
    );
}

fn finish_completed(ctx: &WorkerContext, client: &GitHubClient, account: &Account) {
    // Top-level snapshot mirrors the most-constrained sub-bucket so the
    // status bar's single budget label surfaces the worst-case across
    // core / search / graphql instead of whatever bucket was updated last.
    let snap = client.rate().snapshot();
    let pct = budget::remaining_pct(snap.remaining, snap.limit);
    let synced_at = format_rfc3339(SystemTime::now());
    let state = ctx.state.update(account.id, |s| {
        s.phase = SyncPhase::Synced;
        s.last_synced_at = synced_at.clone();
        s.next_sync_in_seconds = next_sync_hint(ctx, None);
        s.message = None;
        if pct.is_some() {
            s.rate_remaining_pct = pct;
        }
        if snap.limit > 0 {
            s.rate_limit = Some(snap.limit);
        }
    });
    emit_status(&ctx.emit, &state);
}

/// Show why a sync ended before it was done, and tell the account's loop.
fn finish_early(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    phase: SyncPhaseLabel,
    err: CycleError,
) -> CycleOutcome {
    match err {
        CycleError::Unauthorized => {
            let message = "signed out; sign in again";
            let state = ctx.state.update(account.id, |s| {
                s.phase = SyncPhase::Unauthorized;
                s.message = Some(message.into());
                s.next_sync_in_seconds = None;
            });
            emit_status(&ctx.emit, &state);
            emit_activity_cycle_failed(ctx, account, phase.as_str(), message);
            CycleOutcome::Unauthorized
        }
        CycleError::RateLimited {
            retry_after,
            resource,
        } => pause(ctx, client, account, resource, retry_after),
        CycleError::Other(cause) => {
            let message = format!("{}: {cause}", phase.as_str());
            record_failure(ctx, account, &message);
            emit_activity_cycle_failed(ctx, account, phase.as_str(), &cause);
            CycleOutcome::Failed { message }
        }
    }
}

/// Show that the account waits for its rate limit, and for how long: until the
/// next regular sync if GitHub doesn't say.
fn pause(
    ctx: &WorkerContext,
    client: &GitHubClient,
    account: &Account,
    resource: RateResource,
    retry_after: Option<Duration>,
) -> CycleOutcome {
    let next_sync = (!ctx.config.is_manual()).then(|| ctx.config.interval());
    let wait = retry_after
        .or(next_sync)
        .map(|wait| wait.max(MIN_RATE_LIMIT_WAIT));
    let reset_in_seconds = wait.map(|wait| wait.as_secs());
    let budget = client.rate().snapshot().for_bucket(resource);
    let pct = budget::remaining_pct(budget.remaining, budget.limit).unwrap_or(0);
    let limit = (budget.limit > 0).then_some(budget.limit);
    let label = resource.as_str();
    let state = ctx.state.update(account.id, |s| {
        s.phase = SyncPhase::RateLimited;
        s.message = Some(format!("{label} budget low; upstream throttled"));
        s.rate_remaining_pct = Some(pct);
        s.rate_limit = limit.or(s.rate_limit);
        s.next_sync_in_seconds = next_sync_hint(ctx, reset_in_seconds);
    });
    emit_status(&ctx.emit, &state);
    let warning = SyncRateLimitPayload {
        account_id: account.id,
        rate_remaining_pct: pct,
        limit,
        reset_in_seconds,
        resource: Some(label.into()),
    };
    ctx.emit.emit(
        SYNC_RATE_LIMIT_EVENT,
        &serde_json::to_value(warning).unwrap_or(serde_json::Value::Null),
    );
    emit_activity_rate_pause(ctx, account, wait, pct);
    CycleOutcome::RateLimited { reset_in_seconds }
}
