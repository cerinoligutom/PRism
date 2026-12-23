//! PR discovery via the GitHub Search API (ADR 0009).
//!
//! The first phase of every sync cycle. Three searches (authored, review
//! requested, involves) say which open pull requests concern the account. They
//! all run before anything is stored, so a search that fails changes nothing.
//!
//! A pull request that the searches no longer return is left alone here. The
//! rest of the cycle looks it up to find out what became of it (ADR 0035).

use std::collections::BTreeMap;

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde_json::json;
use thiserror::Error;

use crate::conversation::writer::upsert_user_avatar;
use crate::db::DbHandle;
use crate::github::graphql::{DiscoveryData, DiscoveryPullRequest, DISCOVERY_QUERY};
use crate::github::{AccountId, GitHubClient, GitHubError, RepoNode, RepoOwner};

/// Max search-result pages walked per query. 4 pages * 50 nodes = 200 results
/// per relation flag, matching the contract in `docs/contracts/dashboard-data.md`.
/// The 50-per-page count is hard-coded in the `DISCOVERY_QUERY` string itself.
pub const MAX_DISCOVERY_PAGES: usize = 4;

/// Errors surfaced by the discovery phase. Split so the worker can route
/// `GitHub` variants by the underlying HTTP status (Unauthorized / RateLimited)
/// while local persistence failures fall through to a generic `Failed` outcome.
#[derive(Debug, Error)]
pub enum DiscoveryError {
    #[error(transparent)]
    GitHub(#[from] GitHubError),
    #[error("discovery persistence: {0}")]
    Db(#[from] rusqlite::Error),
}

/// Which relation a discovery query populates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoveryRelation {
    Authored,
    ReviewRequested,
    Involves,
}

impl DiscoveryRelation {
    /// Search-API qualifier for this relation. `@me` resolves on the server.
    pub fn query_string(self) -> &'static str {
        match self {
            Self::Authored => "is:pr is:open author:@me sort:updated",
            Self::ReviewRequested => "is:pr is:open review-requested:@me sort:updated",
            Self::Involves => "is:pr is:open involves:@me sort:updated",
        }
    }
}

/// An open pull request that a search returned, or the listing of a tracked
/// repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredPr {
    pub pull_request_id: i64,
    /// GitHub's GraphQL id.
    pub node_id: String,
}

/// One flag per search, in the shape of `pull_request_viewer_relations`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Relations {
    authored: bool,
    review_requested: bool,
    involved: bool,
}

impl Relations {
    fn add(&mut self, relation: DiscoveryRelation) {
        match relation {
            DiscoveryRelation::Authored => self.authored = true,
            DiscoveryRelation::ReviewRequested => self.review_requested = true,
            DiscoveryRelation::Involves => self.involved = true,
        }
    }
}

/// What the searches returned: every pull request once, with the searches that
/// matched it.
#[derive(Debug, Default)]
struct Matches {
    pulls: BTreeMap<i64, (DiscoveryPullRequest, Relations)>,
    /// The searches that had more results than [`MAX_DISCOVERY_PAGES`].
    cut_short: Relations,
}

/// Search for the account's open pull requests and store them.
pub async fn discover_account(
    db: &DbHandle,
    client: &GitHubClient,
    account_id: AccountId,
) -> Result<Vec<DiscoveredPr>, DiscoveryError> {
    let mut matches = Matches::default();
    for relation in [
        DiscoveryRelation::Authored,
        DiscoveryRelation::ReviewRequested,
        DiscoveryRelation::Involves,
    ] {
        search(client, relation, &mut matches).await?;
    }

    {
        let mut conn = crate::db::lock_db(db)?;
        let tx = conn.transaction()?;
        store(&tx, account_id as i64, &matches)?;
        tx.commit()?;
    }

    let discovered = matches.pulls.into_iter().map(|(id, (pr, _))| DiscoveredPr {
        pull_request_id: id,
        node_id: pr.id,
    });
    Ok(discovered.collect())
}

