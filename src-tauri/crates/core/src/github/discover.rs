//! Finding the open pull requests that concern an account.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::queries;
use crate::github::timestamps;
use crate::github::wire::{
    self, DiscoverData, RepositoriesData, RepositoryNode, RepositoryRef, SearchConnection,
    SearchNode, SearchPageData,
};
use crate::model::{Found, Person, Timestamp};

const MAX_SEARCH_PAGES: usize = 5;
const MAX_REPOSITORIES_PER_REQUEST: usize = 10;

const AUTHORED_QUERY: &str = "is:pr state:open archived:false author:@me sort:updated-desc";
const ASKED_QUERY: &str =
    "is:pr state:open archived:false user-review-requested:@me sort:updated-desc";
const TEAM_QUERY: &str =
    "is:pr state:open archived:false team-review-requested-user:@me sort:updated-desc";
const INVOLVED_QUERY: &str = "is:pr state:open archived:false involves:@me sort:updated-desc";
const REVIEWED_QUERY: &str = "is:pr state:open archived:false reviewed-by:@me sort:updated-desc";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    /// The account this answer was fetched for.
    pub viewer: Person,
    /// Each pull request once.
    pub pull_requests: Vec<Discovered>,
    /// False when a search had more results than PRism reads.
    pub is_complete: bool,
    /// Tracked repositories GitHub wouldn't show, as `acme/web`.
    pub unreadable: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovered {
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub updated_at: Timestamp,
    pub found: Found,
}

struct SearchOutcome {
    hits: Vec<Discovered>,
    is_complete: bool,
}

impl GitHubClient {
    /// Finds the open pull requests that involve this account or are in a
    /// tracked repository.
    pub async fn discover(&self, tracked: &[(String, String)]) -> Result<Discovery, GitHubError> {
        let (searches, repositories) =
            tokio::join!(self.search_discovery(), self.tracked_discovery(tracked));
        let (viewer, search_hits, is_complete) = searches?;
        let (tracked_hits, unreadable) = repositories?;
        let mut by_id = BTreeMap::new();
        for hit in search_hits.into_iter().chain(tracked_hits) {
            merge_hit(&mut by_id, hit);
        }
        Ok(Discovery {
            viewer,
            pull_requests: by_id.into_values().collect(),
            is_complete,
            unreadable,
        })
    }

    async fn search_discovery(&self) -> Result<(Person, Vec<Discovered>, bool), GitHubError> {
        let data: DiscoverData = self.post_graphql(queries::DISCOVER, json!({})).await?;
        let viewer = map_viewer(data.viewer.as_ref(), &self.account().login);
        let involved = Found {
            involved: true,
            ..Found::default()
        };
        let (authored, asked, team, involved_search, reviewed) = tokio::join!(
            self.finish_search(data.authored, AUTHORED_QUERY, involved),
            self.finish_search(data.asked, ASKED_QUERY, involved),
            self.finish_search(
                data.team,
                TEAM_QUERY,
                Found {
                    team_review: true,
                    ..Found::default()
                }
            ),
            self.finish_search(data.involved, INVOLVED_QUERY, involved),
            self.finish_search(data.reviewed, REVIEWED_QUERY, involved),
        );
        let outcomes = [authored?, asked?, team?, involved_search?, reviewed?];
        let mut hits = Vec::new();
        let mut is_complete = true;
        for outcome in outcomes {
            hits.extend(outcome.hits);
            is_complete &= outcome.is_complete;
        }
        Ok((viewer, hits, is_complete))
    }

    async fn finish_search(
        &self,
        first: Option<SearchConnection>,
        query: &'static str,
        found: Found,
    ) -> Result<SearchOutcome, GitHubError> {
        let first = first.unwrap_or_default();
        let mut hits = Vec::new();
        let mut seen = 0usize;
        let mut issue_count = first.issue_count;
        collect_search(&first, found, &mut hits, &mut seen);
        let mut page_info = first.page_info.clone().unwrap_or_default();
        let mut pages = 1usize;
        while pages < MAX_SEARCH_PAGES && page_info.has_next_page {
            let Some(after) = page_info.end_cursor.clone() else {
                break;
            };
            let data: SearchPageData = self
                .post_graphql(
                    queries::SEARCH_PAGE,
                    json!({"query": query, "after": after}),
                )
                .await?;
            let next = data.search.unwrap_or_default();
            collect_search(&next, found, &mut hits, &mut seen);
            if next.issue_count.is_some() {
                issue_count = next.issue_count;
            }
            page_info = next.page_info.unwrap_or_default();
            pages += 1;
        }
        let incomplete =
            page_info.has_next_page || issue_count.is_some_and(|total| total > seen as i64);
        Ok(SearchOutcome {
            hits,
            is_complete: !incomplete,
        })
    }

