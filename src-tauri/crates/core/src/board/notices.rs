//! What the person is told about, from the asks that were stored for the
//! first time.

use std::collections::{HashMap, HashSet};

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
    let built: Vec<Notice> = groups.into_iter().filter_map(notice_for_group).collect();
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

fn notice_for_group(group: Group) -> Option<Notice> {
    let mut title = title(&group.first, &group.row.base_branch)?;
    if group.more > 0 {
        title.push_str(&format!(", and {} more", group.more));
    }
    Some(Notice {
        title,
        body: body(&group.row, &group.first),
        opens: Some(OpenPullRequest {
            pull_request: group.pull_request,
            ask: Some(group.first.key),
        }),
    })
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
        body.push_str(&truncate(&detail, EXCERPT_LIMIT));
    }
    body
}

fn title(ask: &Ask, base_branch: &str) -> Option<String> {
    let who = || {
        ask.person
            .as_ref()
            .map(|person| person.login.as_str())
            .unwrap_or("Someone")
    };
    let title = match ask.kind {
        AskKind::Mention => format!("{} mentioned you{}", who(), in_place(ask)),
        AskKind::Reply => format!("{} replied{}", who(), in_place(ask)),
        AskKind::Thread => match place(ask) {
            Some(place) => format!("{} commented on {place}", who()),
            None => format!("{} commented", who()),
        },
        AskKind::Comment | AskKind::FollowUp => format!("{} commented", who()),
        AskKind::ReviewRequested => match &ask.person {
            Some(person) => format!("{} asked you to review", person.login),
            None => "You were asked to review".into(),
        },
        AskKind::ReviewAgain => match &ask.person {
            Some(person) => format!("{} asked you to review again", person.login),
            None => "You were asked to review again".into(),
        },
        AskKind::UnsubmittedReview => return None,
        AskKind::TeamReview => {
            let teams = if ask.names.is_empty() {
                "your team".to_string()
            } else {
                join_names(&ask.names)
            };
            format!("{} asked {} to review", who(), teams)
        }
        AskKind::ChangesRequested => format!("{} requested changes", who()),
        AskKind::ChecksFailed => {
            if ask.count == 1 {
                "1 check failed".into()
            } else {
                format!("{} checks failed", ask.count)
            }
        }
        AskKind::Conflicts => format!("Conflicts with {base_branch}"),
        AskKind::Behind => format!("Out of date with {base_branch}"),
        AskKind::Blocked => "A branch rule blocks the merge".into(),
        AskKind::Ready => {
            if ask.names.is_empty() {
                "Ready to merge".into()
            } else {
                format!("Approved by {}", join_names(&ask.names))
            }
        }
    };
    Some(title)
}

fn in_place(ask: &Ask) -> String {
    match place(ask) {
        Some(place) => format!(" in {place}"),
        None => String::new(),
    }
}

fn place(ask: &Ask) -> Option<String> {
    let path = ask.path.as_deref()?;
    let file = path.rsplit(['/', '\\']).next()?;
    if file.is_empty() {
        return None;
    }
    Some(match ask.line {
        Some(line) => format!("{file}:{line}"),
        None => file.to_string(),
    })
}

fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
        format!("{}…", cut.trim_end())
    }
}
