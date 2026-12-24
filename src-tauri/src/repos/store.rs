//! SQL helpers for the `repos` table.
//!
//! The `repos.is_tracked` flag drives the Tracked view (M2 dashboard). The
//! upsert preserves it across refreshes — re-discovering a repo from GitHub
//! must never reset the user's opt-in state.

use rusqlite::{params, Connection, OptionalExtension};

use crate::github::rest::RepoNode;
use crate::repos::types::RepoSummary;

/// Read every `repos` row for an account, ordered for stable display.
pub fn list_for_account(
    conn: &Connection,
    account_id: i64,
) -> Result<Vec<RepoSummary>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, account_id, owner, name, visibility, is_tracked
         FROM repos
         WHERE account_id = ?1
         ORDER BY owner COLLATE NOCASE, name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map(params![account_id], row_to_summary)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Flip the `is_tracked` flag for one repo. Returns the account it belongs to,
/// or `None` if the id is stale.
pub fn set_tracked(
    conn: &Connection,
    repo_id: i64,
    tracked: bool,
) -> Result<Option<i64>, rusqlite::Error> {
    conn.query_row(
        "UPDATE repos SET is_tracked = ?1 WHERE id = ?2 RETURNING account_id",
        params![tracked as i64, repo_id],
        |row| row.get(0),
    )
    .optional()
}

/// Upsert a batch of repos for an account, preserving each repo's existing
/// `is_tracked` flag.
///
/// Two accounts pointing at the same GitHub repo each get their own row, so
/// they own their opt-in state independently.
///
/// Returns the resulting summaries (ordered the same as `list_for_account`)
/// so the caller can return the post-write state without a second query.
pub fn upsert_for_account(
    conn: &mut Connection,
    account_id: i64,
    repos: &[RepoNode],
) -> Result<Vec<RepoSummary>, rusqlite::Error> {
    let tx = conn.transaction()?;
    for repo in repos {
        upsert(&tx, account_id, repo)?;
    }
    tx.commit()?;
    list_for_account(conn, account_id)
}

/// Store one repo for an account and return its local id.
///
/// GitHub's id decides which row a repo is, so a renamed or transferred repo
/// keeps its row, and one that was deleted and created again gets a new one. A
/// row that has no GitHub id yet is recognised by its name.
pub(crate) fn upsert(
    conn: &Connection,
    account_id: i64,
    repo: &RepoNode,
) -> Result<i64, rusqlite::Error> {
    let owner = &repo.owner.login;
    let known: Option<i64> = conn
        .query_row(
            "SELECT id FROM repos
              WHERE account_id = ?1
                AND (github_id = ?2
                     OR (github_id IS NULL AND owner = ?3 AND name = ?4))
              ORDER BY github_id = ?2 DESC
              LIMIT 1",
            params![account_id, repo.id, owner, repo.name],
            |row| row.get(0),
        )
        .optional()?;
    // Another row can still have the name, if its repo was renamed or deleted.
    // GitHub hasn't said which, so that one keeps all it has under a name that
    // no repo can have, until GitHub returns it under its new one.
    conn.execute(
        "UPDATE repos
            SET name = name || ' (old ' || id || ')'
          WHERE account_id = ?1 AND owner = ?2 AND name = ?3 AND id IS NOT ?4",
        params![account_id, owner, repo.name, known],
    )?;
    let Some(id) = known else {
        return conn.query_row(
            "INSERT INTO repos (account_id, github_id, owner, name, visibility)
                 VALUES (?1, ?2, ?3, ?4, ?5)
              RETURNING id",
            params![account_id, repo.id, owner, repo.name, repo.visibility],
            |row| row.get(0),
        );
    };
    conn.execute(
        "UPDATE repos
            SET github_id = ?2, owner = ?3, name = ?4, visibility = ?5
          WHERE id = ?1",
        params![id, repo.id, owner, repo.name, repo.visibility],
    )?;
    Ok(id)
}

