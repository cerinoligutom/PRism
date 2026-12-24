//! What one round should fetch, check and save.

use std::collections::HashMap;

use crate::github::{Discovered, Discovery};
use crate::model::{Found, State, Timestamp};
use crate::store::Known;

pub(crate) const CHECK_BATCH_SIZE: usize = 15;
pub(crate) const CHECK_BATCHES_AT_ONCE: usize = 3;
pub(crate) const CHECK_MAX: usize = 150;
pub(crate) const FETCH_BATCH_SIZE: usize = 5;
pub(crate) const FETCH_BATCHES_AT_ONCE: usize = 2;
pub(crate) const MISSING_GRACE_SECONDS: Timestamp = 600;
pub(crate) const MISSING_FORGET_SECONDS: Timestamp = 14 * 86_400;
pub(crate) const TEAMS_MAX_AGE_SECONDS: Timestamp = 3_600;
pub(crate) const PROGRESS_PUBLISH_SECONDS: Timestamp = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FetchItem {
    pub id: String,
    pub owner: String,
    pub repo: String,
    pub number: i64,
    pub updated_at: Timestamp,
    pub found: Found,
    pub involves: bool,
    pub known_state: Option<State>,
    pub known_archived: bool,
    pub has_facts: bool,
    pub missing_since: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckItem {
    pub id: String,
    pub missing: bool,
    pub involves: bool,
    pub archived: bool,
    pub found: Found,
    pub missing_since: Option<Timestamp>,
    pub can_forget: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Plan {
    pub fetch: Vec<FetchItem>,
    pub check: Vec<CheckItem>,
    pub found_updates: Vec<(String, Found)>,
    pub desired_found: HashMap<String, Found>,
    pub unreadable_repos: Vec<String>,
    pub forget_without_check: Vec<String>,
}

pub(crate) fn plan(
    known: &[Known],
    discovery: &Discovery,
    now: Timestamp,
    last_checked: &HashMap<String, Timestamp>,
) -> Plan {
    let known_by_id: HashMap<&str, &Known> =
        known.iter().map(|item| (item.id.as_str(), item)).collect();
    let discovered_by_id: HashMap<&str, &Discovered> = discovery
        .pull_requests
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let mut planned = Plan {
        unreadable_repos: discovery.unreadable.clone(),
        ..Plan::default()
    };
    for discovered in &discovery.pull_requests {
        plan_discovered(
            &mut planned,
            discovered,
            known_by_id.get(discovered.id.as_str()).copied(),
        );
    }
    plan_missing(&mut planned, known, &discovered_by_id, discovery, now);
    sort_fetch(&mut planned.fetch);
    sort_check(&mut planned.check, last_checked);
    planned.check.truncate(CHECK_MAX);
    planned
}

fn plan_discovered(planned: &mut Plan, discovered: &Discovered, known: Option<&Known>) {
    let desired = Found {
        missing_since: None,
        ..discovered.found
    };
    planned.desired_found.insert(discovered.id.clone(), desired);
    let involves = desired.involved || desired.team_review;
    let Some(known) = known else {
        planned.fetch.push(FetchItem {
            id: discovered.id.clone(),
            owner: discovered.owner.clone(),
            repo: discovered.repo.clone(),
            number: discovered.number,
            updated_at: discovered.updated_at,
            found: desired,
            involves,
            known_state: None,
            known_archived: false,
            has_facts: false,
            missing_since: None,
        });
        return;
    };
    if known.found != desired {
        planned.found_updates.push((discovered.id.clone(), desired));
    }
    if !known.has_facts || known.updated_at != discovered.updated_at {
        planned.fetch.push(FetchItem {
            id: discovered.id.clone(),
            owner: discovered.owner.clone(),
            repo: discovered.repo.clone(),
            number: discovered.number,
            updated_at: discovered.updated_at,
            found: desired,
            involves,
            known_state: Some(known.state),
            known_archived: known.is_archived,
            has_facts: known.has_facts,
            missing_since: None,
        });
    } else if !known.is_archived {
        planned.check.push(CheckItem {
            id: discovered.id.clone(),
            missing: false,
            involves,
            archived: false,
            found: desired,
            missing_since: None,
            can_forget: false,
        });
    }
}

fn plan_missing(
    planned: &mut Plan,
    known: &[Known],
    discovered_by_id: &HashMap<&str, &Discovered>,
    discovery: &Discovery,
    now: Timestamp,
) {
    for item in known {
        if discovered_by_id.contains_key(item.id.as_str()) || item.state != State::Open {
            continue;
        }
        let missing_since = item.found.missing_since.unwrap_or(now);
        let found = Found {
            missing_since: Some(missing_since),
            ..item.found
        };
        if found != item.found {
            planned.found_updates.push((item.id.clone(), found));
        }
        planned.desired_found.insert(item.id.clone(), found);
        let only_tracked = found.tracked && !found.involved && !found.team_review;
        let unreadable_repo = discovery
            .unreadable
            .iter()
            .any(|repo| same_repository(repo, &item.owner, &item.repo));
        let blocked = !discovery.is_complete || (only_tracked && unreadable_repo);
        let can_forget = !blocked && now.saturating_sub(missing_since) >= MISSING_GRACE_SECONDS;
        if item.has_facts {
            planned.check.push(CheckItem {
                id: item.id.clone(),
                missing: true,
                involves: found.involved || found.team_review,
                archived: item.is_archived,
                found,
                missing_since: Some(missing_since),
                can_forget,
            });
        } else if can_forget {
            planned.forget_without_check.push(item.id.clone());
        }
    }
}

fn sort_fetch(fetch: &mut [FetchItem]) {
    fetch.sort_by(|a, b| {
        b.involves
            .cmp(&a.involves)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn sort_check(check: &mut [CheckItem], last_checked: &HashMap<String, Timestamp>) {
    let when = |id: &str| last_checked.get(id).copied().unwrap_or(i64::MIN);
    check.sort_by(|a, b| {
        check_group(a)
            .cmp(&check_group(b))
            .then_with(|| when(&a.id).cmp(&when(&b.id)))
            .then_with(|| a.id.cmp(&b.id))
    });
}

fn check_group(item: &CheckItem) -> u8 {
    if item.missing {
        0
    } else if item.involves {
        1
    } else {
        2
    }
}

fn same_repository(repository: &str, owner: &str, repo: &str) -> bool {
    let Some((repo_owner, repo_name)) = repository.split_once('/') else {
        return false;
    };
    repo_owner.eq_ignore_ascii_case(owner) && repo_name.eq_ignore_ascii_case(repo)
}