    async fn tracked_discovery(
        &self,
        tracked: &[(String, String)],
    ) -> Result<(Vec<Discovered>, Vec<String>), GitHubError> {
        let mut hits = Vec::new();
        let mut unreadable = Vec::new();
        for batch in tracked.chunks(MAX_REPOSITORIES_PER_REQUEST) {
            let entries: Vec<_> = batch
                .iter()
                .map(|(owner, name)| (owner.clone(), name.clone(), None))
                .collect();
            let data = self.fetch_repositories(&entries).await?;
            let mut next_pages = Vec::new();
            for (index, (owner, name)) in batch.iter().enumerate() {
                match data.get(&format!("repo{index}")) {
                    Some(Some(repository)) => {
                        let cursor = collect_repository(repository, &mut hits);
                        if let Some(cursor) = cursor {
                            next_pages.push((owner.clone(), name.clone(), cursor));
                        }
                    }
                    _ => unreadable.push(format!("{owner}/{name}")),
                }
            }
            if next_pages.is_empty() {
                continue;
            }
            let entries: Vec<_> = next_pages
                .iter()
                .map(|(owner, name, cursor)| (owner.clone(), name.clone(), Some(cursor.clone())))
                .collect();
            let data = self.fetch_repositories(&entries).await?;
            for (index, (owner, name, _)) in next_pages.iter().enumerate() {
                if let Some(Some(repository)) = data.get(&format!("repo{index}")) {
                    let _ = collect_repository(repository, &mut hits);
                } else if !unreadable.contains(&format!("{owner}/{name}")) {
                    unreadable.push(format!("{owner}/{name}"));
                }
            }
        }
        Ok((hits, unreadable))
    }

    async fn fetch_repositories(
        &self,
        entries: &[(String, String, Option<String>)],
    ) -> Result<RepositoriesData, GitHubError> {
        let mut variables = serde_json::Map::new();
        for index in 0..MAX_REPOSITORIES_PER_REQUEST {
            let Some((owner, name, after)) = entries.get(index).or_else(|| entries.first()) else {
                return Ok(RepositoriesData::new());
            };
            variables.insert(format!("owner{index}"), Value::from(owner.as_str()));
            variables.insert(format!("name{index}"), Value::from(name.as_str()));
            variables.insert(format!("after{index}"), json!(after));
        }
        self.post_graphql(queries::REPOSITORIES, Value::Object(variables))
            .await
    }
}

fn map_viewer(actor: Option<&wire::Actor>, fallback_login: &str) -> Person {
    let Some(actor) = actor else {
        return Person {
            login: fallback_login.to_string(),
            avatar_url: None,
            is_bot: false,
        };
    };
    Person {
        login: actor
            .login
            .clone()
            .filter(|login| !login.is_empty())
            .unwrap_or_else(|| fallback_login.to_string()),
        avatar_url: actor.avatar_url.clone(),
        is_bot: false,
    }
}

fn merge_hit(by_id: &mut BTreeMap<String, Discovered>, hit: Discovered) {
    match by_id.get_mut(&hit.id) {
        Some(existing) => {
            existing.found.involved |= hit.found.involved;
            existing.found.team_review |= hit.found.team_review;
            existing.found.tracked |= hit.found.tracked;
        }
        None => {
            by_id.insert(hit.id.clone(), hit);
        }
    }
}

fn collect_search(
    page: &SearchConnection,
    found: Found,
    hits: &mut Vec<Discovered>,
    seen: &mut usize,
) {
    let nodes = page.nodes.as_deref().unwrap_or(&[]);
    *seen += nodes.len();
    for node in nodes {
        if let Some(hit) = search_node_hit(node.as_ref(), found) {
            hits.push(hit);
        }
    }
}

fn collect_repository(repository: &RepositoryNode, hits: &mut Vec<Discovered>) -> Option<String> {
    let open = repository.pull_requests.as_ref()?;
    let found = Found {
        tracked: true,
        ..Found::default()
    };
    let nodes = open.nodes.as_deref().unwrap_or(&[]);
    hits.extend(
        nodes
            .iter()
            .filter_map(|node| search_node_hit(node.as_ref(), found)),
    );
    open.page_info
        .as_ref()
        .filter(|page_info| page_info.has_next_page)
        .and_then(|page_info| page_info.end_cursor.clone())
}

fn search_node_hit(node: Option<&SearchNode>, found: Found) -> Option<Discovered> {
    let SearchNode::PullRequest {
        id,
        number,
        updated_at,
        repository,
    } = node?
    else {
        return None;
    };
    let id = id.clone()?;
    Some(Discovered {
        id,
        owner: repository_owner(repository.as_ref()),
        repo: repository_name(repository.as_ref()),
        number: number.unwrap_or(0),
        updated_at: timestamps::unix(updated_at.as_deref()),
        found,
    })
}

fn repository_owner(repository: Option<&RepositoryRef>) -> String {
    repository
        .and_then(|repository| repository.owner.as_ref())
        .and_then(|owner| owner.login.clone())
        .unwrap_or_default()
}

fn repository_name(repository: Option<&RepositoryRef>) -> String {
    repository
        .and_then(|repository| repository.name.clone())
        .unwrap_or_default()
}
