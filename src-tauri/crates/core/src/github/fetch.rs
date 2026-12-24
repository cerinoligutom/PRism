//! Fetching a pull request in full and turning GitHub's answer into PRism's
//! types.

use std::collections::BTreeMap;

use serde_json::json;

use crate::github::checks;
use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::fields;
use crate::github::people;
use crate::github::queries;
use crate::github::text;
use crate::github::timestamps;
use crate::github::wire::{
    self, Actor, Comment as WireComment, CommentState, DetailNode, DetailsData, HistoryPageData,
    Review as WireReview, ThreadConnection, ThreadPageData, ThreadSubjectType, TimelineConnection,
    TimelineEvent,
};

use crate::model::{
    Bodies, Comment, Description, Event, EventKind, Fetched, Label, Observed, Person, PullRequest,
    Review, ReviewRequest, Thread,
};

const MAX_FURTHER_THREAD_PAGES: usize = 10;
const MAX_FURTHER_HISTORY_PAGES: usize = 4;

impl GitHubClient {
    /// Fetches pull requests in full. At most 10 ids.
    pub async fn fetch(&self, ids: &[String]) -> Result<Vec<Fetched>, GitHubError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let data: DetailsData = self
            .post_graphql(queries::DETAIL, json!({"ids": ids}))
            .await?;
        let mut fetched = Vec::new();
        for mut node in data.nodes.unwrap_or_default().into_iter().flatten() {
            let Some(id) = node.id.clone() else {
                continue;
            };
            self.load_more_threads(&id, &mut node.review_threads)
                .await?;
            self.load_earlier_history(&id, &mut node.comments, &mut node.reviews)
                .await?;
            checks::fill_failed_checks(self, &id, &mut node.status_check_rollup).await?;
            fetched.push(map_fetched(node, &self.account().login));
        }
        Ok(fetched)
    }

    async fn load_more_threads(
        &self,
        id: &str,
        threads: &mut Option<ThreadConnection>,
    ) -> Result<(), GitHubError> {
        let Some(connection) = threads.as_ref() else {
            return Ok(());
        };
        let mut page_info = connection.page_info.clone().unwrap_or_default();
        let mut further_pages = 0usize;
        while page_info.has_next_page && further_pages < MAX_FURTHER_THREAD_PAGES {
            let Some(after) = page_info.end_cursor.clone() else {
                break;
            };
            let data: ThreadPageData = self
                .post_graphql(queries::THREADS, json!({"id": id, "after": after}))
                .await?;
            let Some(next) = data.node.and_then(|node| node.review_threads) else {
                break;
            };
            let Some(target) = threads.as_mut() else {
                break;
            };
            let nodes = target.nodes.get_or_insert_with(Vec::new);
            nodes.extend(next.nodes.unwrap_or_default());
            page_info = next.page_info.unwrap_or_default();
            further_pages += 1;
        }
        Ok(())
    }

    async fn load_earlier_history(
        &self,
        id: &str,
        comments: &mut Option<wire::Connection<WireComment>>,
        reviews: &mut Option<wire::Connection<WireReview>>,
    ) -> Result<(), GitHubError> {
        let mut comment_cursor = earlier_cursor(comments);
        let mut review_cursor = earlier_cursor(reviews);
        let mut comment_pages = 0usize;
        let mut review_pages = 0usize;
        loop {
            let include_comments =
                comment_cursor.is_some() && comment_pages < MAX_FURTHER_HISTORY_PAGES;
            let include_reviews =
                review_cursor.is_some() && review_pages < MAX_FURTHER_HISTORY_PAGES;
            if !include_comments && !include_reviews {
                break;
            }
            let data: HistoryPageData = self
                .post_graphql(
                    queries::DETAIL_HISTORY,
                    json!({
                        "id": id,
                        "commentsBefore": if include_comments { comment_cursor.clone() } else { None },
                        "reviewsBefore": if include_reviews { review_cursor.clone() } else { None },
                        "includeComments": include_comments,
                        "includeReviews": include_reviews,
                    }),
                )
                .await?;
            let Some(node) = data.node else {
                break;
            };
            if include_comments {
                comment_pages += 1;
                comment_cursor = prepend_page(comments, node.comments);
            }
            if include_reviews {
                review_pages += 1;
                review_cursor = prepend_page(reviews, node.reviews);
            }
        }
        Ok(())
    }
}

