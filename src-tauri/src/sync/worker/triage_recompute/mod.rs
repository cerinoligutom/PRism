//! `needs_attention` roll-up recompute + edge-with-re-arm dispatch (ADR 0031;
//! supersedes the ADR 0015 four-signal composite and the ADR 0017 pure-edge
//! trigger).
//!
//! Runs inside the same DB transaction as `enrichment::write_pr_updates` so the
//! recompute sees the freshest threads, comments, requested reviewers, and
//! review decision. After the recompute, [`rearm::rearm_dispatch`] produces at
//! most one per-unit [`NotificationTrigger`] when the PR crosses its per-PR
//! `last_emitted_activity_at` watermark, and [`rearm::role_dispatch`] produces
//! at most one role-obligation trigger when the viewer newly acquires a role
//! obligation (review-requested / changes-requested) under a separate per-PR
//! `last_emitted_role` dedup (ADR 0031 amendment, issue #450) - the caller
//! dispatches both after commit.

use rusqlite::params;

use crate::github::AccountId;
use crate::notify::NotificationTrigger;

mod rearm;
#[cfg(test)]
mod tests;

/// Recompute the `needs_attention` roll-up, then run the edge-with-re-arm
/// dispatch (ADR 0031).
///
/// Host isolation (issue #169): GitHub logins are unique per host, not
/// globally. Two PRism accounts can share the same login on different hosts
/// (e.g. `ada` on github.com and `ada` on github.acme.corp) but they are
/// different identities. The recompute therefore matches on the viewer's
/// `(login, host)` pair, derived from `accounts WHERE id = ?1` and the PR's
/// owning host from `repos -> accounts`. A relation row whose viewer host
/// differs from the PR's host is treated as a no-op so cross-host login
/// collisions never flip `needs_attention`.
pub(super) fn recompute_attention(
    tx: &rusqlite::Transaction<'_>,
    account_id: AccountId,
    pr_id: i64,
) -> Result<Vec<NotificationTrigger>, rusqlite::Error> {
    let account_id = account_id as i64;

    // Viewer (login, host). The relation row may not exist on this account
    // (Team-view path where the active account has no discovered relation to
    // the PR); in that case the UPDATE matches zero rows and this is a clean
    // no-op.
    let viewer: Option<(String, String)> = tx
        .query_row(
            "SELECT login, host FROM accounts WHERE id = ?1",
            params![account_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .ok();
    let Some((viewer_login, viewer_host)) = viewer else {
        return Ok(Vec::new());
    };

    // PR's owning host: the host of the account that owns the repo. Used to
    // confirm the viewer's identity lives on this PR's host before matching
    // mentions, the PR author or the requested reviewers. A missing PR row
    // reads the same as "no relation" - clean no-op.
    let pr_owner_host: Option<String> = tx
        .query_row(
            "SELECT acc.host
               FROM pull_requests pr
               JOIN repos r ON r.id = pr.repo_id
               JOIN accounts acc ON acc.id = r.account_id
              WHERE pr.id = ?1",
            params![pr_id],
            |r| r.get::<_, String>(0),
        )
        .ok();
    let Some(pr_owner_host) = pr_owner_host else {
        return Ok(Vec::new());
    };
    if viewer_host != pr_owner_host {
        return Ok(Vec::new());
    }

    // Composite recompute via the shared host-aware, row-correlated builder
    // in `triage::query` so this per-cycle path and the command paths run one
    // formula (ADR 0031). The WHERE scopes the UPDATE to this single
    // `(account_id, pull_request_id)` pair; the builder resolves the viewer's
    // `(login, host)` from `accounts viewer ON viewer.id = rel.account_id` and
    // matches it against the PR's owning host, so the early-exit above and the
    // formula agree on host isolation.
    tx.execute(
        &format!(
            "UPDATE pull_request_viewer_relations AS rel
                SET needs_attention = ({case_expr})
              WHERE rel.account_id = ?1 AND rel.pull_request_id = ?2",
            case_expr = crate::triage::query::needs_attention_case_expr(),
        ),
        params![account_id, pr_id],
    )?;

    // Edge-with-re-arm dispatch (ADR 0031, per-PR dedup). Emit one per-unit
    // trigger iff the PR currently needs the viewer AND the newest
    // other-authored crossing activity beats the per-PR
    // `last_emitted_activity_at` watermark; then advance the watermark
    // (MAX-only) so the same activity never re-fires. Reading a unit advances
    // its engagement watermark, drops the PR out of "needs me", and re-arms
    // for the next genuinely-new reply.
    let (trigger, advance_to) = rearm::rearm_dispatch(tx, account_id, pr_id, &viewer_login)?;
    if let Some(advance_to) = advance_to {
        tx.execute(
            "UPDATE pull_request_viewer_relations
                SET last_emitted_activity_at =
                    MAX(COALESCE(last_emitted_activity_at, 0), ?3)
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id, advance_to],
        )?;
    }

    // Role-obligation dispatch (ADR 0031 amendment, issue #450), a SEPARATE
    // per-PR dedup keyed on `last_emitted_role`. The viewer newly acquiring a
    // role obligation (became a requested reviewer, OR their authored PR
    // flipped to CHANGES_REQUESTED) emits one trigger; the obligation clearing
    // re-arms the marker. A PR may emit both a conversation trigger and a role
    // trigger in the same cycle - both are collected.
    let role = rearm::role_dispatch(tx, account_id, pr_id, &viewer_login)?;
    if let Some(marker) = role.set_marker {
        tx.execute(
            "UPDATE pull_request_viewer_relations
                SET last_emitted_role = ?3
              WHERE account_id = ?1 AND pull_request_id = ?2",
            params![account_id, pr_id, marker],
        )?;
    }

    Ok(trigger.into_iter().chain(role.trigger).collect())
}
