//! Tauri command surface for the dashboard.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use tauri::State;
use thiserror::Error;

use crate::dashboard::query;
use crate::dashboard::types::{
    DashboardPullRequest, DashboardSort, DashboardView, DashboardViewCounts,
};
use crate::db::DbHandle;
use crate::triage::query::CONCERNS_ACCOUNT;
use crate::triage::types::ChipKey;

/// User-facing error shape for `dashboard::*` commands. Mirrors the
/// `AuthCommandError` pattern: internal failures (lock poison, rusqlite errors)
/// fold into a single opaque variant so internals never leak to the renderer
/// (CLAUDE.md security rule).
#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DashboardCommandError {
    /// The (account, PR) pair carried by a route-metadata lookup doesn't
    /// resolve to a row. Distinct from `Internal` so the caller (currently
    /// `useNotificationRouter`) can drop the route push without surfacing a
    /// generic error - the in-app badge stays the source of truth.
    #[error("pull request not found")]
    NotFound,
    #[error("an unexpected error occurred")]
    Internal,
}

/// Read the dashboard PR list for the active view.
///
/// `view` selects the relation (Authored / Assigned / Watching) or the
/// repo opt-in (Tracked). `sort` controls ordering. `account_id = None`
/// returns the union across every tracked account. `active_chips = None`
/// (or an empty `Some` vector) skips the chip filter; otherwise the chips
/// AND-compose into the WHERE per `docs/contracts/triage-ux.md`
/// ("Filter chip semantics").
#[tauri::command]
pub fn list_dashboard_pull_requests(
    view: DashboardView,
    sort: DashboardSort,
    account_id: Option<i64>,
    active_chips: Option<Vec<ChipKey>>,
    db: State<'_, DbHandle>,
) -> Result<Vec<DashboardPullRequest>, DashboardCommandError> {
    let conn = db.lock().map_err(|_| internal("db lock poisoned"))?;
    let chips = active_chips.unwrap_or_default();
    query::list_pull_requests(&conn, view, sort, account_id, &chips)
        .map_err(|e| internal(&format!("list_dashboard_pull_requests: {e}")))
}

/// Return the five view row counts for the active account scope in one SQL
/// round-trip (M7 perf, issue #230). Mirrors the predicate shapes of
/// `list_dashboard_pull_requests` so each field equals the length of the
/// matching per-view call.
///
/// Replaces the dashboard store's five-way `Promise.all` fan-out: the sidebar
/// chips stay honest while the SQL planner walks the row scope once per view
/// instead of executing the full projection, hydration, and ordering for each.
#[tauri::command]
pub fn list_dashboard_view_counts(
    account_id: Option<i64>,
    db: State<'_, DbHandle>,
) -> Result<DashboardViewCounts, String> {
    let conn = db.lock().map_err(|_| "db lock poisoned".to_string())?;
    query::list_view_counts(&conn, account_id).map_err(|err| err.to_string())
}

/// Row metadata the frontend needs to push onto the `pr-detail` route after a
/// notification click (ADR 0017 decision 4, issue #201).
///
/// The router's `pr-detail` path takes `:view` and `:id`, and `view` has to be
/// one that lists the PR. The repo coords aren't strictly required by the existing route but are
/// returned so future surfaces (an "Open in GitHub" deep link, a cold-load
/// breadcrumb) don't need a second round-trip.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrRouteMetadata {
    pub pull_request_id: i64,
    pub number: i64,
    pub owner: String,
    pub name: String,
    /// The dashboard view name (kebab-case) the route should target. Picked
    /// from the relation row's flags in this order: `archive` if the relation
    /// is archived, then `authored`, `assigned`, `watching`. Without any of
    /// those the account only tracks the repo, so it's `tracked`.
    pub view: &'static str,
}