async fn search(
    client: &GitHubClient,
    relation: DiscoveryRelation,
    matches: &mut Matches,
) -> Result<(), GitHubError> {
    let mut cursor: Option<String> = None;
    for _ in 0..MAX_DISCOVERY_PAGES {
        let vars = json!({ "q": relation.query_string(), "after": cursor });
        let data: DiscoveryData = client.graphql(DISCOVERY_QUERY, vars).await?;
        for pr in data.search.pull_requests() {
            let (_, relations) = matches
                .pulls
                .entry(pr.database_id)
                .or_insert_with(|| (pr.clone(), Relations::default()));
            relations.add(relation);
        }
        let page = data.search.page_info;
        if !page.has_next_page || page.end_cursor.is_none() {
            return Ok(());
        }
        cursor = page.end_cursor;
    }
    matches.cut_short.add(relation);
    tracing::warn!(?relation, "discovery: more results than PRism reads");
    Ok(())
}

fn store(tx: &Transaction<'_>, account_id: i64, matches: &Matches) -> rusqlite::Result<()> {
    for (pr, relations) in matches.pulls.values() {
        store_pull_request(tx, account_id, pr)?;
        upsert_viewer_relation(
            tx,
            account_id,
            pr.database_id,
            *relations,
            matches.cut_short,
        )?;
    }
    Ok(())
}

/// Store what a search or listing says about a pull request, and its repository.
pub(super) fn store_pull_request(
    tx: &Transaction<'_>,
    account_id: i64,
    pr: &DiscoveryPullRequest,
) -> rusqlite::Result<()> {
    let repo_id = upsert_repo(tx, account_id, pr)?;
    upsert_pull_request(tx, repo_id, pr)
}

/// Store the repository for this account, and return the row that `pr` belongs
/// to. Accounts that share a repository have a row each, so a pull request
/// stays in the one it's in for as long as that has the right name.
fn upsert_repo(
    conn: &Connection,
    account_id: i64,
    pr: &DiscoveryPullRequest,
) -> rusqlite::Result<i64> {
    let repo = RepoNode {
        id: pr.repository.database_id,
        name: pr.repository.name.clone(),
        owner: RepoOwner {
            login: pr.repository.owner.login.clone(),
        },
        visibility: pr.repository.visibility().into(),
    };
    let own = crate::repos::store::upsert(conn, account_id, &repo)?;
    let current = conn
        .query_row(
            "SELECT r.id
               FROM pull_requests pr
               JOIN repos r ON r.id = pr.repo_id
              WHERE pr.id = ?1 AND r.owner = ?2 AND r.name = ?3",
            params![pr.database_id, repo.owner.login, repo.name],
            |row| row.get(0),
        )
        .optional()?;
    Ok(current.unwrap_or(own))
}

fn upsert_pull_request(
    tx: &Transaction<'_>,
    repo_id: i64,
    pr: &DiscoveryPullRequest,
) -> rusqlite::Result<()> {
    let state = pr.state.to_lowercase();
    let author = pr.author.as_ref().map(|a| a.login.as_str()).unwrap_or("");
    let created = rfc3339_to_unix(&pr.created_at).unwrap_or(0);
    let updated = rfc3339_to_unix(&pr.updated_at).unwrap_or(0);

    if state == "open" {
        unarchive_if_reopened(tx, pr.database_id)?;
    }
    // Removing an account can move a pull request to the row of another
    // repository with the same name, where it may hold this number.
    tx.execute(
        "DELETE FROM pull_requests WHERE repo_id = ?1 AND number = ?2 AND id <> ?3",
        params![repo_id, pr.number, pr.database_id],
    )?;
    tx.execute(
        "INSERT INTO pull_requests
            (id, repo_id, number, title, state, is_draft, author_login,
             created_at, updated_at, base_ref, head_ref)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
            repo_id = excluded.repo_id,
            title = excluded.title,
            state = excluded.state,
            is_draft = excluded.is_draft,
            author_login = excluded.author_login,
            updated_at = excluded.updated_at,
            base_ref = excluded.base_ref,
            head_ref = excluded.head_ref",
        params![
            pr.database_id,
            repo_id,
            pr.number,
            pr.title,
            state,
            pr.is_draft as i64,
            author,
            created,
            updated,
            pr.base_ref_name,
            pr.head_ref_name,
        ],
    )?;

    // Users cache (ADR 0013). Discovery is the only place where a PR's author
    // first lands, so the avatar URL we surface here primes the cache before
    // the per-PR enrichment cycle runs.
    if let Some(actor) = pr.author.as_ref() {
        upsert_user_avatar(tx, &actor.login, actor.avatar_url.as_deref(), updated)?;
    }
    Ok(())
}

