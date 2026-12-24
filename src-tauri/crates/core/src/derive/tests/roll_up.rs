use super::*;

use crate::derive::roll_up as derive_roll_up;

fn synthetic_row(
    account: AccountId,
    id: &str,
    section: Option<Section>,
    is_new: bool,
    updated: Timestamp,
) -> Row {
    let pr = theirs(id);
    let viewer = viewer();
    let signals = all_signals();
    let marks = Marks::new();
    let mut row = run_row_with(
        account,
        &pr,
        &viewer,
        &signals,
        Found::default(),
        None,
        &marks,
    );
    row.section = section;
    row.is_new = is_new;
    row.updated_at = updated;
    row
}

#[test]
fn rows_sort_by_updated_latest_first_then_by_key() {
    let rows = vec![
        synthetic_row(2, "a", None, false, 100),
        synthetic_row(1, "b", None, false, 200),
        synthetic_row(2, "a2", None, false, 200),
        synthetic_row(1, "a", None, false, 200),
    ];
    let inbox = derive_roll_up(rows, 7);

    let keys: Vec<(AccountId, &str)> = inbox
        .rows
        .iter()
        .map(|row| (row.key.account_id, row.key.id.as_str()))
        .collect();
    assert_eq!(keys, vec![(1, "a"), (1, "b"), (2, "a2"), (2, "a")]);
    assert_eq!(inbox.revision, 7);
}

#[test]
fn duplicate_pull_requests_keep_the_earliest_section_in_the_all_order() {
    let mut order: Vec<Option<Section>> = Section::ALL.iter().copied().map(Some).collect();
    order.push(None);
    for pair in order.windows(2) {
        let earlier = pair[0];
        let later = pair[1];
        let rows = vec![
            synthetic_row(1, "p", later, true, 200),
            synthetic_row(2, "p", earlier, false, 100),
        ];
        let inbox = derive_roll_up(rows, 1);
        let keeper = inbox
            .rows
            .iter()
            .find(|row| !row.is_duplicate)
            .expect("keeper");
        assert_eq!(keeper.key.account_id, 2, "{earlier:?} vs {later:?}");
        assert_eq!(keeper.section, earlier);
        assert_eq!(inbox.rows.iter().filter(|row| row.is_duplicate).count(), 1);
    }
}

#[test]
fn duplicate_pull_requests_prefer_new_then_the_lowest_account() {
    let rows = vec![
        synthetic_row(3, "p", Some(Section::NeedsReply), false, 300),
        synthetic_row(2, "p", Some(Section::NeedsReply), true, 300),
        synthetic_row(1, "p", Some(Section::NeedsReply), false, 300),
    ];
    let inbox = derive_roll_up(rows, 1);
    let keeper = inbox
        .rows
        .iter()
        .find(|row| !row.is_duplicate)
        .expect("keeper");
    assert_eq!(keeper.key.account_id, 2);

    let rows = vec![
        synthetic_row(3, "p", Some(Section::NeedsReply), true, 300),
        synthetic_row(1, "p", Some(Section::NeedsReply), true, 300),
        synthetic_row(2, "p", Some(Section::NeedsReply), true, 300),
    ];
    let inbox = derive_roll_up(rows, 1);
    let keeper = inbox
        .rows
        .iter()
        .find(|row| !row.is_duplicate)
        .expect("keeper");
    assert_eq!(keeper.key.account_id, 1);
}

#[test]
fn new_count_only_counts_new_rows_that_are_not_duplicates() {
    let rows = vec![
        synthetic_row(1, "p", Some(Section::NeedsAction), true, 300),
        synthetic_row(2, "p", Some(Section::NeedsReply), true, 300),
        synthetic_row(1, "q", Some(Section::NeedsAction), true, 200),
        synthetic_row(1, "r", Some(Section::NeedsAction), false, 100),
    ];
    let inbox = derive_roll_up(rows, 9);

    assert_eq!(inbox.new_count, 2);
    assert_eq!(inbox.rows.len(), 4);
    let duplicated: Vec<&Row> = inbox.rows.iter().filter(|row| row.is_duplicate).collect();
    assert_eq!(duplicated.len(), 1);
    assert_eq!(duplicated[0].key.account_id, 1);
    assert_eq!(duplicated[0].key.id, "p");
}
