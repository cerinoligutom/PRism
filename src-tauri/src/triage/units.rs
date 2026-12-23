//! Per-conversation-unit helpers for the ADR 0031 attention model.
//!
//! A *conversation unit* is either a review thread (keyed on its GraphQL
//! `node_id`) or the PR's general comment stream (one dismissible unit per
//! PR). Two concerns live here:
//!
//! * **Seen-watermark writers** ([`advance_thread_seen`],
//!   [`advance_general_stream_seen`], [`advance_reviews_seen`]) - record an
//!   explicit "mark seen" act. The watermark is the time of the newest comment
//!   or review that PRism has, not the time of the act: nobody has seen what
//!   was posted since the last sync (issue #494). They never move a watermark
//!   backwards.
//! * **The per-row "needs me" predicate** ([`row_unit_needs_me_predicate`]) -
//!   the same host-aware unit shape the roll-up's (A)/(B) branches use
//!   ([`crate::triage::query::needs_attention_case_expr`]), but gated to one
//!   unit and correlated to a `notifications` row `n`. The derived inbox uses
//!   it so a live row is unread iff *its own* unit still needs me, not the
//!   whole PR roll-up (ADR 0031 inbox decision: per-row, not roll-up).
//!
//! Keeping the predicate as a string fragment - rather than a second copy of
//! the EXISTS shape - means the inbox and the roll-up cannot drift apart on
//! what "this unit needs me" means.

use rusqlite::{params, Connection};

/// Mark a review thread as seen, up to the newest comment that PRism has.
///
/// MAX-only: an INSERT that conflicts on the `(account_id,
/// review_thread_node_id)` key keeps whichever `seen_at` is larger. Keyed on
/// the GraphQL `node_id` so it survives a transient delete+re-add of the
/// `review_threads` row during a paginated fetch (ADR 0031 schema note).
pub fn advance_thread_seen(
    conn: &Connection,
    account_id: i64,
    review_thread_node_id: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO thread_read_state (account_id, review_thread_node_id, seen_at)
         SELECT ?1, t.node_id, MAX(c.created_at)
           FROM review_threads t
           JOIN review_comments c ON c.review_thread_id = t.id
          WHERE t.node_id = ?2
          GROUP BY t.node_id
         ON CONFLICT(account_id, review_thread_node_id) DO UPDATE SET
            seen_at = MAX(seen_at, excluded.seen_at)",
        params![account_id, review_thread_node_id],
    )?;
    Ok(())
}

/// Mark a PR's general comment stream as seen, up to the newest comment that
/// PRism has.
///
/// MAX-only: `COALESCE(...)` makes a NULL column (never marked) and a stream
/// without comments count as 0. No-op when the relation row is missing (the
/// conversation surface marks units seen against rows the viewer already has a
/// relation to).
pub fn advance_general_stream_seen(
    conn: &Connection,
    account_id: i64,
    pull_request_id: i64,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE pull_request_viewer_relations
            SET general_stream_seen_at = MAX(
                COALESCE(general_stream_seen_at, 0),
                COALESCE((SELECT MAX(created_at) FROM issue_comments
                           WHERE pull_request_id = ?2), 0)
            )
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id, pull_request_id],
    )?;
    Ok(())
}

/// Mark a PR's reviews stream as seen, up to the newest review that PRism has
/// (ADR 0033). Peer to [`advance_general_stream_seen`] for the reviews unit
/// (branch E). A mention-only unit, so there is no "my own comment" component -
/// the watermark is `reviews_seen_at` alone.
pub fn advance_reviews_seen(
    conn: &Connection,
    account_id: i64,
    pull_request_id: i64,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE pull_request_viewer_relations
            SET reviews_seen_at = MAX(
                COALESCE(reviews_seen_at, 0),
                COALESCE((SELECT MAX(submitted_at) FROM reviews
                           WHERE pull_request_id = ?2), 0)
            )
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id, pull_request_id],
    )?;
    Ok(())
}

