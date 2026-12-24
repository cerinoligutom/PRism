//! Refreshing the parts of a pull request that change without an update.

use serde_json::json;

use crate::github::checks;
use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::fields;
use crate::github::people;
use crate::github::queries;
use crate::github::timestamps;
use crate::github::wire::{PulseData, PulseNode};
use crate::model::{
    Checks, MergeState, Mergeable, Person, PullRequest, QueuePosition, ReviewDecision,
    StackPosition, State, Timestamp,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub id: String,
    pub updated_at: Timestamp,
    pub state: State,
    pub is_draft: bool,
    pub head_sha: String,
    pub review_decision: Option<ReviewDecision>,
    pub mergeable: Mergeable,
    pub merge_state: MergeState,
    pub auto_merge: bool,
    pub queue: Option<QueuePosition>,
    pub stack: Option<StackPosition>,
    pub checks: Checks,
    pub threads: Vec<ThreadCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadCheck {
    pub id: String,
    pub is_resolved: bool,
    pub is_outdated: bool,
    pub resolved_by: Option<Person>,
}

impl Check {
    /// Writes these facts into `pull_request`. Returns false, and changes
    /// nothing, if the pull request has moved on (`updated_at` or `head_sha`
    /// differ, or there's a thread it doesn't have), because it has to be
    /// fetched in full then.
    pub fn apply(&self, pull_request: &mut PullRequest) -> bool {
        if self.updated_at != pull_request.updated_at
            || self.head_sha != pull_request.head_sha
            || !self.threads.iter().all(|check| {
                pull_request
                    .threads
                    .iter()
                    .any(|thread| thread.id == check.id)
            })
        {
            return false;
        }
        pull_request.updated_at = self.updated_at;
        pull_request.state = self.state;
        pull_request.is_draft = self.is_draft;
        pull_request.head_sha = self.head_sha.clone();
        pull_request.review_decision = self.review_decision;
        pull_request.mergeable = self.mergeable;
        pull_request.merge_state = self.merge_state;
        pull_request.auto_merge = self.auto_merge;
        pull_request.queue = self.queue.clone();
        pull_request.stack = self.stack;
        pull_request.checks = self.checks.clone();
        for check in &self.threads {
            if let Some(thread) = pull_request
                .threads
                .iter_mut()
                .find(|thread| thread.id == check.id)
            {
                thread.is_resolved = check.is_resolved;
                thread.is_outdated = check.is_outdated;
                thread.resolved_by = check.resolved_by.clone();
            }
        }
        true
    }
}

impl GitHubClient {
    /// Refreshes what changes without GitHub counting it as an update. At most
    /// 25 ids.
    pub async fn check(&self, ids: &[String]) -> Result<Vec<Check>, GitHubError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let data: PulseData = self
            .post_graphql(queries::PULSE, json!({"ids": ids}))
            .await?;
        let mut checks = Vec::new();
        for mut node in data.nodes.unwrap_or_default().into_iter().flatten() {
            let Some(id) = node.id.clone() else {
                continue;
            };
            checks::fill_failed_checks(self, &id, &mut node.status_check_rollup).await?;
            checks.push(map_check(node));
        }
        Ok(checks)
    }
}

