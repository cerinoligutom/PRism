use std::time::{Duration, Instant};

use super::*;
use crate::derive::{is_valid_span, work};

fn standard_span() -> WorkSpan {
    WorkSpan {
        previous_from: 0,
        edges: vec![100, 200, 300],
    }
}

fn stats_of(past: &[PastPullRequest]) -> WorkStats {
    work(past, &standard_span())
}

fn yours(id: &str, opened_at: Timestamp) -> PastPullRequest {
    let mut pr = past_pull_request(id, "you", true);
    pr.opened_at = opened_at;
    pr.updated_at = opened_at;
    pr
}

fn reviewed(id: &str, author: &str) -> PastPullRequest {
    let mut pr = past_pull_request(id, author, false);
    pr.opened_at = 10;
    pr.updated_at = 10;
    pr
}

fn numbered(mut pr: PastPullRequest, number: i64) -> PastPullRequest {
    pr.number = number;
    pr.url = format!("https://github.com/acme/web/pull/{number}");
    pr
}

fn merged(mut pr: PastPullRequest, at: Timestamp) -> PastPullRequest {
    pr.state = State::Merged;
    pr.closed_at = Some(at);
    pr
}

fn with_avatar(mut person: Person, url: &str) -> Person {
    person.avatar_url = Some(url.into());
    person
}

#[test]
fn spans_need_two_to_four_hundred_increasing_edges_before_the_start() {
    let span = |previous_from, edges: Vec<Timestamp>| WorkSpan {
        previous_from,
        edges,
    };
    assert!(!is_valid_span(&span(0, vec![])));
    assert!(!is_valid_span(&span(0, vec![10])));
    assert!(is_valid_span(&span(9, vec![10, 20])));
    assert!(!is_valid_span(&span(10, vec![10, 20])));
    assert!(!is_valid_span(&span(11, vec![10, 20])));
    assert!(!is_valid_span(&span(0, vec![10, 10])));
    assert!(!is_valid_span(&span(0, vec![20, 10])));
    let mut edges: Vec<Timestamp> = (0..400).collect();
    assert!(is_valid_span(&span(-1, edges.clone())));
    edges.push(400);
    assert!(!is_valid_span(&span(-1, edges)));
}

#[test]
fn opened_merged_closed_and_lines_follow_the_time() {
    let mut closed = yours("closed", 60);
    closed.state = State::Closed;
    closed.closed_at = Some(150);
    let mut merged_before = merged(yours("merged_before", 20), 80);
    merged_before.additions = 2;
    merged_before.deletions = 1;
    let mut merged_now = merged(yours("merged_now", 120), 250);
    merged_now.additions = 10;
    merged_now.deletions = 4;
    let end = merged(yours("end", 130), 300);

    let stats = stats_of(&[
        yours("open_before", 50),
        closed,
        merged_before,
        merged_now,
        end,
    ]);

    assert_eq!(stats.now.opened, 2);
    assert_eq!(stats.now.merged, 1);
    assert_eq!(stats.now.closed, 1);
    assert_eq!(stats.now.additions, 10);
    assert_eq!(stats.now.deletions, 4);
    assert_eq!(stats.before.opened, 3);
    assert_eq!(stats.before.merged, 1);
    assert_eq!(stats.before.closed, 0);
    assert_eq!(stats.before.additions, 2);
    assert_eq!(stats.before.deletions, 1);
}

