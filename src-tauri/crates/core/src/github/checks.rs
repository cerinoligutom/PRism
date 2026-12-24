//! Mapping check runs, status contexts and the counts GitHub keeps for them.

use std::collections::BTreeMap;

use serde_json::json;

use crate::github::client::GitHubClient;
use crate::github::error::GitHubError;
use crate::github::queries;
use crate::github::timestamps;
use crate::github::wire::{
    CheckConclusionState, CheckContext, CheckRunState, CheckStatusState, CheckSuite,
    StatusCheckRollup, StatusState,
};
use crate::model::{CheckOutcome, CheckRun, CheckState, Checks};

const MAX_FURTHER_CHECK_PAGES: usize = 5;
const MAX_RUNS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bucket {
    Passed,
    Running,
    Failed,
}

#[derive(Default)]
struct Tally {
    total: i64,
    passed: i64,
    failed: i64,
    running: i64,
}

pub(super) fn map_checks(rollup: Option<&StatusCheckRollup>) -> Checks {
    let contexts = rollup.and_then(|rollup| rollup.contexts.as_ref());
    let nodes = contexts
        .and_then(|contexts| contexts.nodes.as_deref())
        .unwrap_or(&[]);
    let kept = kept_contexts(nodes);
    let has_more = contexts
        .and_then(|contexts| contexts.page_info.as_ref())
        .is_some_and(|page_info| page_info.has_next_page);
    let tally = if has_more {
        rollup
            .and_then(tally_from_counts)
            .unwrap_or_else(|| tally_from_kept(&kept))
    } else {
        tally_from_kept(&kept)
    };
    let mut runs: Vec<CheckRun> = kept.iter().filter_map(|node| map_context(node)).collect();
    runs.sort_by(|left, right| {
        left.outcome
            .cmp(&right.outcome)
            .then_with(|| left.name.cmp(&right.name))
    });
    runs.truncate(MAX_RUNS);
    let state = if tally.total == 0 {
        CheckState::None
    } else if tally.failed > 0 {
        CheckState::Failed
    } else if tally.running > 0 {
        CheckState::Running
    } else {
        CheckState::Passed
    };
    Checks {
        state,
        total: tally.total,
        passed: tally.passed,
        failed: tally.failed,
        running: tally.running,
        runs,
    }
}

pub(super) async fn fill_failed_checks(
    client: &GitHubClient,
    id: &str,
    rollup: &mut Option<StatusCheckRollup>,
) -> Result<(), GitHubError> {
    let Some(current) = rollup.as_ref() else {
        return Ok(());
    };
    let Some(contexts) = current.contexts.as_ref() else {
        return Ok(());
    };
    let nodes = contexts.nodes.as_deref().unwrap_or(&[]);
    let failed = match tally_from_counts(current) {
        Some(tally) => tally.failed,
        None => count_failed(&kept_contexts(nodes)),
    };
    if failed <= 0 {
        return Ok(());
    }
    let mut page_info = contexts.page_info.clone().unwrap_or_default();
    let mut further_pages = 0usize;
    while page_info.has_next_page && further_pages < MAX_FURTHER_CHECK_PAGES {
        let Some(after) = page_info.end_cursor.clone() else {
            break;
        };
        let data: crate::github::wire::ContextsPageData = client
            .post_graphql(queries::CONTEXTS, json!({"id": id, "after": after}))
            .await?;
        let Some(next) = data
            .node
            .and_then(|node| node.status_check_rollup)
            .and_then(|rollup| rollup.contexts)
        else {
            break;
        };
        let Some(target) = rollup.as_mut().and_then(|rollup| rollup.contexts.as_mut()) else {
            break;
        };
        let nodes = target.nodes.get_or_insert_with(Vec::new);
        nodes.extend(next.nodes.unwrap_or_default());
        page_info = next.page_info.unwrap_or_default();
        target.page_info = Some(page_info.clone());
        further_pages += 1;
    }
    Ok(())
}

