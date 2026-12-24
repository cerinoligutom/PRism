//! Loading the pull requests you opened or reviewed in the past.

use std::collections::HashSet;

use serde_json::json;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::fields;
use crate::github::people;
use crate::github::queries;
use crate::github::timestamps;
use crate::github::wire::past::{
    PastData, PastEvent, PastNode, PastReview as WireReview, RequestedReviewer,
};
use crate::github::wire::{
    self, PullRequestReviewState, RepositoryRef, SearchNode, SearchPageData,
};
use crate::model::{DraftChange, PastPullRequest, PastReview, ReviewState, Timestamp};

/// GitHub gives no more than these for one search.
const MAX_SEARCH_PAGES: usize = 10;

/// Whose pull requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Whose {
    Yours,
    Reviewed,
}

/// A pull request that a search found, before it's fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub updated_at: Timestamp,
}

impl GitHubClient {
    /// Every one that changed in that time, the newest first. `until: None`
    /// means until now.
    pub async fn list_past(
        &self,
        whose: Whose,
        from: Timestamp,
        until: Option<Timestamp>,
    ) -> Result<Vec<Listed>, GitHubError> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut listed = Vec::new();
        let mut until = until;
        loop {
            let query = search_text(whose, from, until);
            let outcome = self.search_past(&query).await?;
            for result in outcome.results {
                if seen.insert(result.id.clone()) {
                    listed.push(result);
                }
            }
            if !outcome.is_cut_off {
                break;
            }
            let Some(last_updated) = outcome.last_updated else {
                break;
            };
            if until.is_some_and(|previous| last_updated >= previous) {
                break;
            }
            until = Some(last_updated);
        }
        listed.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(listed)
    }

    /// At most 25 ids. The ones GitHub won't show are missing in the answer.
    pub async fn fetch_past(
        &self,
        whose: Whose,
        ids: &[String],
    ) -> Result<Vec<PastPullRequest>, GitHubError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let me = self.account().login.clone();
        let data: PastData = self
            .post_graphql(
                queries::PAST,
                json!({
                    "ids": ids,
                    "reviewed": whose == Whose::Reviewed,
                    "me": me,
                }),
            )
            .await?;
        let mut past = Vec::new();
        for node in data.nodes.unwrap_or_default().into_iter().flatten() {
            if let Some(mapped) = map_past(node, whose, &me) {
                past.push(mapped);
            }
        }
        Ok(past)
    }

    async fn search_past(&self, query: &str) -> Result<SearchOutcome, GitHubError> {
        let mut outcome = SearchOutcome::default();
        let mut after: Option<String> = None;
        for page in 1..=MAX_SEARCH_PAGES {
            let data: SearchPageData = self
                .post_graphql(
                    queries::SEARCH_PAGE,
                    json!({"query": query, "after": after}),
                )
                .await?;
            let search = data.search.unwrap_or_default();
            let nodes = search.nodes.as_deref().unwrap_or(&[]);
            outcome.is_cut_off = page == MAX_SEARCH_PAGES;
            for node in nodes.iter().flatten() {
                if let Some(listed) = listed_from_node(node) {
                    outcome.last_updated = Some(listed.updated_at);
                    outcome.results.push(listed);
                }
            }
            let page_info = search.page_info.unwrap_or_default();
            if !page_info.has_next_page {
                break;
            }
            let Some(cursor) = page_info.end_cursor else {
                break;
            };
            after = Some(cursor);
        }
        Ok(outcome)
    }
}

#[derive(Default)]
struct SearchOutcome {
    results: Vec<Listed>,
    /// Every page was used, so there may be more.
    is_cut_off: bool,
    last_updated: Option<Timestamp>,
}

fn search_text(whose: Whose, from: Timestamp, until: Option<Timestamp>) -> String {
    let subject = match whose {
        Whose::Yours => "is:pr author:@me",
        Whose::Reviewed => "is:pr reviewed-by:@me -author:@me",
    };
    let range = match until {
        Some(until) => format!("{}..{}", utc(from), utc(until)),
        None => format!(">={}", utc(from)),
    };
    format!("{subject} updated:{range} sort:updated-desc")
}

fn utc(timestamp: Timestamp) -> String {
    OffsetDateTime::from_unix_timestamp(timestamp)
        .map(|time| time.format(&Rfc3339).unwrap_or_default())
        .unwrap_or_default()
}

fn listed_from_node(node: &SearchNode) -> Option<Listed> {
    let SearchNode::PullRequest { id, updated_at, .. } = node else {
        return None;
    };
    Some(Listed {
        id: id.clone()?,
        updated_at: timestamps::unix(updated_at.as_deref()),
    })
}