/// Take a pull request that was closed and is open again out of the archive,
/// unless the user archived it while it was open.
fn unarchive_if_reopened(tx: &Transaction<'_>, pr_id: i64) -> rusqlite::Result<()> {
    tx.execute(
        "UPDATE pull_request_viewer_relations
            SET archived_at = NULL
          WHERE pull_request_id = ?1
            AND archived_at > (SELECT updated_at FROM pull_requests
                                WHERE id = ?1 AND state <> 'open')",
        params![pr_id],
    )?;
    Ok(())
}

/// Set the flags to what the searches say now, and leave what the user has read
/// or archived alone, also where the pull request had stopped concerning the
/// account in between. A search that was cut short says nothing about the pull
/// requests it left out, so its flag stays on where it was.
fn upsert_viewer_relation(
    tx: &Transaction<'_>,
    account_id: i64,
    pr_id: i64,
    now: Relations,
    cut_short: Relations,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO pull_request_viewer_relations
            (account_id, pull_request_id, is_authored, is_review_requested,
             is_involved, relation_observed_at)
            VALUES (?1, ?2, ?3, ?4, ?5, unixepoch())
         ON CONFLICT(account_id, pull_request_id) DO UPDATE SET
            is_authored = excluded.is_authored | (is_authored & ?6),
            is_review_requested = excluded.is_review_requested
                                  | (is_review_requested & ?7),
            is_involved = excluded.is_involved | (is_involved & ?8),
            relation_observed_at = excluded.relation_observed_at,
            gone_at = NULL",
        params![
            account_id,
            pr_id,
            now.authored,
            now.review_requested,
            now.involved,
            cut_short.authored,
            cut_short.review_requested,
            cut_short.involved,
        ],
    )?;
    Ok(())
}