fn earlier_cursor<T>(connection: &Option<wire::Connection<T>>) -> Option<String> {
    let info = connection.as_ref()?.page_info.as_ref()?;
    if !info.has_previous_page {
        return None;
    }
    info.start_cursor.clone()
}

fn prepend_page<T>(
    connection: &mut Option<wire::Connection<T>>,
    page: Option<wire::Connection<T>>,
) -> Option<String> {
    let mut page = page?;
    let cursor = page
        .page_info
        .as_ref()
        .filter(|info| info.has_previous_page)
        .and_then(|info| info.start_cursor.clone());
    let nodes = page.nodes.take().unwrap_or_default();
    if let Some(target) = connection.as_mut() {
        let mut merged = nodes;
        merged.extend(target.nodes.take().unwrap_or_default());
        target.nodes = Some(merged);
        if page.page_info.is_some() {
            target.page_info = page.page_info;
        }
    }
    cursor
}

fn map_fetched(node: DetailNode, viewer: &str) -> Fetched {
    let description_html = node.body_html.clone().unwrap_or_default();
    let mut bodies = Bodies {
        description: description_html.clone(),
        ..Bodies::default()
    };
    let description = Description {
        excerpt: text::excerpt(Some(&description_html), viewer),
        mentions_you: text::mentions_you(Some(&description_html), viewer),
        you_reacted: people::you_reacted(node.reaction_groups.as_deref()),
    };
    let threads = map_threads(
        node.review_threads.as_ref(),
        viewer,
        &mut bodies.comments,
        &mut bodies.hunks,
    );
    let comments = map_comments(node.comments.as_ref(), viewer, &mut bodies.comments);
    let reviews = map_reviews(node.reviews.as_ref(), viewer, &mut bodies.comments);
    let events = merge_events(node.commits.as_ref(), node.events.as_ref());
    let collected = Collected {
        description,
        threads,
        comments,
        reviews,
        events,
        labels: map_labels(node.labels.as_ref()),
        assignees: wire::nodes(node.assignees.as_ref())
            .iter()
            .flatten()
            .map(people::person)
            .collect(),
        review_requests: map_review_requests(node.review_requests.as_ref()),
    };
    Fetched {
        pull_request: build_pull_request(node, collected),
        bodies,
    }
}

struct Collected {
    description: Description,
    threads: Vec<Thread>,
    comments: Vec<Comment>,
    reviews: Vec<Review>,
    events: Vec<Event>,
    labels: Vec<Label>,
    assignees: Vec<Person>,
    review_requests: Vec<ReviewRequest>,
}

fn build_pull_request(node: DetailNode, collected: Collected) -> PullRequest {
    let (owner, repo) = split_repository(node.repository.as_ref());
    PullRequest {
        id: node.id.unwrap_or_default(),
        owner,
        repo,
        number: node.number.unwrap_or(0),
        url: node.url.unwrap_or_default(),
        title: node.title.unwrap_or_default(),
        author: people::optional_person(node.author.as_ref()),
        state: fields::state(node.state),
        is_draft: node.is_draft.unwrap_or(false),
        base_branch: node.base_ref_name.unwrap_or_default(),
        head_branch: node.head_ref_name.unwrap_or_default(),
        head_sha: node.head_ref_oid.unwrap_or_default(),
        opened_at: timestamps::unix(node.created_at.as_deref()),
        updated_at: timestamps::unix(node.updated_at.as_deref()),
        closed_at: timestamps::optional(node.merged_at.as_deref().or(node.closed_at.as_deref())),
        additions: node.additions.unwrap_or(0),
        deletions: node.deletions.unwrap_or(0),
        changed_files: node.changed_files.unwrap_or(0),
        labels: collected.labels,
        assignees: collected.assignees,
        viewer_can_merge: fields::viewer_can_merge(node.repository.as_ref()),
        review_decision: fields::review_decision(node.review_decision),
        mergeable: fields::mergeable(node.mergeable),
        merge_state: fields::merge_state(node.merge_state_status),
        auto_merge: node.auto_merge_request.is_some(),
        queue: fields::queue(node.merge_queue_entry.as_ref()),
        stack: fields::stack(node.stack_entry.as_ref(), node.stack.as_ref()),
        checks: checks::map_checks(node.status_check_rollup.as_ref()),
        review_requests: collected.review_requests,
        reviews: collected.reviews,
        threads: collected.threads,
        comments: collected.comments,
        description: collected.description,
        events: collected.events,
        observed: Observed::default(),
    }
}