/// Resolve route-shaped metadata for the (account, PR) pair carried by a
/// `notification://open-pr` event.
///
/// Errors when the PR id doesn't exist or when no relation row pins the
/// (account, PR) pair - both indicate the caller's payload pre-dates a
/// schema change or a relation prune, and routing to a row the viewer
/// doesn't have a relation with would land on an empty detail view.
#[tauri::command]
pub fn get_pr_route_metadata(
    account_id: i64,
    pull_request_id: i64,
    db: State<'_, DbHandle>,
) -> Result<PrRouteMetadata, DashboardCommandError> {
    let conn = db.lock().map_err(|_| internal("db lock poisoned"))?;
    resolve_pr_route_metadata(&conn, account_id, pull_request_id).map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => DashboardCommandError::NotFound,
        other => internal(&format!("resolve_pr_route_metadata: {other}")),
    })
}

/// SQL row buffer for the route-metadata lookup. Lifting the columns into a
/// named struct keeps the query function clippy-clean (the tuple form trips
/// `clippy::type_complexity`) and the field-by-name reads document the SQL
/// projection order at the use site.
struct RouteMetadataRow {
    number: i64,
    owner: String,
    name: String,
    archived_at: Option<i64>,
    is_authored: i64,
    is_review_requested: i64,
    is_involved: i64,
}

fn resolve_pr_route_metadata(
    conn: &rusqlite::Connection,
    account_id: i64,
    pull_request_id: i64,
) -> rusqlite::Result<PrRouteMetadata> {
    let row = conn
        .query_row(
            "SELECT pr.number,
                    r.owner,
                    r.name,
                    rel.archived_at,
                    COALESCE(rel.is_authored, 0),
                    COALESCE(rel.is_review_requested, 0),
                    COALESCE(rel.is_involved, 0)
               FROM pull_requests pr
               JOIN repos r ON r.id = pr.repo_id
               LEFT JOIN pull_request_viewer_relations rel
                 ON rel.pull_request_id = pr.id
                AND rel.account_id = ?1
              WHERE pr.id = ?2",
            params![account_id, pull_request_id],
            |row| {
                Ok(RouteMetadataRow {
                    number: row.get(0)?,
                    owner: row.get(1)?,
                    name: row.get(2)?,
                    archived_at: row.get(3)?,
                    is_authored: row.get(4)?,
                    is_review_requested: row.get(5)?,
                    is_involved: row.get(6)?,
                })
            },
        )
        .optional()?;
    let row = row.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let view = if row.archived_at.is_some() {
        "archive"
    } else if row.is_authored != 0 {
        "authored"
    } else if row.is_review_requested != 0 {
        "assigned"
    } else if row.is_involved != 0 {
        "watching"
    } else {
        "tracked"
    };
    Ok(PrRouteMetadata {
        pull_request_id,
        number: row.number,
        owner: row.owner,
        name: row.name,
        view,
    })
}

/// PR coordinates the deep-link surface (issue #339) resolves before it can
/// route into the in-app detail view. The fields mirror the URL shape
/// `prism://pr/<owner>/<repo>/<number>?host=<host>`.
///
/// `host` defaults to `github.com` when the deep-link omits the query
/// parameter; that's the canonical v1 host per ADR 0016.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrCoordinatesMatch {
    pub account_id: i64,
    pub pull_request_id: i64,
    pub number: i64,
    pub owner: String,
    pub name: String,
    /// Dashboard view name (kebab-case) chosen the same way
    /// `resolve_pr_route_metadata` picks it for the notification deep-link.
    pub view: &'static str,
}