fn rfc3339_to_unix(s: &str) -> Option<i64> {
    use time::format_description::well_known::Rfc3339;
    use time::OffsetDateTime;
    OffsetDateTime::parse(s, &Rfc3339)
        .ok()
        .map(|t| t.unix_timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::graphql::{Actor, DiscoveryRepository};

    /// Alice (account 1) and Bob (account 2), with nothing discovered yet.
    fn fresh_conn() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate::run(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (id, label, host, login, created_at)
                VALUES (1, 'a', 'github.com', 'alice', 0),
                       (2, 'b', 'github.com', 'bob', 0);",
        )
        .unwrap();
        conn
    }

    /// Pull request 1007, number 7 in `owner/repo`.
    fn make_pr() -> DiscoveryPullRequest {
        DiscoveryPullRequest {
            id: "PR_1007".into(),
            database_id: 1007,
            number: 7,
            title: "Title".into(),
            url: "https://github.com/owner/repo/pull/7".into(),
            state: "OPEN".into(),
            is_draft: false,
            created_at: "2026-05-18T10:00:00Z".into(),
            updated_at: "2026-05-19T10:00:00Z".into(),
            author: Some(Actor::new("alice")),
            base_ref_name: "main".into(),
            head_ref_name: "feat/x".into(),
            repository: DiscoveryRepository {
                database_id: 50,
                owner: Actor::new("owner"),
                name: "repo".into(),
                is_private: false,
            },
        }
    }

    const NONE: Relations = Relations {
        authored: false,
        review_requested: false,
        involved: false,
    };

    /// Store `pr` as if `relations` had matched it.
    fn discover(
        conn: &mut Connection,
        account_id: i64,
        pr: &DiscoveryPullRequest,
        relations: Relations,
        cut_short: Relations,
    ) {
        let matches = Matches {
            pulls: BTreeMap::from([(pr.database_id, (pr.clone(), relations))]),
            cut_short,
        };
        let tx = conn.transaction().unwrap();
        store(&tx, account_id, &matches).unwrap();
        tx.commit().unwrap();
    }

    fn stored_relations(conn: &Connection, account_id: i64) -> Relations {
        conn.query_row(
            "SELECT is_authored, is_review_requested, is_involved
               FROM pull_request_viewer_relations
              WHERE account_id = ?1 AND pull_request_id = 1007",
            params![account_id],
            |row| {
                Ok(Relations {
                    authored: row.get(0)?,
                    review_requested: row.get(1)?,
                    involved: row.get(2)?,
                })
            },
        )
        .unwrap()
    }

    #[test]
    fn discovery_relation_query_string_uses_at_me_qualifier() {
        assert!(DiscoveryRelation::Authored
            .query_string()
            .contains("author:@me"));
        assert!(DiscoveryRelation::ReviewRequested
            .query_string()
            .contains("review-requested:@me"));
        assert!(DiscoveryRelation::Involves
            .query_string()
            .contains("involves:@me"));
    }

    #[test]
    fn store_writes_the_columns_the_search_returns() {
        let mut conn = fresh_conn();
        discover(&mut conn, 1, &make_pr(), NONE, NONE);

        let row: (i64, String, String, String, String) = conn
            .query_row(
                "SELECT number, title, state, base_ref, head_ref
                   FROM pull_requests WHERE id = 1007",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
        assert_eq!(
            row,
            (
                7,
                "Title".into(),
                "open".into(),
                "main".into(),
                "feat/x".into()
            )
        );
    }

    #[test]
    fn a_flag_only_outlives_a_search_that_was_cut_short() {
        let everything = Relations {
            authored: true,
            review_requested: true,
            involved: true,
        };
        let involved = Relations {
            involved: true,
            ..NONE
        };
        let mut conn = fresh_conn();
        discover(&mut conn, 1, &make_pr(), everything, NONE);

        let review_requests_cut_short = Relations {
            review_requested: true,
            ..NONE
        };
        discover(
            &mut conn,
            1,
            &make_pr(),
            involved,
            review_requests_cut_short,
        );

        let expected = Relations {
            authored: false,
            ..everything
        };
        assert_eq!(stored_relations(&conn, 1), expected);
    }

    #[test]
    fn discovery_keeps_what_the_user_has_read_or_archived() {
        let mut conn = fresh_conn();
        discover(&mut conn, 1, &make_pr(), NONE, NONE);
        conn.execute_batch(
            "UPDATE pull_request_viewer_relations
                SET read_at = 1500, read_pr_updated_at = 1400, needs_attention = 1,
                    archived_at = 1600",
        )
        .unwrap();

        discover(&mut conn, 1, &make_pr(), NONE, NONE);

        let kept: (i64, i64, bool, i64) = conn
            .query_row(
                "SELECT read_at, read_pr_updated_at, needs_attention, archived_at
                   FROM pull_request_viewer_relations",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!(kept, (1500, 1400, true, 1600));
    }

    #[test]
    fn a_shared_pull_request_stays_with_one_account_until_its_repository_is_renamed() {
        let owner_of_the_row = |conn: &Connection| -> i64 {
            conn.query_row(
                "SELECT r.account_id FROM pull_requests pr JOIN repos r ON r.id = pr.repo_id",
                [],
                |r| r.get(0),
            )
            .unwrap()
        };
        let mut conn = fresh_conn();
        discover(&mut conn, 1, &make_pr(), NONE, NONE);

        discover(&mut conn, 2, &make_pr(), NONE, NONE);
        assert_eq!(owner_of_the_row(&conn), 1);

        let mut renamed = make_pr();
        renamed.repository.name = "new-name".into();
        discover(&mut conn, 2, &renamed, NONE, NONE);
        assert_eq!(owner_of_the_row(&conn), 2);
    }
}
