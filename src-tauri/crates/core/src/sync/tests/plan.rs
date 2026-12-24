use std::collections::HashMap;

use crate::github::{Discovered, Discovery};
use crate::model::{Found, State, Timestamp};
use crate::store::Known;
use crate::sync::plan::{self, CHECK_MAX, MISSING_FORGET_SECONDS, MISSING_GRACE_SECONDS};

use super::BASE;

fn known(
    id: &str,
    number: i64,
    state: State,
    updated_at: Timestamp,
    archived: bool,
    has_facts: bool,
    found: Found,
) -> Known {
    Known {
        id: id.into(),
        owner: "acme".into(),
        repo: "web".into(),
        number,
        state,
        updated_at,
        is_archived: archived,
        has_facts,
        found,
    }
}

fn open_known(id: &str, found: Found) -> Known {
    known(id, 1, State::Open, 1000, false, true, found)
}

fn hit(id: &str, number: i64, updated_at: Timestamp, found: Found) -> Discovered {
    Discovered {
        id: id.into(),
        owner: "acme".into(),
        repo: "web".into(),
        number,
        updated_at,
        found,
    }
}

fn make_discovery(hits: Vec<Discovered>) -> Discovery {
    Discovery {
        viewer: super::viewer("you"),
        pull_requests: hits,
        is_complete: true,
        unreadable: Vec::new(),
    }
}

fn found(involved: bool, team_review: bool, tracked: bool) -> Found {
    Found {
        involved,
        team_review,
        tracked,
        missing_since: None,
    }
}

fn empty_checked() -> HashMap<String, Timestamp> {
    HashMap::new()
}

#[test]
fn fetch_covers_new_changed_and_ones_without_facts() {
    let new = hit("PR_new", 1, 500, found(true, false, false));
    let changed = hit("PR_changed", 2, 600, found(true, false, false));
    let no_facts = hit("PR_nofacts", 3, 700, found(false, false, true));
    let unchanged = hit("PR_same", 4, 800, found(true, false, false));
    let archived = hit("PR_archived", 5, 900, found(false, false, true));
    let known = vec![
        known(
            "PR_changed",
            2,
            State::Open,
            550,
            false,
            true,
            found(true, false, false),
        ),
        known(
            "PR_nofacts",
            3,
            State::Open,
            700,
            false,
            false,
            found(false, false, true),
        ),
        known(
            "PR_same",
            4,
            State::Open,
            800,
            false,
            true,
            found(true, false, false),
        ),
        known(
            "PR_archived",
            5,
            State::Open,
            900,
            true,
            true,
            found(false, false, true),
        ),
    ];
    let found_plan = plan::plan(
        &known,
        &make_discovery(vec![new, changed, no_facts, unchanged, archived]),
        BASE,
        &empty_checked(),
    );
    let fetched: Vec<&str> = found_plan
        .fetch
        .iter()
        .map(|item| item.id.as_str())
        .collect();
    assert!(fetched.contains(&"PR_new"));
    assert!(fetched.contains(&"PR_changed"));
    assert!(fetched.contains(&"PR_nofacts"));
    assert!(!fetched.contains(&"PR_same"));
    assert!(!fetched.contains(&"PR_archived"));
    let checked: Vec<&str> = found_plan
        .check
        .iter()
        .map(|item| item.id.as_str())
        .collect();
    assert_eq!(checked, vec!["PR_same"]);
}

#[test]
fn found_updates_are_saved_only_when_they_differ() {
    let same = hit("PR_same", 1, 1000, found(true, false, false));
    let different = hit("PR_diff", 2, 1000, found(false, true, false));
    let known = vec![
        open_known("PR_same", found(true, false, false)),
        open_known("PR_diff", found(false, false, false)),
    ];
    let planned = plan::plan(
        &known,
        &make_discovery(vec![same, different]),
        BASE,
        &empty_checked(),
    );
    assert_eq!(planned.found_updates.len(), 1);
    assert_eq!(planned.found_updates[0].0, "PR_diff");
    assert_eq!(planned.found_updates[0].1, found(false, true, false));
}