#[test]
fn merged_after_review_first_try_merge_seconds_and_merged_items() {
    let mut first = numbered(merged(yours("p1", 100), 250), 1);
    first.draft_changes = vec![draft_change(110, true), draft_change(150, false)];
    first.reviews = vec![past_review("ben", ReviewState::Approved, 200)];
    first.additions = 5;
    first.deletions = 1;

    let mut second = numbered(merged(yours("p2", 100), 260), 2);
    second.reviews = vec![
        past_review("cara", ReviewState::ChangesRequested, 180),
        past_review("ben", ReviewState::Approved, 220),
    ];

    let mut third = numbered(merged(yours("p3", 100), 240), 3);
    let mut bot_review = past_review("dependabot", ReviewState::Approved, 150);
    bot_review.author = Some(bot("dependabot"));
    third.reviews = vec![bot_review, past_review("you", ReviewState::Approved, 160)];

    let mut fourth = numbered(merged(yours("p4", 100), 230), 4);
    fourth.reviews = vec![
        past_review("ben", ReviewState::Commented, 150),
        past_review("ben", ReviewState::ChangesRequested, 240),
    ];

    let mut fifth = numbered(merged(yours("p5", 100), 270), 5);
    fifth.reviews = vec![past_review("dana", ReviewState::ChangesRequested, 270)];

    let stats = stats_of(&[first, second, third, fourth, fifth]);

    assert_eq!(stats.now.merged, 5);
    assert_eq!(stats.now.merged_after_review, 4);
    assert_eq!(stats.now.merged_first_try, 2);
    assert_eq!(stats.now.merge_seconds, Some(140));
    let numbers: Vec<(i64, Option<i64>, Option<ReviewState>)> = stats
        .merged
        .iter()
        .map(|item| (item.number, item.seconds, item.verdict))
        .collect();
    assert_eq!(
        numbers,
        vec![
            (5, Some(170), Some(ReviewState::ChangesRequested)),
            (2, Some(160), Some(ReviewState::ChangesRequested)),
            (1, Some(100), Some(ReviewState::Approved)),
            (3, Some(140), None),
            (4, Some(130), Some(ReviewState::Approved)),
        ]
    );
}

#[test]
fn ready_since_is_the_last_ready_change_or_opened_at() {
    let mut pr = merged(yours("p", 100), 200);
    pr.draft_changes = vec![
        draft_change(110, false),
        draft_change(120, true),
        draft_change(130, false),
    ];
    let stats = stats_of(&[pr]);
    assert_eq!(stats.now.merge_seconds, Some(70));

    let mut reopened_draft = merged(yours("draft", 100), 200);
    reopened_draft.draft_changes = vec![draft_change(110, false), draft_change(120, true)];
    let stats = stats_of(&[reopened_draft]);
    assert_eq!(stats.now.merge_seconds, Some(90));
}

#[test]
fn first_review_seconds_uses_the_first_review_by_another_person() {
    let span = WorkSpan {
        previous_from: 100,
        edges: vec![200, 300, 400],
    };
    let mut now_pr = yours("now", 10);
    now_pr.draft_changes = vec![draft_change(220, false)];
    let mut own_review = past_review("you", ReviewState::Approved, 210);
    own_review.author = Some(person("you"));
    let mut bot_review = past_review("dependabot", ReviewState::Approved, 215);
    bot_review.author = Some(bot("dependabot"));
    now_pr.reviews = vec![
        own_review,
        bot_review,
        past_review("ben", ReviewState::Approved, 250),
    ];

    let mut before_pr = yours("before", 10);
    before_pr.reviews = vec![
        past_review("ben", ReviewState::Approved, 150),
        past_review("cara", ReviewState::Approved, 260),
    ];

    let mut bots_only = yours("bots", 200);
    let mut bot_review = past_review("dependabot", ReviewState::Approved, 250);
    bot_review.author = Some(bot("dependabot"));
    bots_only.reviews = vec![bot_review, past_review("you", ReviewState::Approved, 260)];

    let stats = work(&[now_pr, before_pr, bots_only], &span);
    assert_eq!(stats.now.first_review_seconds, Some(30));
    assert_eq!(stats.before.first_review_seconds, Some(140));
}

