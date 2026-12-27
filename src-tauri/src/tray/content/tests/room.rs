use prism_core::model::{Section, TrayLayout};
use prism_core::outlet::{Shortlist, ShortlistSection};

use super::super::*;
use super::support::*;

fn five_sections() -> Vec<ShortlistSection> {
    [
        (Section::NeedsReply, 101),
        (Section::NeedsReview, 102),
        (Section::NeedsAction, 103),
        (Section::ReadyToMerge, 104),
        (Section::TeamReview, 105),
    ]
    .into_iter()
    .map(|(kind, number)| section(kind, vec![pr(number, false)]))
    .collect()
}

fn fit_fixture(layout: TrayLayout) -> Shortlist {
    shortlist(
        look(layout, 15),
        (1..=8).map(|number| pr(number, true)).collect(),
        (101..=107).map(|number| pr(number, false)).collect(),
        vec![
            section(
                Section::NeedsReply,
                (1..=4)
                    .map(|number| pr(number, true))
                    .chain((101..=103).map(|number| pr(number, false)))
                    .collect(),
            ),
            section(
                Section::NeedsReview,
                (5..=8)
                    .map(|number| pr(number, true))
                    .chain((104..=107).map(|number| pr(number, false)))
                    .collect(),
            ),
        ],
    )
}

fn entry_number(entry: &Entry) -> Option<i64> {
    entry.title.strip_prefix("Pull request ")?.parse().ok()
}

fn entry_numbers(items: &[MenuItem]) -> Vec<i64> {
    let mut numbers = Vec::new();
    for item in items {
        match item {
            MenuItem::Entry(entry) => {
                if let Some(number) = entry_number(entry) {
                    numbers.push(number);
                }
            }
            MenuItem::Submenu(submenu) => numbers.extend(entry_numbers(&submenu.items)),
            MenuItem::Heading(_) | MenuItem::Separator | MenuItem::Text { .. } => {}
        }
    }
    numbers
}

#[test]
fn folded_with_room_shows_ten_new_ones_and_five_more() {
    let list = shortlist(
        look(TrayLayout::Folded, 15),
        (1..=15).map(|number| pr(number, true)).collect(),
        Vec::new(),
        five_sections(),
    );
    let content = build_with_room(&list, &[idle_status()], System::Linux, NOW, Some(22));
    assert_eq!(content.items.len(), 22);

    let new_rows: Vec<i64> = content
        .items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Entry(entry) => entry_number(entry),
            _ => None,
        })
        .collect();
    assert_eq!(new_rows, (1..=10).collect::<Vec<_>>());
    let more = content
        .items
        .iter()
        .find_map(|item| match item {
            MenuItem::Submenu(submenu) if submenu.title == "5 more" => Some(submenu),
            _ => None,
        })
        .expect("the more submenu");
    assert_eq!(entry_numbers(&more.items), (11..=15).collect::<Vec<_>>());
    let sections = content
        .items
        .iter()
        .filter(|item| matches!(item, MenuItem::Submenu(submenu) if submenu.count.is_some()))
        .count();
    assert_eq!(sections, 5);
}

#[test]
fn sections_and_list_fit_and_lose_nothing() {
    let rooms = [8, 10, 12, 15, 18, 22];
    let mut expected: Vec<i64> = (1..=8).chain(101..=107).collect();
    expected.sort();
    for layout in [TrayLayout::Sections, TrayLayout::List] {
        for room in rooms {
            let content = build_with_room(
                &fit_fixture(layout),
                &[idle_status()],
                System::Linux,
                NOW,
                Some(room),
            );
            assert!(
                content.items.len() <= room,
                "{layout:?} {room}: {}",
                content.items.len()
            );
            let mut numbers = entry_numbers(&content.items);
            numbers.sort();
            assert_eq!(numbers, expected, "{layout:?} {room}");
        }
    }
}

#[test]
fn a_room_too_small_still_shows_one_pull_request_and_the_actions() {
    for layout in [TrayLayout::Folded, TrayLayout::Sections, TrayLayout::List] {
        let content = build_with_room(
            &fit_fixture(layout),
            &[idle_status()],
            System::Linux,
            NOW,
            Some(0),
        );
        let entries = content
            .items
            .iter()
            .filter(|item| matches!(item, MenuItem::Entry(_)))
            .count();
        assert_eq!(entries, 1, "{layout:?}");
        assert!(content.items.ends_with(&actions()), "{layout:?}");
    }
}

#[test]
fn without_a_room_nothing_changes() {
    for layout in [TrayLayout::Folded, TrayLayout::Sections, TrayLayout::List] {
        let list = fit_fixture(layout);
        let plain = build(&list, &[idle_status()], System::Linux, NOW);
        let roomless = build_with_room(&list, &[idle_status()], System::Linux, NOW, None);
        assert_eq!(roomless, plain, "{layout:?}");
    }
}