#[test]
fn missing_open_pull_requests_get_missing_since_once_and_lose_it_when_found_again() {
    let missing = known(
        "PR_1",
        1,
        State::Open,
        1000,
        false,
        true,
        found(true, false, false),
    );
    let discovery = make_discovery(Vec::new());
    let first = plan::plan(
        std::slice::from_ref(&missing),
        &discovery,
        BASE,
        &empty_checked(),
    );
    assert_eq!(
        first.found_updates,
        vec![(
            "PR_1".into(),
            Found {
                missing_since: Some(BASE),
                ..found(true, false, false)
            }
        )]
    );
    assert_eq!(first.check.len(), 1);
    assert!(first.check[0].missing);
    assert_eq!(first.check[0].missing_since, Some(BASE));

    let already = Known {
        found: Found {
            missing_since: Some(BASE - 50),
            ..missing.found
        },
        ..missing.clone()
    };
    let second = plan::plan(&[already], &discovery, BASE, &empty_checked());
    assert!(second.found_updates.is_empty());
    assert_eq!(second.check[0].missing_since, Some(BASE - 50));

    let back = make_discovery(vec![hit("PR_1", 1, 1000, found(true, false, false))]);
    let returned = plan::plan(
        &[second_check_known(&missing, BASE - 50)],
        &back,
        BASE,
        &empty_checked(),
    );
    assert_eq!(
        returned.found_updates,
        vec![("PR_1".into(), found(true, false, false))]
    );
    assert!(returned.check.iter().all(|item| !item.missing));
}

fn second_check_known(known: &Known, missing_since: Timestamp) -> Known {
    Known {
        found: Found {
            missing_since: Some(missing_since),
            ..known.found
        },
        ..known.clone()
    }
}

#[test]
fn merged_and_closed_pull_requests_that_are_missing_are_left_alone() {
    let merged = known(
        "PR_merged",
        1,
        State::Merged,
        1000,
        false,
        true,
        found(true, false, false),
    );
    let closed = known(
        "PR_closed",
        2,
        State::Closed,
        1000,
        true,
        true,
        found(true, false, false),
    );
    let planned = plan::plan(
        &[merged, closed],
        &make_discovery(Vec::new()),
        BASE,
        &empty_checked(),
    );
    assert!(planned.fetch.is_empty());
    assert!(planned.check.is_empty());
    assert!(planned.found_updates.is_empty());
}

#[test]
fn fetch_order_puts_involved_first_then_most_recent() {
    let hits = vec![
        hit("PR_old_tracked", 1, 100, found(false, false, true)),
        hit("PR_old_involved", 2, 200, found(true, false, false)),
        hit("PR_new_tracked", 3, 900, found(false, false, true)),
        hit("PR_new_team", 4, 800, found(false, true, false)),
    ];
    let planned = plan::plan(&[], &make_discovery(hits), BASE, &empty_checked());
    let ids: Vec<&str> = planned.fetch.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "PR_new_team",
            "PR_old_involved",
            "PR_new_tracked",
            "PR_old_tracked"
        ]
    );
}

#[test]
fn check_order_is_missing_then_involved_then_others_by_oldest_check() {
    let missing = Known {
        found: Found {
            missing_since: Some(BASE),
            ..found(false, false, true)
        },
        ..open_known("PR_missing", found(false, false, true))
    };
    let involved = open_known("PR_involved", found(true, false, false));
    let tracked_a = open_known("PR_tracked_a", found(false, false, true));
    let tracked_b = open_known("PR_tracked_b", found(false, false, true));
    let discovery = make_discovery(vec![
        hit("PR_involved", 2, 1000, found(true, false, false)),
        hit("PR_tracked_a", 3, 1000, found(false, false, true)),
        hit("PR_tracked_b", 4, 1000, found(false, false, true)),
    ]);
    let mut checked = HashMap::new();
    checked.insert("PR_tracked_a".to_string(), BASE - 10);
    checked.insert("PR_tracked_b".to_string(), BASE - 100);
    let planned = plan::plan(
        &[tracked_a, tracked_b, involved, missing],
        &discovery,
        BASE,
        &checked,
    );
    let ids: Vec<&str> = planned.check.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(
        ids,
        vec!["PR_missing", "PR_involved", "PR_tracked_b", "PR_tracked_a"]
    );
}

