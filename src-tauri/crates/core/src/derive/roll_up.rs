//! Combining the rows of every account into one inbox.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::model::{Inbox, Row, Section};

pub(crate) fn roll_up(mut rows: Vec<Row>, revision: i64) -> Inbox {
    rows.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.key.account_id.cmp(&b.key.account_id))
            .then_with(|| a.key.id.cmp(&b.key.id))
    });

    let mut keepers: HashMap<String, usize> = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        let id = row.key.id.clone();
        match keepers.get(&id) {
            Some(&best) => {
                let ordering = compare_rows(&rows[best], row);
                if ordering == Ordering::Greater {
                    keepers.insert(id, index);
                }
            }
            None => {
                keepers.insert(id, index);
            }
        }
    }

    for (index, row) in rows.iter_mut().enumerate() {
        row.is_duplicate = keepers.get(&row.key.id).is_some_and(|&best| best != index);
    }
    let new_count = rows
        .iter()
        .filter(|row| row.is_new && !row.is_duplicate)
        .count() as i64;
    Inbox {
        revision,
        rows,
        new_count,
    }
}

fn compare_rows(a: &Row, b: &Row) -> Ordering {
    section_rank(a.section)
        .cmp(&section_rank(b.section))
        .then_with(|| b.is_new.cmp(&a.is_new))
        .then_with(|| a.key.account_id.cmp(&b.key.account_id))
}

fn section_rank(section: Option<Section>) -> usize {
    match section {
        None => Section::ALL.len(),
        Some(section) => Section::ALL
            .iter()
            .position(|item| *item == section)
            .unwrap_or(Section::ALL.len()),
    }
}