fn tally_from_counts(rollup: &StatusCheckRollup) -> Option<Tally> {
    let contexts = rollup.contexts.as_ref()?;
    let check_counts = contexts.check_run_counts_by_state.as_ref();
    let status_counts = contexts.status_context_counts_by_state.as_ref();
    if check_counts.is_none() && status_counts.is_none() {
        return None;
    }
    let mut tally = Tally::default();
    for entry in check_counts.into_iter().flatten().flatten() {
        let count = entry.count.unwrap_or(0).max(0);
        add(
            &mut tally,
            count,
            check_run_state_bucket(entry.state.as_ref()),
        );
    }
    for entry in status_counts.into_iter().flatten().flatten() {
        let count = entry.count.unwrap_or(0).max(0);
        add(&mut tally, count, status_state_bucket(entry.state.as_ref()));
    }
    Some(tally)
}

fn tally_from_kept(kept: &[&CheckContext]) -> Tally {
    let mut tally = Tally::default();
    for node in kept.iter().copied() {
        let Some(outcome) = context_outcome(node) else {
            continue;
        };
        add(&mut tally, 1, bucket(outcome));
    }
    tally
}

fn add(tally: &mut Tally, count: i64, bucket: Bucket) {
    tally.total += count;
    match bucket {
        Bucket::Passed => tally.passed += count,
        Bucket::Running => tally.running += count,
        Bucket::Failed => tally.failed += count,
    }
}

fn count_failed(kept: &[&CheckContext]) -> i64 {
    kept.iter()
        .copied()
        .filter_map(context_outcome)
        .filter(|outcome| bucket(*outcome) == Bucket::Failed)
        .count() as i64
}

type GroupKey = (String, Option<String>, Option<String>);

#[derive(Default)]
struct GroupStats {
    has_non_skipped: bool,
    highest_non_skipped: Option<i64>,
    highest_skipped: Option<i64>,
}

struct WorkflowInfo {
    name: String,
    workflow: Option<String>,
    event: Option<String>,
    run_number: Option<i64>,
    skipped: bool,
}

impl WorkflowInfo {
    fn key(&self) -> GroupKey {
        (self.name.clone(), self.workflow.clone(), self.event.clone())
    }

    fn run_number_value(&self) -> i64 {
        self.run_number.unwrap_or(i64::MIN)
    }
}

fn kept_contexts(nodes: &[Option<CheckContext>]) -> Vec<&CheckContext> {
    let mut groups: BTreeMap<GroupKey, GroupStats> = BTreeMap::new();
    for node in nodes.iter().flatten() {
        let Some(info) = workflow_info(node) else {
            continue;
        };
        let stats = groups.entry(info.key()).or_default();
        if info.skipped {
            stats.highest_skipped = keep_highest(stats.highest_skipped, info.run_number_value());
        } else {
            stats.has_non_skipped = true;
            stats.highest_non_skipped =
                keep_highest(stats.highest_non_skipped, info.run_number_value());
        }
    }
    let mut kept = Vec::new();
    for node in nodes.iter().flatten() {
        if matches!(node, CheckContext::Other) {
            continue;
        }
        let Some(info) = workflow_info(node) else {
            kept.push(node);
            continue;
        };
        let Some(stats) = groups.get(&info.key()) else {
            kept.push(node);
            continue;
        };
        if stats.has_non_skipped && info.skipped {
            continue;
        }
        let highest = if stats.has_non_skipped {
            stats.highest_non_skipped
        } else {
            stats.highest_skipped
        };
        if Some(info.run_number_value()) == highest {
            kept.push(node);
        }
    }
    kept
}

fn keep_highest(current: Option<i64>, value: i64) -> Option<i64> {
    Some(current.map_or(value, |current| current.max(value)))
}

fn workflow_info(node: &CheckContext) -> Option<WorkflowInfo> {
    let CheckContext::CheckRun {
        name,
        conclusion,
        check_suite,
        ..
    } = node
    else {
        return None;
    };
    let run = check_suite.as_ref()?.workflow_run.as_ref()?;
    Some(WorkflowInfo {
        name: name.clone().unwrap_or_default(),
        workflow: run
            .workflow
            .as_ref()
            .and_then(|workflow| workflow.name.clone()),
        event: run.event.clone(),
        run_number: run.run_number,
        skipped: matches!(conclusion, Some(CheckConclusionState::Skipped)),
    })
}