#[test]
fn check_is_capped_at_150() {
    let known: Vec<Known> = (0..160)
        .map(|index| open_known(&format!("PR_{index:03}"), found(true, false, false)))
        .collect();
    let hits: Vec<Discovered> = (0..160)
        .map(|index| {
            hit(
                &format!("PR_{index:03}"),
                index,
                1000,
                found(true, false, false),
            )
        })
        .collect();
    let planned = plan::plan(&known, &make_discovery(hits), BASE, &empty_checked());
    assert_eq!(planned.check.len(), CHECK_MAX);
}

#[test]
fn missing_pull_requests_are_forgotten_after_ten_minutes_with_exceptions() {
    let missing_for = |since: Timestamp| Known {
        found: Found {
            missing_since: Some(since),
            ..found(false, false, true)
        },
        ..open_known("PR_1", found(false, false, true))
    };
    let just_before = missing_for(BASE - MISSING_GRACE_SECONDS + 1);
    let at_limit = missing_for(BASE - MISSING_GRACE_SECONDS);
    let planned = plan::plan(
        &[just_before],
        &make_discovery(Vec::new()),
        BASE,
        &empty_checked(),
    );
    assert!(!planned.check[0].can_forget);
    let planned = plan::plan(
        &[at_limit],
        &make_discovery(Vec::new()),
        BASE,
        &empty_checked(),
    );
    assert!(planned.check[0].can_forget);

    let mut incomplete = make_discovery(Vec::new());
    incomplete.is_complete = false;
    let planned = plan::plan(
        &[missing_for(BASE - MISSING_GRACE_SECONDS)],
        &incomplete,
        BASE,
        &empty_checked(),
    );
    assert!(!planned.check[0].can_forget);

    let tracked = missing_for(BASE - MISSING_GRACE_SECONDS);
    let mut unreadable = make_discovery(Vec::new());
    unreadable.unreadable = vec!["acme/web".into()];
    let planned = plan::plan(
        std::slice::from_ref(&tracked),
        &unreadable,
        BASE,
        &empty_checked(),
    );
    assert!(!planned.check[0].can_forget);

    let involved = Known {
        found: Found {
            missing_since: Some(BASE - MISSING_GRACE_SECONDS),
            ..found(true, false, true)
        },
        ..open_known("PR_involved", found(true, false, true))
    };
    let planned = plan::plan(&[involved], &unreadable, BASE, &empty_checked());
    assert!(planned.check[0].can_forget);
}

#[test]
fn unreadable_repositories_are_carried_through_plan() {
    let mut discovery = make_discovery(Vec::new());
    discovery.unreadable = vec!["acme/blocked".into()];
    let planned = plan::plan(&[], &discovery, BASE, &empty_checked());
    assert_eq!(planned.unreadable_repos, vec!["acme/blocked"]);
}

#[test]
fn far_missing_pull_requests_without_facts_can_be_forgotten() {
    let known = Known {
        has_facts: false,
        found: Found {
            missing_since: Some(BASE - MISSING_FORGET_SECONDS),
            ..found(false, false, false)
        },
        ..open_known("PR_1", found(false, false, false))
    };
    let planned = plan::plan(
        &[known],
        &make_discovery(Vec::new()),
        BASE,
        &empty_checked(),
    );
    assert_eq!(planned.forget_without_check, vec!["PR_1"]);
}

#[test]
fn desired_found_includes_missing_and_found_pull_requests() {
    let known = Known {
        found: Found {
            missing_since: Some(BASE - 5),
            ..found(false, false, true)
        },
        ..open_known("PR_missing", found(false, false, true))
    };
    let planned = plan::plan(
        &[known],
        &make_discovery(vec![hit("PR_1", 1, 1000, found(true, false, false))]),
        BASE,
        &empty_checked(),
    );
    assert_eq!(planned.desired_found["PR_1"], found(true, false, false));
    assert_eq!(
        planned.desired_found["PR_missing"].missing_since,
        Some(BASE - 5)
    );
}
