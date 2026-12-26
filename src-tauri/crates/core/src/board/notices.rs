//! What the person is told about, from the asks that were stored for the
//! first time.

use std::collections::{HashMap, HashSet};

use super::wording;
use crate::model::{
    AccountId, Ask, AskKind, Inbox, OpenPullRequest, PullRequestKey, Row, Settings, Timestamp,
};
use crate::outlet::Notice;
use crate::store::Raised;

const DAY: Timestamp = 86_400;
const EXCERPT_LIMIT: usize = 140;
const SEPARATE_LIMIT: usize = 3;

struct Group {
    pull_request: PullRequestKey,
    row: Row,
    first: Ask,
    more: i64,
}

pub(crate) fn build(
    inbox: &Inbox,
    raised: &[Raised],
    settings: &Settings,
    as_seen: &HashSet<AccountId>,
    now: Timestamp,
) -> Vec<Notice> {
    if !settings.notifications {
        return Vec::new();
    }
    let rows: HashMap<&PullRequestKey, &Row> =
        inbox.rows.iter().map(|row| (&row.key, row)).collect();
    let groups = collect_groups(raised, as_seen, &rows, now);
    let built: Vec<Notice> = groups.into_iter().map(notice_for_group).collect();
    if built.len() > SEPARATE_LIMIT {
        return vec![summary(&built)];
    }
    built
}

fn collect_groups(
    raised: &[Raised],
    as_seen: &HashSet<AccountId>,
    rows: &HashMap<&PullRequestKey, &Row>,
    now: Timestamp,
) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut by_pull_request: HashMap<String, usize> = HashMap::new();
    for raised in raised {
        let Some(row) = rows.get(&raised.pull_request) else {
            continue;
        };
        if row.is_duplicate || as_seen.contains(&raised.pull_request.account_id) {
            continue;
        }
        let Some(ask) = row
            .asks
            .iter()
            .find(|ask| ask.key == raised.ask.key && ask.is_new)
        else {
            continue;
        };
        if ask.kind == AskKind::UnsubmittedReview {
            continue;
        }
        if now.saturating_sub(ask.at) > DAY {
            continue;
        }
        if let Some(&index) = by_pull_request.get(&row.key.id) {
            groups[index].more += 1;
            continue;
        }
        by_pull_request.insert(row.key.id.clone(), groups.len());
        groups.push(Group {
            pull_request: row.key.clone(),
            row: (*row).clone(),
            first: ask.clone(),
            more: 0,
        });
    }
    groups
}

fn notice_for_group(group: Group) -> Notice {
    let mut title = wording::reason(&group.first, &group.row.base_branch);
    if group.more > 0 {
        title.push_str(&format!(", and {} more", group.more));
    }
    Notice {
        title,
        body: body(&group.row, &group.first),
        opens: Some(OpenPullRequest {
            pull_request: group.pull_request,
            ask: Some(group.first.key),
        }),
    }
}

fn summary(notices: &[Notice]) -> Notice {
    let more = notices.len() - SEPARATE_LIMIT;
    let mut body = String::new();
    for notice in notices.iter().take(SEPARATE_LIMIT) {
        body.push_str(&notice.title);
        body.push('\n');
    }
    body.push_str(&format!("and {more} more"));
    Notice {
        title: format!("{} pull requests need you", notices.len()),
        body,
        opens: None,
    }
}

fn body(row: &Row, ask: &Ask) -> String {
    let mut body = format!("{} ({}/{} #{})", row.title, row.owner, row.repo, row.number);
    let detail = if ask.kind == AskKind::ChecksFailed {
        (!ask.names.is_empty()).then(|| ask.names.join(", "))
    } else {
        ask.excerpt.clone().filter(|excerpt| !excerpt.is_empty())
    };
    if let Some(detail) = detail {
        body.push('\n');
        body.push_str(&wording::truncate(&detail, EXCERPT_LIMIT));
    }
    body
}
