//! Private shapes of GitHub's answers about pull requests from the past.

use serde::Deserialize;

use super::{Actor, Connection, PullRequestReviewState, PullRequestState, RepositoryRef};

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PastData {
    pub nodes: Option<Vec<Option<PastNode>>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PastNode {
    pub id: Option<String>,
    pub number: Option<i64>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub state: Option<PullRequestState>,
    pub is_draft: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub closed_at: Option<String>,
    pub merged_at: Option<String>,
    pub additions: Option<i64>,
    pub deletions: Option<i64>,
    pub author: Option<Actor>,
    pub repository: Option<RepositoryRef>,
    pub reviews: Option<Connection<PastReview>>,
    pub mine: Option<Connection<PastReview>>,
    pub events: Option<PastEvents>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PastReview {
    pub id: Option<String>,
    pub state: Option<PullRequestReviewState>,
    pub submitted_at: Option<String>,
    pub author: Option<Actor>,
    pub comments: Option<TotalCount>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct TotalCount {
    pub total_count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PastEvents {
    pub nodes: Option<Vec<Option<PastEvent>>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
pub(crate) enum PastEvent {
    ReadyForReviewEvent {
        #[serde(default)]
        created_at: Option<String>,
    },
    ConvertToDraftEvent {
        #[serde(default)]
        created_at: Option<String>,
    },
    ReviewRequestedEvent {
        #[serde(default)]
        created_at: Option<String>,
        #[serde(default)]
        requested_reviewer: Option<RequestedReviewer>,
    },
    ReviewDismissedEvent {
        #[serde(default)]
        previous_review_state: Option<PullRequestReviewState>,
        #[serde(default)]
        review: Option<ReviewRef>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "__typename")]
pub(crate) enum RequestedReviewer {
    User {
        #[serde(default)]
        login: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ReviewRef {
    pub id: Option<String>,
}
