//! Activity-feed event helpers used by the cycle to record phase, per-PR,
//! and cycle-level events. Each emits through the [`super::WorkerContext`]'s
//! `ActivityBuffer` and `EmitSink`, mirroring the wire shape the status-bar
//! diagnostics panel consumes.

use std::time::Duration;

use crate::auth::store::Account;
use crate::sync::activity::{
    record as record_activity, ActivityEventBuilder, ActivityKind, ActivityLevel, SyncPhaseLabel,
};

use super::queue::QueuedPr;
use super::tracked::TrackedRepo;
use super::WorkerContext;

/// User-facing phase label. Mirrors the chip ticker's wording in
/// `phaseLabelFor` (src/stores/syncActivity.ts) so the panel row and the
/// chip describe the same frame identically. The internal `as_str()`
/// equivalent stays lowercase for wire/log compatibility.
fn phase_display_label(phase: SyncPhaseLabel) -> &'static str {
    match phase {
        SyncPhaseLabel::Discovery => "Discovering",
        SyncPhaseLabel::Enrichment => "Fetching detail",
        SyncPhaseLabel::Tracked => "Listing tracked repositories",
        SyncPhaseLabel::Pruning => "Pruning",
    }
}

/// Past-tense phase label used by the `... complete - {summary}` row.
fn phase_completed_label(phase: SyncPhaseLabel) -> &'static str {
    match phase {
        SyncPhaseLabel::Discovery => "Discovery",
        SyncPhaseLabel::Enrichment => "Detail fetch",
        SyncPhaseLabel::Tracked => "Tracked repositories",
        SyncPhaseLabel::Pruning => "Pruning",
    }
}

pub(super) fn emit_activity_cycle_started(ctx: &WorkerContext, account: &Account) {
    let message = format!("Sync started for {}", account.login);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::CycleStarted,
            message,
        )
        .build(),
    );
}

pub(super) fn emit_activity_phase_started(
    ctx: &WorkerContext,
    account: &Account,
    phase: SyncPhaseLabel,
) {
    let message = match phase {
        SyncPhaseLabel::Discovery => format!("Discovering for {}", account.login),
        _ => phase_display_label(phase).to_string(),
    };
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::PhaseStarted { phase },
            message,
        )
        .build(),
    );
}

pub(super) fn emit_activity_phase_progress(
    ctx: &WorkerContext,
    account: &Account,
    phase: SyncPhaseLabel,
    current: u32,
    total: u32,
) {
    let label = phase_display_label(phase);
    let message = if total > 0 {
        format!("{label} ({current}/{total})")
    } else {
        format!("{label} ({current})")
    };
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::PhaseProgress {
                phase,
                current,
                total,
            },
            message,
        )
        .build(),
    );
}

pub(super) fn emit_activity_pr_fetched(ctx: &WorkerContext, account: &Account, pr: &QueuedPr) {
    let (owner, name, number) = (&pr.owner, &pr.name, pr.number);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::PrFetched {
                number,
                owner: owner.clone(),
                name: name.clone(),
                url: pr.url(),
            },
            format!("Fetched detail for {owner}/{name}#{number}"),
        )
        .build(),
    );
}

/// One pull request failed and the sync goes on with the next (issue #483).
pub(super) fn emit_activity_pr_failed(
    ctx: &WorkerContext,
    account: &Account,
    pr: &QueuedPr,
    error_message: &str,
) {
    let (owner, name, number) = (&pr.owner, &pr.name, pr.number);
    tracing::warn!(
        account_id = account.id,
        %owner,
        %name,
        number,
        error_message,
        "couldn't sync a pull request"
    );
    let error_message = super::super::short_error_message(error_message);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Warn,
            Some(account.id),
            ActivityKind::PrFailed {
                number,
                owner: owner.clone(),
                name: name.clone(),
                url: pr.url(),
                error_message: error_message.clone(),
            },
            format!("Couldn't sync {owner}/{name}#{number}: {error_message}"),
        )
        .build(),
    );
}