fn map_check(node: PulseNode) -> Check {
    let threads = node
        .review_threads
        .and_then(|connection| connection.nodes)
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .filter_map(|thread| {
            let id = thread.id?;
            Some(ThreadCheck {
                id,
                is_resolved: thread.is_resolved.unwrap_or(false),
                is_outdated: thread.is_outdated.unwrap_or(false),
                resolved_by: people::optional_person(thread.resolved_by.as_ref()),
            })
        })
        .collect();
    Check {
        id: node.id.unwrap_or_default(),
        updated_at: timestamps::unix(node.updated_at.as_deref()),
        state: fields::state(node.state),
        is_draft: node.is_draft.unwrap_or(false),
        head_sha: node.head_ref_oid.unwrap_or_default(),
        review_decision: fields::review_decision(node.review_decision),
        mergeable: fields::mergeable(node.mergeable),
        merge_state: fields::merge_state(node.merge_state_status),
        auto_merge: node.auto_merge_request.is_some(),
        queue: fields::queue(node.merge_queue_entry.as_ref()),
        stack: fields::stack(node.stack_entry.as_ref(), node.stack.as_ref()),
        checks: checks::map_checks(node.status_check_rollup.as_ref()),
        threads,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CheckOutcome, MergeState, Mergeable, ReviewDecision, State};
    use crate::testing::{checks, comment, person, pull_request, thread};

    fn check_for(pull_request: &PullRequest) -> Check {
        Check {
            id: pull_request.id.clone(),
            updated_at: pull_request.updated_at,
            state: pull_request.state,
            is_draft: pull_request.is_draft,
            head_sha: pull_request.head_sha.clone(),
            review_decision: pull_request.review_decision,
            mergeable: pull_request.mergeable,
            merge_state: pull_request.merge_state,
            auto_merge: pull_request.auto_merge,
            queue: pull_request.queue.clone(),
            stack: pull_request.stack,
            checks: pull_request.checks.clone(),
            threads: pull_request
                .threads
                .iter()
                .map(|thread| ThreadCheck {
                    id: thread.id.clone(),
                    is_resolved: thread.is_resolved,
                    is_outdated: thread.is_outdated,
                    resolved_by: thread.resolved_by.clone(),
                })
                .collect(),
        }
    }

    fn changed_check(pull_request: &PullRequest) -> Check {
        let mut check = check_for(pull_request);
        check.state = State::Merged;
        check.is_draft = true;
        check.review_decision = Some(ReviewDecision::Approved);
        check.mergeable = Mergeable::Conflicting;
        check.merge_state = MergeState::Dirty;
        check.auto_merge = true;
        check.queue = Some(crate::model::QueuePosition {
            position: 1,
            entered_at: 2000,
            estimated_seconds: Some(60),
        });
        check.stack = Some(crate::model::StackPosition {
            position: 2,
            size: 3,
        });
        check.checks = checks(&[("test", CheckOutcome::Failed)]);
        check.threads = vec![ThreadCheck {
            id: "T_1".into(),
            is_resolved: true,
            is_outdated: true,
            resolved_by: Some(person("ben")),
        }];
        check
    }

    #[test]
    fn apply_writes_the_refreshed_facts_and_matching_threads() {
        let mut pull_request = pull_request("PR_1", "ada");
        let first = thread("T_1", vec![comment("C_1", "ada", 1000)]);
        let second = thread("T_2", vec![comment("C_2", "ben", 1010)]);
        pull_request.threads = vec![first.clone(), second.clone()];
        let original = pull_request.clone();
        let check = changed_check(&pull_request);

        assert!(check.apply(&mut pull_request));

        assert_eq!(pull_request.state, State::Merged);
        assert!(pull_request.is_draft);
        assert_eq!(pull_request.head_sha, original.head_sha);
        assert_eq!(pull_request.review_decision, Some(ReviewDecision::Approved));
        assert_eq!(pull_request.mergeable, Mergeable::Conflicting);
        assert_eq!(pull_request.merge_state, MergeState::Dirty);
        assert!(pull_request.auto_merge);
        assert_eq!(pull_request.queue, check.queue);
        assert_eq!(pull_request.stack, check.stack);
        assert_eq!(pull_request.checks, check.checks);
        assert!(pull_request.threads[0].is_resolved);
        assert!(pull_request.threads[0].is_outdated);
        assert_eq!(pull_request.threads[0].resolved_by, Some(person("ben")));
        assert_eq!(pull_request.threads[1], second);
        assert_eq!(pull_request.observed, original.observed);
        assert_eq!(pull_request.title, original.title);
    }

    #[test]
    fn apply_refuses_each_reason_without_changing_anything() {
        let mut pull_request = pull_request("PR_1", "ada");
        let first = thread("T_1", vec![comment("C_1", "ada", 1000)]);
        pull_request.threads = vec![first.clone(), thread("T_2", vec![])];
        let base = changed_check(&pull_request);
        let original = pull_request.clone();

        let mut moved = base.clone();
        moved.updated_at += 1;
        assert!(!moved.apply(&mut pull_request));
        assert_eq!(pull_request, original);

        let mut new_head = base.clone();
        new_head.head_sha = "sha-2".into();
        assert!(!new_head.apply(&mut pull_request));
        assert_eq!(pull_request, original);

        let mut new_thread = base;
        new_thread.threads.push(ThreadCheck {
            id: "T_new".into(),
            is_resolved: false,
            is_outdated: false,
            resolved_by: None,
        });
        assert!(!new_thread.apply(&mut pull_request));
        assert_eq!(pull_request, original);
    }

    #[test]
    fn apply_accepts_a_pull_request_with_no_threads() {
        let mut pull_request = pull_request("PR_1", "ada");
        let mut check = changed_check(&pull_request);
        check.threads.clear();
        assert!(check.apply(&mut pull_request));
        assert_eq!(pull_request.state, State::Merged);
        assert!(pull_request.threads.is_empty());
    }
}