#[test]
fn reviewed_verdicts_code_comments_and_reviewed_items() {
    let mut a = numbered(reviewed("a", "ben"), 1);
    a.reviews = vec![
        past_your_review(ReviewState::Commented, 180, 1),
        past_your_review(ReviewState::Approved, 200, 3),
        past_your_review(ReviewState::Commented, 220, 2),
    ];
    let mut b = numbered(reviewed("b", "ben"), 2);
    b.reviews = vec![
        past_your_review(ReviewState::Approved, 150, 0),
        past_your_review(ReviewState::ChangesRequested, 210, 4),
    ];
    let mut c = numbered(reviewed("c", "ben"), 3);
    c.reviews = vec![past_your_review(ReviewState::Dismissed, 160, 2)];
    let mut d = numbered(reviewed("d", "ben"), 4);
    d.reviews = vec![
        past_your_review(ReviewState::Approved, 170, 1),
        past_your_review(ReviewState::Dismissed, 230, 1),
    ];
    let mut e = reviewed("e", "ben");
    e.reviews = vec![past_your_review(ReviewState::Approved, 50, 5)];

    let stats = stats_of(&[a, b, c, d, e]);

    assert_eq!(stats.now.reviewed, 4);
    assert_eq!(stats.now.approved, 2);
    assert_eq!(stats.now.changes_requested, 1);
    assert_eq!(stats.now.commented, 1);
    assert_eq!(stats.now.code_comments, 14);
    assert_eq!(stats.before.reviewed, 1);
    assert_eq!(stats.before.approved, 1);
    assert_eq!(stats.before.code_comments, 5);
    let items: Vec<(i64, Timestamp, Option<i64>, Option<ReviewState>)> = stats
        .reviewed
        .iter()
        .map(|item| (item.number, item.at, item.seconds, item.verdict))
        .collect();
    assert_eq!(
        items,
        vec![
            (4, 230, None, Some(ReviewState::Approved)),
            (1, 220, None, Some(ReviewState::Approved)),
            (2, 210, None, Some(ReviewState::ChangesRequested)),
            (3, 160, None, Some(ReviewState::Commented)),
        ]
    );
}

#[test]
fn answer_seconds_pairs_requests_and_reviews_and_keeps_the_last_sample_per_item() {
    let answer_case = |id: &str, asks: &[Timestamp], reviews: Vec<PastReview>| {
        let number: i64 = id[1..].parse().unwrap();
        let mut pr = numbered(reviewed(id, "ben"), number);
        pr.asked_at = asks.to_vec();
        pr.reviews = reviews;
        pr
    };
    let p1 = answer_case(
        "p1",
        &[120],
        vec![past_your_review(ReviewState::Approved, 180, 0)],
    );
    let p2 = answer_case(
        "p2",
        &[110, 130],
        vec![past_your_review(ReviewState::Approved, 190, 0)],
    );
    let p3 = answer_case(
        "p3",
        &[100, 170],
        vec![
            past_your_review(ReviewState::Approved, 150, 0),
            past_your_review(ReviewState::Commented, 210, 0),
        ],
    );
    let mut p4 = answer_case(
        "p4",
        &[120],
        vec![past_your_review(ReviewState::Approved, 200, 0)],
    );
    p4.draft_changes = vec![draft_change(110, true), draft_change(160, false)];
    let mut p5 = answer_case(
        "p5",
        &[120],
        vec![past_your_review(ReviewState::Approved, 200, 0)],
    );
    p5.is_draft = true;
    let mut p6 = answer_case(
        "p6",
        &[120],
        vec![past_your_review(ReviewState::Approved, 200, 0)],
    );
    p6.draft_changes = vec![draft_change(100, true)];
    let mut p7 = answer_case(
        "p7",
        &[120],
        vec![past_your_review(ReviewState::Approved, 200, 0)],
    );
    p7.draft_changes = vec![draft_change(250, true)];
    let mut p8 = answer_case(
        "p8",
        &[120],
        vec![past_your_review(ReviewState::Approved, 200, 0)],
    );
    p8.draft_changes = vec![draft_change(50, false), draft_change(100, true)];
    let p9 = answer_case(
        "p9",
        &[],
        vec![past_your_review(ReviewState::Approved, 150, 0)],
    );
    let p10 = answer_case(
        "p10",
        &[250],
        vec![past_your_review(ReviewState::Approved, 150, 0)],
    );
    let p11 = answer_case(
        "p11",
        &[50],
        vec![
            past_your_review(ReviewState::Approved, 80, 0),
            past_your_review(ReviewState::Approved, 220, 0),
        ],
    );

    let stats = stats_of(&[p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11]);

    assert_eq!(stats.now.reviewed, 11);
    assert_eq!(stats.now.answer_seconds, Some(80));
    let seconds_for = |number: i64| {
        stats
            .reviewed
            .iter()
            .find(|item| item.number == number)
            .unwrap()
            .seconds
    };
    assert_eq!(seconds_for(1), Some(60));
    assert_eq!(seconds_for(3), Some(40));
    assert_eq!(seconds_for(9), None);
    assert_eq!(seconds_for(10), None);
    assert_eq!(seconds_for(11), None);
}