/// Record that the viewer opened the PR at `read_at`.
///
/// - The dashboard's `unread` derivation (`read_at IS NULL OR
///   pull_requests.updated_at > read_pr_updated_at`) clears.
///   `read_pr_updated_at` snapshots the PR's current `updated_at` so a later
///   update re-flags the row unread.
/// - A review request is settled, because it's compared with `read_at`. Its time
///   is when PRism first saw it, so one that a later sync brings is newer.
/// - Requested changes are settled up to the newest that PRism has, for the
///   reason above: their time is GitHub's.
/// - The next request or requested changes notify, even if there was no sync in
///   between that could notice the end of the last ones.
///
/// The conversation units stay lit; the functions above are for those.
///
/// UPDATE-only (no UPSERT) so it is a no-op on a missing relation row, matching
/// [`advance_general_stream_seen`]: opening a PR the viewer has no relation to
/// must not manufacture one.
pub fn advance_read_watermark(
    conn: &Connection,
    account_id: i64,
    pull_request_id: i64,
    read_at: i64,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE pull_request_viewer_relations
            SET read_at = ?3,
                read_pr_updated_at = (
                    SELECT updated_at FROM pull_requests WHERE id = ?2
                ),
                changes_requested_seen_at = MAX(
                    COALESCE(changes_requested_seen_at, 0),
                    COALESCE((SELECT MAX(submitted_at) FROM reviews
                               WHERE pull_request_id = ?2
                                 AND state = 'CHANGES_REQUESTED'), 0)
                ),
                last_emitted_role = NULL
          WHERE account_id = ?1 AND pull_request_id = ?2",
        params![account_id, pull_request_id, read_at],
    )?;
    Ok(())
}

