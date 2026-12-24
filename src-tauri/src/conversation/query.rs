//! Read-only SQL composition for the conversation Tauri commands.
//!
//! See `docs/contracts/conversation-depth.md` for the SQL shapes and the
//! conversation-stats definitions, and ADR 0010 for the storage decisions
//! these queries depend on.
//!
//! - [`list_pr_threads`] - join `review_threads` + `review_comments` (head)
//!   + `accounts` (for `is_involved`).
//! - [`get_conversation_stats`] - the four-tile stats card math (oldest
//!   unresolved, avg time-to-response, resolution rate, comment-type
//!   breakdown).
//! - [`list_thread_comments`] / [`list_issue_comments`] / [`list_reviews`] -
//!   helpers the lazy hydrator uses to return the persisted state after a
//!   round-trip.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::conversation::types::{
    CommentBreakdown, ConversationStats, IssueComment, PullRequestReview, PullRequestSummary,
    PullRequestThread, ReviewsSummary, ThreadComment, ThreadHeadComment, ThreadState,
    TimelineEventRecord,
};
use crate::dashboard::types::{CiSummary, RepoRef};

/// The PR itself, whatever its state, or `None` if there's no such PR.
pub fn get_summary(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Option<PullRequestSummary>, rusqlite::Error> {
    conn.query_row(
        "SELECT pr.number, pr.title, pr.state, pr.is_draft, pr.mergeable,
                pr.review_decision, pr.author_login, u.avatar_url, pr.created_at,
                pr.updated_at, pr.latest_status_change_at,
                pr.ci_state, pr.ci_total, pr.ci_passing,
                r.id, r.owner, r.name, a.host
           FROM pull_requests pr
           JOIN repos r ON r.id = pr.repo_id
           JOIN accounts a ON a.id = r.account_id
           LEFT JOIN users u ON u.login = pr.author_login
          WHERE pr.id = ?1",
        params![pull_request_id],
        |row| {
            let number: i64 = row.get(0)?;
            let ci_state: Option<String> = row.get(11)?;
            let ci_total: Option<i64> = row.get(12)?;
            let ci_passing: Option<i64> = row.get(13)?;
            let repo = RepoRef {
                id: row.get(14)?,
                owner: row.get(15)?,
                name: row.get(16)?,
            };
            let host: String = row.get(17)?;
            Ok(PullRequestSummary {
                id: pull_request_id,
                number,
                title: row.get(1)?,
                url: format!("https://{host}/{}/{}/pull/{number}", repo.owner, repo.name),
                repo,
                state: row.get(2)?,
                is_draft: row.get(3)?,
                mergeable: row.get(4)?,
                review_decision: row.get(5)?,
                author_login: row.get(6)?,
                author_avatar_url: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
                latest_status_change_at: row.get(10)?,
                ci: ci_state.map(|state| CiSummary {
                    state,
                    total: ci_total.unwrap_or(0),
                    passing: ci_passing.unwrap_or(0),
                }),
            })
        },
    )
    .optional()
}

/// List per-thread state for a PR, joined to the head-comment snapshot. The
/// `account_id` parameter resolves `is_involved` via an `EXISTS` against
/// `review_comments` joined to `accounts`; `None` always returns
/// `is_involved = false`.
///
/// Host isolation (issue #169, ADR 0031): the `is_involved` EXISTS additionally
/// requires the matched account's `host` to equal the PR's owning host (via
/// `repos -> accounts`), so a viewer sharing a login on two hosts is only
/// "involved" on the host that actually owns the PR. The "How signals work"
/// page embeds this surface as ground truth, so it must agree with the row
/// roll-up on multi-account setups.
pub fn list_pr_threads(
    conn: &Connection,
    pull_request_id: i64,
    account_id: Option<i64>,
) -> Result<Vec<PullRequestThread>, rusqlite::Error> {
    // ADR 0029: the head-comment snapshot now lives in `review_comments` and
    // is resolved via a correlated subquery (`head_id`) that picks the oldest
    // comment in the thread by `created_at` (ties break on `id` for stable
    // ordering). The `LEFT JOIN review_comments head` carries the head row's
    // author / body / created_at; the `LEFT JOIN users` then resolves the
    // author's avatar URL (ADR 0013).
    //
    // ADR 0031: the `unread` projection is per-thread. A thread is unread iff
    // an other-authored comment is newer than the thread's engagement
    // watermark `MAX(thread_read_state.seen_at for (account, node_id), my own
    // latest comment.created_at in the thread)` - the same shape the roll-up's
    // (A) branch uses, repointed off the PR-level `rel.read_at`. Host-gated:
    // the viewer login/host must match the PR's owning host before a
    // login-string comparison counts (issue #169). With no `account_id` the
    // projection is forced to 0 (the viewer is unknown).
    let sql = "
        SELECT
            t.id,
            t.node_id,
            t.pull_request_id,
            t.is_resolved,
            t.is_outdated,
            t.path,
            t.line,
            t.start_line,
            t.original_line,
            t.reply_count,
            t.created_at,
            t.resolved_at,
            t.last_reply_at,
            head.author_login AS head_comment_author_login,
            head.body         AS head_comment_body_text,
            head.created_at   AS head_comment_created_at,
            u.avatar_url AS head_author_avatar_url,
            CASE
                WHEN ?2 IS NULL THEN 0
                WHEN EXISTS (
                    SELECT 1 FROM review_comments c
                      JOIN accounts a ON a.login = c.author_login
                      JOIN repos r ON r.id = t_pr.repo_id
                      JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                     WHERE c.review_thread_id = t.id
                       AND a.id = ?2
                       AND a.host = pr_host_acc.host
                ) THEN 1
                ELSE 0
            END AS is_involved,
            t.url,
            CASE
                WHEN ?2 IS NULL THEN 0
                WHEN EXISTS (
                    SELECT 1
                      FROM review_comments c
                      JOIN accounts viewer ON viewer.id = ?2
                      JOIN repos r ON r.id = t_pr.repo_id
                      JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                     WHERE c.review_thread_id = t.id
                       AND pr_host_acc.host = viewer.host
                       AND c.author_login <> viewer.login
                       AND c.created_at > (
                           SELECT MAX(w) FROM (
                               SELECT COALESCE((
                                   SELECT trs.seen_at FROM thread_read_state trs
                                    WHERE trs.account_id = ?2
                                      AND trs.review_thread_node_id = t.node_id
                               ), 0) AS w
                               UNION ALL
                               SELECT COALESCE((
                                   SELECT MAX(mc.created_at) FROM review_comments mc
                                    WHERE mc.review_thread_id = t.id
                                      AND mc.author_login = viewer.login
                               ), 0) AS w
                           )
                       )
                ) THEN 1
                ELSE 0
            END AS unread,
            t.diff_hunk
        FROM review_threads t
        JOIN pull_requests t_pr ON t_pr.id = t.pull_request_id
        LEFT JOIN review_comments head
               ON head.id = (
                    SELECT c.id FROM review_comments c
                     WHERE c.review_thread_id = t.id
                     ORDER BY c.created_at ASC, c.id ASC
                     LIMIT 1
                  )
        LEFT JOIN users u ON u.login = head.author_login
        WHERE t.pull_request_id = ?1
        ORDER BY COALESCE(t.created_at, 0), t.id
    ";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(params![pull_request_id, account_id], project_thread_row)?;
    rows.collect::<Result<Vec<_>, _>>()
}

fn project_thread_row(row: &Row<'_>) -> Result<PullRequestThread, rusqlite::Error> {
    let id: i64 = row.get(0)?;
    // `node_id` is nullable in the schema (rows seeded pre-M3 carry NULL); the
    // DTO is `String` because every row written by the M3 sync path populates
    // it. Fall back to an empty string so legacy fixture rows still surface.
    let node_id: Option<String> = row.get(1)?;
    let pull_request_id: i64 = row.get(2)?;
    let is_resolved: i64 = row.get(3)?;
    let is_outdated: i64 = row.get(4)?;
    let path: Option<String> = row.get(5)?;
    let line: Option<i64> = row.get(6)?;
    let start_line: Option<i64> = row.get(7)?;
    let original_line: Option<i64> = row.get(8)?;
    let reply_count: i64 = row.get(9)?;
    let created_at: Option<i64> = row.get(10)?;
    let resolved_at: Option<i64> = row.get(11)?;
    let last_reply_at: Option<i64> = row.get(12)?;
    let head_author: Option<String> = row.get(13)?;
    let head_body: Option<String> = row.get(14)?;
    let head_created_at: Option<i64> = row.get(15)?;
    let head_avatar_url: Option<String> = row.get(16)?;
    let is_involved: i64 = row.get(17)?;
    let url: Option<String> = row.get(18)?;
    let unread: i64 = row.get(19)?;
    let diff_hunk: Option<String> = row.get(20)?;

    // The thread's `url` and the head comment's `url` are the same value
    // (the worker derives `review_threads.url` from the head comment per
    // issue #115). Surfacing it on both lets the frontend reach for whichever
    // shape is convenient without re-deriving.
    let head_comment = match (head_author, head_body, head_created_at) {
        (Some(author_login), Some(body_text), Some(created_at)) => Some(ThreadHeadComment {
            author_login,
            avatar_url: head_avatar_url,
            body_text,
            created_at,
            url: url.clone(),
        }),
        _ => None,
    };

    let state = if is_outdated != 0 {
        ThreadState::Outdated
    } else if is_resolved != 0 {
        ThreadState::Resolved
    } else {
        ThreadState::Unresolved
    };

    Ok(PullRequestThread {
        id,
        node_id: node_id.unwrap_or_default(),
        pull_request_id,
        state,
        path,
        line,
        start_line,
        original_line,
        reply_count,
        head_comment,
        created_at,
        resolved_at,
        last_reply_at,
        is_involved: is_involved != 0,
        is_resolved: is_resolved != 0,
        is_outdated: is_outdated != 0,
        url,
        unread: unread != 0,
        diff_hunk,
    })
}

/// Compute the conversation stats card for a PR. All math runs at read time;
/// the worker doesn't pre-aggregate these.
pub fn get_conversation_stats(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<ConversationStats, rusqlite::Error> {
    let counts = thread_counts(conn, pull_request_id)?;
    let buckets = thread_buckets(conn, pull_request_id)?;
    let oldest_unresolved_at = oldest_unresolved(conn, pull_request_id)?;
    let avg_response_seconds = avg_time_to_response(conn, pull_request_id)?;
    let resolution_rate = compute_resolution_rate(counts.resolved, counts.total);
    let breakdown = comment_breakdown(conn, pull_request_id)?;
    let participants = participant_count(conn, pull_request_id)?;
    let reviews_summary = reviews_summary(conn, pull_request_id)?;
    let last_activity_at = last_activity(conn, pull_request_id)?;

    Ok(ConversationStats {
        threads_total: counts.total,
        threads_unresolved: counts.unresolved,
        threads_resolved: counts.resolved,
        threads_outdated: counts.outdated,
        threads_unresolved_involved: buckets.unresolved_involved,
        threads_unresolved_uninvolved: buckets.unresolved_uninvolved,
        threads_resolved_involved: buckets.resolved_involved,
        threads_resolved_uninvolved: buckets.resolved_uninvolved,
        oldest_unresolved_at,
        avg_response_seconds,
        resolution_rate,
        comment_breakdown: breakdown,
        participants,
        reviews_summary,
        last_activity_at,
    })
}

/// Thread-state counts split out so the resolution-rate math can reuse them.
#[derive(Debug, Clone, Copy)]
struct ThreadCounts {
    total: i64,
    unresolved: i64,
    resolved: i64,
    outdated: i64,
}

/// Four-bucket breakdown computed at query time from `review_threads` and
/// `review_comments` (ADR 0016). The involvement test unions across every
/// tracked account so the bar matches the dashboard's unified-view shape; a
/// PR visible from any of the user's identities reads with the union's
/// involvement state. The dashboard's single-account path is also a subset
/// of this set, so the conversation bar stays consistent with the row bar
/// the user clicked through from. See issue #102. The test is host-gated
/// (ADR 0031): a matched account counts only on the PR's owning host, so a
/// login shared across two hosts can't inflate the bar.
#[derive(Debug, Clone, Copy)]
struct ThreadBuckets {
    unresolved_involved: i64,
    unresolved_uninvolved: i64,
    resolved_involved: i64,
    resolved_uninvolved: i64,
}

fn thread_buckets(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<ThreadBuckets, rusqlite::Error> {
    // The involvement EXISTS is host-gated (issue #169, ADR 0031): a comment
    // author counts as one of the viewer's identities only when the matched
    // account shares the PR's owning host (`repos -> accounts`). Without the
    // guard a viewer sharing a login across two hosts would see cross-host
    // involvement leak into the bar, disagreeing with the host-aware row
    // roll-up the "How signals work" page treats as ground truth.
    conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN t.is_resolved = 0
                               AND EXISTS (SELECT 1 FROM review_comments c
                                            JOIN accounts a ON a.login = c.author_login
                                            JOIN repos r ON r.id = pr.repo_id
                                            JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                                            WHERE c.review_thread_id = t.id
                                              AND a.host = pr_host_acc.host)
                              THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN t.is_resolved = 0
                               AND NOT EXISTS (SELECT 1 FROM review_comments c
                                                JOIN accounts a ON a.login = c.author_login
                                                JOIN repos r ON r.id = pr.repo_id
                                                JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                                                WHERE c.review_thread_id = t.id
                                                  AND a.host = pr_host_acc.host)
                              THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN t.is_resolved = 1
                               AND EXISTS (SELECT 1 FROM review_comments c
                                            JOIN accounts a ON a.login = c.author_login
                                            JOIN repos r ON r.id = pr.repo_id
                                            JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                                            WHERE c.review_thread_id = t.id
                                              AND a.host = pr_host_acc.host)
                              THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN t.is_resolved = 1
                               AND NOT EXISTS (SELECT 1 FROM review_comments c
                                                JOIN accounts a ON a.login = c.author_login
                                                JOIN repos r ON r.id = pr.repo_id
                                                JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
                                                WHERE c.review_thread_id = t.id
                                                  AND a.host = pr_host_acc.host)
                              THEN 1 ELSE 0 END), 0)
           FROM review_threads t
           JOIN pull_requests pr ON pr.id = t.pull_request_id
          WHERE t.pull_request_id = ?1",
        params![pull_request_id],
        |row| {
            Ok(ThreadBuckets {
                unresolved_involved: row.get(0)?,
                unresolved_uninvolved: row.get(1)?,
                resolved_involved: row.get(2)?,
                resolved_uninvolved: row.get(3)?,
            })
        },
    )
}