#[test]
fn medians_take_the_lower_middle() {
    let mut first = merged(yours("a", 150), 180);
    first.additions = 1;
    let second = merged(yours("b", 150), 200);

    let stats = stats_of(&[first, second]);
    assert_eq!(stats.now.merge_seconds, Some(30));

    let mut a = reviewed("ra", "ben");
    a.asked_at = vec![110];
    a.reviews = vec![past_your_review(ReviewState::Approved, 120, 0)];
    let mut b = reviewed("rb", "ben");
    b.asked_at = vec![110];
    b.reviews = vec![past_your_review(ReviewState::Approved, 140, 0)];
    let stats = stats_of(&[a, b]);
    assert_eq!(stats.now.answer_seconds, Some(10));

    let mut sa = yours("sa", 100);
    sa.reviews = vec![past_review("ben", ReviewState::Approved, 110)];
    let mut sb = yours("sb", 100);
    sb.reviews = vec![past_review("cara", ReviewState::Approved, 130)];
    let stats = stats_of(&[sa, sb]);
    assert_eq!(stats.now.first_review_seconds, Some(10));
}

#[test]
fn parts_follow_the_edges_and_add_up_to_the_totals() {
    let m1 = merged(yours("m1", 10), 100);
    let m2 = merged(yours("m2", 10), 200);
    let m3 = merged(yours("m3", 10), 300);
    let mut a = reviewed("a", "ben");
    a.reviews = vec![
        past_your_review(ReviewState::Approved, 150, 0),
        past_your_review(ReviewState::Commented, 250, 0),
    ];
    let mut b = reviewed("b", "ben");
    b.reviews = vec![past_your_review(ReviewState::Approved, 250, 0)];
    let mut c = reviewed("c", "ben");
    c.reviews = vec![past_your_review(ReviewState::Approved, 300, 0)];
    let mut d = reviewed("d", "ben");
    d.reviews = vec![
        past_your_review(ReviewState::Approved, 90, 0),
        past_your_review(ReviewState::Approved, 260, 0),
    ];

    let stats = stats_of(&[m1, m2, m3, a, b, c, d]);

    assert_eq!(stats.parts.len(), 2);
    assert_eq!(stats.parts[0].from, 100);
    assert_eq!(stats.parts[1].from, 200);
    assert_eq!(stats.parts[0].merged, 1);
    assert_eq!(stats.parts[1].merged, 1);
    assert_eq!(stats.parts[0].reviewed, 1);
    assert_eq!(stats.parts[1].reviewed, 2);
    assert_eq!(
        stats.parts.iter().map(|part| part.merged).sum::<i64>(),
        stats.now.merged
    );
    assert_eq!(
        stats.parts.iter().map(|part| part.reviewed).sum::<i64>(),
        stats.now.reviewed
    );
}