fn row_to_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<RepoSummary> {
    Ok(RepoSummary {
        id: row.get(0)?,
        account_id: row.get(1)?,
        owner: row.get(2)?,
        name: row.get(3)?,
        visibility: row.get(4)?,
        is_tracked: row.get::<_, i64>(5)? != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::db::migrate;
    use crate::github::rest::RepoOwner;

    fn fresh_conn() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate::run(&mut conn).unwrap();
        // Seed an account so the foreign key holds.
        conn.execute(
            "INSERT INTO accounts (id, label, host, login, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![1, "Work", "github.com", "ada", 0i64],
        )
        .unwrap();
        conn
    }

    fn repo_node(id: i64, owner: &str, name: &str, visibility: &str) -> RepoNode {
        RepoNode {
            id,
            name: name.into(),
            owner: RepoOwner {
                login: owner.into(),
            },
            visibility: visibility.into(),
        }
    }

    #[test]
    fn upsert_inserts_new_repo() {
        let mut conn = fresh_conn();
        let inserted = upsert_for_account(
            &mut conn,
            1,
            &[repo_node(100, "sitemate", "web", "private")],
        )
        .unwrap();

        assert_eq!(inserted.len(), 1);
        assert_eq!(inserted[0].owner, "sitemate");
        assert_eq!(inserted[0].name, "web");
        assert_eq!(inserted[0].visibility, "private");
        assert!(!inserted[0].is_tracked);
    }

    #[test]
    fn upsert_preserves_is_tracked_across_refreshes() {
        // Discovering a repo a second time must never reset the user's opt-in.
        let mut conn = fresh_conn();
        let inserted = upsert_for_account(
            &mut conn,
            1,
            &[repo_node(100, "sitemate", "web", "private")],
        )
        .unwrap();
        let local_id = inserted[0].id;
        let account_id = set_tracked(&conn, local_id, true).unwrap();
        assert_eq!(account_id, Some(1));

        // Same repo, slightly different visibility (e.g. user made it public).
        let after =
            upsert_for_account(&mut conn, 1, &[repo_node(100, "sitemate", "web", "public")])
                .unwrap();
        assert_eq!(after.len(), 1);
        assert!(after[0].is_tracked, "tracked flag must survive");
        assert_eq!(after[0].visibility, "public");
        assert_eq!(after[0].id, local_id, "local repo id must be stable");
    }

    #[test]
    fn upsert_follows_a_rename_even_onto_a_name_that_was_taken() {
        let mut conn = fresh_conn();
        let before = upsert_for_account(
            &mut conn,
            1,
            &[
                repo_node(1, "ada", "old", "public"),
                repo_node(2, "ada", "new", "public"),
            ],
        )
        .unwrap();
        let id_of = |name: &str| before.iter().find(|r| r.name == name).unwrap().id;
        let (renamed_id, other_id) = (id_of("old"), id_of("new"));

        let after =
            upsert_for_account(&mut conn, 1, &[repo_node(1, "ada", "new", "public")]).unwrap();

        // The other one's new name isn't known yet, and it may be gone.
        let placeholder = format!("new (old {other_id})");
        let rows: Vec<(i64, &str)> = after.iter().map(|r| (r.id, r.name.as_str())).collect();
        assert_eq!(
            rows,
            vec![(renamed_id, "new"), (other_id, placeholder.as_str())]
        );
    }

    #[test]
    fn upsert_recognises_a_row_from_before_github_ids_were_stored() {
        let mut conn = fresh_conn();
        conn.execute(
            "INSERT INTO repos (id, account_id, owner, name, visibility, is_tracked)
                 VALUES (7, 1, 'ada', 'alpha', 'public', 1)",
            [],
        )
        .unwrap();

        let after =
            upsert_for_account(&mut conn, 1, &[repo_node(100, "ada", "alpha", "public")]).unwrap();

        assert_eq!(after.len(), 1);
        assert_eq!((after[0].id, after[0].is_tracked), (7, true));
    }

    #[test]
    fn upsert_does_not_delete_repos_missing_from_the_payload() {
        // A repo that disappears from GitHub's response must stay in the DB
        // for now: the user may still want to opt it out of the Tracked view
        // explicitly. Pruning is a separate (out-of-scope) concern.
        let mut conn = fresh_conn();
        upsert_for_account(
            &mut conn,
            1,
            &[
                repo_node(1, "ada", "alpha", "public"),
                repo_node(2, "ada", "beta", "public"),
            ],
        )
        .unwrap();
        let after =
            upsert_for_account(&mut conn, 1, &[repo_node(1, "ada", "alpha", "public")]).unwrap();
        assert_eq!(after.len(), 2, "beta must still be present");
    }

    #[test]
    fn list_for_account_orders_by_owner_then_name() {
        let mut conn = fresh_conn();
        upsert_for_account(
            &mut conn,
            1,
            &[
                repo_node(3, "zoe", "alpha", "public"),
                repo_node(1, "ada", "beta", "public"),
                repo_node(2, "ada", "alpha", "public"),
            ],
        )
        .unwrap();
        let list = list_for_account(&conn, 1).unwrap();
        let names: Vec<(&str, &str)> = list
            .iter()
            .map(|r| (r.owner.as_str(), r.name.as_str()))
            .collect();
        assert_eq!(
            names,
            vec![("ada", "alpha"), ("ada", "beta"), ("zoe", "alpha")]
        );
    }

    #[test]
    fn set_tracked_returns_none_for_unknown_repo() {
        let conn = fresh_conn();
        assert_eq!(set_tracked(&conn, 999, true).unwrap(), None);
    }

    #[test]
    fn upsert_handles_empty_input() {
        let mut conn = fresh_conn();
        let got = upsert_for_account(&mut conn, 1, &[]).unwrap();
        assert!(got.is_empty());
    }

    #[test]
    fn list_for_account_returns_empty_when_no_repos() {
        let conn = fresh_conn();
        let got = list_for_account(&conn, 1).unwrap();
        assert!(got.is_empty());
    }

    #[test]
    fn list_for_account_filters_by_account_id() {
        let mut conn = fresh_conn();
        // Add a second account so we can prove the filter works.
        conn.execute(
            "INSERT INTO accounts (id, label, host, login, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![2, "Personal", "github.com", "bob", 0i64],
        )
        .unwrap();
        upsert_for_account(&mut conn, 1, &[repo_node(10, "ada", "alpha", "public")]).unwrap();
        upsert_for_account(&mut conn, 2, &[repo_node(20, "bob", "beta", "public")]).unwrap();

        let one = list_for_account(&conn, 1).unwrap();
        let two = list_for_account(&conn, 2).unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].owner, "ada");
        assert_eq!(one[0].name, "alpha");
        assert_eq!(two.len(), 1);
        assert_eq!(two[0].owner, "bob");
        assert_eq!(two[0].name, "beta");
    }

    #[test]
    fn two_accounts_sharing_one_github_repo_get_independent_rows() {
        // Multi-account scenario: account A and account B both have access to
        // the same GitHub repo. They must own their `is_tracked` flag
        // independently — opting in from A must not toggle B.
        let mut conn = fresh_conn();
        conn.execute(
            "INSERT INTO accounts (id, label, host, login, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![2, "Personal", "github.com", "bob", 0i64],
        )
        .unwrap();
        let a =
            upsert_for_account(&mut conn, 1, &[repo_node(42, "shared", "repo", "public")]).unwrap();
        let b =
            upsert_for_account(&mut conn, 2, &[repo_node(42, "shared", "repo", "public")]).unwrap();
        assert_ne!(a[0].id, b[0].id, "each account must own a distinct row");

        set_tracked(&conn, a[0].id, true).unwrap();
        let a_after = list_for_account(&conn, 1).unwrap();
        let b_after = list_for_account(&conn, 2).unwrap();
        assert!(a_after[0].is_tracked);
        assert!(!b_after[0].is_tracked);
    }
}