fn map_labels(connection: Option<&wire::Connection<wire::Label>>) -> Vec<Label> {
    wire::nodes(connection)
        .iter()
        .flatten()
        .map(|label| Label {
            name: label.name.clone().unwrap_or_default(),
            color: label.color.clone().unwrap_or_default(),
        })
        .collect()
}

fn map_review_requests(
    connection: Option<&wire::Connection<wire::ReviewRequest>>,
) -> Vec<ReviewRequest> {
    wire::nodes(connection)
        .iter()
        .flatten()
        .map(|request| ReviewRequest {
            reviewer: people::reviewer(request.requested_reviewer.clone()),
            as_code_owner: request.as_code_owner.unwrap_or(false),
        })
        .collect()
}

fn split_repository(repository: Option<&wire::RepositoryRef>) -> (String, String) {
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

fn map_threads(
    connection: Option<&ThreadConnection>,
    viewer: &str,
    bodies: &mut BTreeMap<String, String>,
    hunks: &mut BTreeMap<String, String>,
) -> Vec<Thread> {
    let Some(connection) = connection else {
        return Vec::new();
    };
    let nodes = connection.nodes.as_deref().unwrap_or(&[]);
    nodes
        .iter()
        .flatten()
        .filter_map(|thread| {
            let id = thread.id.clone()?;
            let mut comments: Vec<&WireComment> = wire::nodes(thread.comments.as_ref())
                .iter()
                .flatten()
                .filter(|comment| {
                    !comment.is_minimized.unwrap_or(false)
                        && comment.state != Some(CommentState::Pending)
                })
                .collect();
            if comments.is_empty() {
                return None;
            }
            comments.sort_by_key(|comment| timestamps::unix(comment.created_at.as_deref()));
            let hunk = comments[0].diff_hunk.clone().unwrap_or_default();
            let mapped = comments
                .into_iter()
                .map(|comment| map_comment(comment, viewer, bodies))
                .collect();
            let line = if thread.subject_type == Some(ThreadSubjectType::File) {
                None
            } else {
                thread.line.or(thread.original_line)
            };
            hunks.insert(id.clone(), hunk);
            Some(Thread {
                id,
                path: thread.path.clone().unwrap_or_default(),
                line,
                is_resolved: thread.is_resolved.unwrap_or(false),
                is_outdated: thread.is_outdated.unwrap_or(false),
                resolved_by: people::optional_person(thread.resolved_by.as_ref()),
                comments: mapped,
            })
        })
        .collect()
}

fn map_comments(
    connection: Option<&wire::Connection<WireComment>>,
    viewer: &str,
    bodies: &mut BTreeMap<String, String>,
) -> Vec<Comment> {
    let mut comments: Vec<Comment> = wire::nodes(connection)
        .iter()
        .flatten()
        .filter(|comment| !comment.is_minimized.unwrap_or(false))
        .map(|comment| map_comment(comment, viewer, bodies))
        .collect();
    comments.sort_by_key(|comment| comment.at);
    comments
}

fn map_comment(
    comment: &WireComment,
    viewer: &str,
    bodies: &mut BTreeMap<String, String>,
) -> Comment {
    let id = comment.id.clone().unwrap_or_default();
    let html = comment.body_html.clone().unwrap_or_default();
    bodies.insert(id.clone(), html);
    Comment {
        id,
        url: comment.url.clone().unwrap_or_default(),
        author: people::optional_person(comment.author.as_ref()),
        at: timestamps::unix(comment.created_at.as_deref()),
        excerpt: text::excerpt(comment.body_html.as_deref(), viewer),
        mentions_you: text::mentions_you(comment.body_html.as_deref(), viewer),
        you_reacted: people::you_reacted(comment.reaction_groups.as_deref()),
    }
}

fn map_reviews(
    connection: Option<&wire::Connection<WireReview>>,
    viewer: &str,
    bodies: &mut BTreeMap<String, String>,
) -> Vec<Review> {
    let mut reviews: Vec<Review> = wire::nodes(connection)
        .iter()
        .flatten()
        .map(|review| map_review(review, viewer, bodies))
        .collect();
    reviews.sort_by_key(|review| review.at);
    reviews
}

fn map_review(review: &WireReview, viewer: &str, bodies: &mut BTreeMap<String, String>) -> Review {
    let id = review.id.clone().unwrap_or_default();
    let html = review.body_html.clone().unwrap_or_default();
    if !html.is_empty() {
        bodies.insert(id.clone(), html);
    }
    let pending = matches!(review.state, Some(wire::PullRequestReviewState::Pending));
    let at = if pending {
        timestamps::unix(review.created_at.as_deref())
    } else {
        timestamps::unix(
            review
                .submitted_at
                .as_deref()
                .or(review.created_at.as_deref()),
        )
    };
    Review {
        id,
        url: review.url.clone().unwrap_or_default(),
        author: people::optional_person(review.author.as_ref()),
        state: fields::review_state(review.state),
        at,
        excerpt: text::excerpt(review.body_html.as_deref(), viewer),
        mentions_you: text::mentions_you(review.body_html.as_deref(), viewer),
        you_reacted: people::you_reacted(review.reaction_groups.as_deref()),
        commit: review.commit.as_ref().and_then(|commit| commit.oid.clone()),
    }
}

fn merge_events(
    commits: Option<&TimelineConnection>,
    events: Option<&TimelineConnection>,
) -> Vec<Event> {
    let mut merged = Vec::new();
    for connection in [commits, events] {
        let Some(connection) = connection else {
            continue;
        };
        for event in connection.nodes.as_deref().unwrap_or(&[]).iter().flatten() {
            if let Some(event) = map_event(event) {
                merged.push(event);
            }
        }
    }
    merged.sort_by_key(|event| event.at);
    merged
}

fn map_event(event: &TimelineEvent) -> Option<Event> {
    match event {
        TimelineEvent::ReviewRequestedEvent {
            created_at,
            actor,
            requested_reviewer,
        } => Some(review_event(
            EventKind::ReviewRequested,
            created_at.as_deref(),
            actor,
            requested_reviewer.clone(),
        )),
        TimelineEvent::ReviewRequestRemovedEvent {
            created_at,
            actor,
            requested_reviewer,
        } => Some(review_event(
            EventKind::ReviewRequestRemoved,
            created_at.as_deref(),
            actor,
            requested_reviewer.clone(),
        )),
        TimelineEvent::ReviewDismissedEvent {
            created_at,
            actor,
            dismissal_message,
        } => Some(Event {
            text: dismissal_message.clone(),
            ..simple_event(EventKind::ReviewDismissed, created_at.as_deref(), actor)
        }),
        TimelineEvent::RemovedFromMergeQueueEvent {
            created_at,
            actor,
            reason,
        } => Some(Event {
            text: reason.clone(),
            ..simple_event(EventKind::Dequeued, created_at.as_deref(), actor)
        }),
        TimelineEvent::PullRequestCommit { commit } => map_commit_event(commit.as_ref()),
        TimelineEvent::Other => None,
        other => map_simple_event(other),
    }
}

fn map_simple_event(event: &TimelineEvent) -> Option<Event> {
    let (kind, created_at, actor) = match event {
        TimelineEvent::ReadyForReviewEvent { created_at, actor } => {
            (EventKind::MarkedReady, created_at, actor)
        }
        TimelineEvent::ConvertToDraftEvent { created_at, actor } => {
            (EventKind::MarkedDraft, created_at, actor)
        }
        TimelineEvent::HeadRefForcePushedEvent { created_at, actor } => {
            (EventKind::ForcePushed, created_at, actor)
        }
        TimelineEvent::MergedEvent { created_at, actor } => (EventKind::Merged, created_at, actor),
        TimelineEvent::ClosedEvent { created_at, actor } => (EventKind::Closed, created_at, actor),
        TimelineEvent::ReopenedEvent { created_at, actor } => {
            (EventKind::Reopened, created_at, actor)
        }
        TimelineEvent::AddedToMergeQueueEvent { created_at, actor } => {
            (EventKind::Queued, created_at, actor)
        }
        TimelineEvent::AutoMergeEnabledEvent { created_at, actor } => {
            (EventKind::AutoMergeEnabled, created_at, actor)
        }
        TimelineEvent::AutoMergeDisabledEvent { created_at, actor } => {
            (EventKind::AutoMergeDisabled, created_at, actor)
        }
        _ => return None,
    };
    Some(simple_event(kind, created_at.as_deref(), actor))
}

fn simple_event(kind: EventKind, at: Option<&str>, actor: &Option<Actor>) -> Event {
    Event {
        kind,
        at: timestamps::unix(at),
        actor: people::optional_person(actor.as_ref()),
        reviewer: None,
        text: None,
    }
}

fn review_event(
    kind: EventKind,
    at: Option<&str>,
    actor: &Option<Actor>,
    reviewer: Option<wire::RequestedReviewer>,
) -> Event {
    Event {
        kind,
        at: timestamps::unix(at),
        actor: people::optional_person(actor.as_ref()),
        reviewer: Some(people::reviewer(reviewer)),
        text: None,
    }
}

fn map_commit_event(commit: Option<&wire::TimelineCommit>) -> Option<Event> {
    let commit = commit?;
    let actor = match commit
        .author
        .as_ref()
        .and_then(|author| author.user.as_ref())
    {
        Some(user) => Some(people::person(user)),
        None => commit
            .author
            .as_ref()
            .and_then(|author| author.name.as_ref())
            .map(|name| Person {
                login: name.clone(),
                avatar_url: None,
                is_bot: false,
            }),
    };
    Some(Event {
        kind: EventKind::Committed,
        at: timestamps::unix(commit.committed_date.as_deref()),
        actor,
        reviewer: None,
        text: commit.message_headline.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn closed_at_prefers_merged_at_then_closed_at() {
        let merged: DetailNode = serde_json::from_value(json!({
            "id": "PR_1",
            "mergedAt": "2026-05-19T10:00:00Z",
            "closedAt": "2026-05-18T10:00:00Z"
        }))
        .unwrap();
        assert_eq!(
            map_fetched(merged, "ada").pull_request.closed_at,
            Some(1_779_184_800)
        );
        let closed: DetailNode = serde_json::from_value(json!({
            "id": "PR_2",
            "closedAt": "2026-05-18T10:00:00Z"
        }))
        .unwrap();
        assert_eq!(
            map_fetched(closed, "ada").pull_request.closed_at,
            Some(1_779_098_400)
        );
    }

    #[test]
    fn merge_events_is_stable_at_the_same_time() {
        let commits: TimelineConnection = serde_json::from_value(json!({
            "nodes": [
                {
                    "__typename": "PullRequestCommit",
                    "commit": {
                        "messageHeadline": "commit",
                        "committedDate": "2026-05-19T10:00:00Z",
                        "author": {"user": null, "name": "Ada"}
                    }
                },
                {"__typename": "SomethingNew"}
            ]
        }))
        .unwrap();
        let events: TimelineConnection = serde_json::from_value(json!({
            "nodes": [
                {
                    "__typename": "ClosedEvent",
                    "createdAt": "2026-05-19T10:00:00Z",
                    "actor": null
                },
                {
                    "__typename": "ReopenedEvent",
                    "createdAt": "2026-05-19T09:00:00Z",
                    "actor": null
                }
            ]
        }))
        .unwrap();
        let merged = merge_events(Some(&commits), Some(&events));
        let kinds: Vec<EventKind> = merged.iter().map(|event| event.kind).collect();
        assert_eq!(
            kinds,
            vec![EventKind::Reopened, EventKind::Committed, EventKind::Closed,]
        );
    }
}