#[test]
fn repositories_merge_spellings_and_order_by_work_then_name() {
    let mut web_reviewed = reviewed("web_reviewed", "ben");
    web_reviewed.owner = "acme".into();
    web_reviewed.repo = "web".into();
    web_reviewed.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut web_first = numbered(merged(yours("web1", 150), 250), 1);
    web_first.owner = "Acme".into();
    web_first.repo = "Web".into();
    let mut web_second = numbered(merged(yours("web2", 200), 260), 2);
    web_second.owner = "ACME".into();
    web_second.repo = "web".into();
    let mut api = numbered(merged(yours("api", 190), 220), 3);
    api.repo = "api".into();
    let mut docs1 = reviewed("docs1", "ben");
    docs1.repo = "docs".into();
    docs1.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut docs2 = reviewed("docs2", "cara");
    docs2.repo = "docs".into();
    docs2.reviews = vec![past_your_review(ReviewState::Approved, 160, 0)];
    let mut tools = numbered(merged(yours("tools", 190), 230), 4);
    tools.owner = "beta".into();
    tools.repo = "tools".into();
    let mut tools_reviewed = reviewed("tools_reviewed", "ben");
    tools_reviewed.owner = "beta".into();
    tools_reviewed.repo = "tools".into();
    tools_reviewed.reviews = vec![past_your_review(ReviewState::Approved, 170, 0)];
    let mut closed = yours("closed", 100);
    closed.repo = "closed".into();
    closed.state = State::Closed;
    closed.closed_at = Some(220);

    let past = [
        web_reviewed,
        web_first,
        web_second,
        api,
        docs1,
        docs2,
        tools,
        tools_reviewed,
        closed,
    ];
    let stats = stats_of(&past);

    let names: Vec<(String, String, i64, i64, Option<i64>)> = stats
        .repositories
        .iter()
        .map(|repo| {
            (
                repo.owner.clone(),
                repo.name.clone(),
                repo.merged,
                repo.reviewed,
                repo.merge_seconds,
            )
        })
        .collect();
    assert_eq!(
        names,
        vec![
            ("acme".into(), "web".into(), 2, 1, Some(60)),
            ("acme".into(), "docs".into(), 0, 2, None),
            ("beta".into(), "tools".into(), 1, 1, Some(40)),
            ("acme".into(), "api".into(), 1, 0, Some(30)),
        ]
    );
}

#[test]
fn people_count_each_pull_request_once_and_skip_bots_you_and_deleted_accounts() {
    let mut y1 = yours("y1", 10);
    let mut second_ben = past_review("Ben", ReviewState::Approved, 160);
    second_ben.author = Some(person("Ben"));
    let mut bot_review = past_review("dependabot", ReviewState::Approved, 150);
    bot_review.author = Some(bot("dependabot"));
    y1.reviews = vec![
        past_review("ben", ReviewState::Approved, 150),
        second_ben,
        bot_review,
        past_review("you", ReviewState::Approved, 160),
    ];
    let mut y2 = yours("y2", 10);
    let mut ben_avatar = past_review("ben", ReviewState::Approved, 170);
    ben_avatar.author = Some(with_avatar(person("ben"), "https://example.test/ben.png"));
    y2.reviews = vec![ben_avatar, past_review("dana", ReviewState::Approved, 180)];
    let mut y3 = yours("y3", 10);
    y3.reviews = vec![past_review("ben", ReviewState::Approved, 50)];
    let mut y4 = yours("y4", 10);
    y4.reviews = vec![past_review("farah", ReviewState::Approved, 140)];

    let mut r1 = reviewed("r1", "ben");
    r1.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut r2 = reviewed("r2", "ben");
    r2.author = Some(with_avatar(person("ben"), "https://example.test/ben2.png"));
    r2.reviews = vec![past_your_review(ReviewState::Approved, 160, 0)];
    let mut r3 = reviewed("r3", "dependabot");
    r3.author = Some(bot("dependabot"));
    r3.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut r4 = reviewed("r4", "ghost");
    r4.author = None;
    r4.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut r5 = reviewed("r5", "cara");
    r5.reviews = vec![past_your_review(ReviewState::Approved, 170, 0)];
    let mut r6 = reviewed("r6", "dana");
    r6.reviews = vec![past_your_review(ReviewState::Approved, 50, 0)];

    let stats = stats_of(&[y1, y2, y3, y4, r1, r2, r3, r4, r5, r6]);

    let people: Vec<(String, i64, i64, bool)> = stats
        .people
        .iter()
        .map(|person| {
            (
                person.person.login.clone(),
                person.reviewed_yours,
                person.you_reviewed,
                person.person.avatar_url.is_some(),
            )
        })
        .collect();
    assert_eq!(
        people,
        vec![
            ("ben".into(), 2, 2, true),
            ("cara".into(), 0, 1, false),
            ("dana".into(), 1, 0, false),
            ("farah".into(), 1, 0, false),
        ]
    );
}

