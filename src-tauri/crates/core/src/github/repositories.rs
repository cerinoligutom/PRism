//! The repositories an account can see, and the teams it's in.

use serde::Deserialize;
use url::Url;

use crate::github::client::{GitHubClient, parse_next_link};
use crate::github::error::GitHubError;
use crate::model::Repository;

/// GitHub's largest page is 100, so this covers 1000 repositories.
const MAX_PAGES: usize = 10;

#[derive(Deserialize)]
struct RepositoryNode {
    name: String,
    owner: Owner,
    private: bool,
}

#[derive(Deserialize)]
struct Owner {
    login: String,
}

#[derive(Deserialize)]
struct TeamNode {
    slug: String,
    organization: Owner,
}

impl GitHubClient {
    /// Every repository the account owns, works on, or sees through an
    /// organisation. None of them are marked as tracked, which GitHub doesn't
    /// know about.
    pub async fn repositories(&self) -> Result<Vec<Repository>, GitHubError> {
        let repositories: Vec<RepositoryNode> = self
            .all_pages("/user/repos?per_page=100&sort=full_name")
            .await?;
        Ok(repositories
            .into_iter()
            .map(|repository| Repository {
                owner: repository.owner.login,
                name: repository.name,
                is_private: repository.private,
                is_tracked: false,
            })
            .collect())
    }

    /// The teams the account is in, such as `acme/platform`.
    pub async fn teams(&self) -> Result<Vec<String>, GitHubError> {
        let teams: Vec<TeamNode> = self.all_pages("/user/teams?per_page=100").await?;
        Ok(teams
            .into_iter()
            .map(|team| format!("{}/{}", team.organization.login, team.slug))
            .collect())
    }

    async fn all_pages<T: serde::de::DeserializeOwned>(
        &self,
        first: &str,
    ) -> Result<Vec<T>, GitHubError> {
        let mut items = Vec::new();
        let mut path = Some(first.to_string());
        for _ in 0..MAX_PAGES {
            let Some(current) = path else { break };
            let (body, headers) = self.get(&current).await?;
            items.extend(serde_json::from_slice::<Vec<T>>(&body)?);
            path = parse_next_link(&headers).and_then(|next| path_and_query(&next));
        }
        Ok(items)
    }
}

/// GitHub gives the next page as a full address. The client takes a path, so
/// that a token only ever goes to GitHub.
fn path_and_query(address: &str) -> Option<String> {
    let url = Url::parse(address).ok()?;
    Some(match url.query() {
        Some(query) => format!("{}?{query}", url.path()),
        None => url.path().to_string(),
    })
}
