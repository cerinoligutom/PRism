//! The words the notifications and the menu bar list use for an ask.

use crate::model::{Ask, AskKind};

pub(super) fn reason(ask: &Ask, base_branch: &str) -> String {
    let who = || {
        ask.person
            .as_ref()
            .map(|person| person.login.as_str())
            .unwrap_or("Someone")
    };
    match ask.kind {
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
        AskKind::UnsubmittedReview => "You haven't submitted your review".into(),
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
    }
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

pub(super) fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        let cut: String = text.chars().take(limit.saturating_sub(1)).collect();
        format!("{}…", cut.trim_end())
    }
}