fn map_past(node: PastNode, whose: Whose, me: &str) -> Option<PastPullRequest> {
    let id = node.id.clone()?;
    let events: Vec<&PastEvent> = node
        .events
        .as_ref()
        .and_then(|events| events.nodes.as_deref())
        .unwrap_or(&[])
        .iter()
        .flatten()
        .collect();
    let (draft_changes, asked_at) = map_events(&events, whose, me);
    let connection = if whose == Whose::Reviewed {
        node.mine.as_ref()
    } else {
        node.reviews.as_ref()
    };
    let reviews = map_reviews(connection, &events, whose);
    let author = people::optional_person(node.author.as_ref());
    let (owner, repo) = repository_parts(node.repository.as_ref());
    Some(PastPullRequest {
        id,
        owner,
        repo,
        number: node.number.unwrap_or(0),
        url: node.url.unwrap_or_default(),
        title: node.title.unwrap_or_default(),
        author,
        is_yours: whose == Whose::Yours,
        state: fields::state(node.state),
        is_draft: node.is_draft.unwrap_or(false),
        opened_at: timestamps::unix(node.created_at.as_deref()),
        updated_at: timestamps::unix(node.updated_at.as_deref()),
        closed_at: timestamps::optional(node.merged_at.as_deref().or(node.closed_at.as_deref())),
        additions: node.additions.unwrap_or(0),
        deletions: node.deletions.unwrap_or(0),
        draft_changes,
        asked_at,
        reviews,
    })
}

fn map_events(events: &[&PastEvent], whose: Whose, me: &str) -> (Vec<DraftChange>, Vec<Timestamp>) {
    let mut draft_changes = Vec::new();
    let mut asked_at = Vec::new();
    for event in events {
        match event {
            PastEvent::ReadyForReviewEvent { created_at } => draft_changes.push(DraftChange {
                at: timestamps::unix(created_at.as_deref()),
                is_draft: false,
            }),
            PastEvent::ConvertToDraftEvent { created_at } => draft_changes.push(DraftChange {
                at: timestamps::unix(created_at.as_deref()),
                is_draft: true,
            }),
            PastEvent::ReviewRequestedEvent {
                created_at,
                requested_reviewer,
            } => {
                let asked_you = whose == Whose::Reviewed
                    && matches!(
                        requested_reviewer.as_ref(),
                        Some(RequestedReviewer::User { login: Some(login) })
                            if login.eq_ignore_ascii_case(me)
                    );
                if asked_you {
                    asked_at.push(timestamps::unix(created_at.as_deref()));
                }
            }
            PastEvent::ReviewDismissedEvent { .. } | PastEvent::Other => {}
        }
    }
    draft_changes.sort_by_key(|change| change.at);
    asked_at.sort_unstable();
    (draft_changes, asked_at)
}

fn map_reviews(
    connection: Option<&wire::Connection<WireReview>>,
    events: &[&PastEvent],
    whose: Whose,
) -> Vec<PastReview> {
    let mut reviews: Vec<PastReview> = wire::nodes(connection)
        .iter()
        .flatten()
        .filter(|review| review.submitted_at.is_some())
        .filter(|review| review.state != Some(PullRequestReviewState::Pending))
        .map(|review| {
            let state = match review.state {
                Some(PullRequestReviewState::Dismissed) => {
                    dismissed_state(events, review.id.as_deref()).unwrap_or(ReviewState::Dismissed)
                }
                state => fields::review_state(state),
            };
            let (author, comments) = if whose == Whose::Reviewed {
                (
                    None,
                    review
                        .comments
                        .as_ref()
                        .and_then(|comments| comments.total_count)
                        .unwrap_or(0),
                )
            } else {
                (people::optional_person(review.author.as_ref()), 0)
            };
            PastReview {
                author,
                state,
                at: timestamps::unix(review.submitted_at.as_deref()),
                comments,
            }
        })
        .collect();
    reviews.sort_by_key(|review| review.at);
    reviews
}

fn dismissed_state(events: &[&PastEvent], review_id: Option<&str>) -> Option<ReviewState> {
    let review_id = review_id?;
    for event in events {
        let PastEvent::ReviewDismissedEvent {
            previous_review_state,
            review,
        } = event
        else {
            continue;
        };
        let same_review = review
            .as_ref()
            .and_then(|review| review.id.as_deref())
            .is_some_and(|id| id == review_id);
        if !same_review {
            continue;
        }
        return match previous_review_state {
            Some(PullRequestReviewState::Approved) => Some(ReviewState::Approved),
            Some(PullRequestReviewState::ChangesRequested) => Some(ReviewState::ChangesRequested),
            Some(PullRequestReviewState::Commented) => Some(ReviewState::Commented),
            Some(PullRequestReviewState::Dismissed) => Some(ReviewState::Dismissed),
            Some(PullRequestReviewState::Pending | PullRequestReviewState::Other) | None => None,
        };
    }
    None
}

fn repository_parts(repository: Option<&RepositoryRef>) -> (String, String) {
    let Some(repository) = repository else {
        return (String::new(), String::new());
    };
    let owner = repository
        .owner
        .as_ref()
        .and_then(|owner| owner.login.clone())
        .unwrap_or_default();
    let name = repository.name.clone().unwrap_or_default();
    (owner, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_search_texts_use_utc_ranges() {
        let from = 1_792_972_800; // 2026-10-26T00:00:00Z
        let until = 1_795_651_200; // 2026-11-26T00:00:00Z
        assert_eq!(
            search_text(Whose::Yours, from, None),
            "is:pr author:@me updated:>=2026-10-26T00:00:00Z sort:updated-desc"
        );
        assert_eq!(
            search_text(Whose::Reviewed, from, Some(until)),
            "is:pr reviewed-by:@me -author:@me updated:2026-10-26T00:00:00Z..2026-11-26T00:00:00Z sort:updated-desc"
        );
    }
}