/// The per-row "does this notification's own unit still need me" predicate, as
/// a `CASE WHEN ... THEN 1 ELSE 0 END` SQL expression correlated to a
/// `notifications n` row. Resolves `n.unit_kind` / `n.unit_ref` against the
/// same per-unit watermark shape the roll-up uses, host-gated.
///
/// Result `1` (unread) iff the PR still concerns the account (ADR 0035) and ANY
/// of:
///
/// - `n.unit_kind = 'thread'`: the review thread whose `node_id = n.unit_ref`
///   on `n.pull_request_id` is involved-and-lit for `n.account_id` - I authored
///   the PR, OR I have a comment in the thread, OR a comment mentions me; AND
///   an other-authored comment in that thread is newer than
///   `MAX(thread_read_state.seen_at, my latest comment.created_at)`.
/// - `n.unit_kind = 'general'`: the same shape over `n.pull_request_id`'s
///   `issue_comments`, watermark `MAX(rel.general_stream_seen_at, my latest
///   issue_comment.created_at)`.
/// - `n.unit_kind = 'review_request'`: the PR is open on GitHub, the viewer is
///   in `requested_reviewers` for `n.pull_request_id` AND the request is newer
///   than the open watermark (`requested_at > read_at`, host-gated, roll-up
///   branch C). ADR 0033: the obligation clears on PR open (read_at advances
///   past it) or from GitHub state (submitting drops the viewer); a fresh
///   request re-arms it.
/// - `n.unit_kind = 'changes_requested'`: the PR is open on GitHub, has
///   `review_decision = 'CHANGES_REQUESTED'` and `author_login = viewer.login`,
///   and the newest blocking review is newer than the newest one the viewer has
///   seen (`submitted_at > changes_requested_seen_at`, host-gated, roll-up
///   branch D). ADR 0033: clears on open, or when the decision flips.
/// - `n.unit_kind = 'review'`: a formal review by someone else whose body
///   `@`-mentions the viewer, newer than `rel.reviews_seen_at` (host-gated,
///   roll-up branch E). Clears when the reviews stream is marked seen.
///
/// `0` otherwise (the unit settled, the obligation cleared, or the kind/ref
/// don't resolve). A row with `unit_kind IS NULL` is NOT handled here - the
/// caller falls back to `read_at` for legacy rows. Host isolation matches the
/// roll-up: every branch joins the PR's owning host (`repos -> accounts`) and
/// requires it to equal the viewer's host before a login-string match counts
/// (issue #169, ADR 0031).
///
/// References only `n.account_id`, `n.pull_request_id`, `n.unit_kind`, and
/// `n.unit_ref`, so a caller can embed it under any `notifications n` scope.
pub(crate) fn row_unit_needs_me_predicate() -> &'static str {
    "CASE WHEN EXISTS (
        SELECT 1 FROM pull_request_viewer_relations rel
         WHERE rel.account_id = n.account_id
           AND rel.pull_request_id = n.pull_request_id
           AND rel.gone_at IS NULL
    ) AND (
        (n.unit_kind = 'thread' AND EXISTS (
            SELECT 1
              FROM review_threads t
              JOIN pull_requests pr ON pr.id = t.pull_request_id
              JOIN accounts viewer ON viewer.id = n.account_id
              JOIN repos r ON r.id = pr.repo_id
              JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
             WHERE t.pull_request_id = n.pull_request_id
               AND t.node_id = n.unit_ref
               AND pr_host_acc.host = viewer.host
               AND (
                   pr.author_login = viewer.login
                   OR EXISTS (
                       SELECT 1 FROM review_comments c
                        WHERE c.review_thread_id = t.id
                          AND c.author_login = viewer.login
                   )
                   OR EXISTS (
                       SELECT 1 FROM review_comments c
                        WHERE c.review_thread_id = t.id
                          AND instr(c.mentions, ' ' || lower(viewer.login) || ' ') > 0
                   )
               )
               AND EXISTS (
                   SELECT 1 FROM review_comments c
                    WHERE c.review_thread_id = t.id
                      AND c.author_login <> viewer.login
                      AND c.created_at > (
                          SELECT MAX(w) FROM (
                              SELECT COALESCE((
                                  SELECT trs.seen_at FROM thread_read_state trs
                                   WHERE trs.account_id = n.account_id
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
               )
        ))
        OR (n.unit_kind = 'general' AND EXISTS (
            SELECT 1
              FROM pull_requests pr
              JOIN accounts viewer ON viewer.id = n.account_id
              JOIN repos r ON r.id = pr.repo_id
              JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
              JOIN pull_request_viewer_relations rel
                ON rel.account_id = n.account_id
               AND rel.pull_request_id = pr.id
             WHERE pr.id = n.pull_request_id
               AND pr_host_acc.host = viewer.host
               AND (
                   pr.author_login = viewer.login
                   OR EXISTS (
                       SELECT 1 FROM issue_comments ic
                        WHERE ic.pull_request_id = pr.id
                          AND ic.author_login = viewer.login
                   )
                   OR EXISTS (
                       SELECT 1 FROM issue_comments ic
                        WHERE ic.pull_request_id = pr.id
                          AND instr(ic.mentions, ' ' || lower(viewer.login) || ' ') > 0
                   )
               )
               AND EXISTS (
                   SELECT 1 FROM issue_comments ic
                    WHERE ic.pull_request_id = pr.id
                      AND ic.author_login <> viewer.login
                      AND ic.created_at > (
                          SELECT MAX(w) FROM (
                              SELECT COALESCE(rel.general_stream_seen_at, 0) AS w
                              UNION ALL
                              SELECT COALESCE((
                                  SELECT MAX(mic.created_at) FROM issue_comments mic
                                   WHERE mic.pull_request_id = pr.id
                                     AND mic.author_login = viewer.login
                              ), 0) AS w
                          )
                      )
               )
        ))
        OR (n.unit_kind = 'review_request' AND EXISTS (
            SELECT 1
              FROM requested_reviewers rr
              JOIN pull_requests pr ON pr.id = rr.pull_request_id
              JOIN accounts viewer ON viewer.id = n.account_id
              JOIN repos r ON r.id = pr.repo_id
              JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
              JOIN pull_request_viewer_relations rel
                ON rel.account_id = n.account_id AND rel.pull_request_id = pr.id
             WHERE rr.pull_request_id = n.pull_request_id
               AND pr.state = 'open'
               AND rr.login = viewer.login
               AND pr_host_acc.host = viewer.host
               AND COALESCE(rr.requested_at, 0) > COALESCE(rel.read_at, 0)
        ))
        OR (n.unit_kind = 'changes_requested' AND EXISTS (
            SELECT 1
              FROM pull_requests pr
              JOIN accounts viewer ON viewer.id = n.account_id
              JOIN repos r ON r.id = pr.repo_id
              JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
              JOIN pull_request_viewer_relations rel
                ON rel.account_id = n.account_id AND rel.pull_request_id = pr.id
             WHERE pr.id = n.pull_request_id
               AND pr.state = 'open'
               AND pr.author_login = viewer.login
               AND pr_host_acc.host = viewer.host
               AND pr.review_decision = 'CHANGES_REQUESTED'
               AND COALESCE((
                   SELECT MAX(rv.submitted_at) FROM reviews rv
                    WHERE rv.pull_request_id = pr.id
                      AND rv.state = 'CHANGES_REQUESTED'
               ), 0) > COALESCE(rel.changes_requested_seen_at, 0)
        ))
        OR (n.unit_kind = 'review' AND EXISTS (
            SELECT 1
              FROM reviews rv
              JOIN pull_requests pr ON pr.id = rv.pull_request_id
              JOIN accounts viewer ON viewer.id = n.account_id
              JOIN repos r ON r.id = pr.repo_id
              JOIN accounts pr_host_acc ON pr_host_acc.id = r.account_id
              JOIN pull_request_viewer_relations rel
                ON rel.account_id = n.account_id AND rel.pull_request_id = pr.id
             WHERE rv.pull_request_id = n.pull_request_id
               AND pr_host_acc.host = viewer.host
               AND rv.reviewer_login <> viewer.login
               AND instr(rv.mentions, ' ' || lower(viewer.login) || ' ') > 0
               AND COALESCE(rv.submitted_at, 0) > COALESCE(rel.reviews_seen_at, 0)
        ))
    ) THEN 1 ELSE 0 END"
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::OptionalExtension;

    /// PR 100 by `me`, which is account 1, with an empty review thread `RT_1`.
    /// The account has no relation to it yet.
    fn seeded() -> Connection {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        crate::db::migrate::run(&mut conn).expect("migrations");
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (1, 'a', 'github.com', 'me', 0);
             INSERT INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'o', 'r', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (100, 10, 1, 't', 'open', 'me', 0, 500, 'main', 'feat');
             INSERT INTO review_threads (id, pull_request_id, is_resolved, node_id)
                VALUES (500, 100, 0, 'RT_1');",
        )
        .unwrap();
        conn
    }

    fn relate(conn: &Connection) {
        conn.execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, relation_observed_at)
                VALUES (1, 100, 0)",
            [],
        )
        .unwrap();
    }

    fn add_reply(conn: &Connection, created_at: i64) {
        conn.execute(
            "INSERT INTO review_comments (review_thread_id, author_login, body, created_at)
                SELECT id, 'bob', '', ?1 FROM review_threads WHERE node_id = 'RT_1'",
            params![created_at],
        )
        .unwrap();
    }

    fn read_thread_seen(conn: &Connection) -> Option<i64> {
        conn.query_row(
            "SELECT seen_at FROM thread_read_state
              WHERE account_id = 1 AND review_thread_node_id = 'RT_1'",
            [],
            |r| r.get(0),
        )
        .optional()
        .unwrap()
    }

    #[test]
    fn a_thread_is_seen_up_to_its_newest_comment() {
        let conn = seeded();
        advance_thread_seen(&conn, 1, "RT_1").unwrap();
        assert_eq!(read_thread_seen(&conn), None, "there's nothing to see yet");

        for newest in [100, 200] {
            add_reply(&conn, newest);
            advance_thread_seen(&conn, 1, "RT_1").unwrap();
            assert_eq!(read_thread_seen(&conn), Some(newest));
        }

        conn.execute("DELETE FROM review_comments WHERE created_at = 200", [])
            .unwrap();
        advance_thread_seen(&conn, 1, "RT_1").unwrap();
        assert_eq!(read_thread_seen(&conn), Some(200), "never moves back");
    }

    #[test]
    fn advance_thread_seen_survives_node_delete_and_readd() {
        // node_id keying: the watermark lives on the node, not the
        // review_threads row id. Deleting and re-adding the row (a paginated
        // fetch can do this) leaves the seen watermark intact and still
        // applicable.
        let conn = seeded();
        add_reply(&conn, 150);
        advance_thread_seen(&conn, 1, "RT_1").unwrap();

        // Delete + re-add the node under a new row id.
        conn.execute_batch(
            "DELETE FROM review_threads WHERE id = 500;
             INSERT INTO review_threads (id, pull_request_id, is_resolved, node_id)
                VALUES (501, 100, 0, 'RT_1');",
        )
        .unwrap();

        assert_eq!(
            read_thread_seen(&conn),
            Some(150),
            "seen watermark keyed on node_id survives a row delete+re-add"
        );
    }

    #[test]
    fn a_stream_is_seen_up_to_its_newest_entry() {
        type MarkSeen = fn(&Connection, i64, i64) -> Result<(), rusqlite::Error>;
        let streams: [(MarkSeen, &str, &str); 2] = [
            (
                advance_general_stream_seen,
                "general_stream_seen_at",
                "INSERT INTO issue_comments (pull_request_id, author_login, body, created_at)
                    VALUES (100, 'bob', '', ?1)",
            ),
            (
                advance_reviews_seen,
                "reviews_seen_at",
                "INSERT INTO reviews (pull_request_id, reviewer_login, state, submitted_at)
                    VALUES (100, 'bob', 'COMMENTED', ?1)",
            ),
        ];
        for (mark_seen, column, add) in streams {
            let conn = seeded();
            let read_seen = || -> Option<i64> {
                let sql = format!("SELECT MAX({column}) FROM pull_request_viewer_relations");
                conn.query_row(&sql, [], |r| r.get(0)).unwrap()
            };
            conn.execute(add, params![100]).unwrap();
            mark_seen(&conn, 1, 100).unwrap();
            assert_eq!(read_seen(), None, "{column}: no relation is made up");

            relate(&conn);
            for newest in [100, 200] {
                conn.execute(add, params![newest]).unwrap();
                mark_seen(&conn, 1, 100).unwrap();
                assert_eq!(read_seen(), Some(newest), "{column}");
            }

            conn.execute_batch("DELETE FROM issue_comments; DELETE FROM reviews;")
                .unwrap();
            mark_seen(&conn, 1, 100).unwrap();
            assert_eq!(read_seen(), Some(200), "{column}: never moves back");
        }
    }

    #[test]
    fn advance_read_watermark_sets_read_at_snapshots_updated_at_and_skips_missing_row() {
        let conn = seeded();

        // No relation row yet: the UPDATE is a clean no-op and manufactures
        // nothing (matches the general-stream semantic).
        advance_read_watermark(&conn, 1, 100, 999).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pull_request_viewer_relations
                  WHERE account_id = 1 AND pull_request_id = 100",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 0, "no relation row is manufactured on a missing row");

        relate(&conn);
        advance_read_watermark(&conn, 1, 100, 999).unwrap();
        let (read_at, read_pr_updated_at): (Option<i64>, Option<i64>) = conn
            .query_row(
                "SELECT read_at, read_pr_updated_at FROM pull_request_viewer_relations
                  WHERE account_id = 1 AND pull_request_id = 100",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(read_at, Some(999), "read_at set to the passed clock");
        assert_eq!(
            read_pr_updated_at,
            Some(500),
            "read_pr_updated_at snapshots the PR's updated_at so a later update re-flags unread",
        );
    }

    #[test]
    fn opening_a_pr_settles_the_requested_changes_that_prism_has() {
        let conn = seeded();
        relate(&conn);
        conn.execute_batch(
            "UPDATE pull_request_viewer_relations SET last_emitted_role = 'changes_requested';
             INSERT INTO reviews (pull_request_id, reviewer_login, state, submitted_at) VALUES
                (100, 'bob', 'CHANGES_REQUESTED', 100),
                (100, 'carol', 'CHANGES_REQUESTED', 200),
                (100, 'dave', 'APPROVED', 300);",
        )
        .unwrap();

        for change in ["", "DELETE FROM reviews WHERE reviewer_login = 'carol'"] {
            conn.execute_batch(change).unwrap();
            advance_read_watermark(&conn, 1, 100, 999).unwrap();
            let (seen_at, last_emitted_role): (Option<i64>, Option<String>) = conn
                .query_row(
                    "SELECT changes_requested_seen_at, last_emitted_role
                       FROM pull_request_viewer_relations",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!((seen_at, last_emitted_role), (Some(200), None));
        }
    }
}