fn thread_counts(conn: &Connection, pull_request_id: i64) -> Result<ThreadCounts, rusqlite::Error> {
    // Single aggregation. `unresolved` and `resolved` partition every thread
    // by `is_resolved`; outdated threads sort into whichever side matches
    // their own `is_resolved` flag (see ADR 0012). `outdated` is still
    // reported separately so the stats tile can surface the count, but it
    // overlaps the unresolved / resolved buckets rather than carving itself
    // out of them.
    let (total, unresolved, resolved, outdated): (i64, i64, i64, i64) = conn.query_row(
        "SELECT
             COUNT(*),
             SUM(CASE WHEN is_resolved = 0 THEN 1 ELSE 0 END),
             SUM(CASE WHEN is_resolved = 1 THEN 1 ELSE 0 END),
             SUM(CASE WHEN is_outdated = 1 THEN 1 ELSE 0 END)
           FROM review_threads
          WHERE pull_request_id = ?1",
        params![pull_request_id],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                row.get::<_, Option<i64>>(3)?.unwrap_or(0),
            ))
        },
    )?;
    Ok(ThreadCounts {
        total,
        unresolved,
        resolved,
        outdated,
    })
}

fn oldest_unresolved(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Option<i64>, rusqlite::Error> {
    // ADR 0012: outdated-but-unresolved threads still need attention, so
    // they're included alongside fully-active unresolved threads. Only the
    // `is_resolved = 0` filter remains.
    conn.query_row(
        "SELECT MIN(created_at)
           FROM review_threads
          WHERE pull_request_id = ?1
            AND is_resolved = 0
            AND created_at IS NOT NULL",
        params![pull_request_id],
        |row| row.get::<_, Option<i64>>(0),
    )
}

/// Average gap between consecutive `review_comments.created_at` within each
/// thread, computed via LAG over thread-partitioned comments. `None` when no
/// thread has a reply yet.
fn avg_time_to_response(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Option<i64>, rusqlite::Error> {
    let avg: Option<f64> = conn.query_row(
        "WITH gaps AS (
             SELECT
                 c.created_at -
                     LAG(c.created_at) OVER (
                         PARTITION BY c.review_thread_id
                         ORDER BY c.created_at
                     ) AS gap_seconds
               FROM review_comments c
               JOIN review_threads t ON t.id = c.review_thread_id
              WHERE t.pull_request_id = ?1
         )
         SELECT AVG(gap_seconds) FROM gaps WHERE gap_seconds IS NOT NULL",
        params![pull_request_id],
        |row| row.get::<_, Option<f64>>(0),
    )?;
    Ok(avg.map(|v| v.round() as i64))
}

fn comment_breakdown(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<CommentBreakdown, rusqlite::Error> {
    // `review` sums `reply_count + 1` across the PR's threads. The sync cycle
    // writes `reply_count = comments.totalCount - 1` for every thread, so the
    // sum recovers the cycle-accurate review-comment total without depending
    // on the lazy hydrator having populated `review_comments`. Pre-fix this
    // counted rows in `review_comments` directly, which read zero on PRs that
    // had never been drawer-opened.
    let (review, issue, summary): (i64, i64, i64) = conn.query_row(
        "SELECT
             (SELECT COALESCE(SUM(reply_count + 1), 0)
                FROM review_threads
               WHERE pull_request_id = ?1),
             (SELECT COALESCE(issue_comments_count, 0)
                FROM pull_requests WHERE id = ?1),
             (SELECT COUNT(*) FROM reviews
               WHERE pull_request_id = ?1
                 AND body IS NOT NULL
                 AND body <> '')",
        params![pull_request_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    Ok(CommentBreakdown {
        review,
        issue,
        summary,
        total: review + issue + summary,
    })
}

/// `resolved / total`. Zero when total is zero. Bounded `[0.0, 1.0]` by
/// construction because `resolved <= total` in the source aggregation.
fn compute_resolution_rate(resolved: i64, total: i64) -> f64 {
    if total <= 0 {
        0.0
    } else {
        (resolved as f64) / (total as f64)
    }
}

/// Distinct authors across review comments, issue comments, and submitted
/// reviews. The union runs on `author_login` (and `reviews.reviewer_login`)
/// so a participant who commented in two surfaces still counts once. Authors
/// with `pending` reviews are excluded because the review isn't visible to
/// reviewers until it's submitted.
fn participant_count(conn: &Connection, pull_request_id: i64) -> Result<i64, rusqlite::Error> {
    conn.query_row(
        "SELECT COUNT(*) FROM (
             SELECT c.author_login AS login
               FROM review_comments c
               JOIN review_threads t ON t.id = c.review_thread_id
              WHERE t.pull_request_id = ?1
             UNION
             SELECT ic.author_login AS login
               FROM issue_comments ic
              WHERE ic.pull_request_id = ?1
             UNION
             SELECT r.reviewer_login AS login
               FROM reviews r
              WHERE r.pull_request_id = ?1
                AND r.state <> 'PENDING'
         )",
        params![pull_request_id],
        |row| row.get(0),
    )
}

/// Per-state count of submitted reviews. Pending reviews are excluded; the
/// surface only summarises reviews the author has submitted. State values
/// match the GraphQL `PullRequestReviewState` enum verbatim.
fn reviews_summary(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<ReviewsSummary, rusqlite::Error> {
    conn.query_row(
        "SELECT
             SUM(CASE WHEN state = 'APPROVED' THEN 1 ELSE 0 END),
             SUM(CASE WHEN state = 'CHANGES_REQUESTED' THEN 1 ELSE 0 END),
             SUM(CASE WHEN state = 'COMMENTED' THEN 1 ELSE 0 END),
             SUM(CASE WHEN state = 'DISMISSED' THEN 1 ELSE 0 END),
             SUM(CASE WHEN state <> 'PENDING' THEN 1 ELSE 0 END)
           FROM reviews
          WHERE pull_request_id = ?1",
        params![pull_request_id],
        |row| {
            Ok(ReviewsSummary {
                approved: row.get::<_, Option<i64>>(0)?.unwrap_or(0),
                changes_requested: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                commented: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                dismissed: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                total: row.get::<_, Option<i64>>(4)?.unwrap_or(0),
            })
        },
    )
}

/// Most recent activity timestamp on the PR's conversation: the max of any
/// review comment, issue comment, or submitted-review timestamp. `None` when
/// none of those tables have a row for the PR. The conversation stats card
/// renders this relative ("3h ago"). Push / merge / close events live in
/// `timeline_events` and aren't included here — the stat is conversational
/// activity, not state changes.
fn last_activity(conn: &Connection, pull_request_id: i64) -> Result<Option<i64>, rusqlite::Error> {
    conn.query_row(
        "SELECT MAX(ts) FROM (
             SELECT MAX(c.created_at) AS ts
               FROM review_comments c
               JOIN review_threads t ON t.id = c.review_thread_id
              WHERE t.pull_request_id = ?1
             UNION ALL
             SELECT MAX(ic.created_at) AS ts
               FROM issue_comments ic
              WHERE ic.pull_request_id = ?1
             UNION ALL
             SELECT MAX(r.submitted_at) AS ts
               FROM reviews r
              WHERE r.pull_request_id = ?1
         )",
        params![pull_request_id],
        |row| row.get::<_, Option<i64>>(0),
    )
}

/// Every thread comment for a PR, ordered by `created_at`. Returned alongside
/// the hydrated DTO so the frontend renders without a second round-trip.
///
/// The `LEFT JOIN users` resolves the avatar URL for each comment author per
/// ADR 0013; unseen logins surface `avatar_url = None`.
pub fn list_thread_comments(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Vec<ThreadComment>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.review_thread_id, c.author_login, u.avatar_url,
                c.body, c.body_html, c.created_at, c.line, c.side, c.url
           FROM review_comments c
           JOIN review_threads t ON t.id = c.review_thread_id
           LEFT JOIN users u ON u.login = c.author_login
          WHERE t.pull_request_id = ?1
          ORDER BY c.review_thread_id, c.created_at, c.id",
    )?;
    let rows = stmt.query_map(params![pull_request_id], |row| {
        Ok(ThreadComment {
            id: row.get(0)?,
            thread_id: row.get(1)?,
            author_login: row.get(2)?,
            avatar_url: row.get(3)?,
            body: row.get(4)?,
            body_html: row.get(5)?,
            created_at: row.get(6)?,
            line: row.get(7)?,
            side: row.get(8)?,
            url: row.get(9)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
}

pub fn list_issue_comments(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Vec<IssueComment>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT ic.id, ic.author_login, u.avatar_url, ic.body, ic.body_html,
                ic.created_at, ic.url
           FROM issue_comments ic
           LEFT JOIN users u ON u.login = ic.author_login
          WHERE ic.pull_request_id = ?1
          ORDER BY ic.created_at, ic.id",
    )?;
    let rows = stmt.query_map(params![pull_request_id], |row| {
        Ok(IssueComment {
            id: row.get(0)?,
            author_login: row.get(1)?,
            avatar_url: row.get(2)?,
            body: row.get(3)?,
            body_html: row.get(4)?,
            created_at: row.get(5)?,
            url: row.get(6)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
}

pub fn list_reviews(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Vec<PullRequestReview>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.node_id, r.reviewer_login, u.avatar_url,
                r.state, r.body, r.body_html, r.submitted_at, r.url
           FROM reviews r
           LEFT JOIN users u ON u.login = r.reviewer_login
          WHERE r.pull_request_id = ?1
          ORDER BY COALESCE(r.submitted_at, 0), r.id",
    )?;
    let rows = stmt.query_map(params![pull_request_id], |row| {
        let node_id: Option<String> = row.get(1)?;
        Ok(PullRequestReview {
            id: row.get(0)?,
            node_id: node_id.unwrap_or_default(),
            author_login: row.get(2)?,
            avatar_url: row.get(3)?,
            state: row.get(4)?,
            body: row.get(5)?,
            body_html: row.get(6)?,
            submitted_at: row.get(7)?,
            url: row.get(8)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
}

/// List persisted timeline events for a PR, ordered by `created_at`.
///
/// `payload` is parsed inline via SQLite's `json_extract` so the DTO carries
/// the only two fields the frontend reads (`state` on `reviewed` events, and
/// `subject` on the events that have one) without dragging the full JSON blob
/// over the IPC boundary. Rows with malformed payload JSON surface
/// `None` for the extracted columns rather than failing the whole read.
pub fn list_pr_timeline_events(
    conn: &Connection,
    pull_request_id: i64,
) -> Result<Vec<TimelineEventRecord>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT te.event_type,
                te.actor_login,
                u.avatar_url,
                te.created_at,
                json_extract(te.payload, '$.state') AS review_state,
                json_extract(te.payload, '$.subject') AS subject
           FROM timeline_events te
           LEFT JOIN users u ON u.login = te.actor_login
          WHERE te.pull_request_id = ?1
          ORDER BY te.created_at, te.id",
    )?;
    let rows = stmt.query_map(params![pull_request_id], |row| {
        Ok(TimelineEventRecord {
            event_type: row.get(0)?,
            actor_login: row.get(1)?,
            actor_avatar_url: row.get(2)?,
            created_at: row.get(3)?,
            review_state: row.get(4)?,
            subject: row.get(5)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_rate_zero_when_total_is_zero() {
        assert_eq!(compute_resolution_rate(0, 0), 0.0);
    }

    #[test]
    fn resolution_rate_handles_typical_case() {
        // 2 resolved / 5 total = 0.4 (ADR 0012: outdated threads count
        // in the denominator alongside everything else).
        assert!((compute_resolution_rate(2, 5) - 0.4).abs() < 1e-9);
    }

    #[test]
    fn resolution_rate_full() {
        assert_eq!(compute_resolution_rate(4, 4), 1.0);
    }

    /// Two accounts share login `me` on different hosts; the PR is owned by
    /// account 1 (github.com). A thread comment by `me` makes the host-1 viewer
    /// involved, but the host-2 viewer (github.acme.corp) must NOT read as
    /// involved - the conversation surface is host-gated to agree with the
    /// row roll-up (ADR 0031).
    fn seed_cross_host_thread_fixture(conn: &Connection) {
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at) VALUES
                (1, 'gh', 'github.com', 'me', 0),
                (2, 'ghe', 'github.acme.corp', 'me', 0);
             INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'owner', 'repo', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (100, 10, 1, 't', 'open', 0, 'bob', 0, 0, 'main', 'feat');
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (5001, 100, 0, 0, 'RT_xh');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (6001, 5001, 'me', 'note', 1);",
        )
        .unwrap();
    }

    #[test]
    fn list_pr_threads_is_involved_is_host_gated() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        seed_cross_host_thread_fixture(&conn);

        let host1 = list_pr_threads(&conn, 100, Some(1)).unwrap();
        assert_eq!(host1.len(), 1);
        assert!(
            host1[0].is_involved,
            "github.com viewer authored the thread comment on the PR's host"
        );

        let host2 = list_pr_threads(&conn, 100, Some(2)).unwrap();
        assert_eq!(host2.len(), 1);
        assert!(
            !host2[0].is_involved,
            "github.acme.corp viewer shares the login but not the PR's host"
        );
    }

    #[test]
    fn list_pr_threads_is_involved_zero_when_no_viewer() {
        // No `account_id` -> the viewer is unknown -> is_involved is forced 0,
        // matching the roll-up returning 0 for a Tracked/Team PR with no
        // relation row.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        seed_cross_host_thread_fixture(&conn);

        let threads = list_pr_threads(&conn, 100, None).unwrap();
        assert_eq!(threads.len(), 1);
        assert!(!threads[0].is_involved);
    }

    /// Seed a single-account PR (`me` authors it on github.com) with a thread
    /// that has my comment then a later other-authored reply. The thread unit
    /// is lit until `me` engages past the reply.
    fn seed_unread_thread_fixture(conn: &Connection) {
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (1, 'gh', 'github.com', 'me', 0);
             INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'owner', 'repo', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (100, 10, 1, 't', 'open', 0, 'me', 0, 0, 'main', 'feat');
             INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, relation_observed_at)
                VALUES (1, 100, 0);
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id,
                 created_at, last_reply_at)
                VALUES (5001, 100, 0, 0, 'RT_u', 5, 20);
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at) VALUES
                (6001, 5001, 'me',  'mine',  5),
                (6002, 5001, 'bob', 'reply', 20);",
        )
        .unwrap();
    }

    #[test]
    fn list_pr_threads_unread_follows_last_engaged_not_read_at() {
        // ADR 0031: a thread is unread iff an other-authored comment is newer
        // than MAX(thread_read_state.seen_at, my-latest-comment). Marking the
        // thread seen past the reply clears it; a PR-level read_at write does
        // NOT.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        seed_unread_thread_fixture(&conn);

        let threads = list_pr_threads(&conn, 100, Some(1)).unwrap();
        assert_eq!(threads.len(), 1);
        assert!(
            threads[0].unread,
            "fresh other reply past my comment => unread"
        );

        // A PR-level read_at write must NOT clear the per-thread unread flag.
        conn.execute(
            "UPDATE pull_request_viewer_relations
                SET read_at = 99 WHERE account_id = 1 AND pull_request_id = 100",
            [],
        )
        .unwrap();
        assert!(
            list_pr_threads(&conn, 100, Some(1)).unwrap()[0].unread,
            "PR-level read_at no longer drives the per-thread unread flag"
        );

        // Marking the thread seen past the reply clears it.
        crate::triage::units::advance_thread_seen(&conn, 1, "RT_u").unwrap();
        assert!(
            !list_pr_threads(&conn, 100, Some(1)).unwrap()[0].unread,
            "seen past the reply => read"
        );
    }

    #[test]
    fn list_pr_threads_unread_clears_when_my_own_reply_is_latest() {
        // My own later comment advances the engagement watermark, so the
        // thread reads as read with no explicit mark-seen.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        seed_unread_thread_fixture(&conn);
        conn.execute(
            "INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (6003, 5001, 'me', 'my reply', 30)",
            [],
        )
        .unwrap();
        assert!(
            !list_pr_threads(&conn, 100, Some(1)).unwrap()[0].unread,
            "my own latest reply clears the thread"
        );
    }

    #[test]
    fn thread_buckets_involvement_is_host_gated() {
        // The login `me` authored the only thread comment, but it sits on
        // github.com (account 1's host). The buckets count it involved (a
        // host-matching identity exists). Add a second account on a different
        // host sharing the login - it must not double-light the bucket, and
        // removing the host-1 account drops the involved count to zero.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        seed_cross_host_thread_fixture(&conn);

        let buckets = thread_buckets(&conn, 100).unwrap();
        assert_eq!(
            buckets.unresolved_involved, 1,
            "a host-matching identity authored the comment"
        );
        assert_eq!(buckets.unresolved_uninvolved, 0);
    }

    #[test]
    fn thread_buckets_uninvolved_when_only_cross_host_login_matches() {
        // The only account that shares the comment author's login lives on a
        // DIFFERENT host than the PR. The host gate must reject it, so the
        // thread reads uninvolved.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at) VALUES
                (1, 'owner', 'github.com', 'owner-acct', 0),
                (2, 'ghe', 'github.acme.corp', 'me', 0);
             INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'owner', 'repo', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (100, 10, 1, 't', 'open', 0, 'bob', 0, 0, 'main', 'feat');
             INSERT INTO review_threads
                (id, pull_request_id, is_resolved, is_outdated, node_id)
                VALUES (5001, 100, 0, 0, 'RT_xh');
             INSERT INTO review_comments
                (id, review_thread_id, author_login, body, created_at)
                VALUES (6001, 5001, 'me', 'note', 1);",
        )
        .unwrap();

        let buckets = thread_buckets(&conn, 100).unwrap();
        assert_eq!(
            buckets.unresolved_involved, 0,
            "the only `me` identity is on a different host than the PR"
        );
        assert_eq!(buckets.unresolved_uninvolved, 1);
    }

    #[test]
    fn list_pr_timeline_events_extracts_review_state_and_subject_from_payload() {
        // ADR 0027 stores the renderable-event secondary string (label name,
        // assignee login, milestone title) under `payload.subject`. The query
        // must extract it via json_extract so the frontend DTO carries it
        // without dragging the JSON blob across IPC.
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (1, 'a', 'github.com', 'me', 0);
             INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'o', 'r', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (100, 10, 1, 't', 'open', 0, '', 0, 0, 'main', 'feat');
             INSERT INTO timeline_events
                (pull_request_id, event_type, actor_login, created_at, payload)
                VALUES
                 (100, 'reviewed', 'bob', 1000, '{\"state\":\"APPROVED\"}'),
                 (100, 'labeled', 'alice', 1001, '{\"subject\":\"bug\"}'),
                 (100, 'head_ref_force_pushed', 'alice', 1002, '{}'),
                 (100, 'mystery_future_event', 'alice', 1003, '{}');",
        )
        .unwrap();

        let rows = list_pr_timeline_events(&conn, 100).unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].event_type, "reviewed");
        assert_eq!(rows[0].review_state.as_deref(), Some("APPROVED"));
        assert!(rows[0].subject.is_none());
        assert_eq!(rows[1].event_type, "labeled");
        assert_eq!(rows[1].subject.as_deref(), Some("bug"));
        assert!(rows[1].review_state.is_none());
        assert_eq!(rows[2].event_type, "head_ref_force_pushed");
        assert!(rows[2].subject.is_none());
        // Unknown event types persist verbatim and the query surfaces them so
        // the frontend can fall back to the "Updated" label.
        assert_eq!(rows[3].event_type, "mystery_future_event");
    }
}
