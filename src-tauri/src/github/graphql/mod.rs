//! GraphQL surface of the GitHub client.
//!
//! Per ADR 0006, GraphQL is the primary protocol for PR detail and reviews.
//! Query strings live in [`queries`]; helper methods on `GitHubClient` live in
//! [`client`].

pub mod client;
pub mod queries;

pub use client::{PrCoord, RepoPage, TimelinePage};
pub use queries::{
    Actor, DiscoveryData, DiscoveryNode, DiscoveryPullRequest, DiscoveryRepository,
    DiscoverySearch, IssueCommentConnection, IssueCommentNode, OpenPrsPage, PageInfo, PrCommit,
    PrCommitConnection, PrCommitNode, PrDetailData, PrRefreshData, PrTimelineData,
    PullRequestDetail, PullRequestRefresh, PullRequestReviewConnection, PullRequestReviewNode,
    PullRequestTimeline, RequestedReviewer, ReviewCommentConnection, ReviewCommentNode,
    ReviewRequest, ReviewRequestConnection, ReviewThread, ReviewThreadConnection,
    StatusCheckContext, StatusCheckContexts, StatusCheckRollup, ThreadState, ThreadStateConnection,
    TimelineConnection, TimelineEvent, DISCOVERY_QUERY, PR_DETAIL_QUERY, PR_REFRESH_QUERY,
    PR_TIMELINE_QUERY,
};