fn map_context(node: &CheckContext) -> Option<CheckRun> {
    let outcome = context_outcome(node)?;
    match node {
        CheckContext::CheckRun {
            name,
            started_at,
            completed_at,
            details_url,
            check_suite,
            ..
        } => Some(CheckRun {
            name: name.clone().unwrap_or_default(),
            workflow: workflow_name(check_suite.as_ref()),
            outcome,
            started_at: timestamps::optional(started_at.as_deref()),
            finished_at: timestamps::optional(completed_at.as_deref()),
            url: details_url.clone(),
        }),
        CheckContext::StatusContext {
            context,
            target_url,
            created_at,
            ..
        } => {
            // A status has one time: when it got the state it's in.
            let since = timestamps::optional(created_at.as_deref());
            let (started_at, finished_at) = match outcome {
                CheckOutcome::Running | CheckOutcome::Queued => (since, None),
                _ => (None, since),
            };
            Some(CheckRun {
                name: context.clone().unwrap_or_default(),
                workflow: None,
                outcome,
                started_at,
                finished_at,
                url: target_url.clone(),
            })
        }
        CheckContext::Other => None,
    }
}

fn workflow_name(suite: Option<&CheckSuite>) -> Option<String> {
    suite
        .and_then(|suite| suite.workflow_run.as_ref())
        .and_then(|run| run.workflow.as_ref())
        .and_then(|workflow| workflow.name.clone())
}

fn context_outcome(node: &CheckContext) -> Option<CheckOutcome> {
    match node {
        CheckContext::CheckRun {
            status, conclusion, ..
        } => Some(check_run_outcome(status.as_ref(), conclusion.as_ref())),
        CheckContext::StatusContext { state, .. } => Some(status_context_outcome(state.as_ref())),
        CheckContext::Other => None,
    }
}

fn check_run_outcome(
    status: Option<&CheckStatusState>,
    conclusion: Option<&CheckConclusionState>,
) -> CheckOutcome {
    match status {
        Some(CheckStatusState::Completed) => match conclusion {
            Some(CheckConclusionState::Success) => CheckOutcome::Passed,
            Some(CheckConclusionState::Neutral) => CheckOutcome::Neutral,
            Some(CheckConclusionState::Skipped) => CheckOutcome::Skipped,
            Some(CheckConclusionState::ActionRequired) => CheckOutcome::ActionRequired,
            Some(CheckConclusionState::Cancelled | CheckConclusionState::Stale) => {
                CheckOutcome::Cancelled
            }
            Some(
                CheckConclusionState::Failure
                | CheckConclusionState::TimedOut
                | CheckConclusionState::StartupFailure
                | CheckConclusionState::Other,
            )
            | None => CheckOutcome::Failed,
        },
        Some(CheckStatusState::InProgress) => CheckOutcome::Running,
        Some(
            CheckStatusState::Pending
            | CheckStatusState::Queued
            | CheckStatusState::Requested
            | CheckStatusState::Waiting
            | CheckStatusState::Other,
        )
        | None => CheckOutcome::Queued,
    }
}

fn status_context_outcome(state: Option<&StatusState>) -> CheckOutcome {
    match state {
        Some(StatusState::Success) => CheckOutcome::Passed,
        Some(StatusState::Pending) => CheckOutcome::Running,
        Some(StatusState::Expected) => CheckOutcome::Queued,
        Some(StatusState::Error | StatusState::Failure | StatusState::Other) | None => {
            CheckOutcome::Failed
        }
    }
}

fn check_run_state_bucket(state: Option<&CheckRunState>) -> Bucket {
    match state {
        Some(CheckRunState::Success | CheckRunState::Neutral | CheckRunState::Skipped) => {
            Bucket::Passed
        }
        Some(
            CheckRunState::InProgress
            | CheckRunState::Pending
            | CheckRunState::Queued
            | CheckRunState::Waiting,
        ) => Bucket::Running,
        _ => Bucket::Failed,
    }
}

fn status_state_bucket(state: Option<&StatusState>) -> Bucket {
    match state {
        Some(StatusState::Success) => Bucket::Passed,
        Some(StatusState::Expected | StatusState::Pending) => Bucket::Running,
        _ => Bucket::Failed,
    }
}

fn bucket(outcome: CheckOutcome) -> Bucket {
    match outcome {
        CheckOutcome::Passed | CheckOutcome::Neutral | CheckOutcome::Skipped => Bucket::Passed,
        CheckOutcome::Running | CheckOutcome::Queued => Bucket::Running,
        CheckOutcome::Failed | CheckOutcome::ActionRequired | CheckOutcome::Cancelled => {
            Bucket::Failed
        }
    }
}

#[cfg(test)]
mod tests;