/// Resolve `(host, owner, repo, number)` to an in-app `(account, pr, view)`
/// triple so the deep-link handler can open the detail surface (drawer or
/// route, per the appearance setting).
///
/// Returns `NotFound` when no tracked account on the matching host has the
/// PR cached locally. The deep-link composable maps that into a fallback
/// browser open via `tauri-plugin-opener` so an external link still ends up
/// somewhere useful (issue #339 acceptance criterion 4).
///
/// When the PR concerns several accounts, `account_id` says which one to open
/// it as: a notification is for one account in particular. Without it, an
/// account that the PR concerns goes before one that only tracks the repository.
/// An account that the PR has stopped concerning (ADR 0035) only counts if it
/// archived it, because no other view would show it.
#[tauri::command]
pub fn pr_lookup_by_coordinates(
    host: String,
    owner: String,
    repo: String,
    number: i64,
    account_id: Option<i64>,
    db: State<'_, DbHandle>,
) -> Result<PrCoordinatesMatch, DashboardCommandError> {
    let conn = db.lock().map_err(|_| internal("db lock poisoned"))?;
    resolve_pr_by_coordinates(&conn, &host, &owner, &repo, number, account_id).map_err(|err| {
        match err {
            rusqlite::Error::QueryReturnedNoRows => DashboardCommandError::NotFound,
            other => internal(&format!("resolve_pr_by_coordinates: {other}")),
        }
    })
}

/// Buffer row for the coordinates lookup.
struct CoordinatesRow {
    account_id: i64,
    pull_request_id: i64,
    number: i64,
    archived_at: Option<i64>,
    is_authored: bool,
    is_review_requested: bool,
    is_involved: bool,
}

fn resolve_pr_by_coordinates(
    conn: &rusqlite::Connection,
    host: &str,
    owner: &str,
    repo: &str,
    number: i64,
    account_id: Option<i64>,
) -> rusqlite::Result<PrCoordinatesMatch> {
    // A shared repo has a row per account but its PRs are stored under one of
    // them, so the relations decide which account the PR concerns.
    let row = conn
        .query_row(
            &format!(
                "SELECT rel.account_id,
                        pr.id,
                        pr.number,
                        rel.archived_at,
                        rel.is_authored,
                        rel.is_review_requested,
                        rel.is_involved
                   FROM accounts a
                   JOIN repos r ON r.account_id = a.id
                   JOIN pull_requests pr ON pr.repo_id = r.id
                   JOIN pull_request_viewer_relations rel
                     ON rel.pull_request_id = pr.id
                  WHERE a.host = ?1
                    AND r.owner = ?2 COLLATE NOCASE
                    AND r.name  = ?3 COLLATE NOCASE
                    AND pr.number = ?4
                    AND (rel.gone_at IS NULL OR rel.archived_at IS NOT NULL)
                  ORDER BY rel.account_id = ?5 DESC,
                           {CONCERNS_ACCOUNT} DESC,
                           rel.account_id
                  LIMIT 1"
            ),
            params![host, owner, repo, number, account_id],
            |row| {
                Ok(CoordinatesRow {
                    account_id: row.get(0)?,
                    pull_request_id: row.get(1)?,
                    number: row.get(2)?,
                    archived_at: row.get(3)?,
                    is_authored: row.get(4)?,
                    is_review_requested: row.get(5)?,
                    is_involved: row.get(6)?,
                })
            },
        )
        .optional()?;
    let row = row.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let view = if row.archived_at.is_some() {
        "archive"
    } else if row.is_authored {
        "authored"
    } else if row.is_review_requested {
        "assigned"
    } else if row.is_involved {
        "watching"
    } else {
        "tracked"
    };
    Ok(PrCoordinatesMatch {
        account_id: row.account_id,
        pull_request_id: row.pull_request_id,
        number: row.number,
        owner: owner.to_string(),
        name: repo.to_string(),
        view,
    })
}