/// A tracked repository couldn't be listed and the sync goes on without it.
pub(super) fn emit_activity_repo_failed(
    ctx: &WorkerContext,
    account: &Account,
    repo: &TrackedRepo,
    error_message: &str,
) {
    let TrackedRepo { owner, name, .. } = repo;
    tracing::warn!(
        account_id = account.id,
        %owner,
        %name,
        error_message,
        "couldn't list a tracked repository"
    );
    let error_message = super::super::short_error_message(error_message);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Warn,
            Some(account.id),
            ActivityKind::RepoFailed {
                owner: owner.clone(),
                name: name.clone(),
                url: format!("https://github.com/{owner}/{name}/pulls"),
                error_message: error_message.clone(),
            },
            format!("Couldn't list {owner}/{name}: {error_message}"),
        )
        .build(),
    );
}

/// GitHub answered a detail request without a pull request (issue #402).
/// Surfacing the start of the response lets the user see whatever GitHub put
/// into the `errors` array without enabling `RUST_LOG`.
pub(super) fn emit_activity_pr_detail_empty(
    ctx: &WorkerContext,
    account: &Account,
    pr: &QueuedPr,
    body: &[u8],
) {
    let (owner, name, number) = (&pr.owner, &pr.name, pr.number);
    let body_prefix = body_prefix_for_log(body);
    tracing::warn!(
        account_id = account.id,
        %owner,
        %name,
        number,
        %body_prefix,
        "pr_detail returned null pullRequest"
    );
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Warn,
            Some(account.id),
            ActivityKind::PrDetailEmpty {
                number,
                owner: owner.clone(),
                name: name.clone(),
                body_prefix,
            },
            format!("GraphQL returned null pullRequest for {owner}/{name}#{number}"),
        )
        .build(),
    );
}

/// The start of a response body, for the row above. Wide enough to carry
/// GitHub's typical `errors` array (one `message + path + extensions`) without
/// becoming a wall of text.
fn body_prefix_for_log(body: &[u8]) -> String {
    const LIMIT: usize = 256;
    let mut prefix = String::from_utf8_lossy(&body[..body.len().min(LIMIT)]).into_owned();
    if body.len() > LIMIT {
        prefix.push('\u{2026}');
    }
    prefix
}

pub(super) fn emit_activity_phase_completed(
    ctx: &WorkerContext,
    account: &Account,
    phase: SyncPhaseLabel,
    summary: String,
) {
    let message = format!("{} complete - {}", phase_completed_label(phase), summary);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::PhaseCompleted { phase, summary },
            message,
        )
        .build(),
    );
}

pub(super) fn emit_activity_cycle_completed(
    ctx: &WorkerContext,
    account: &Account,
    prs_visited: u32,
    summary: String,
) {
    let message = format!("Sync complete for {} - {}", account.login, summary);
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::CycleCompleted {
                prs_visited,
                summary,
            },
            message,
        )
        .build(),
    );
}

/// The account was removed, or PRism is quitting. The status bar shows a sync as
/// running until one of these events says that it has ended.
pub(in crate::sync::worker) fn emit_activity_cycle_stopped(ctx: &WorkerContext, account: &Account) {
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Info,
            Some(account.id),
            ActivityKind::CycleCompleted {
                prs_visited: 0,
                summary: "stopped".to_string(),
            },
            format!("Sync stopped for {}", account.login),
        )
        .build(),
    );
}

pub(in crate::sync::worker) fn emit_activity_cycle_failed(
    ctx: &WorkerContext,
    account: &Account,
    error_kind: &str,
    error_message: &str,
) {
    let truncated = super::super::short_error_message(error_message);
    let message = format!("Sync failed ({error_kind}): {truncated}");
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Error,
            Some(account.id),
            ActivityKind::CycleFailed {
                error_message: truncated,
                error_kind: error_kind.to_string(),
            },
            message,
        )
        .build(),
    );
}

pub(super) fn emit_activity_rate_pause(
    ctx: &WorkerContext,
    account: &Account,
    reset_in: Option<Duration>,
    pct: u8,
) {
    let reset_in_seconds = reset_in.map(|d| d.as_secs()).unwrap_or(0);
    let message = if reset_in_seconds > 0 {
        format!(
            "Paused {} - API budget at {}%, resumes in {}s",
            account.login, pct, reset_in_seconds
        )
    } else {
        format!("Paused {} - API budget at {}%", account.login, pct)
    };
    record_activity(
        &ctx.activity,
        ctx.emit.as_ref(),
        ActivityEventBuilder::new(
            ActivityLevel::Warn,
            Some(account.id),
            ActivityKind::RateLimitPause { reset_in_seconds },
            message,
        )
        .build(),
    );
}