#[test]
fn duplicate_pull_requests_count_once_in_each_kind_and_the_first_wins() {
    let mut first = numbered(merged(yours("duplicate", 120), 250), 1);
    first.title = "first".into();
    first.additions = 11;
    let mut second = numbered(merged(yours("duplicate", 130), 260), 2);
    second.title = "second".into();
    second.additions = 22;
    let mut reviewed_first = numbered(reviewed("reviewed", "ben"), 3);
    reviewed_first.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];
    let mut reviewed_second = numbered(reviewed("reviewed", "cara"), 4);
    reviewed_second.reviews = vec![past_your_review(ReviewState::Approved, 160, 1)];
    let both_yours = numbered(merged(yours("both", 120), 240), 5);
    let mut both_reviewed = numbered(reviewed("both", "dana"), 5);
    both_reviewed.reviews = vec![past_your_review(ReviewState::Approved, 150, 0)];

    let stats = stats_of(&[
        first,
        second,
        reviewed_first,
        reviewed_second,
        both_yours,
        both_reviewed,
    ]);

    assert_eq!(stats.now.merged, 2);
    assert_eq!(stats.now.reviewed, 2);
    assert_eq!(stats.now.additions, 11 + 10);
    let titles: Vec<(&str, i64)> = stats
        .merged
        .iter()
        .map(|item| (item.title.as_str(), item.additions))
        .collect();
    assert_eq!(titles, vec![("first", 11), ("Add a thing", 10)]);
    assert_eq!(stats.reviewed.len(), 2);
    assert_eq!(stats.repositories.len(), 1);
    assert_eq!(stats.repositories[0].merged, 2);
    assert_eq!(stats.repositories[0].reviewed, 2);
    let people: Vec<(&str, i64)> = stats
        .people
        .iter()
        .map(|person| (person.person.login.as_str(), person.you_reviewed))
        .collect();
    assert_eq!(people, vec![("ben", 1), ("dana", 1)]);
    assert!(
        !stats
            .people
            .iter()
            .any(|person| person.person.login == "cara")
    );
}

#[test]
fn nothing_at_all_is_zeros_and_every_part_stays() {
    let stats = stats_of(&[]);
    assert_eq!(
        stats,
        WorkStats {
            now: WorkNumbers::default(),
            before: WorkNumbers::default(),
            parts: vec![
                WorkPart {
                    from: 100,
                    merged: 0,
                    reviewed: 0,
                },
                WorkPart {
                    from: 200,
                    merged: 0,
                    reviewed: 0,
                },
            ],
            repositories: Vec::new(),
            people: Vec::new(),
            merged: Vec::new(),
            reviewed: Vec::new(),
        }
    );
    let invalid = WorkSpan {
        previous_from: 0,
        edges: vec![10],
    };
    assert_eq!(work(&[], &invalid), WorkStats::default());
}

#[test]
#[ignore = "measures a release build; run with --release --ignored --nocapture"]
fn five_thousand_past_pull_requests_count_fast() {
    let mut past = Vec::with_capacity(5_000);
    for index in 0..5_000usize {
        let mut pr = if index % 2 == 0 {
            let mut pr = yours(&format!("PR_{index}"), 100 + (index as Timestamp % 1_000));
            if index % 4 == 0 {
                pr = merged(pr, 200 + (index as Timestamp % 1_000));
            }
            pr.draft_changes = vec![draft_change(120, true), draft_change(150, false)];
            pr.reviews = vec![past_review("ben", ReviewState::Approved, 250)];
            pr
        } else {
            let mut pr = reviewed(&format!("PR_{index}"), "ben");
            pr.asked_at = vec![120];
            pr.reviews = vec![past_your_review(
                ReviewState::Approved,
                150 + (index as Timestamp % 50),
                2,
            )];
            pr
        };
        pr.additions = 10;
        pr.deletions = 2;
        past.push(pr);
    }
    let span = WorkSpan {
        previous_from: 0,
        edges: vec![100, 200, 300],
    };
    let start = Instant::now();
    let stats = work(&past, &span);
    let elapsed = start.elapsed();
    assert_eq!(stats.now.reviewed, 2_500);
    println!(
        "5000 past pull requests: {:.2} ms",
        elapsed.as_secs_f64() * 1_000.0
    );
    assert!(
        elapsed < Duration::from_millis(100),
        "counting took {elapsed:?}"
    );
}