fn internal(message: &str) -> DashboardCommandError {
    tracing::error!(message, "dashboard command internal error");
    DashboardCommandError::Internal
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn fresh_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("in-memory db");
        crate::db::migrate::run(&mut conn).expect("migrations");
        conn
    }

    fn seed_pr(conn: &Connection, pr_id: i64, number: i64) {
        conn.execute_batch(&format!(
            "INSERT OR IGNORE INTO accounts (id, label, host, login, created_at)
                VALUES (1, 'a', 'github.com', 'alice', 0);
             INSERT OR IGNORE INTO repos (id, account_id, owner, name, visibility)
                VALUES (10, 1, 'owner', 'web', 'public');
             INSERT INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES ({pr_id}, 10, {number}, 't', 'open', 0, 'bob',
                        0, 0, 'main', 'feat');"
        ))
        .unwrap();
    }

    fn seed_relation(
        conn: &Connection,
        pr_id: i64,
        is_authored: i64,
        is_review_requested: i64,
        is_involved: i64,
        archived_at: Option<i64>,
    ) {
        conn.execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at, archived_at)
                VALUES (1, ?1, ?2, ?3, ?4, 0, ?5)",
            params![
                pr_id,
                is_authored,
                is_review_requested,
                is_involved,
                archived_at
            ],
        )
        .unwrap();
    }

    #[test]
    fn resolves_repo_coords_and_picks_authored_view() {
        let conn = fresh_db();
        seed_pr(&conn, 100, 42);
        seed_relation(&conn, 100, 1, 0, 0, None);

        let meta = resolve_pr_route_metadata(&conn, 1, 100).expect("resolved");

        assert_eq!(meta.pull_request_id, 100);
        assert_eq!(meta.number, 42);
        assert_eq!(meta.owner, "owner");
        assert_eq!(meta.name, "web");
        assert_eq!(meta.view, "authored");
    }

    #[test]
    fn picks_assigned_view_for_review_requested_relation() {
        let conn = fresh_db();
        seed_pr(&conn, 100, 42);
        seed_relation(&conn, 100, 0, 1, 0, None);

        let meta = resolve_pr_route_metadata(&conn, 1, 100).expect("resolved");

        assert_eq!(meta.view, "assigned");
    }

    #[test]
    fn picks_watching_view_for_involved_only_relation() {
        let conn = fresh_db();
        seed_pr(&conn, 100, 42);
        seed_relation(&conn, 100, 0, 0, 1, None);

        let meta = resolve_pr_route_metadata(&conn, 1, 100).expect("resolved");

        assert_eq!(meta.view, "watching");
    }

    #[test]
    fn archived_relation_wins_over_other_flags() {
        let conn = fresh_db();
        seed_pr(&conn, 100, 42);
        // Even a multi-flag relation routes through Archive when it's archived,
        // matching the W2 Archive view's "show archived rows here" rule.
        seed_relation(&conn, 100, 1, 1, 1, Some(123));

        let meta = resolve_pr_route_metadata(&conn, 1, 100).expect("resolved");

        assert_eq!(meta.view, "archive");
    }

    #[test]
    fn picks_tracked_view_when_the_pull_request_doesnt_involve_the_account() {
        let conn = fresh_db();
        seed_pr(&conn, 100, 42);
        seed_relation(&conn, 100, 0, 0, 0, None);

        let meta = resolve_pr_route_metadata(&conn, 1, 100).expect("resolved");

        assert_eq!(meta.view, "tracked");
    }

    #[test]
    fn missing_pr_returns_no_rows_error() {
        let conn = fresh_db();

        let err = resolve_pr_route_metadata(&conn, 1, 999).unwrap_err();

        assert!(
            matches!(err, rusqlite::Error::QueryReturnedNoRows),
            "expected QueryReturnedNoRows, got {err:?}"
        );
    }

    #[test]
    fn internal_variant_serialises_without_leaking_inner_message() {
        // CLAUDE.md security rule: internal failure detail must never reach
        // the renderer. The `Internal` variant carries no payload, so the
        // serialised JSON only ever exposes its kind tag.
        let err = internal("rusqlite: table 'pull_requests' has no column named secret");
        let serialised = serde_json::to_string(&err).expect("serialise");
        assert_eq!(serialised, r#"{"kind":"internal"}"#);
        assert!(!serialised.contains("rusqlite"));
        assert!(!serialised.contains("secret"));
    }

    #[test]
    fn not_found_variant_serialises_to_kind_only() {
        let err = DashboardCommandError::NotFound;
        let serialised = serde_json::to_string(&err).expect("serialise");
        assert_eq!(serialised, r#"{"kind":"not_found"}"#);
    }

    fn seed_account(conn: &Connection, id: i64, host: &str, login: &str) {
        conn.execute(
            "INSERT OR IGNORE INTO accounts (id, label, host, login, created_at)
                VALUES (?1, ?2, ?3, ?4, 0)",
            params![id, login, host, login],
        )
        .unwrap();
    }

    fn seed_repo(conn: &Connection, repo_id: i64, account_id: i64, owner: &str, name: &str) {
        conn.execute(
            "INSERT OR IGNORE INTO repos (id, account_id, owner, name, visibility)
                VALUES (?1, ?2, ?3, ?4, 'public')",
            params![repo_id, account_id, owner, name],
        )
        .unwrap();
    }

    fn seed_pr_only(conn: &Connection, pr_id: i64, repo_id: i64, number: i64) {
        conn.execute(
            "INSERT OR IGNORE INTO pull_requests
                (id, repo_id, number, title, state, is_draft, author_login,
                 created_at, updated_at, base_ref, head_ref)
                VALUES (?1, ?2, ?3, 't', 'open', 0, 'bob', 0, 0, 'main', 'feat')",
            params![pr_id, repo_id, number],
        )
        .unwrap();
    }

    fn seed_relation_for(
        conn: &Connection,
        account_id: i64,
        pr_id: i64,
        is_authored: i64,
        is_review_requested: i64,
        is_involved: i64,
        archived_at: Option<i64>,
    ) {
        conn.execute(
            "INSERT INTO pull_request_viewer_relations
                (account_id, pull_request_id, is_authored, is_review_requested,
                 is_involved, relation_observed_at, archived_at)
                VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
            params![
                account_id,
                pr_id,
                is_authored,
                is_review_requested,
                is_involved,
                archived_at
            ],
        )
        .unwrap();
    }

    #[test]
    fn pr_lookup_resolves_known_coordinates_with_relation_view() {
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_relation_for(&conn, 1, 100, 1, 0, 0, None);

        let m = resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, None)
            .expect("resolved");

        assert_eq!(m.account_id, 1);
        assert_eq!(m.pull_request_id, 100);
        assert_eq!(m.number, 42);
        assert_eq!(m.owner, "owner");
        assert_eq!(m.name, "web");
        assert_eq!(m.view, "authored");
    }

    #[test]
    fn pr_lookup_case_insensitive_on_owner_and_repo() {
        // GitHub URLs are case-insensitive; an external link with mixed case
        // shouldn't miss because the cached row's owner / name is lowercased.
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_repo(&conn, 10, 1, "Owner", "Web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_relation_for(&conn, 1, 100, 1, 0, 0, None);

        let m = resolve_pr_by_coordinates(&conn, "github.com", "OWNER", "web", 42, None)
            .expect("resolved");

        assert_eq!(m.account_id, 1);
        assert_eq!(m.pull_request_id, 100);
    }

    #[test]
    fn pr_lookup_picks_account_with_relation_over_one_without() {
        // Two accounts have the same repo cached; only account 2 holds a
        // viewer-relation. The deep-link should land on the relation-bearing
        // account so the drawer opens in the user's matching view.
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_account(&conn, 2, "github.com", "bob");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_repo(&conn, 20, 2, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_pr_only(&conn, 200, 20, 42);
        seed_relation_for(&conn, 2, 200, 0, 1, 0, None);

        let m = resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, None)
            .expect("resolved");

        assert_eq!(m.account_id, 2);
        assert_eq!(m.pull_request_id, 200);
        assert_eq!(m.view, "assigned");
    }

    #[test]
    fn pr_lookup_finds_the_account_a_shared_pull_request_concerns() {
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_account(&conn, 2, "github.com", "bob");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_repo(&conn, 20, 2, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_relation_for(&conn, 2, 100, 0, 1, 0, None);

        let m = resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, None)
            .expect("resolved");

        assert_eq!((m.account_id, m.view), (2, "assigned"));
    }

    #[test]
    fn pr_lookup_returns_no_rows_when_host_does_not_match() {
        // Account is on github.com; the deep-link names a GHES host. The
        // composable's caller handles `NotFound` by falling back to the
        // browser via `tauri-plugin-opener`.
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_relation_for(&conn, 1, 100, 1, 0, 0, None);

        let err = resolve_pr_by_coordinates(&conn, "ghes.example.com", "owner", "web", 42, None)
            .unwrap_err();

        assert!(matches!(err, rusqlite::Error::QueryReturnedNoRows));
    }

    #[test]
    fn pr_lookup_returns_no_rows_for_untracked_pr() {
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_repo(&conn, 10, 1, "owner", "web");
        // No PR row seeded.

        let err =
            resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, None).unwrap_err();

        assert!(matches!(err, rusqlite::Error::QueryReturnedNoRows));
    }

    #[test]
    fn pr_lookup_routes_archived_relation_to_archive_view() {
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        seed_relation_for(&conn, 1, 100, 1, 0, 0, Some(123));

        let m = resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, None)
            .expect("resolved");

        assert_eq!(m.view, "archive");
    }

    /// A PR in a repository that both accounts have, with a relation for each.
    fn shared_pr(flags: [(i64, i64); 2]) -> Connection {
        let conn = fresh_db();
        seed_account(&conn, 1, "github.com", "alice");
        seed_account(&conn, 2, "github.com", "bob");
        seed_repo(&conn, 10, 1, "owner", "web");
        seed_pr_only(&conn, 100, 10, 42);
        for (account_id, (is_authored, is_review_requested)) in (1..).zip(flags) {
            seed_relation_for(
                &conn,
                account_id,
                100,
                is_authored,
                is_review_requested,
                0,
                None,
            );
        }
        conn
    }

    fn mark_gone(conn: &Connection, account_id: i64) {
        conn.execute(
            "UPDATE pull_request_viewer_relations
                SET is_authored = 0, is_review_requested = 0, gone_at = 1
              WHERE account_id = ?1",
            params![account_id],
        )
        .unwrap();
    }

    #[test]
    fn pr_lookup_prefers_the_account_that_was_asked_for() {
        const AUTHORED: (i64, i64) = (1, 0);
        const ASSIGNED: (i64, i64) = (0, 1);
        const TRACKED: (i64, i64) = (0, 0);
        for (flags, asked_for, expected) in [
            ([AUTHORED, ASSIGNED], None, (1, "authored")),
            ([AUTHORED, ASSIGNED], Some(2), (2, "assigned")),
            ([TRACKED, ASSIGNED], None, (2, "assigned")),
            ([TRACKED, ASSIGNED], Some(1), (1, "tracked")),
        ] {
            let conn = shared_pr(flags);

            let m = resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, asked_for)
                .expect("resolved");

            assert_eq!((m.account_id, m.view), expected, "asked for {asked_for:?}");
        }
    }

    #[test]
    fn pr_lookup_only_finds_a_pull_request_that_is_gone_in_the_archive() {
        let conn = shared_pr([(1, 0), (0, 1)]);
        let look_up =
            || resolve_pr_by_coordinates(&conn, "github.com", "owner", "web", 42, Some(2));
        mark_gone(&conn, 2);
        let m = look_up().expect("resolved");
        assert_eq!((m.account_id, m.view), (1, "authored"));

        mark_gone(&conn, 1);
        assert!(matches!(
            look_up(),
            Err(rusqlite::Error::QueryReturnedNoRows)
        ));

        conn.execute_batch(
            "UPDATE pull_request_viewer_relations SET archived_at = 1 WHERE account_id = 2",
        )
        .unwrap();
        let m = look_up().expect("resolved");
        assert_eq!((m.account_id, m.view), (2, "archive"));
    }
}
